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

async function main() {
  const app = await startEngine();
  setStatus("Piikki Pro on tuotannossa. Valitse asiakas.", "good");
  const select = $("piikki-asukas");
  await loadPeople(app, localStorage.getItem("piikki-asukas"));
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
    localStorage.setItem("piikki-asukas", select.value);
    refresh(app);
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
  app.onChange(async () => {
    await loadPeople(app, $("piikki-asukas").value);
    await refresh(app);
  });
  await refresh(app);
}

async function loadPeople(app, wanted) {
  const select = $("piikki-asukas");
  const people = await app.query(`VALKKAA tunnus, nimi, KATO JOS omistaja ON JOTAI NII 1 MUUTE 0 HOMMA SELVÄ NIINKU oma
TOST asukkaat
TIETSÄ MISS omistaja EI OO MITÄÄ TAI SIT omistaja ON NIINKU MINÄ()
JA NIINKO JÄRJESTYKSES oma ALAS, nimi;`);
  const key = people.map((p) => p.tunnus).join(",");
  if (select.dataset.people === key && select.value === String(wanted)) {
    return;
  }
  select.dataset.people = key;
  select.replaceChildren(
    ...people.map((person) => new Option(person.oma ? `${person.nimi} (sun oma)` : person.nimi, person.tunnus)),
  );
  select.value = people.some((p) => String(p.tunnus) === String(wanted)) ? String(wanted) : String(people[0]?.tunnus ?? "");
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
  const korso = `VIE TOST asukkaat TIETSÄ MISS tunnus ON NIINKU ${id};`;
  $("piikki-spede").textContent = spedeRoute(410, "sule_piikki");
  $("piikki-korso").textContent = korso;
  feedback("Suljetaan piikkiä…");
  const result = await app.change(korso);
  if (!result.ok) {
    const reason = result.reason || result.output?.blocks.find((b) => b.kind === "error")?.text || "ei onnistunu";
    feedback(`Voe rähmä: ${reason}`, true);
    return;
  }
  localStorage.removeItem("piikki-asukas");
  await loadPeople(app, null);
  await refresh(app);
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
  $("piikki-spede").textContent = spedeRoute(201, "uus_asiakas");
  $("piikki-korso").textContent = korso;
  feedback("Avataan piikkiä…");
  const result = await app.change(korso);
  if (!result.ok) {
    const reason = result.reason || result.output?.blocks.find((b) => b.kind === "error")?.text || "ei onnistunu";
    feedback(`Voe rähmä: ${reason}`, true);
    return;
  }
  const table = result.output?.blocks.find((b) => b.kind === "table");
  const id = table?.rows[0]?.[0];
  if (id !== undefined) {
    localStorage.setItem("piikki-asukas", String(id));
    await loadPeople(app, String(id));
  }
  $("piikki-new-name").value = "";
  $("piikki-new").hidden = true;
  $("piikki-open").setAttribute("aria-expanded", "false");
  await refresh(app);
  feedback(`Tervetuloa Steissille, ${name}! Piikki on auki ja varattu tälle selaimelle, eikä kukaan muu voi valita sitä.`);
}

function selectedPerson() {
  const id = Number($("piikki-asukas").value);
  return Number.isInteger(id) && id > 0 ? id : null;
}

async function addToTab(app, action) {
  const id = selectedPerson();
  if (id === null) {
    return;
  }
  const korso = `PAA steissin_piikki (asukas_id, selite, muutos_sentteinä)\nNÄÄ VITUN (${id}, '${action.selite}', ${action.sentit});`;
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
  const korso = `PAA steissin_piikki (asukas_id, selite, muutos_sentteinä)\nNÄÄ VITUN (${id}, 'Koko piikki maksettu', ${-cents});`;
  await send(app, 402, "maksu", korso, `Maksettu ${euros(cents)}. Respect.`);
}

async function send(app, route, name, korso, success) {
  $("piikki-spede").textContent = spedeRoute(route, name);
  $("piikki-korso").textContent = korso;
  feedback("Lähetetään…");
  const started = performance.now();
  const result = await app.change(korso);
  const ms = (performance.now() - started).toFixed(0);
  if (!result.ok) {
    const reason = result.reason || result.output?.blocks.find((b) => b.kind === "error")?.text || "voe rähmä";
    feedback(`Voe rähmä: ${reason}`, true);
    return;
  }
  const where = result.local ? "vaan tähän selaimeen (ei yhteyttä)" : `kaikille, muutos #${result.seq}`;
  feedback(`${success} Meni ${where}, ${ms} ms.`);
}

function spedeRoute(route, name) {
  return [
    '#include "spedescriptlib.hpp"',
    "",
    `suottaapi reitti olla_vuan (${route})`,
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
