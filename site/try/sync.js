const MAX_PEERS = 8;
const RECONNECT_MS = 3000;

const $ = (id) => document.getElementById(id);

export class Sync {
  constructor(app) {
    this.app = app;
    this.socket = null;
    this.me = null;
    this.writer = false;
    this.online = 0;
    this.key = null;
    this.epoch = null;
    this.ops = new Map();
    this.peers = new Map();
    this.requests = new Map();
    this.nextRequest = 1;
    this.changes = [];
    this.iceServers = [];
    this.owner = null;
    this.closed = false;
  }

  async prepare() {
    this.owner = localStorage.getItem("korsosql-omistaja") || (await ownerOf(sessionSecret()));
    this.writer = Boolean(localStorage.getItem("korsosql-writer-token"));
  }

  available() {
    return ["http:", "https:"].includes(location.protocol);
  }

  start() {
    if (!this.available()) {
      this.render("Ei palvelinta: muutokset jää tähän selaimeen.");
      return;
    }
    window.addEventListener("online", () => {
      if (!this.me) {
        this.reconnect();
      }
    });
    this.open();
  }

  reconnect() {
    this.closePeers();
    if (this.socket) {
      this.socket.onclose = null;
      this.socket.close();
    }
    this.open();
  }

  open() {
    const scheme = location.protocol === "https:" ? "wss:" : "ws:";
    const socket = new WebSocket(`${scheme}//${location.host}/p2p`);
    this.socket = socket;
    this.render("Yhdistetään palvelimeen…");
    socket.onopen = () => {
      const token = localStorage.getItem("korsosql-writer-token") || undefined;
      const name = localStorage.getItem("piikki-oma-nimi") || undefined;
      this.send({ type: "hello", token, session: sessionSecret(), name });
    };
    socket.onmessage = (event) => this.onServerMessage(JSON.parse(event.data));
    socket.onclose = () => {
      this.me = null;
      this.closePeers();
      for (const resolve of this.requests.values()) {
        resolve({ ok: false, lost: true, reason: "Yhteys palvelimeen katkes. Muutos ei menny läpi." });
      }
      this.requests.clear();
      this.app.offline = true;
      const waiting = this.app.queuedCount();
      this.render(`Ei yhteyttä palvelimeen, offline-moodi päällä${waiting ? `: ${waiting} muutosta jonossa` : ""}. Yritetään uudestaan…`);
      setTimeout(() => this.open(), RECONNECT_MS);
    };
  }

  send(message) {
    if (this.socket && this.socket.readyState === WebSocket.OPEN) {
      this.socket.send(JSON.stringify(message));
    }
  }

  canSubmit() {
    return this.me !== null;
  }

  submit(korso) {
    const request = this.nextRequest++;
    return new Promise((resolve) => {
      this.requests.set(request, resolve);
      this.send({ type: "submit", request, korso });
    });
  }

  async onServerMessage(message) {
    switch (message.type) {
      case "welcome":
        return this.onWelcome(message);
      case "op":
        return this.onOp(message.op, null);
      case "accepted":
      case "rejected": {
        const resolve = this.requests.get(message.request);
        this.requests.delete(message.request);
        resolve?.(message.type === "accepted" ? { ok: true, seq: message.seq } : { ok: false, reason: message.reason, slowDown: message.reason.startsWith("Rauhotu") });
        return;
      }
      case "signal":
        return this.onSignal(message.from, message.name, message.near, message.data);
      case "online":
        this.online = message.count;
        return this.render();
      case "reset":
        return this.onReset(message);
      case "closed":
        this.closed = true;
        this.render();
        this.app.notify();
        return undefined;
      default:
        return undefined;
    }
  }

  async onWelcome(message) {
    this.me = { id: message.id, name: message.name };
    this.writer = message.writer;
    this.online = message.online;
    this.owner = message.owner;
    localStorage.setItem("korsosql-omistaja", message.owner);
    this.closed = Boolean(message.closed);
    this.iceServers = message.stun ? [{ urls: message.stun }] : [];
    this.app.offline = false;
    await this.useKey(message.epoch, message.public_key);
    const queued = this.app.queuedCount() > 0;
    if (this.app.seed.epoch !== message.epoch) {
      await this.app.resetEpoch();
    } else if (this.app.hasLocalChanges()) {
      await this.app.dropLocalChanges();
    }
    for (const op of message.ops) {
      await this.onOp(op, null);
    }
    if (queued) {
      this.app.sendQueue();
    }
    for (const peer of message.peers) {
      this.connectTo(peer.id, peer.name, peer.near);
    }
    this.render();
    this.app.notify();
  }

  async onReset(message) {
    this.closed = false;
    this.closePeers();
    await this.useKey(message.epoch, message.public_key);
    await this.app.resetEpoch();
    this.changes = [];
    this.render();
  }

  async useKey(epoch, publicKey) {
    this.epoch = epoch;
    this.ops.clear();
    const raw = Uint8Array.from(atob(publicKey), (c) => c.charCodeAt(0));
    this.key = await crypto.subtle.importKey("raw", raw, { name: "Ed25519" }, false, ["verify"]);
  }

  async onOp(op, fromPeer) {
    if (!isWellFormedOp(op)) {
      if (fromPeer) {
        fromPeer.rejected++;
        this.render();
      }
      return;
    }
    if (op.epoch !== this.epoch || this.ops.has(op.seq)) {
      return;
    }
    const signed = new TextEncoder().encode(
      `${op.epoch}\n${op.seq}\n${op.time}\n${op.author}\n${op.owner}\n${op.writer ? 1 : 0}\n${op.korso}`,
    );
    const signature = Uint8Array.from(atob(op.signature), (c) => c.charCodeAt(0));
    const valid = await crypto.subtle.verify({ name: "Ed25519" }, this.key, signature, signed);
    if (!valid) {
      if (fromPeer) {
        fromPeer.rejected++;
        this.render();
      }
      return;
    }
    if (this.ops.has(op.seq)) {
      return;
    }
    this.ops.set(op.seq, op);
    if (fromPeer) {
      fromPeer.received++;
    }
    this.app.receiveOp(op);
    for (const peer of this.peers.values()) {
      if (peer !== fromPeer) {
        peer.send({ type: "op", op });
      }
    }
    this.render();
  }

  logChange(op, failed) {
    this.changes.unshift({ seq: op.seq, author: op.author, korso: op.korso, failed });
    this.changes.length = Math.min(this.changes.length, 20);
    this.render();
  }

  connectTo(id, name, near) {
    if (!this.me || id === this.me.id || this.peers.has(id) || this.peers.size >= MAX_PEERS) {
      return;
    }
    const peer = this.newPeer(id, name, near);
    if (this.me.id < id) {
      peer.call();
    } else {
      this.send({ type: "signal", to: id, data: { kind: "call-me" } });
    }
  }

  newPeer(id, name, near) {
    const peer = new Peer(this, id, name, near);
    this.peers.set(id, peer);
    this.render();
    return peer;
  }

  async onSignal(from, name, near, data) {
    if (!this.me) {
      return;
    }
    let peer = this.peers.get(from);
    if (data.kind === "call-me") {
      if (!peer) {
        peer = this.newPeer(from, name, near);
      }
      if (!peer.connection) {
        peer.call();
      }
      return;
    }
    if (!peer) {
      if (this.peers.size >= MAX_PEERS) {
        return;
      }
      peer = this.newPeer(from, name, near);
    }
    if (near !== undefined) {
      peer.near = near;
    }
    await peer.onSignal(data);
  }

  dropPeer(peer) {
    if (this.peers.get(peer.id) === peer) {
      this.peers.delete(peer.id);
      this.render();
    }
  }

  closePeers() {
    for (const peer of this.peers.values()) {
      peer.close();
    }
    this.peers.clear();
  }

  peerList() {
    const list = [...this.peers.values()].filter((p) => p.open).map((p) => ({ id: p.id, name: p.name }));
    return this.me ? [{ id: this.me.id, name: this.me.name }, ...list] : list;
  }

  onPeerMessage(peer, message) {
    switch (message.type) {
      case "peers":
        for (const other of message.peers) {
          this.connectTo(other.id, other.name, undefined);
        }
        return;
      case "op":
        return this.onOp(message.op, peer);
      case "have":
        for (const op of this.ops.values()) {
          if (op.seq > message.seq) {
            peer.send({ type: "op", op });
          }
        }
        return;
      default:
        return undefined;
    }
  }

  render(problem) {
    const status = $("korso-sync-status");
    if (!status) {
      return;
    }
    if (problem) {
      status.textContent = problem;
      status.dataset.mood = "bad";
    } else if (this.me) {
      const role = this.writer ? "kirjottaja" : "vieras (saa muokata vaan äpin tauluja)";
      status.textContent = `Sä oot ${this.me.name}, ${role}. Palvelimella ${this.online} selainta. Muutoksia ${this.ops.size}.`;
      status.dataset.mood = "good";
      if (this.closed) {
        status.textContent += " Steissin pubi on kiinni: muutoksia ei oteta vastaan ennen yön nollausta.";
        status.dataset.mood = "bad";
      }
    }
    const list = $("korso-peers");
    if (!list) {
      return;
    }
    list.replaceChildren();
    if (this.peers.size === 0) {
      const item = document.createElement("li");
      item.className = "korso-muted";
      item.textContent = "Ei vielä suoria kavereita. Avaa sivu toisella koneella tai puhelimella.";
      list.append(item);
    }
    for (const peer of this.peers.values()) {
      const item = document.createElement("li");
      const state = peer.open ? "yhdistetty" : "yhdistää…";
      const where = peer.near === true ? ", samasta verkosta" : peer.near === false ? ", muualta" : "";
      item.textContent = `${peer.name}: ${state}${where}, ${peer.received} muutosta suoraan`;
      if (peer.rejected) {
        item.textContent += `, ${peer.rejected} väärennettyä heitetty roskiin`;
      }
      item.dataset.open = peer.open;
      list.append(item);
    }
    const feed = $("korso-changes");
    if (!feed) {
      return;
    }
    feed.replaceChildren();
    for (const change of this.changes) {
      const item = document.createElement("li");
      const first = change.korso.split("\n")[0];
      item.textContent = `#${change.seq} ${change.author}: ${first.length > 70 ? `${first.slice(0, 70)}…` : first}${change.failed ? " (kusi)" : ""}`;
      feed.append(item);
    }
  }
}

class Peer {
  constructor(sync, id, name, near) {
    this.sync = sync;
    this.id = id;
    this.name = name || id;
    this.near = near;
    this.connection = null;
    this.channel = null;
    this.open = false;
    this.received = 0;
    this.rejected = 0;
    this.waitingCandidates = [];
  }

  setup() {
    this.connection = new RTCPeerConnection({ iceServers: this.sync.iceServers });
    this.connection.onicecandidate = (event) => {
      if (event.candidate) {
        this.signal({ kind: "ice", candidate: event.candidate.toJSON() });
      }
    };
    this.connection.onconnectionstatechange = () => {
      if (["failed", "closed", "disconnected"].includes(this.connection.connectionState)) {
        this.close();
      }
    };
    this.connection.ondatachannel = (event) => this.useChannel(event.channel);
  }

  async call() {
    this.setup();
    this.useChannel(this.connection.createDataChannel("korso"));
    const offer = await this.connection.createOffer();
    await this.connection.setLocalDescription(offer);
    this.signal({ kind: "offer", sdp: offer.sdp });
  }

  async onSignal(data) {
    if (data.kind === "offer") {
      if (!this.connection) {
        this.setup();
      }
      if (this.connection.signalingState === "have-local-offer") {
        if (this.sync.me.id < this.id) {
          return;
        }
        await this.connection.setLocalDescription({ type: "rollback" });
      }
      await this.connection.setRemoteDescription({ type: "offer", sdp: data.sdp });
      await this.flushCandidates();
      const answer = await this.connection.createAnswer();
      await this.connection.setLocalDescription(answer);
      this.signal({ kind: "answer", sdp: answer.sdp });
    } else if (data.kind === "answer" && this.connection && this.connection.signalingState === "have-local-offer") {
      await this.connection.setRemoteDescription({ type: "answer", sdp: data.sdp });
      await this.flushCandidates();
    } else if (data.kind === "ice") {
      if (this.connection && this.connection.remoteDescription) {
        await this.connection.addIceCandidate(data.candidate).catch(() => {});
      } else {
        this.waitingCandidates.push(data.candidate);
      }
    }
  }

  async flushCandidates() {
    for (const candidate of this.waitingCandidates.splice(0)) {
      await this.connection.addIceCandidate(candidate).catch(() => {});
    }
  }

  useChannel(channel) {
    this.channel = channel;
    channel.onopen = () => {
      this.open = true;
      this.send({ type: "peers", peers: this.sync.peerList() });
      this.send({ type: "have", seq: this.sync.app.applied });
      this.sync.render();
    };
    channel.onmessage = (event) => this.sync.onPeerMessage(this, JSON.parse(event.data));
    channel.onclose = () => this.close();
  }

  signal(data) {
    this.sync.send({ type: "signal", to: this.id, data });
  }

  send(message) {
    if (this.channel && this.channel.readyState === "open") {
      this.channel.send(JSON.stringify(message));
    }
  }

  close() {
    this.open = false;
    this.channel?.close();
    this.connection?.close();
    this.sync.dropPeer(this);
  }
}

function sessionSecret() {
  let secret = localStorage.getItem("korsosql-session");
  if (!secret || secret.length < 32) {
    const bytes = crypto.getRandomValues(new Uint8Array(16));
    secret = [...bytes].map((b) => b.toString(16).padStart(2, "0")).join("");
    localStorage.setItem("korsosql-session", secret);
  }
  return secret;
}

const MAX_SEQ = 100000;
const MAX_KORSO_LENGTH = 8192;

function isWellFormedOp(op) {
  return (
    op !== null &&
    typeof op === "object" &&
    Number.isInteger(op.seq) &&
    op.seq >= 1 &&
    op.seq <= MAX_SEQ &&
    typeof op.epoch === "string" &&
    typeof op.time === "string" &&
    typeof op.author === "string" &&
    typeof op.owner === "string" &&
    typeof op.writer === "boolean" &&
    typeof op.korso === "string" &&
    op.korso.length <= MAX_KORSO_LENGTH &&
    typeof op.signature === "string"
  );
}

async function ownerOf(secret) {
  const digest = await crypto.subtle.digest("SHA-256", new TextEncoder().encode(`korsosql-omistaja:${secret}`));
  return [...new Uint8Array(digest).slice(0, 8)].map((b) => b.toString(16).padStart(2, "0")).join("");
}
