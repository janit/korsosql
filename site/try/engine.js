import { Sync } from "./sync.js";

const ROW_LIMIT = 500;
const DEFAULT_ERROR = "Joku meni päin vittua.";

const APP_RULES = [
  "CREATE TABLE korso_tekija (omistaja TEXT, kirjottaja INTEGER NOT NULL)",
  "INSERT INTO korso_tekija VALUES (NULL, 0)",
  `CREATE TRIGGER korso_varattu_piikki_lisays BEFORE INSERT ON steissin_piikki
   WHEN (SELECT kirjottaja FROM korso_tekija) = 0
    AND (SELECT omistaja FROM asukkaat WHERE tunnus = NEW.asukas_id) IS NOT NULL
    AND (SELECT omistaja FROM asukkaat WHERE tunnus = NEW.asukas_id) IS NOT (SELECT omistaja FROM korso_tekija)
   BEGIN SELECT RAISE(ABORT, 'Tää piikki on varattu toiselle selaimelle.'); END`,
  `CREATE TRIGGER korso_varattu_piikki_muutos BEFORE UPDATE ON steissin_piikki
   WHEN (SELECT kirjottaja FROM korso_tekija) = 0
    AND (((SELECT omistaja FROM asukkaat WHERE tunnus = OLD.asukas_id) IS NOT NULL
         AND (SELECT omistaja FROM asukkaat WHERE tunnus = OLD.asukas_id) IS NOT (SELECT omistaja FROM korso_tekija))
     OR ((SELECT omistaja FROM asukkaat WHERE tunnus = NEW.asukas_id) IS NOT NULL
         AND (SELECT omistaja FROM asukkaat WHERE tunnus = NEW.asukas_id) IS NOT (SELECT omistaja FROM korso_tekija)))
   BEGIN SELECT RAISE(ABORT, 'Tää piikki on varattu toiselle selaimelle.'); END`,
  `CREATE TRIGGER korso_vaan_oman_nollatun_voi_sulkea BEFORE DELETE ON asukkaat
   WHEN (SELECT kirjottaja FROM korso_tekija) = 0
    AND (OLD.omistaja IS NULL
         OR OLD.omistaja IS NOT (SELECT omistaja FROM korso_tekija)
         OR coalesce((SELECT sum(muutos_sentteinä) FROM steissin_piikki WHERE asukas_id = OLD.tunnus), 0) <> 0)
   BEGIN SELECT RAISE(ABORT, 'Vaan oman piikin voi sulkea, ja vaan kun saldo on nolla.'); END`,
  `CREATE TRIGGER korso_varattu_nimi BEFORE INSERT ON asukkaat
   WHEN EXISTS (SELECT 1 FROM asukkaat WHERE lower(nimi) = lower(NEW.nimi))
   BEGIN SELECT RAISE(ABORT, 'Tää nimi on jo varattu.'); END`,
];

const $ = (id) => document.getElementById(id);

export async function startEngine() {
  setStatus("Ladataan kääntäjää ja kantaa…");
  if (!window.crossOriginIsolated) {
    throw new Error("selain ei anna käyttää jaettua muistia. Sivu pitää avata https:n tai localhostin kautta.");
  }
  const { translate, spede } = await loadTranslator(new URL("./korsosql.wasm", import.meta.url));
  const { connect } = await import(new URL("../vendor/turso/turso.js", import.meta.url).href);
  const app = new App(translate, connect, spede);
  await app.start();
  return app;
}

async function loadTranslator(url) {
  const { instance } = await WebAssembly.instantiateStreaming(fetch(url), {});
  const exports = instance.exports;
  const encoder = new TextEncoder();
  const decoder = new TextDecoder();
  const write = (bytes) => {
    const size = Math.max(bytes.length, 1);
    const pointer = exports.korso_alloc(size);
    new Uint8Array(exports.memory.buffer, pointer, bytes.length).set(bytes);
    return [pointer, size];
  };
  const result = (length) => JSON.parse(decoder.decode(new Uint8Array(exports.memory.buffer, exports.korso_result(), length).slice()));
  const spede = (source) => {
    const sourceBytes = encoder.encode(source);
    const [sourcePointer, sourceSize] = write(sourceBytes);
    const length = exports.korso_spede(sourcePointer, sourceBytes.length);
    exports.korso_free(sourcePointer, sourceSize);
    return result(length);
  };
  const translate = (source, now, owner) => {
    const sourceBytes = encoder.encode(source);
    const nowBytes = encoder.encode(now || "");
    const ownerBytes = encoder.encode(owner || "");
    const [sourcePointer, sourceSize] = write(sourceBytes);
    const [nowPointer, nowSize] = write(nowBytes);
    const [ownerPointer, ownerSize] = write(ownerBytes);
    const length = exports.korso_translate(
      sourcePointer,
      sourceBytes.length,
      nowPointer,
      nowBytes.length,
      ownerPointer,
      ownerBytes.length,
    );
    exports.korso_free(sourcePointer, sourceSize);
    exports.korso_free(nowPointer, nowSize);
    exports.korso_free(ownerPointer, ownerSize);
    return result(length);
  };
  return { translate, spede };
}

export class App {
  constructor(translate, connect, spede) {
    this.translate = translate;
    this.spede = spede;
    this.connect = connect;
    this.db = null;
    this.queue = Promise.resolve();
    this.seed = null;
    this.applied = 0;
    this.pendingOps = new Map();
    this.myRequests = new Map();
    this.waiters = new Map();
    this.listeners = [];
    this.flushListeners = [];
    this.madeListeners = [];
    this.flushing = false;
    this.offline = false;
    this.sync = new Sync(this);
  }

  async start() {
    await this.loadSeed();
    await this.sync.prepare();
    await this.rebuild();
    this.sync.start();
  }

  async loadSeed() {
    const response = await fetch("/api/seed", { cache: "no-store" }).catch(() => null);
    if (response && response.ok) {
      this.seed = { epoch: response.headers.get("x-korso-epoch"), text: await response.text() };
      this.offline = false;
      rememberSeed(this.seed);
      return;
    }
    const saved = savedState();
    if (saved) {
      this.seed = { epoch: saved.epoch, text: saved.seed };
      this.offline = true;
      return;
    }
    this.offline = !navigator.onLine;
    const parts = await Promise.all(["./steissi.ksql", "./steissi-1337.ksql"].map((f) => fetch(new URL(f, import.meta.url)).then((r) => r.text())));
    this.seed = { epoch: null, text: parts.join("\n") };
  }

  rebuild(message, { withQueue = true } = {}) {
    return this.enqueue(async () => {
      setStatus("Ladataan kantaa…");
      if (this.db) {
        await this.db.close().catch(() => {});
      }
      this.db = await this.connect(":memory:");
      const translated = this.translate(this.seed.text);
      if (!translated.ok) {
        throw new Error(`siemen ei käänny: rivi ${translated.error.line}: ${translated.error.message}`);
      }
      await new Runner(this.db).steps(translated.steps, new Output());
      for (const sql of APP_RULES) {
        await this.db.exec(sql);
      }
      this.applied = 0;
      for (const op of savedOps(this.seed.epoch)) {
        if (!this.pendingOps.has(op.seq)) {
          this.pendingOps.set(op.seq, op);
        }
      }
      await this.applyPending();
      if (withQueue) {
        await this.applyQueueLocally();
        await this.applyHeardLocally();
      }
      setStatus(message || this.readyText(), this.offline ? "" : "good");
      this.renderSchema();
      this.notify();
    });
  }

  readyText() {
    if (this.offline) {
      const waiting = queuedChanges().length;
      return `Offline-moodi: kanta on tallessa tässä selaimessa${waiting ? `, ${waiting} muutosta jonossa` : ""}. Muutokset lähtee muille ku netti palaa.`;
    }
    return "Valmista. Kirjota KorsoSQL:ää ja paina Aja (Ctrl+Enter).";
  }

  async applyQueueLocally() {
    for (const change of queuedChanges()) {
      if (change.epoch !== this.seed.epoch) {
        continue;
      }
      const translated = this.translate(change.korso, change.time, change.owner);
      if (!translated.ok) {
        continue;
      }
      await this.actAs(change.owner, change.writer);
      await this.execute(translated.steps, new Output());
    }
  }

  async applyHeardLocally() {
    for (const change of heardChanges()) {
      if (change.epoch === this.seed.epoch) {
        await this.runHeard(change);
      }
    }
  }

  async runHeard(change) {
    const translated = this.translate(change.korso, change.time, change.owner);
    if (!translated.ok) {
      return false;
    }
    const output = new Output();
    await this.actAs(change.owner, false);
    await this.execute(translated.steps, output);
    return !output.failed;
  }

  async applyHeard(change) {
    if (this.sync.canSubmit()) {
      return false;
    }
    if (change.epoch !== this.seed.epoch || heardChanges().some((known) => known.id === change.id)) {
      return false;
    }
    const applied = await this.enqueue(() => this.runHeard(change));
    if (applied) {
      saveHeard([...heardChanges(), change]);
      this.notify();
    }
    return applied;
  }

  ownQueue() {
    return queuedChanges().filter((change) => change.epoch === this.seed.epoch);
  }

  hasLocalChanges() {
    return queuedChanges().length > 0 || heardChanges().length > 0;
  }

  onMade(listener) {
    this.madeListeners.push(listener);
  }

  tellMade(change) {
    for (const listener of this.madeListeners) {
      listener(change);
    }
  }

  queuedCount() {
    return queuedChanges().length;
  }

  onFlush(listener) {
    this.flushListeners.push(listener);
  }

  async dropLocalChanges() {
    saveHeard([]);
    await this.rebuild(null, { withQueue: false });
  }

  async sendQueue() {
    if (this.flushing) {
      return;
    }
    this.flushing = true;
    const report = { sent: 0, failed: [], dropped: 0, left: 0 };
    try {
      let changes = queuedChanges();
      const current = changes.filter((change) => change.epoch === this.seed.epoch);
      report.dropped = changes.length - current.length;
      changes = current;
      saveQueue(changes);
      while (changes.length > 0 && this.sync.canSubmit()) {
        const reply = await this.sync.submit(changes[0].korso);
        if (!reply.ok && reply.lost) {
          break;
        }
        if (!reply.ok && reply.slowDown) {
          await new Promise((resolve) => setTimeout(resolve, 1000));
          continue;
        }
        const change = changes.shift();
        saveQueue(changes);
        if (!reply.ok) {
          report.failed.push(`${firstLine(change.korso)}: ${reply.reason}`);
          continue;
        }
        const output = await new Promise((resolve) => this.waiters.set(reply.seq, resolve));
        if (output.failed) {
          const error = output.blocks.find((block) => block.kind === "error");
          report.failed.push(`${firstLine(change.korso)}: ${error ? error.text : "ei menny läpi"}`);
        } else {
          report.sent++;
        }
      }
      report.left = changes.length;
    } finally {
      this.flushing = false;
    }
    if (report.left > 0) {
      await this.rebuild();
    }
    for (const listener of this.flushListeners) {
      listener(report);
    }
    this.notify();
    return report;
  }

  enqueue(work) {
    const next = this.queue.then(work);
    this.queue = next.catch(() => {});
    return next;
  }

  onChange(listener) {
    this.listeners.push(listener);
  }

  translateHere(korso) {
    return this.translate(korso, null, this.sync.owner);
  }

  async actAs(owner, writer) {
    const statement = await this.db.prepare("UPDATE korso_tekija SET omistaja = ?, kirjottaja = ?");
    await statement.run(owner ?? null, writer ? 1 : 0);
  }

  async query(korso) {
    const translated = this.translateHere(korso);
    if (!translated.ok) {
      throw new Error(translated.error.message);
    }
    return this.enqueue(async () => {
      const output = new Output();
      await new Runner(this.db).steps(translated.steps, output);
      const table = output.blocks.filter((b) => b.kind === "table").pop();
      return table ? table.rows.map((row) => Object.fromEntries(table.columns.map((c, n) => [c, row[n]]))) : [];
    });
  }

  async change(korso) {
    const translated = this.translateHere(korso);
    if (!translated.ok) {
      return { ok: false, reason: translated.error.message };
    }
    if (this.sync.canSubmit() && !this.flushing && queuedChanges().length === 0) {
      const reply = await this.sync.submit(korso);
      if (!reply.ok) {
        return reply;
      }
      const output = await new Promise((resolve) => this.waiters.set(reply.seq, resolve));
      if (!output.failed) {
        this.tellMade({ id: randomId(), korso, epoch: this.seed.epoch, owner: this.sync.owner, writer: this.sync.writer, time: localTime() });
      }
      return { ok: !output.failed, seq: reply.seq, output };
    }
    const output = await this.runLocallyAndQueue(korso, translated);
    return { ok: !output.failed, output, queued: this.sync.available() && !output.failed, local: true };
  }

  async runLocallyAndQueue(korso, translated) {
    const output = new Output();
    const change = { id: randomId(), korso, epoch: this.seed.epoch, owner: this.sync.owner, writer: this.sync.writer, time: localTime() };
    await this.enqueue(async () => {
      await this.actAs(change.owner, change.writer);
      await this.execute(translated.steps, output);
    });
    if (!output.failed && this.sync.available()) {
      saveQueue([...queuedChanges(), change]);
      this.sync.render();
      this.tellMade(change);
    }
    this.notify();
    return output;
  }

  notify() {
    for (const listener of this.listeners) {
      listener();
    }
  }

  async run(source, results) {
    const translated = this.translateHere(source);
    if (!translated.ok) {
      const output = new Output();
      output.error(`Rivi ${translated.error.line}, sarake ${translated.error.column}: ${translated.error.message}`);
      output.render(results);
      return;
    }
    if (translated.effect !== "read" && this.sync.canSubmit() && !this.flushing && queuedChanges().length === 0) {
      setStatus("Lähetetään muutos palvelimelle…");
      const reply = await this.sync.submit(source);
      if (!reply.ok) {
        const output = new Output();
        output.error(reply.reason);
        output.render(results);
        setStatus("Palvelin ei hyväksyny muutosta.", "bad");
        return;
      }
      this.myRequests.set(reply.seq, results);
      setStatus(`Muutos #${reply.seq} hyväksytty, ajetaan kaikilla.`, "good");
      return;
    }
    if (translated.effect !== "read") {
      const output = await this.runLocallyAndQueue(source, translated);
      if (this.sync.available() && !output.failed) {
        output.notice("Ei yhteyttä palvelimeen: muutos tehtiin tähän selaimeen ja se on jonossa. Se lähtee muille ku yhteys palaa.");
      } else if (!output.failed) {
        output.notice("Ei palvelinta: tää muutos jäi vaan sun selaimeen.");
      }
      output.render(results);
      this.renderSchema();
      return;
    }
    await this.enqueue(async () => {
      const output = new Output();
      await this.execute(translated.steps, output);
      output.render(results);
    });
  }

  async execute(steps, output) {
    const started = performance.now();
    try {
      await new Runner(this.db).steps(steps, output);
    } catch (error) {
      output.error(describeError(error));
      if (error instanceof EndSession) {
        output.warning("Sessio päättyi. Kanta ladataan uusiks.");
        this.rebuild("SAATANAN PERKELE lopetti session, kanta ladattiin uusiks.");
      }
    }
    if (this.db.inTransaction) {
      await this.db.exec("ROLLBACK").catch(() => {});
      output.warning("Transaktio jäi auki, joten se peruttiin.");
    }
    output.took(performance.now() - started);
  }

  receiveOp(op) {
    if (op.epoch !== this.seed.epoch || !Number.isInteger(op.seq) || op.seq <= this.applied || op.seq > this.applied + MAX_PENDING_OPS) {
      return;
    }
    this.pendingOps.set(op.seq, op);
    this.enqueue(() => this.applyPending());
  }

  async applyPending() {
    while (this.pendingOps.has(this.applied + 1)) {
      const op = this.pendingOps.get(this.applied + 1);
      this.pendingOps.delete(op.seq);
      await this.applyOp(op);
    }
  }

  async applyOp(op) {
    const output = new Output();
    const translated = this.translate(op.korso, op.time, op.owner);
    if (translated.ok) {
      await this.actAs(op.owner, op.writer);
      await this.execute(translated.steps, output);
    } else {
      output.error(translated.error.message);
    }
    this.applied = op.seq;
    rememberOp(op);
    const target = this.myRequests.get(op.seq);
    if (target) {
      this.myRequests.delete(op.seq);
      output.render(target);
    }
    const waiter = this.waiters.get(op.seq);
    if (waiter) {
      this.waiters.delete(op.seq);
      waiter(output);
    }
    this.sync.logChange(op, output.failed);
    this.renderSchema();
    this.notify();
  }

  async resetEpoch() {
    this.pendingOps.clear();
    forgetOps();
    saveHeard([]);
    await this.loadSeed();
    await this.rebuild("Yön nollaus: kanta on taas tehtaan asetuksilla.");
  }

  renderSchema() {
    if (!$("korso-tables")) {
      return;
    }
    this.enqueue(async () => {
      const statement = await this.db.prepare("SELECT name FROM sqlite_schema WHERE type = 'table' AND name NOT LIKE 'korso\\_%' ESCAPE '\\' ORDER BY name");
      const tables = (await statement.raw().all()).map((row) => row[0]);
      const list = $("korso-tables");
      list.replaceChildren();
      for (const table of tables) {
        const count = await (await this.db.prepare(`SELECT count(*) FROM "${table.replaceAll('"', '""')}"`)).raw().get();
        const item = document.createElement("li");
        item.textContent = `${table} (${count[0]})`;
        list.append(item);
      }
    });
  }
}

class Runner {
  constructor(db) {
    this.db = db;
    this.tryDepth = 0;
  }

  async steps(steps, output, caught = null) {
    for (const step of steps) {
      await this.step(step, output, caught);
    }
  }

  async step(step, output, caught) {
    switch (step.kind) {
      case "sql":
        return this.sql(step, output);
      case "message": {
        const message = await this.text(step.message);
        return step.level === "warning" ? output.warning(`VOI VITTU: ${message}`) : output.notice(`OHO: ${message}`);
      }
      case "raise": {
        if (!step.message && caught) {
          throw caught;
        }
        const message = step.message ? await this.text(step.message) : DEFAULT_ERROR;
        throw new KorsoError("P0001", message);
      }
      case "end_session":
        throw new EndSession(await this.text(step.message));
      case "if": {
        const value = await this.value(`CASE WHEN (${step.condition}) THEN 1 ELSE 0 END`);
        return this.steps(value === 1 ? step.then : step.otherwise, output, caught);
      }
      case "try":
        return this.tryBlock(step, output, caught);
      default:
        throw new Error(`tuntematon askel ${step.kind}`);
    }
  }

  async tryBlock(step, output, caught) {
    const savepoint = `korso_yrita_${++this.tryDepth}`;
    await this.db.exec(`SAVEPOINT ${savepoint}`);
    try {
      await this.steps(step.body, output, caught);
      await this.db.exec(`RELEASE ${savepoint}`);
    } catch (error) {
      if (error instanceof EndSession) {
        throw error;
      }
      await this.db.exec(`ROLLBACK TO ${savepoint}`);
      await this.db.exec(`RELEASE ${savepoint}`);
      await this.steps(step.handler, output, error);
    } finally {
      this.tryDepth--;
    }
  }

  async sql(step, output) {
    const several = step.statements.length > 1;
    if (several) {
      await this.db.exec("SAVEPOINT korso_monta");
    }
    try {
      for (const sql of step.statements) {
        await this.statement(sql, step, output);
      }
      if (several) {
        await this.db.exec("RELEASE korso_monta");
      }
    } catch (error) {
      if (several) {
        await this.db.exec("ROLLBACK TO korso_monta").catch(() => {});
        await this.db.exec("RELEASE korso_monta").catch(() => {});
      }
      throw error;
    }
  }

  async statement(sql, step, output) {
    let statement;
    try {
      statement = await this.db.prepare(sql);
    } catch (error) {
      console.warn("Turso ei hyväksyny lausetta:", sql, "KorsoSQL:", step.korso);
      throw error;
    }
    if (!statement.reader) {
      const result = await statement.run();
      output.changed(step.korso, sql, result.changes);
      return;
    }
    const columns = statement.columns().map((c) => c.name);
    let rows = await statement.raw().all();
    if (step.unique_rows) {
      rows = uniqueRows(rows, step.unique_rows);
    }
    output.table(step.korso, sql, columns, rows);
  }

  async value(expression) {
    const row = await (await this.db.prepare(`SELECT ${expression}`)).raw().get();
    return row ? row[0] : null;
  }

  async text(expression) {
    const value = await this.value(expression);
    if (value === null || value === undefined) {
      throw new KorsoError("P0001", "viestin pitää olla tekstiä eikä EMT");
    }
    return String(value);
  }
}

function uniqueRows(rows, rule) {
  const seen = new Set();
  const kept = [];
  for (const row of rows) {
    const key = JSON.stringify(row.map((value) => {
      if (typeof value !== "string") {
        return value;
      }
      const normal = value.normalize("NFC");
      return rule.ignore_case ? normal.toUpperCase().toLowerCase() : normal;
    }));
    if (!seen.has(key)) {
      seen.add(key);
      kept.push(row);
    }
  }
  const end = rule.limit === null ? undefined : rule.offset + rule.limit;
  return kept.slice(rule.offset, end);
}

class KorsoError extends Error {
  constructor(sqlstate, message) {
    super(message);
    this.sqlstate = sqlstate;
  }
}

class EndSession extends Error {}

function describeError(error) {
  if (error instanceof EndSession) {
    return `SAATANAN PERKELE: ${error.message}`;
  }
  if (error instanceof KorsoError) {
    return `PERKELE: ${error.message} (SQLSTATE ${error.sqlstate})`;
  }
  return `Kanta sano: ${String(error.message || error).replace(/^step failed: /, "")}`;
}

export class Output {
  constructor() {
    this.blocks = [];
    this.failed = false;
  }

  table(korso, sql, columns, rows) {
    this.blocks.push({ kind: "table", korso, sql, columns, rows });
  }

  changed(korso, sql, changes) {
    this.blocks.push({ kind: "info", korso, sql, text: `${changes} riviä muuttu.` });
  }

  notice(text) {
    this.blocks.push({ kind: "notice", text });
  }

  warning(text) {
    this.blocks.push({ kind: "warning", text });
  }

  error(text) {
    this.failed = true;
    this.blocks.push({ kind: "error", text });
  }

  took(ms) {
    this.ms = ms;
  }

  render(target) {
    target.replaceChildren();
    for (const block of this.blocks) {
      target.append(renderBlock(block));
    }
    if (this.ms !== undefined) {
      const time = document.createElement("p");
      time.className = "korso-time";
      time.textContent = `Meni ${this.ms.toFixed(1)} ms.`;
      target.append(time);
    }
  }
}

export function renderBlock(block) {
  const section = document.createElement("section");
  section.className = `korso-block korso-${block.kind}`;
  if (block.sql) {
    const details = document.createElement("details");
    const summary = document.createElement("summary");
    summary.textContent = firstLine(block.korso);
    const pre = document.createElement("pre");
    pre.textContent = block.sql;
    details.append(summary, pre);
    section.append(details);
  }
  if (block.kind === "table") {
    section.append(renderTable(block.columns, block.rows));
    const count = document.createElement("p");
    count.className = "korso-count";
    count.textContent = block.rows.length > ROW_LIMIT ? `${block.rows.length} riviä, näytetään ${ROW_LIMIT} ekaa.` : `${block.rows.length} riviä.`;
    section.append(count);
  } else {
    const text = document.createElement("p");
    text.textContent = block.text;
    section.append(text);
  }
  return section;
}

function renderTable(columns, rows) {
  const wrapper = document.createElement("div");
  wrapper.className = "table";
  const table = document.createElement("table");
  const head = table.createTHead().insertRow();
  for (const column of columns) {
    const th = document.createElement("th");
    th.textContent = column;
    head.append(th);
  }
  const body = table.createTBody();
  for (const row of rows.slice(0, ROW_LIMIT)) {
    const tr = body.insertRow();
    for (const value of row) {
      const td = tr.insertCell();
      td.textContent = value === null ? "EMT" : String(value);
      if (value === null) {
        td.className = "korso-null";
      }
    }
  }
  wrapper.append(table);
  return wrapper;
}

function firstLine(text) {
  const line = (text || "").split("\n")[0];
  return line.length > 90 ? `${line.slice(0, 90)}…` : line;
}

export function setStatus(text, mood = "") {
  const status = $("korso-status");
  if (!status) {
    return;
  }
  status.textContent = text;
  status.dataset.mood = mood;
}

const MAX_PENDING_OPS = 10000;

const STATE_KEY = "korsosql-tila";
const QUEUE_KEY = "korsosql-jono";
const HEARD_KEY = "korsosql-kuultu";
const MAX_HEARD = 500;

function savedState() {
  try {
    const state = JSON.parse(localStorage.getItem(STATE_KEY) || "null");
    return state && typeof state.seed === "string" && Array.isArray(state.ops) ? state : null;
  } catch {
    return null;
  }
}

function writeState(state) {
  try {
    localStorage.setItem(STATE_KEY, JSON.stringify(state));
  } catch (error) {
    console.warn("Kantaa ei saatu tallennettua selaimeen:", error);
  }
}

function rememberSeed(seed) {
  const saved = savedState();
  const ops = saved && saved.epoch === seed.epoch ? saved.ops : [];
  writeState({ epoch: seed.epoch, seed: seed.text, ops });
}

function rememberOp(op) {
  const saved = savedState();
  if (!saved || saved.epoch !== op.epoch || saved.ops.some((known) => known.seq === op.seq)) {
    return;
  }
  saved.ops.push(op);
  writeState(saved);
}

function forgetOps() {
  const saved = savedState();
  if (saved) {
    writeState({ ...saved, ops: [] });
  }
}

function savedOps(epoch) {
  const saved = savedState();
  return saved && saved.epoch === epoch ? saved.ops.filter((op) => Number.isInteger(op.seq)) : [];
}

function queuedChanges() {
  try {
    const queue = JSON.parse(localStorage.getItem(QUEUE_KEY) || "[]");
    return Array.isArray(queue) ? queue.filter((change) => typeof change.korso === "string") : [];
  } catch {
    return [];
  }
}

function saveQueue(changes) {
  try {
    if (changes.length === 0) {
      localStorage.removeItem(QUEUE_KEY);
    } else {
      localStorage.setItem(QUEUE_KEY, JSON.stringify(changes));
    }
  } catch (error) {
    console.warn("Jonoa ei saatu tallennettua:", error);
  }
}

function localTime() {
  return new Date().toISOString().slice(0, 19).replace("T", " ");
}

function heardChanges() {
  try {
    const heard = JSON.parse(localStorage.getItem(HEARD_KEY) || "[]");
    return Array.isArray(heard) ? heard.filter((change) => typeof change.korso === "string" && typeof change.id === "string") : [];
  } catch {
    return [];
  }
}

function saveHeard(changes) {
  try {
    if (changes.length === 0) {
      localStorage.removeItem(HEARD_KEY);
    } else {
      localStorage.setItem(HEARD_KEY, JSON.stringify(changes.slice(-MAX_HEARD)));
    }
  } catch (error) {
    console.warn("Kuultuja muutoksia ei saatu tallennettua:", error);
  }
}

function randomId() {
  return [...crypto.getRandomValues(new Uint8Array(8))].map((b) => b.toString(16).padStart(2, "0")).join("");
}
