use std::collections::HashMap;
use std::net::{IpAddr, SocketAddr};
use std::panic::AssertUnwindSafe;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use axum::body::Body;
use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::{ConnectInfo, State};
use axum::http::{header, HeaderMap, HeaderValue, StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::Router;
use base64::engine::general_purpose::STANDARD as BASE64;
use base64::Engine;
use ed25519_dalek::{Signer, SigningKey};
use futures_util::{SinkExt, StreamExt};
use include_dir::{include_dir, Dir};
use korsosql_translate::{changed_tables, translate, translate_as, Action};
use rand::rngs::OsRng;
use rand::seq::SliceRandom;
use rand::Rng;
use serde::{Deserialize, Serialize};
use serde_json::json;
use sha2::{Digest, Sha256};
use tokio::sync::{mpsc, Notify};
use tower_http::compression::CompressionLayer;
use tower_http::set_header::SetResponseHeaderLayer;

static SITE: Dir = include_dir!("$CARGO_MANIFEST_DIR/../_site");

const APP_TABLES: &[(&str, &[Action])] = &[
    ("steissin_piikki", &[Action::Insert, Action::Update]),
    ("asukkaat", &[Action::Insert, Action::Delete]),
];
const MAX_CHANGE_BYTES: usize = 8 * 1024;
const MAX_LOG_BYTES: usize = 4 * 1024 * 1024;
const MAX_SIGNAL_BYTES: usize = 16 * 1024;
const MAX_MESSAGE_BYTES: usize = 32 * 1024;
const MAX_CLIENTS: usize = 1000;
const MAX_CLIENTS_PER_NETWORK: usize = 16;
const OUTBOX_MESSAGES: usize = 512;
const HELLO_TIMEOUT: Duration = Duration::from_secs(10);
const BOOTSTRAP_PEERS: usize = 4;
const SUBMIT_BURST: f64 = 10.0;
const SUBMITS_PER_SECOND: f64 = 2.0;
const SIGNAL_BURST: f64 = 60.0;
const SIGNALS_PER_SECOND: f64 = 30.0;
const STUN_BURST: f64 = 600.0;
const STUN_REPLIES_PER_SECOND: f64 = 300.0;

const FIRST_NAMES: &[&str] = &[
    "Aino", "Aleksi", "Anna", "Antero", "Anneli", "Antti", "Ari", "Arja", "Arto", "Eija", "Eino", "Eila", "Elina",
    "Emilia", "Erkki", "Esa", "Eveliina", "Hanna", "Hannu", "Harri", "Heikki", "Heli", "Helmi", "Hilkka", "Ilkka",
    "Irma", "Jaana", "Jani", "Janne", "Jari", "Jarmo", "Jenni", "Joni", "Jonna", "Jorma", "Jouni", "Juha", "Juho",
    "Jukka", "Jussi", "Kaarina", "Kai", "Kaija", "Kalevi", "Kalle", "Kari", "Katja", "Kimmo", "Kirsi", "Kristiina",
    "Lahja", "Lasse", "Laura", "Leena", "Liisa", "Lotta", "Maija", "Marika", "Markku", "Marko", "Marja", "Matti",
    "Merja", "Mika", "Mikko", "Minna", "Mirja", "Niina", "Niko", "Noora", "Olavi", "Oskari", "Outi", "Paavo",
    "Pasi", "Pekka", "Petri", "Petteri", "Pia", "Pirjo", "Raija", "Raimo", "Reijo", "Riikka", "Riitta", "Risto",
    "Ritva", "Saara", "Sami", "Sanna", "Sari", "Satu", "Seppo", "Siiri", "Simo", "Sirpa", "Sofia", "Taina",
    "Tapani", "Tapio", "Tarja", "Teemu", "Terhi", "Timo", "Tiina", "Toni", "Tuomas", "Tuula", "Tuuli", "Ulla",
    "Unto", "Vappu", "Veikko", "Venla", "Ville", "Väinö", "Ylermi",
];

const SURNAMES: &[&str] = &[
    "Aaltonen", "Ahonen", "Anttila", "Eskola", "Hakala", "Halonen", "Hämäläinen", "Heikkilä", "Heikkinen",
    "Heinonen", "Hiltunen", "Hirvonen", "Holopainen", "Huttunen", "Hyvönen", "Häkkinen", "Jokinen", "Juntunen",
    "Järvinen", "Kallio", "Karjalainen", "Kärkkäinen", "Kauppinen", "Kemppainen", "Kettunen", "Kinnunen", "Kivelä",
    "Koivisto", "Koskinen", "Kurki", "Laaksonen", "Laine", "Lahtinen", "Lappalainen", "Lehtinen", "Lehtonen",
    "Leinonen", "Leppänen", "Lindholm", "Lindroos", "Manninen", "Mattila", "Miettinen", "Mustonen", "Mäkelä",
    "Mäkinen", "Niemi", "Nieminen", "Nurmi", "Ojala", "Oksanen", "Partanen", "Pelkonen", "Peltonen", "Pesonen",
    "Pitkänen", "Pulkkinen", "Rantanen", "Räsänen", "Saarinen", "Salminen", "Salo", "Salonen", "Savolainen",
    "Seppälä", "Sirola", "Suominen", "Tanskanen", "Tikkanen", "Toivonen", "Turunen", "Tuominen", "Vainio",
    "Valtonen", "Vartiainen", "Virtanen", "Väisänen", "Ylönen", "Östman",
];

struct Options {
    bind: SocketAddr,
    stun_bind: Option<SocketAddr>,
    stun_url: Option<String>,
    seeds: Vec<PathBuf>,
    reset_at: (u32, u32),
    trust_proxy: bool,
    writer_token: Option<String>,
    max_changes: usize,
}

struct Shared {
    options: Options,
    state: Mutex<Inner>,
}

struct Inner {
    epoch: String,
    key: SigningKey,
    seed: String,
    ops: Vec<Op>,
    log_bytes: usize,
    clients: HashMap<String, Client>,
    networks: HashMap<String, Network>,
    connections: usize,
}

struct Client {
    name: String,
    owner: String,
    group: String,
    writer: bool,
    outbox: mpsc::Sender<String>,
    kick: Arc<Notify>,
    signals: Bucket,
}

struct Network {
    connections: usize,
    submits: Bucket,
}

struct Bucket {
    allowance: f64,
    last: Instant,
}

impl Bucket {
    fn full(burst: f64) -> Self {
        Bucket { allowance: burst, last: Instant::now() }
    }

    fn take(&mut self, burst: f64, per_second: f64) -> bool {
        let now = Instant::now();
        self.allowance = (self.allowance + now.duration_since(self.last).as_secs_f64() * per_second).min(burst);
        self.last = now;
        if self.allowance < 1.0 {
            return false;
        }
        self.allowance -= 1.0;
        true
    }
}

#[derive(Clone, Serialize)]
struct Op {
    epoch: String,
    seq: u64,
    time: String,
    author: String,
    owner: String,
    writer: bool,
    korso: String,
    signature: String,
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum Incoming {
    Hello { token: Option<String>, session: Option<String> },
    Submit { request: u64, korso: String },
    Signal { to: String, data: serde_json::Value },
}

#[tokio::main]
async fn main() {
    let options = parse_options();
    let seed = load_seed(&options.seeds).unwrap_or_else(|e| {
        eprintln!("korsosql-server: {e}");
        std::process::exit(2);
    });
    let bind = options.bind;
    let shared = Arc::new(Shared {
        options,
        state: Mutex::new(Inner {
            epoch: new_epoch(),
            key: SigningKey::generate(&mut OsRng),
            seed,
            ops: Vec::new(),
            log_bytes: 0,
            clients: HashMap::new(),
            networks: HashMap::new(),
            connections: 0,
        }),
    });
    tokio::spawn(nightly_reset(shared.clone()));
    if let Some(stun_bind) = shared.options.stun_bind {
        let socket = tokio::net::UdpSocket::bind(stun_bind).await.unwrap_or_else(|e| {
            eprintln!("korsosql-server: can't listen for STUN on {stun_bind}: {e}");
            std::process::exit(2);
        });
        println!("korsosql-server answering STUN on udp://{stun_bind}");
        tokio::spawn(stun_server(socket));
    }
    let site = Router::new()
        .route("/api/seed", get(seed_handler))
        .fallback(static_handler)
        .layer(CompressionLayer::new());
    let app = Router::new()
        .route("/p2p", get(socket_handler))
        .merge(site)
        .layer(SetResponseHeaderLayer::overriding(
            header::HeaderName::from_static("cross-origin-opener-policy"),
            HeaderValue::from_static("same-origin"),
        ))
        .layer(SetResponseHeaderLayer::overriding(
            header::HeaderName::from_static("cross-origin-embedder-policy"),
            HeaderValue::from_static("require-corp"),
        ))
        .layer(SetResponseHeaderLayer::overriding(
            header::HeaderName::from_static("cross-origin-resource-policy"),
            HeaderValue::from_static("same-origin"),
        ))
        .layer(SetResponseHeaderLayer::overriding(
            header::HeaderName::from_static("x-content-type-options"),
            HeaderValue::from_static("nosniff"),
        ))
        .with_state(shared);
    let listener = tokio::net::TcpListener::bind(bind).await.unwrap_or_else(|e| {
        eprintln!("korsosql-server: can't listen on {bind}: {e}");
        std::process::exit(2);
    });
    println!("korsosql-server listening on http://{bind}");
    axum::serve(listener, app.into_make_service_with_connect_info::<SocketAddr>())
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await
        .expect("server failed");
}

fn parse_options() -> Options {
    let mut options = Options {
        bind: "127.0.0.1:8080".parse().expect("default address"),
        stun_bind: None,
        stun_url: None,
        seeds: Vec::new(),
        reset_at: (4, 0),
        trust_proxy: false,
        writer_token: std::env::var("KORSOSQL_WRITER_TOKEN").ok().filter(|t| !t.is_empty()),
        max_changes: 5000,
    };
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        let mut value = |name: &str| args.next().unwrap_or_else(|| usage(&format!("{name} needs a value")));
        match arg.as_str() {
            "--bind" => options.bind = value("--bind").parse().unwrap_or_else(|_| usage("--bind needs an address like 127.0.0.1:8080")),
            "--seed" => options.seeds.push(PathBuf::from(value("--seed"))),
            "--stun" => options.stun_bind = Some(value("--stun").parse().unwrap_or_else(|_| usage("--stun needs an address like [::]:3478"))),
            "--stun-url" => options.stun_url = Some(value("--stun-url")),
            "--reset-at" => options.reset_at = parse_time(&value("--reset-at")).unwrap_or_else(|| usage("--reset-at needs a time like 04:00")),
            "--trust-proxy" => options.trust_proxy = true,
            "--max-changes" => options.max_changes = value("--max-changes").parse().unwrap_or_else(|_| usage("--max-changes needs a number")),
            "--help" | "-h" => usage(""),
            other => usage(&format!("unknown option {other}")),
        }
    }
    options
}

fn usage(problem: &str) -> ! {
    if !problem.is_empty() {
        eprintln!("korsosql-server: {problem}\n");
    }
    eprintln!(
        "usage: korsosql-server [--bind ADDR] [--seed FILE]... [--reset-at HH:MM] [--trust-proxy] [--max-changes N] [--stun ADDR] [--stun-url URL]\n\n\
         --bind ADDR       address to listen on (default 127.0.0.1:8080)\n\
         --seed FILE       KorsoSQL file loaded on every reset, in order (default: the built-in Steissi data)\n\
         --reset-at HH:MM  daily reset time in the server's local time (default 04:00)\n\
         --trust-proxy     take the client address from X-Forwarded-For (use behind Caddy)\n\
         --max-changes N   shared changes allowed between resets (default 5000)\n\
         --stun ADDR       also answer STUN binding requests on this UDP address, e.g. [::]:3478\n\
         --stun-url URL    STUN server browsers should use, e.g. stun:korsosql.256.fi:3478\n\n\
         KORSOSQL_WRITER_TOKEN  token that lets a browser delete rows and drop tables"
    );
    std::process::exit(if problem.is_empty() { 0 } else { 2 });
}

fn parse_time(text: &str) -> Option<(u32, u32)> {
    let (hours, minutes) = text.split_once(':')?;
    let (hours, minutes) = (hours.parse().ok()?, minutes.parse().ok()?);
    (hours < 24 && minutes < 60).then_some((hours, minutes))
}

fn load_seed(files: &[PathBuf]) -> Result<String, String> {
    if files.is_empty() {
        let parts = ["try/steissi.ksql", "try/steissi-1337.ksql"]
            .iter()
            .map(|path| SITE.get_file(path).and_then(|f| f.contents_utf8()).ok_or(format!("built-in seed {path} is missing")))
            .collect::<Result<Vec<_>, _>>()?;
        return Ok(parts.join("\n"));
    }
    let mut seed = String::new();
    for file in files {
        let text = std::fs::read_to_string(file).map_err(|e| format!("can't read seed {}: {e}", file.display()))?;
        translate(&text, None).map_err(|e| format!("seed {} doesn't translate: {e}", file.display()))?;
        seed.push_str(&text);
        seed.push('\n');
    }
    Ok(seed)
}

fn new_epoch() -> String {
    format!("{:016x}", rand::thread_rng().gen::<u64>())
}

fn lock(shared: &Shared) -> MutexGuard<'_, Inner> {
    shared.state.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

async fn nightly_reset(shared: Arc<Shared>) {
    loop {
        tokio::time::sleep(until_next(shared.options.reset_at)).await;
        reset(&shared);
    }
}

fn until_next((hours, minutes): (u32, u32)) -> Duration {
    let now = chrono::Local::now();
    let today = now.date_naive().and_hms_opt(hours, minutes, 0).expect("valid time");
    let mut next = today.and_local_timezone(chrono::Local).earliest().unwrap_or(now);
    if next <= now {
        next = (today + chrono::Duration::days(1)).and_local_timezone(chrono::Local).earliest().unwrap_or(now + chrono::Duration::days(1));
    }
    (next - now).to_std().unwrap_or(Duration::from_secs(60))
}

fn reset(shared: &Shared) {
    let seed = load_seed(&shared.options.seeds);
    let mut state = lock(shared);
    match seed {
        Ok(seed) => state.seed = seed,
        Err(e) => eprintln!("korsosql-server: keeping the old seed: {e}"),
    }
    state.epoch = new_epoch();
    state.key = SigningKey::generate(&mut OsRng);
    state.ops.clear();
    state.log_bytes = 0;
    let message = json!({
        "type": "reset",
        "epoch": state.epoch,
        "public_key": BASE64.encode(state.key.verifying_key().as_bytes()),
    })
    .to_string();
    broadcast(&state, &message);
    println!("korsosql-server: reset to the seed, epoch {}", state.epoch);
}

async fn seed_handler(State(shared): State<Arc<Shared>>) -> Response {
    let (epoch, seed) = {
        let state = lock(&shared);
        (state.epoch.clone(), state.seed.clone())
    };
    Response::builder()
        .header(header::CONTENT_TYPE, "text/plain; charset=utf-8")
        .header(header::CACHE_CONTROL, "no-store")
        .header("x-korso-epoch", epoch)
        .body(Body::from(seed))
        .expect("seed response")
}

async fn static_handler(uri: Uri) -> Response {
    let path = uri.path().trim_start_matches('/');
    let candidates = if path.is_empty() || path.ends_with('/') {
        vec![format!("{path}index.html")]
    } else {
        vec![path.to_string(), format!("{path}/index.html")]
    };
    for candidate in &candidates {
        if candidate.contains("..") {
            break;
        }
        if let Some(file) = SITE.get_file(candidate) {
            if !path.is_empty() && !path.ends_with('/') && candidate.ends_with("/index.html") {
                return Response::builder()
                    .status(StatusCode::PERMANENT_REDIRECT)
                    .header(header::LOCATION, format!("/{path}/"))
                    .body(Body::empty())
                    .expect("redirect");
            }
            return file_response(candidate, file.contents(), StatusCode::OK);
        }
    }
    let missing = SITE.get_file("404.html").map(|f| f.contents()).unwrap_or("Ei löytyny.".as_bytes());
    file_response("404.html", missing, StatusCode::NOT_FOUND)
}

fn file_response(path: &str, contents: &'static [u8], status: StatusCode) -> Response {
    let content_type = match path.rsplit('.').next() {
        Some("ksql" | "txt") => "text/plain; charset=utf-8".to_string(),
        Some("md") => "text/markdown; charset=utf-8".to_string(),
        Some("wasm") => "application/wasm".to_string(),
        Some("js") => "text/javascript; charset=utf-8".to_string(),
        Some("html") => "text/html; charset=utf-8".to_string(),
        Some("css") => "text/css; charset=utf-8".to_string(),
        _ => mime_guess::from_path(path).first_or_octet_stream().to_string(),
    };
    let cache = if path.starts_with("vendor/") { "public, max-age=604800" } else { "no-cache" };
    Response::builder()
        .status(status)
        .header(header::CONTENT_TYPE, content_type)
        .header(header::CACHE_CONTROL, cache)
        .body(Body::from(contents))
        .expect("file response")
}

async fn socket_handler(
    upgrade: WebSocketUpgrade,
    State(shared): State<Arc<Shared>>,
    ConnectInfo(address): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
) -> Response {
    let group = client_group(&shared.options, address, &headers);
    if !reserve_connection(&shared, &group) {
        return (StatusCode::TOO_MANY_REQUESTS, "Liikaa yhteyksiä. Yritä hetken päästä uudestaan.").into_response();
    }
    upgrade
        .max_message_size(MAX_MESSAGE_BYTES)
        .max_frame_size(MAX_MESSAGE_BYTES)
        .on_failed_upgrade({
            let shared = shared.clone();
            let group = group.clone();
            move |_| release_connection(&shared, &group)
        })
        .on_upgrade(move |socket| client_session(socket, shared, group))
}

fn client_group(options: &Options, address: SocketAddr, headers: &HeaderMap) -> String {
    let forwarded = options
        .trust_proxy
        .then(|| headers.get("x-forwarded-for")?.to_str().ok()?.split(',').next()?.trim().parse::<IpAddr>().ok())
        .flatten();
    match forwarded.unwrap_or(address.ip()) {
        IpAddr::V4(ip) => ip.to_string(),
        IpAddr::V6(ip) => {
            if let Some(v4) = ip.to_ipv4_mapped() {
                return v4.to_string();
            }
            let s = ip.segments();
            format!("{:x}:{:x}:{:x}:{:x}::/64", s[0], s[1], s[2], s[3])
        }
    }
}

fn reserve_connection(shared: &Shared, group: &str) -> bool {
    let mut state = lock(shared);
    if state.connections >= MAX_CLIENTS {
        return false;
    }
    let network = state
        .networks
        .entry(group.to_string())
        .or_insert_with(|| Network { connections: 0, submits: Bucket::full(SUBMIT_BURST) });
    if network.connections >= MAX_CLIENTS_PER_NETWORK {
        return false;
    }
    network.connections += 1;
    state.connections += 1;
    true
}

fn release_connection(shared: &Shared, group: &str) {
    let mut state = lock(shared);
    state.connections = state.connections.saturating_sub(1);
    if let Some(network) = state.networks.get_mut(group) {
        network.connections = network.connections.saturating_sub(1);
        if network.connections == 0 {
            state.networks.remove(group);
        }
    }
}

async fn client_session(socket: WebSocket, shared: Arc<Shared>, group: String) {
    let (mut sink, mut stream) = socket.split();
    let (outbox, mut inbox) = mpsc::channel::<String>(OUTBOX_MESSAGES);
    let kick = Arc::new(Notify::new());
    let forward = tokio::spawn(async move {
        while let Some(text) = inbox.recv().await {
            if sink.send(Message::Text(text.into())).await.is_err() {
                break;
            }
        }
    });
    let id = format!("{:016x}", rand::thread_rng().gen::<u64>());
    let mut outbox = Some(outbox);
    let hello_deadline = tokio::time::sleep(HELLO_TIMEOUT);
    tokio::pin!(hello_deadline);
    loop {
        let message = tokio::select! {
            message = stream.next() => message,
            _ = kick.notified() => break,
            _ = &mut hello_deadline, if outbox.is_some() => break,
        };
        let Some(Ok(message)) = message else {
            break;
        };
        let Message::Text(text) = message else {
            continue;
        };
        let Ok(incoming) = serde_json::from_str::<Incoming>(&text) else {
            continue;
        };
        match incoming {
            Incoming::Hello { token, session } => {
                if let Some(outbox) = outbox.take() {
                    join(&shared, &id, &group, token, session, outbox, kick.clone());
                }
            }
            Incoming::Submit { request, korso } if outbox.is_none() => submit(&shared, &id, request, korso),
            Incoming::Signal { to, data } if outbox.is_none() => relay_signal(&shared, &id, &to, data),
            _ => {}
        }
    }
    {
        let mut state = lock(&shared);
        if state.clients.remove(&id).is_some() {
            broadcast_online(&state);
        }
    }
    release_connection(&shared, &group);
    forward.abort();
}

fn join(
    shared: &Shared,
    id: &str,
    group: &str,
    token: Option<String>,
    session: Option<String>,
    outbox: mpsc::Sender<String>,
    kick: Arc<Notify>,
) {
    let owner = owner_id(session.as_deref());
    let writer = match (&shared.options.writer_token, token) {
        (Some(expected), Some(given)) => same_secret(expected, &given),
        _ => false,
    };
    let mut state = lock(shared);
    let name = unused_name(&state.clients);
    let mut near: Vec<serde_json::Value> = Vec::new();
    let mut far: Vec<serde_json::Value> = Vec::new();
    for (peer_id, c) in &state.clients {
        let same_network = c.group == group;
        let peer = json!({ "id": peer_id, "name": c.name, "near": same_network });
        if same_network {
            near.push(peer);
        } else {
            far.push(peer);
        }
    }
    near.shuffle(&mut rand::thread_rng());
    far.shuffle(&mut rand::thread_rng());
    let peers: Vec<serde_json::Value> = near.into_iter().chain(far).take(BOOTSTRAP_PEERS).collect();
    let welcome = json!({
        "type": "welcome",
        "id": id,
        "name": name,
        "writer": writer,
        "owner": owner,
        "epoch": state.epoch,
        "public_key": BASE64.encode(state.key.verifying_key().as_bytes()),
        "ops": state.ops,
        "peers": peers,
        "stun": shared.options.stun_url,
        "closed": pub_is_closed(&state, shared.options.max_changes),
        "online": state.clients.len() + 1,
    });
    if outbox.try_send(welcome.to_string()).is_err() {
        kick.notify_one();
        return;
    }
    state.clients.insert(
        id.to_string(),
        Client {
            name,
            owner,
            group: group.to_string(),
            writer,
            outbox,
            kick,
            signals: Bucket::full(SIGNAL_BURST),
        },
    );
    broadcast_online(&state);
}

fn unused_name(clients: &HashMap<String, Client>) -> String {
    let mut rng = rand::thread_rng();
    let mut pick = || {
        format!(
            "{} {}",
            FIRST_NAMES.choose(&mut rng).expect("first names"),
            SURNAMES.choose(&mut rng).expect("surnames")
        )
    };
    for _ in 0..50 {
        let name = pick();
        if !clients.values().any(|c| c.name == name) {
            return name;
        }
    }
    let name = pick();
    let taken = clients.values().filter(|c| c.name.starts_with(&name)).count();
    format!("{name} {}", taken + 1)
}

fn owner_id(session: Option<&str>) -> String {
    let secret = match session {
        Some(secret) if (32..=128).contains(&secret.len()) => secret.to_string(),
        _ => format!("{:032x}", rand::thread_rng().gen::<u128>()),
    };
    let digest = Sha256::digest(format!("korsosql-omistaja:{secret}").as_bytes());
    digest.iter().take(8).map(|b| format!("{b:02x}")).collect()
}

fn same_secret(expected: &str, given: &str) -> bool {
    let (a, b) = (expected.as_bytes(), given.as_bytes());
    a.len() == b.len() && a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

fn submit(shared: &Shared, id: &str, request: u64, korso: String) {
    let reply = |reason: &str| json!({ "type": "rejected", "request": request, "reason": reason }).to_string();
    let (owner, writer, author, outbox) = {
        let mut state = lock(shared);
        let Some(client) = state.clients.get(id) else {
            return;
        };
        let (group, outbox) = (client.group.clone(), client.outbox.clone());
        let allowed = state.networks.get_mut(&group).is_some_and(|n| n.submits.take(SUBMIT_BURST, SUBMITS_PER_SECOND));
        let client = state.clients.get(id).expect("client is still connected");
        if !allowed {
            let _ = outbox.try_send(reply("Rauhotu vähän: liikaa muutoksia liian nopeesti."));
            return;
        }
        (client.owner.clone(), client.writer, client.name.clone(), outbox)
    };
    if korso.len() > MAX_CHANGE_BYTES {
        let _ = outbox.try_send(reply("Muutos on liian iso: max 8 kilotavua."));
        return;
    }
    let time = chrono::Utc::now().format("%Y-%m-%d %H:%M:%S").to_string();
    let translated = std::panic::catch_unwind(AssertUnwindSafe(|| translate_as(&korso, Some(&time), Some(&owner))));
    let changes = match translated {
        Ok(Ok(steps)) => changed_tables(&steps),
        Ok(Err(e)) => {
            let _ = outbox.try_send(reply(&format!("Rivi {}, sarake {}: {}", e.line, e.column, e.message)));
            return;
        }
        Err(_) => {
            eprintln!("korsosql-server: the translator panicked on a submitted change");
            let _ = outbox.try_send(reply("Kääntäjä meni sekasin tästä. Kokeile jotain muuta."));
            return;
        }
    };
    if let Some(problem) = refusal(&changes, writer) {
        let _ = outbox.try_send(reply(problem));
        return;
    }
    let mut state = lock(shared);
    if pub_is_closed(&state, shared.options.max_changes) || state.log_bytes + korso.len() > MAX_LOG_BYTES {
        let _ = outbox.try_send(reply("Steissin pubi on kiinni: tän päivän muutoksille varattu muisti on täynnä. Pubi aukee taas yön nollauksen jälkeen."));
        return;
    }
    let seq = state.ops.len() as u64 + 1;
    let writer_flag = if writer { 1 } else { 0 };
    let signed = format!("{}\n{seq}\n{time}\n{author}\n{owner}\n{writer_flag}\n{korso}", state.epoch);
    let signature = BASE64.encode(state.key.sign(signed.as_bytes()).to_bytes());
    state.log_bytes += korso.len();
    let op = Op { epoch: state.epoch.clone(), seq, time, author, owner, writer, korso, signature };
    let message = json!({ "type": "op", "op": op }).to_string();
    state.ops.push(op);
    let _ = outbox.try_send(json!({ "type": "accepted", "request": request, "seq": seq }).to_string());
    broadcast(&state, &message);
    if pub_is_closed(&state, shared.options.max_changes) {
        broadcast(&state, &json!({ "type": "closed", "reason": "Steissin pubi on kiinni: tän päivän muutoksille varattu muisti on täynnä. Pubi aukee taas yön nollauksen jälkeen." }).to_string());
    }
}

fn pub_is_closed(state: &Inner, max_changes: usize) -> bool {
    state.ops.len() >= max_changes || state.log_bytes + MAX_CHANGE_BYTES > MAX_LOG_BYTES
}

fn refusal(changes: &[(Action, Option<String>)], writer: bool) -> Option<&'static str> {
    if changes.is_empty() {
        return Some("Tää ei muuta mitään, ei oo mitään jaettavaa.");
    }
    if writer {
        return None;
    }
    let allowed = changes.iter().all(|(action, table)| {
        APP_TABLES
            .iter()
            .any(|(name, actions)| table.as_deref() == Some(*name) && actions.contains(action))
    });
    (!allowed).then_some(
        "Ei lupaa: vieraat saa vaan sen mitä Piikki Pro tekee: lisätä ja muuttaa taulua steissin_piikki, ja avata ja sulkea oman piikin taulussa asukkaat. Muuhun tarvii kirjottajan avaimen.",
    )
}

fn relay_signal(shared: &Shared, from: &str, to: &str, data: serde_json::Value) {
    let mut state = lock(shared);
    let Some(sender) = state.clients.get_mut(from) else {
        return;
    };
    if !sender.signals.take(SIGNAL_BURST, SIGNALS_PER_SECOND) {
        return;
    }
    let (name, group) = (sender.name.clone(), sender.group.clone());
    let Some(target) = state.clients.get(to) else {
        return;
    };
    let near = group == target.group;
    let message = json!({ "type": "signal", "from": from, "name": name, "near": near, "data": data }).to_string();
    if message.len() <= MAX_SIGNAL_BYTES {
        deliver(target, message);
    }
}

fn broadcast(state: &Inner, message: &str) {
    for client in state.clients.values() {
        deliver(client, message.to_string());
    }
}

fn broadcast_online(state: &Inner) {
    let message = json!({ "type": "online", "count": state.clients.len() }).to_string();
    broadcast(state, &message);
}

fn deliver(client: &Client, message: String) {
    if client.outbox.try_send(message).is_err() {
        client.kick.notify_one();
    }
}

const STUN_MAGIC: u32 = 0x2112_A442;

async fn stun_server(socket: tokio::net::UdpSocket) {
    let mut buffer = [0u8; 576];
    let mut replies = Bucket::full(STUN_BURST);
    loop {
        let Ok((len, from)) = socket.recv_from(&mut buffer).await else {
            continue;
        };
        let Some(reply) = stun_binding_reply(&buffer[..len], from) else {
            continue;
        };
        if replies.take(STUN_BURST, STUN_REPLIES_PER_SECOND) {
            let _ = socket.send_to(&reply, from).await;
        }
    }
}

fn stun_binding_reply(request: &[u8], from: SocketAddr) -> Option<Vec<u8>> {
    if request.len() < 20 || request[0..2] != [0x00, 0x01] || request[4..8] != STUN_MAGIC.to_be_bytes() {
        return None;
    }
    let body_len = u16::from_be_bytes([request[2], request[3]]) as usize;
    if body_len % 4 != 0 || 20 + body_len != request.len() {
        return None;
    }
    let transaction = &request[8..20];
    let port = from.port() ^ (STUN_MAGIC >> 16) as u16;
    let ip = match from.ip() {
        IpAddr::V6(v6) => v6.to_ipv4_mapped().map(IpAddr::V4).unwrap_or(IpAddr::V6(v6)),
        v4 => v4,
    };
    let mut value = vec![0x00];
    match ip {
        IpAddr::V4(v4) => {
            value.push(0x01);
            value.extend_from_slice(&port.to_be_bytes());
            let xored = u32::from_be_bytes(v4.octets()) ^ STUN_MAGIC;
            value.extend_from_slice(&xored.to_be_bytes());
        }
        IpAddr::V6(v6) => {
            value.push(0x02);
            value.extend_from_slice(&port.to_be_bytes());
            let mut key = STUN_MAGIC.to_be_bytes().to_vec();
            key.extend_from_slice(transaction);
            value.extend(v6.octets().iter().zip(key).map(|(a, b)| a ^ b));
        }
    }
    let mut reply = Vec::with_capacity(20 + 4 + value.len());
    reply.extend_from_slice(&[0x01, 0x01]);
    reply.extend_from_slice(&((4 + value.len()) as u16).to_be_bytes());
    reply.extend_from_slice(&STUN_MAGIC.to_be_bytes());
    reply.extend_from_slice(transaction);
    reply.extend_from_slice(&[0x00, 0x20]);
    reply.extend_from_slice(&(value.len() as u16).to_be_bytes());
    reply.extend_from_slice(&value);
    Some(reply)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stun_reply_carries_the_xored_ipv4_address_and_port() {
        let mut request = vec![0x00, 0x01, 0x00, 0x00];
        request.extend_from_slice(&STUN_MAGIC.to_be_bytes());
        request.extend_from_slice(&[7u8; 12]);
        let from: SocketAddr = "203.0.113.5:54321".parse().unwrap();
        let reply = stun_binding_reply(&request, from).unwrap();
        assert_eq!(&reply[0..2], &[0x01, 0x01]);
        assert_eq!(&reply[8..20], &[7u8; 12]);
        assert_eq!(&reply[20..22], &[0x00, 0x20]);
        let port = u16::from_be_bytes([reply[26], reply[27]]) ^ (STUN_MAGIC >> 16) as u16;
        let ip = u32::from_be_bytes([reply[28], reply[29], reply[30], reply[31]]) ^ STUN_MAGIC;
        assert_eq!(port, 54321);
        assert_eq!(std::net::Ipv4Addr::from(ip), std::net::Ipv4Addr::new(203, 0, 113, 5));
    }

    #[test]
    fn stun_ignores_anything_that_is_not_a_binding_request() {
        let from: SocketAddr = "203.0.113.5:1".parse().unwrap();
        assert!(stun_binding_reply(b"hello", from).is_none());
        let mut wrong_type = vec![0x01, 0x01, 0x00, 0x00];
        wrong_type.extend_from_slice(&STUN_MAGIC.to_be_bytes());
        wrong_type.extend_from_slice(&[0u8; 12]);
        assert!(stun_binding_reply(&wrong_type, from).is_none());
    }

    #[test]
    fn owner_ids_are_stable_for_a_session_and_hide_the_secret() {
        let secret = "0123456789abcdef0123456789abcdef";
        assert_eq!(owner_id(Some(secret)), owner_id(Some(secret)));
        assert_eq!(owner_id(Some(secret)).len(), 16);
        assert!(!owner_id(Some(secret)).contains("0123456789"));
        assert_ne!(owner_id(Some("short")), owner_id(Some("short")));
    }

    #[test]
    fn visitors_may_only_make_the_changes_the_app_makes() {
        let insert = |t: &str| vec![(Action::Insert, Some(t.to_string()))];
        assert_eq!(refusal(&insert("steissin_piikki"), false), None);
        assert_eq!(refusal(&insert("asukkaat"), false), None);
        assert!(refusal(&vec![(Action::Update, Some("asukkaat".to_string()))], false).is_some());
        assert!(refusal(&insert("mestat"), false).is_some());
        assert!(refusal(&vec![(Action::Delete, Some("steissin_piikki".to_string()))], false).is_some());
        assert_eq!(refusal(&vec![(Action::Delete, Some("asukkaat".to_string()))], false), None);
        assert_eq!(refusal(&vec![(Action::Delete, Some("steissin_piikki".to_string()))], true), None);
        assert!(refusal(&[], true).is_some());
    }

    #[test]
    fn a_bucket_refuses_once_its_burst_is_spent() {
        let mut bucket = Bucket::full(3.0);
        assert!(bucket.take(3.0, 0.0));
        assert!(bucket.take(3.0, 0.0));
        assert!(bucket.take(3.0, 0.0));
        assert!(!bucket.take(3.0, 0.0));
    }
}
