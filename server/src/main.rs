use std::collections::HashMap;
use std::net::{IpAddr, SocketAddr};
use std::panic::AssertUnwindSafe;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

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
use korsosql_server::{refusal, same_secret, stun_binding_reply, Bucket};
use korsosql_translate::{changed_tables, translate, translate_as};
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

const MAX_CHANGE_BYTES: usize = 8 * 1024;
const MAX_LOG_BYTES: usize = 1024 * 1024;
const MAX_LOGGED_CHANGE_BYTES: usize = 3 * MAX_CHANGE_BYTES;
const MAX_QUEUED_BYTES_PER_CLIENT: usize = 2 * 1024 * 1024;
const MAX_QUEUED_BYTES: usize = 32 * 1024 * 1024;
const MAX_SIGNAL_BYTES: usize = 16 * 1024;
const MAX_MESSAGE_BYTES: usize = 32 * 1024;
const MAX_CLIENTS: usize = 200;
const MAX_CLIENTS_PER_NETWORK: usize = 16;
const OUTBOX_MESSAGES: usize = 256;
const HELLO_TIMEOUT: Duration = Duration::from_secs(10);
const BOOTSTRAP_PEERS: usize = 4;
const SUBMIT_BURST: f64 = 10.0;
const SUBMITS_PER_SECOND: f64 = 2.0;
const SIGNAL_BURST: f64 = 60.0;
const SIGNALS_PER_SECOND: f64 = 30.0;
const STUN_BURST: f64 = 600.0;
const STUN_REPLIES_PER_SECOND: f64 = 300.0;

const FIRST_NAMES: &[&str] = &[
    "Aino",
    "Aleksi",
    "Anna",
    "Antero",
    "Anneli",
    "Antti",
    "Ari",
    "Arja",
    "Arto",
    "Eija",
    "Eino",
    "Eila",
    "Elina",
    "Emilia",
    "Erkki",
    "Esa",
    "Eveliina",
    "Hanna",
    "Hannu",
    "Harri",
    "Heikki",
    "Heli",
    "Helmi",
    "Hilkka",
    "Ilkka",
    "Irma",
    "Jaana",
    "Jani",
    "Janne",
    "Jari",
    "Jarmo",
    "Jenni",
    "Joni",
    "Jonna",
    "Jorma",
    "Jouni",
    "Juha",
    "Juho",
    "Jukka",
    "Jussi",
    "Kaarina",
    "Kai",
    "Kaija",
    "Kalevi",
    "Kalle",
    "Kari",
    "Katja",
    "Kimmo",
    "Kirsi",
    "Kristiina",
    "Lahja",
    "Lasse",
    "Laura",
    "Leena",
    "Liisa",
    "Lotta",
    "Maija",
    "Marika",
    "Markku",
    "Marko",
    "Marja",
    "Matti",
    "Merja",
    "Mika",
    "Mikko",
    "Minna",
    "Mirja",
    "Niina",
    "Niko",
    "Noora",
    "Olavi",
    "Oskari",
    "Outi",
    "Paavo",
    "Pasi",
    "Pekka",
    "Petri",
    "Petteri",
    "Pia",
    "Pirjo",
    "Raija",
    "Raimo",
    "Reijo",
    "Riikka",
    "Riitta",
    "Risto",
    "Ritva",
    "Saara",
    "Sami",
    "Sanna",
    "Sari",
    "Satu",
    "Seppo",
    "Siiri",
    "Simo",
    "Sirpa",
    "Sofia",
    "Taina",
    "Tapani",
    "Tapio",
    "Tarja",
    "Teemu",
    "Terhi",
    "Timo",
    "Tiina",
    "Toni",
    "Tuomas",
    "Tuula",
    "Tuuli",
    "Ulla",
    "Unto",
    "Vappu",
    "Veikko",
    "Venla",
    "Ville",
    "Väinö",
    "Ylermi",
];

const SURNAMES: &[&str] = &[
    "Aaltonen",
    "Ahonen",
    "Anttila",
    "Eskola",
    "Hakala",
    "Halonen",
    "Hämäläinen",
    "Heikkilä",
    "Heikkinen",
    "Heinonen",
    "Hiltunen",
    "Hirvonen",
    "Holopainen",
    "Huttunen",
    "Hyvönen",
    "Häkkinen",
    "Jokinen",
    "Juntunen",
    "Järvinen",
    "Kallio",
    "Karjalainen",
    "Kärkkäinen",
    "Kauppinen",
    "Kemppainen",
    "Kettunen",
    "Kinnunen",
    "Kivelä",
    "Koivisto",
    "Koskinen",
    "Kurki",
    "Laaksonen",
    "Laine",
    "Lahtinen",
    "Lappalainen",
    "Lehtinen",
    "Lehtonen",
    "Leinonen",
    "Leppänen",
    "Lindholm",
    "Lindroos",
    "Manninen",
    "Mattila",
    "Miettinen",
    "Mustonen",
    "Mäkelä",
    "Mäkinen",
    "Niemi",
    "Nieminen",
    "Nurmi",
    "Ojala",
    "Oksanen",
    "Partanen",
    "Pelkonen",
    "Peltonen",
    "Pesonen",
    "Pitkänen",
    "Pulkkinen",
    "Rantanen",
    "Räsänen",
    "Saarinen",
    "Salminen",
    "Salo",
    "Salonen",
    "Savolainen",
    "Seppälä",
    "Sirola",
    "Suominen",
    "Tanskanen",
    "Tikkanen",
    "Toivonen",
    "Turunen",
    "Tuominen",
    "Vainio",
    "Valtonen",
    "Vartiainen",
    "Virtanen",
    "Väisänen",
    "Ylönen",
    "Östman",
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
    queued: Arc<AtomicUsize>,
}

#[derive(Clone)]
struct Mailbox {
    sender: mpsc::Sender<String>,
    queued: Arc<AtomicUsize>,
    total_queued: Arc<AtomicUsize>,
    kick: Arc<Notify>,
}

impl Mailbox {
    fn send(&self, message: String) {
        let size = message.len();
        let over_client = self.queued.load(Ordering::Relaxed) + size > MAX_QUEUED_BYTES_PER_CLIENT;
        let over_total = self.total_queued.load(Ordering::Relaxed) + size > MAX_QUEUED_BYTES;
        if over_client || over_total {
            self.kick.notify_one();
            return;
        }
        self.queued.fetch_add(size, Ordering::Relaxed);
        self.total_queued.fetch_add(size, Ordering::Relaxed);
        if self.sender.try_send(message).is_err() {
            self.sent(size);
            self.kick.notify_one();
        }
    }

    fn sent(&self, size: usize) {
        self.queued.fetch_sub(size, Ordering::Relaxed);
        self.total_queued.fetch_sub(size, Ordering::Relaxed);
    }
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
    mailbox: Mailbox,
    signals: Bucket,
}

struct Network {
    connections: usize,
    submits: Bucket,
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
    Hello {
        token: Option<String>,
        session: Option<String>,
        name: Option<String>,
    },
    Submit {
        request: u64,
        korso: String,
    },
    Signal {
        to: String,
        data: serde_json::Value,
    },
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
        queued: Arc::new(AtomicUsize::new(0)),
    });
    tokio::spawn(nightly_reset(shared.clone()));
    if let Some(stun_bind) = shared.options.stun_bind {
        let socket = tokio::net::UdpSocket::bind(stun_bind)
            .await
            .unwrap_or_else(|e| {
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
    let listener = tokio::net::TcpListener::bind(bind)
        .await
        .unwrap_or_else(|e| {
            eprintln!("korsosql-server: can't listen on {bind}: {e}");
            std::process::exit(2);
        });
    println!("korsosql-server listening on http://{bind}");
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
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
        writer_token: std::env::var("KORSOSQL_WRITER_TOKEN")
            .ok()
            .filter(|t| !t.is_empty()),
        max_changes: 5000,
    };
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        let mut value = |name: &str| {
            args.next()
                .unwrap_or_else(|| usage(&format!("{name} needs a value")))
        };
        match arg.as_str() {
            "--bind" => {
                options.bind = value("--bind")
                    .parse()
                    .unwrap_or_else(|_| usage("--bind needs an address like 127.0.0.1:8080"))
            }
            "--seed" => options.seeds.push(PathBuf::from(value("--seed"))),
            "--stun" => {
                options.stun_bind = Some(
                    value("--stun")
                        .parse()
                        .unwrap_or_else(|_| usage("--stun needs an address like [::]:3478")),
                )
            }
            "--stun-url" => options.stun_url = Some(value("--stun-url")),
            "--reset-at" => {
                options.reset_at = parse_time(&value("--reset-at"))
                    .unwrap_or_else(|| usage("--reset-at needs a time like 04:00"))
            }
            "--trust-proxy" => options.trust_proxy = true,
            "--max-changes" => {
                options.max_changes = value("--max-changes")
                    .parse()
                    .unwrap_or_else(|_| usage("--max-changes needs a number"))
            }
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
            .map(|path| {
                SITE.get_file(path)
                    .and_then(|f| f.contents_utf8())
                    .ok_or(format!("built-in seed {path} is missing"))
            })
            .collect::<Result<Vec<_>, _>>()?;
        return Ok(parts.join("\n"));
    }
    let mut seed = String::new();
    for file in files {
        let text = std::fs::read_to_string(file)
            .map_err(|e| format!("can't read seed {}: {e}", file.display()))?;
        translate(&text, None)
            .map_err(|e| format!("seed {} doesn't translate: {e}", file.display()))?;
        seed.push_str(&text);
        seed.push('\n');
    }
    Ok(seed)
}

fn new_epoch() -> String {
    format!("{:016x}", rand::thread_rng().gen::<u64>())
}

fn lock(shared: &Shared) -> MutexGuard<'_, Inner> {
    shared
        .state
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

async fn nightly_reset(shared: Arc<Shared>) {
    loop {
        tokio::time::sleep(until_next(shared.options.reset_at)).await;
        reset(&shared);
    }
}

fn until_next((hours, minutes): (u32, u32)) -> Duration {
    let now = chrono::Local::now();
    let today = now
        .date_naive()
        .and_hms_opt(hours, minutes, 0)
        .expect("valid time");
    let mut next = today
        .and_local_timezone(chrono::Local)
        .earliest()
        .unwrap_or(now);
    if next <= now {
        next = (today + chrono::Duration::days(1))
            .and_local_timezone(chrono::Local)
            .earliest()
            .unwrap_or(now + chrono::Duration::days(1));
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
    let missing = SITE
        .get_file("404.html")
        .map(|f| f.contents())
        .unwrap_or("Ei löytyny.".as_bytes());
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
        _ => mime_guess::from_path(path)
            .first_or_octet_stream()
            .to_string(),
    };
    let cache = if path.starts_with("vendor/") {
        "public, max-age=604800"
    } else {
        "no-cache"
    };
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
        return (
            StatusCode::TOO_MANY_REQUESTS,
            "Liikaa yhteyksiä. Yritä hetken päästä uudestaan.",
        )
            .into_response();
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
        .then(|| {
            headers
                .get("x-forwarded-for")?
                .to_str()
                .ok()?
                .split(',')
                .next()?
                .trim()
                .parse::<IpAddr>()
                .ok()
        })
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
        .or_insert_with(|| Network {
            connections: 0,
            submits: Bucket::full(SUBMIT_BURST),
        });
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
    let (sender, mut inbox) = mpsc::channel::<String>(OUTBOX_MESSAGES);
    let kick = Arc::new(Notify::new());
    let mailbox = Mailbox {
        sender,
        queued: Arc::new(AtomicUsize::new(0)),
        total_queued: shared.queued.clone(),
        kick: kick.clone(),
    };
    let draining = mailbox.clone();
    let forward = tokio::spawn(async move {
        while let Some(text) = inbox.recv().await {
            let size = text.len();
            let failed = sink.send(Message::Text(text.into())).await.is_err();
            draining.sent(size);
            if failed {
                break;
            }
        }
        while let Ok(text) = inbox.try_recv() {
            draining.sent(text.len());
        }
    });
    let id = format!("{:016x}", rand::thread_rng().gen::<u64>());
    let mut outbox = Some(mailbox.clone());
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
            Incoming::Hello {
                token,
                session,
                name,
            } => {
                if let Some(outbox) = outbox.take() {
                    join(
                        &shared,
                        &id,
                        &group,
                        Greeting {
                            token,
                            session,
                            name,
                        },
                        outbox,
                    );
                }
            }
            Incoming::Submit { request, korso } if outbox.is_none() => {
                submit(&shared, &id, request, korso)
            }
            Incoming::Signal { to, data } if outbox.is_none() => {
                relay_signal(&shared, &id, &to, data)
            }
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
    let leftover = mailbox.queued.swap(0, Ordering::Relaxed);
    shared.queued.fetch_sub(leftover, Ordering::Relaxed);
}

struct Greeting {
    token: Option<String>,
    session: Option<String>,
    name: Option<String>,
}

fn join(shared: &Shared, id: &str, group: &str, greeting: Greeting, mailbox: Mailbox) {
    let owner = owner_id(greeting.session.as_deref());
    let writer = match (&shared.options.writer_token, greeting.token) {
        (Some(expected), Some(given)) => same_secret(expected.as_bytes(), given.as_bytes()),
        _ => false,
    };
    let mut state = lock(shared);
    let name = display_name(&state.clients, greeting.name.as_deref(), &owner);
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
        "memory": { "used": state.log_bytes, "max": MAX_LOG_BYTES },
        "closed": pub_is_closed(&state, shared.options.max_changes),
        "online": state.clients.len() + 1,
    });
    mailbox.send(welcome.to_string());
    state.clients.insert(
        id.to_string(),
        Client {
            name,
            owner,
            group: group.to_string(),
            writer,
            mailbox,
            signals: Bucket::full(SIGNAL_BURST),
        },
    );
    broadcast_online(&state);
}

fn display_name(clients: &HashMap<String, Client>, chosen: Option<&str>, owner: &str) -> String {
    let taken = |name: &str| {
        clients
            .values()
            .any(|c| c.owner != owner && c.name.to_lowercase() == name.to_lowercase())
    };
    if let Some(chosen) = chosen.map(|n| n.split_whitespace().collect::<Vec<_>>().join(" ")) {
        if is_good_name(&chosen) && !taken(&chosen) {
            return chosen;
        }
    }
    let seed: u64 = owner
        .chars()
        .fold(0u64, |acc, c| acc.wrapping_mul(31).wrapping_add(c as u64));
    let generated = format!(
        "{} {}",
        FIRST_NAMES[(seed % FIRST_NAMES.len() as u64) as usize],
        SURNAMES[((seed / FIRST_NAMES.len() as u64) % SURNAMES.len() as u64) as usize]
    );
    if !taken(&generated) {
        return generated;
    }
    (2..)
        .map(|n| format!("{generated} {n}"))
        .find(|name| !taken(name))
        .expect("a free name")
}

fn is_good_name(name: &str) -> bool {
    let count = name.chars().count();
    (2..=60).contains(&count)
        && name.chars().next().is_some_and(char::is_alphabetic)
        && name
            .chars()
            .all(|c| c.is_alphabetic() || matches!(c, ' ' | '.' | '\'' | '-'))
}

fn owner_id(session: Option<&str>) -> String {
    let secret = match session {
        Some(secret) if (32..=128).contains(&secret.len()) => secret.to_string(),
        _ => format!("{:032x}", rand::thread_rng().gen::<u128>()),
    };
    let digest = Sha256::digest(format!("korsosql-omistaja:{secret}").as_bytes());
    digest.iter().take(8).map(|b| format!("{b:02x}")).collect()
}

fn submit(shared: &Shared, id: &str, request: u64, korso: String) {
    let reply = |reason: &str| {
        json!({ "type": "rejected", "request": request, "reason": reason }).to_string()
    };
    let (owner, writer, author, outbox) = {
        let mut state = lock(shared);
        let Some(client) = state.clients.get(id) else {
            return;
        };
        let (group, outbox) = (client.group.clone(), client.mailbox.clone());
        let allowed = state
            .networks
            .get_mut(&group)
            .is_some_and(|n| n.submits.take(SUBMIT_BURST, SUBMITS_PER_SECOND));
        let client = state.clients.get(id).expect("client is still connected");
        if !allowed {
            outbox.send(reply("Rauhotu vähän: liikaa muutoksia liian nopeesti."));
            return;
        }
        (
            client.owner.clone(),
            client.writer,
            client.name.clone(),
            outbox,
        )
    };
    if korso.len() > MAX_CHANGE_BYTES {
        outbox.send(reply("Muutos on liian iso: max 8 kilotavua."));
        return;
    }
    let time = chrono::Utc::now().format("%Y-%m-%d %H:%M:%S").to_string();
    let translated = std::panic::catch_unwind(AssertUnwindSafe(|| {
        translate_as(&korso, Some(&time), Some(&owner))
    }));
    let changes = match translated {
        Ok(Ok(steps)) => changed_tables(&steps),
        Ok(Err(e)) => {
            outbox.send(reply(&format!(
                "Rivi {}, sarake {}: {}",
                e.line, e.column, e.message
            )));
            return;
        }
        Err(_) => {
            eprintln!("korsosql-server: the translator panicked on a submitted change");
            outbox.send(reply("Kääntäjä meni sekasin tästä. Kokeile jotain muuta."));
            return;
        }
    };
    if let Some(problem) = refusal(&changes, writer) {
        outbox.send(reply(problem));
        return;
    }
    let mut state = lock(shared);
    if pub_is_closed(&state, shared.options.max_changes) {
        outbox.send(reply("Steissin pubi on kiinni: tän päivän muutoksille varattu muisti on täynnä. Pubi aukee taas yön nollauksen jälkeen."));
        return;
    }
    let seq = state.ops.len() as u64 + 1;
    let writer_flag = if writer { 1 } else { 0 };
    let signed = format!(
        "{}\n{seq}\n{time}\n{author}\n{owner}\n{writer_flag}\n{korso}",
        state.epoch
    );
    let signature = BASE64.encode(state.key.sign(signed.as_bytes()).to_bytes());
    let op = Op {
        epoch: state.epoch.clone(),
        seq,
        time,
        author,
        owner,
        writer,
        korso,
        signature,
    };
    let logged = serde_json::to_string(&op)
        .map(|json| json.len())
        .unwrap_or(MAX_LOGGED_CHANGE_BYTES);
    state.log_bytes += logged;
    let message = json!({ "type": "op", "op": op, "memory": { "used": state.log_bytes, "max": MAX_LOG_BYTES } }).to_string();
    state.ops.push(op);
    outbox.send(json!({ "type": "accepted", "request": request, "seq": seq }).to_string());
    broadcast(&state, &message);
    if pub_is_closed(&state, shared.options.max_changes) {
        broadcast(&state, &json!({ "type": "closed", "reason": "Steissin pubi on kiinni: tän päivän muutoksille varattu muisti on täynnä. Pubi aukee taas yön nollauksen jälkeen." }).to_string());
    }
}

fn pub_is_closed(state: &Inner, max_changes: usize) -> bool {
    state.ops.len() >= max_changes || state.log_bytes + MAX_LOGGED_CHANGE_BYTES > MAX_LOG_BYTES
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
    let message =
        json!({ "type": "signal", "from": from, "name": name, "near": near, "data": data })
            .to_string();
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
    client.mailbox.send(message);
}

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
