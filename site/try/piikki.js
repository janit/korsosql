import { setupSound } from "./aani.js";
import { setStatus, startEngine } from "./engine.js";

const $ = (id) => document.getElementById(id);

const ACTIONS = [
  { route: 418, name: "tuoppi", label: "Talon tuoppi +6,50", selite: "Talon tuoppi", sentit: 650 },
  { route: 200, name: "kahvi", label: "Kahvi ja sämpylä +5,50", selite: "Kahvi ja sämpylä", sentit: 550 },
  { route: 201, name: "biljardi", label: "Biljarditunti +12,00", selite: "Biljarditunti", sentit: 1200 },
  { route: 202, name: "kierros", label: "Koko baarin kierros +85,00", selite: "Koko baarin kierros", sentit: 8500 },
  { route: 204, name: "lyhennys", label: "Lyhennä 5 €", selite: "Piikin lyhennys", sentit: -500 },
];

main().catch((error) => {
  setStatus(`Ei lähteny käyntiin: ${error.message}`, "bad");
  console.error(error);
});

let wanted = null;
let updating = Promise.resolve();
let people = [];

function choose(id) {
  wanted = id === null || id === undefined || id === "" ? null : String(id);
  if (wanted === null) {
    localStorage.removeItem("piikki-asukas");
  } else {
    localStorage.setItem("piikki-asukas", wanted);
  }
}

function update(app) {
  updating = updating
    .then(() => loadPeople(app))
    .then(() => refresh(app))
    .catch((error) => console.error(error));
  return updating;
}

async function main() {
  const app = await startEngine();
  if (app.offline) {
    setStatus(app.readyText());
  } else {
    setStatus("Piikki Pro on tuotannossa. Valitse asiakas.", "good");
  }
  const select = $("piikki-asukas");
  choose(localStorage.getItem("piikki-asukas"));
  await loadFlats(app);
  $("piikki-open").addEventListener("click", () => {
    const form = $("piikki-new");
    form.hidden = !form.hidden;
    $("piikki-open").setAttribute("aria-expanded", String(!form.hidden));
    if (!form.hidden) {
      $("piikki-new-name").focus();
    }
  });
  $("piikki-close").addEventListener("click", () => closeTab(app));
  $("piikki-new").addEventListener("submit", (event) => {
    event.preventDefault();
    openTab(app);
  });
  select.addEventListener("change", () => {
    choose(select.value);
    update(app);
  });
  for (const action of ACTIONS) {
    const button = document.createElement("button");
    button.type = "button";
    button.textContent = action.label;
    button.className = action.sentit < 0 ? "piikki-pay" : "";
    button.addEventListener("click", () => addToTab(app, action));
    $("piikki-actions").append(button);
  }
  const payAll = document.createElement("button");
  payAll.type = "button";
  payAll.textContent = "Maksa koko piikki";
  payAll.className = "piikki-pay";
  payAll.addEventListener("click", () => payEverything(app));
  $("piikki-actions").append(payAll);
  app.onChange(() => update(app));
  setupSound(app, feedback);
  app.onFlush((report) => {
    localStorage.removeItem("piikki-valitse-oma");
    feedback(flushText(report), report.failed.length > 0);
  });
  await update(app);
  if (app.offline) {
    feedback("Ei nettiä, mut Piikki Pro toimii: kaikki menee jonoon ja lähtee muille ku yhteys palaa.");
  }
}

function flushText(report) {
  const parts = [`Netti palas: ${report.sent} jonossa ollutta muutosta meni kaikille.`];
  if (report.failed.length > 0) {
    parts.push(`${report.failed.length} ei menny läpi: ${report.failed.join("; ")}`);
  }
  if (report.dropped > 0) {
    parts.push(`${report.dropped} heitettiin pois, koska yön nollaus ehti välissä.`);
  }
  if (report.left > 0) {
    parts.push(`${report.left} odottaa vielä jonossa.`);
  }
  return parts.join(" ");
}

async function loadPeople(app) {
  const select = $("piikki-asukas");
  people = await app.query(`VALKKAA tunnus, nimi, KATO JOS omistaja ON JOTAI NII 1 MUUTE 0 HOMMA SELVÄ NIINKU oma
TOST asukkaat
TIETSÄ MISS omistaja EI OO MITÄÄ TAI SIT omistaja ON NIINKU MINÄ()
JA NIINKO JÄRJESTYKSES oma ALAS, nimi;`);
  const ownName = localStorage.getItem("piikki-oma-nimi");
  const own = people.find((p) => p.oma && p.nimi === ownName);
  if (own && localStorage.getItem("piikki-valitse-oma")) {
    choose(own.tunnus);
  }
  if (!people.some((p) => String(p.tunnus) === wanted)) {
    choose(people[0]?.tunnus ?? null);
  }
  const key = people.map((p) => `${p.tunnus}:${p.oma}`).join(",");
  if (select.dataset.people !== key) {
    select.dataset.people = key;
    select.replaceChildren(
      ...people.map((person) => new Option(person.oma ? `${person.nimi} (sun oma)` : person.nimi, person.tunnus)),
    );
  }
  select.value = wanted ?? "";
}

async function loadFlats(app) {
  const flats = await app.query("VALKKAA tunnus, lempinimi TOST kämppä JA NIINKO JÄRJESTYKSES lempinimi;");
  $("piikki-new-flat").replaceChildren(...flats.map((flat) => new Option(flat.lempinimi, flat.tunnus)));
}

async function closeTab(app) {
  const id = selectedPerson();
  if (id === null || !window.confirm("Suljetaanko sun piikki? Nimi vapautuu muille.")) {
    return;
  }
  const korso = `VIE TOST asukkaat TIETSÄ MISS ${personMatch(id, "tunnus")};`;
  feedback("Suljetaan piikkiä…");
  const routed = runRoute(app, 410, "sule_piikki", korso);
  if (!routed.ok) {
    feedback(`Voe rähmä: ${routed.reason}`, true);
    return;
  }
  const result = await app.change(routed.korso);
  if (!result.ok) {
    const reason = result.reason || result.output?.blocks.find((b) => b.kind === "error")?.text || "ei onnistunu";
    feedback(`Voe rähmä: ${reason}`, true);
    return;
  }
  choose(null);
  localStorage.removeItem("piikki-oma-nimi");
  localStorage.removeItem("piikki-valitse-oma");
  app.sync.reconnect();
  await update(app);
  feedback("Piikki suljettu. Kiitti ja moro!");
}

async function openTab(app) {
  const name = $("piikki-new-name").value.normalize("NFC").replace(/\s+/g, " ").trim();
  const flat = Number($("piikki-new-flat").value);
  if (!/^[\p{L}][\p{L}\p{M} .'-]{1,59}$/u.test(name)) {
    feedback("Nimessä saa olla 2–60 kirjainta, välilyöntejä, viivoja ja heittomerkkejä.", true);
    return;
  }
  if (!Number.isInteger(flat) || flat <= 0) {
    feedback("Valitse kämppä.", true);
    return;
  }
  const quoted = name.replaceAll("'", "''");
  const korso = `PAA asukkaat (nimi, kämppä_id, omistaja)\nNÄÄ VITUN ('${quoted}', ${flat}, MINÄ())\nJA NÄYTÄ VIEL tunnus;`;
  feedback("Avataan piikkiä…");
  const routed = runRoute(app, 201, "uus_asiakas", korso);
  if (!routed.ok) {
    feedback(`Voe rähmä: ${routed.reason}`, true);
    return;
  }
  const result = await app.change(routed.korso);
  if (!result.ok) {
    const reason = result.reason || result.output?.blocks.find((b) => b.kind === "error")?.text || "ei onnistunu";
    feedback(`Voe rähmä: ${reason}`, true);
    return;
  }
  const table = result.output?.blocks.find((b) => b.kind === "table");
  const id = table?.rows[0]?.[0];
  if (id !== undefined) {
    choose(id);
  }
  localStorage.setItem("piikki-oma-nimi", name);
  if (result.queued) {
    localStorage.setItem("piikki-valitse-oma", "1");
  }
  app.sync.reconnect();
  $("piikki-new-name").value = "";
  $("piikki-new").hidden = true;
  $("piikki-open").setAttribute("aria-expanded", "false");
  await update(app);
  const later = result.queued ? " Ei nettiä: piikki on jonossa ja varataan ku yhteys palaa." : "";
  feedback(`Tervetuloa Steissille, ${name}! Piikki on auki ja varattu tälle selaimelle, eikä kukaa muu voi valita sitä.${later}`);
}

function ownPerson(id) {
  return people.find((p) => p.tunnus === id && p.oma);
}

function personId(id) {
  const own = ownPerson(id);
  if (!own) {
    return String(id);
  }
  return `(VALKKAA tunnus TOST asukkaat TIETSÄ MISS ${ownMatch(own)})`;
}

function personMatch(id, column) {
  const own = ownPerson(id);
  return own ? ownMatch(own) : `${column} ON NIINKU ${id}`;
}

function ownMatch(own) {
  return `omistaja ON NIINKU MINÄ() JA TIETSÄ nimi ON NIINKU '${own.nimi.replaceAll("'", "''")}'`;
}

function selectedPerson() {
  const id = Number(wanted);
  return wanted !== null && Number.isInteger(id) && id > 0 ? id : null;
}

async function addToTab(app, action) {
  const id = selectedPerson();
  if (id === null) {
    return;
  }
  const korso = `PAA steissin_piikki (asukas_id, selite, muutos_sentteinä)\nNÄÄ VITUN (${personId(id)}, '${action.selite}', ${action.sentit});`;
  await send(app, action.route, action.name, korso, `${action.selite}: kirjattu.`);
}

async function payEverything(app) {
  const id = selectedPerson();
  if (id === null) {
    return;
  }
  const cents = await balance(app, id);
  if (cents <= 0) {
    feedback("Ei oo mitään maksettavaa. Puhtaat paperit!");
    return;
  }
  const korso = `PAA steissin_piikki (asukas_id, selite, muutos_sentteinä)\nNÄÄ VITUN (${personId(id)}, 'Koko piikki maksettu', ${-cents});`;
  await send(app, 402, "maksu", korso, `Maksettu ${euros(cents)}. Respect.`);
}

async function send(app, route, name, korso, success) {
  const routed = runRoute(app, route, name, korso);
  if (!routed.ok) {
    feedback(`Voe rähmä: ${routed.reason}`, true);
    return;
  }
  feedback("Lähetetään…");
  const started = performance.now();
  const result = await app.change(routed.korso);
  const ms = (performance.now() - started).toFixed(0);
  if (!result.ok) {
    const reason = result.reason || result.output?.blocks.find((b) => b.kind === "error")?.text || "voe rähmä";
    feedback(`Voe rähmä: ${reason}`, true);
    return;
  }
  const where = result.queued
    ? "jonoon (ei nettiä), lähtee kaikille ku yhteys palaa"
    : result.local
      ? "vaan tähän selaimeen (ei palvelinta)"
      : `kaikille, muutos #${result.seq}`;
  feedback(`${success} Meni ${where}, ${ms} ms.`);
}

function runRoute(app, route, name, korso) {
  const program = spedeRoute(route, name, korso);
  $("piikki-spede").textContent = program;
  const reply = app.spede(program);
  if (!reply.ok) {
    $("piikki-ast").textContent = `SpedeScript-virhe rivillä ${reply.error.line}: ${reply.error.message}`;
    $("piikki-korso").textContent = "";
    $("piikki-exit").textContent = "";
    return { ok: false, reason: reply.error.message };
  }
  const run = reply.run;
  $("piikki-ast").textContent = renderAst(run.program);
  $("piikki-korso").textContent = run.output;
  $("piikki-exit").textContent = `Exit code ${run.exit_code}`;
  if (run.exit_code !== 0) {
    return { ok: false, reason: `reitti päätty koodilla ${run.exit_code}: ${run.output.trim()}` };
  }
  return { ok: true, korso: run.output.trimEnd() };
}

function renderAst(program) {
  const lines = ["Ohjelma"];
  const children = [
    ...program.declarations.map((d) => ({ declaration: d })),
    { main: program.main },
  ];
  children.forEach((child, index) => {
    const last = index === children.length - 1;
    if (child.declaration) {
      lines.push(`${last ? "└─" : "├─"} ${describeDeclaration(child.declaration)}`);
    } else {
      lines.push(`${last ? "└─" : "├─"} suottaapi olla`);
      addStatements(lines, child.main, last ? "   " : "│  ");
    }
  });
  return lines.join("\n");
}

function describeDeclaration(declaration) {
  const value = declaration.value;
  if (value.kind === "suottaapi") {
    return `suottaapi ${declaration.name} = ${value.value}`;
  }
  const text = value.value.length > 48 ? `${value.value.slice(0, 48)}…` : value.value;
  return `suattaapi ${declaration.name} = "${text.replaceAll("\n", "\\n")}"`;
}

function addStatements(lines, statements, indent) {
  statements.forEach((statement, index) => {
    const last = index === statements.length - 1;
    const branch = `${indent}${last ? "└─" : "├─"} `;
    const deeper = `${indent}${last ? "   " : "│  "}`;
    if (statement.kind === "helvata") {
      lines.push(`${branch}helvata (${describeExpression(statement.value)})`);
    } else if (statement.kind === "voe_rahma") {
      lines.push(`${branch}voe_rahma`);
    } else {
      lines.push(`${branch}nimittain (${describeExpression(statement.subject)})`);
      statement.arms.forEach((arm, armIndex) => {
        const armLast = armIndex === statement.arms.length - 1;
        const label = arm.label.kind === "vuan_suattaapi_olla" ? "vuan_suattaapi_olla" : `suattaapi_olla_etta (${arm.label.value})`;
        lines.push(`${deeper}${armLast ? "└─" : "├─"} ${label}`);
        addStatements(lines, arm.body, `${deeper}${armLast ? "   " : "│  "}`);
      });
    }
  });
}

function describeExpression(expression) {
  if (expression.kind === "text") {
    return `"${expression.value}"`;
  }
  return String(expression.value);
}

function spedeRoute(route, name, korso) {
  const literal = korso.replaceAll("\\", "\\\\").replaceAll('"', '\\"').replaceAll("\n", "\\n");
  return [
    '#include "spedescriptlib.hpp"',
    "",
    `suottaapi reitti olla_vuan (${route})`,
    "",
    `suattaapi ${name} olla_vuan ("${literal}")`,
    "",
    "suottaapi olla",
    "  nimittain (reitti)",
    `    suattaapi_olla_etta (${route})`,
    `      helvata (${name})`,
    "    vuan_suattaapi_olla",
    "      voe_rahma",
    "  eheheh",
    "eheheh",
  ].join("\n");
}

async function balance(app, id) {
  const rows = await app.query(
    `VALKKAA KELPAA(PALJONKS(muutos_sentteinä), 0) NIINKU sentit TOST steissin_piikki TIETSÄ MISS asukas_id ON NIINKU ${id};`,
  );
  return Number(rows[0]?.sentit ?? 0);
}

async function refresh(app) {
  const closed = app.sync.closed;
  $("piikki-closed").hidden = !closed;
  for (const button of document.querySelectorAll("#piikki-actions button, #piikki-close, #piikki-open, #piikki-new button")) {
    button.disabled = closed;
  }
  const id = selectedPerson();
  if (id === null) {
    return;
  }
  const cents = await balance(app, id);
  $("piikki-saldo").textContent = euros(cents);
  $("piikki-mood").textContent = verdict(cents);
  const [mine] = await app.query(
    `VALKKAA KATO JOS omistaja ON NIINKU MINÄ() NII 1 MUUTE 0 HOMMA SELVÄ NIINKU oma TOST asukkaat TIETSÄ MISS tunnus ON NIINKU ${id};`,
  );
  $("piikki-close").hidden = !(mine?.oma === 1 && cents === 0);
  const recent = await app.query(`VALKKAA p.asukas_id NIINKU asukas, a.nimi NIINKU nimi, p.selite NIINKU selite,
    p.muutos_sentteinä NIINKU sentit, p.lisätty NIINKU lisätty
TOST steissin_piikki NIINKU p OTTAA MESSIIN asukkaat NIINKU a SILLEE ET a.tunnus ON NIINKU p.asukas_id
JA NIINKO JÄRJESTYKSES p.tunnus ALAS
MUT VAA 14;`);
  renderRecent(recent, id);
  const top = await app.query(`VALKKAA a.nimi, PALJONKS(p.muutos_sentteinä) NIINKU sentit
TOST steissin_piikki NIINKU p OTTAA MESSIIN asukkaat NIINKU a SILLEE ET a.tunnus ON NIINKU p.asukas_id
PISTÄ PORUKOIHIN a.tunnus, a.nimi MUT VAA NE PORUKAT JOIL PALJONKS(p.muutos_sentteinä) ENEMMÄ KU 0
JA NIINKO JÄRJESTYKSES sentit ALAS MUT VAA 5;`);
  $("piikki-top").replaceChildren(
    ...top.map((row) => {
      const item = document.createElement("li");
      item.textContent = `${row.nimi}: ${euros(row.sentit)}`;
      return item;
    }),
  );
}

function renderRecent(rows, selected) {
  const target = $("piikki-recent");
  if (rows.length === 0) {
    target.textContent = "Ei tapahtumia. Epäilyttävän siistiä.";
    return;
  }
  const list = document.createElement("ul");
  list.className = "piikki-recent";
  for (const row of rows) {
    const item = document.createElement("li");
    if (row.asukas === selected) {
      item.className = "piikki-recent-selected";
    }
    const what = document.createElement("strong");
    what.textContent = row.selite;
    const amount = document.createElement("b");
    amount.textContent = euros(row.sentit);
    const who = document.createElement("span");
    who.textContent = row.nimi;
    const when = document.createElement("small");
    when.textContent = row.lisätty;
    item.append(what, amount, who, when);
    list.append(item);
  }
  target.replaceChildren(list);
}

function verdict(cents) {
  if (cents <= 0) return "Puhtaat paperit. Steissin pubiin siitä!";
  if (cents < 3000) return "Vähän velkaa, ei hätää.";
  if (cents < 10000) return "Alkaa olla kusessa.";
  return "Totaalisesti kusessa. Baarimikko soittaa kohta äidille.";
}

function euros(cents) {
  return `${(Number(cents) / 100).toFixed(2).replace(".", ",")} €`;
}

function feedback(text, bad = false) {
  const target = $("piikki-feedback");
  target.textContent = text;
  target.dataset.bad = bad;
}
