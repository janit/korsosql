import { createCricket } from "../vendor/cricket/cricket.js";

const $ = (id) => document.getElementById(id);
const FORMAT = 1;
const PASSPHRASE = "Steissin pubi, Korso, Piikki Pro";
const HEADER_BYTES = 1 + 4 + 8 + 4 + 8;

export const DICTIONARY = [
  "VIE TOST asukkaat TIETSÄ MISS ",
  "PAA asukkaat (nimi, kämppä_id, omistaja)\nNÄÄ VITUN ('",
  ", MINÄ())\nJA NÄYTÄ VIEL tunnus;",
  "(VALKKAA tunnus TOST asukkaat TIETSÄ MISS omistaja ON NIINKU MINÄ() JA TIETSÄ nimi ON NIINKU '",
  "'Koko piikki maksettu', -",
  "'Piikin lyhennys', -500);",
  "'Koko baarin kierros', 8500);",
  "'Biljarditunti', 1200);",
  "'Kahvi ja sämpylä', 550);",
  "'Talon tuoppi', 650);",
  "PAA steissin_piikki (asukas_id, selite, muutos_sentteinä)\nNÄÄ VITUN (",
].join("");

export function setupSound(app, feedback) {
  let cricket = null;
  let starting = false;

  $("piikki-sound").addEventListener("click", async () => {
    if (starting) {
      return;
    }
    if (cricket) {
      await cricket.stop();
      cricket = null;
      showOff();
      return;
    }
    starting = true;
    $("piikki-sound").disabled = true;
    status("Pyydetään lupaa mikkiin ja kuunnellaan hetki, ennen ku valitaan oma taajuus…");
    try {
      cricket = await createCricket({
        voice: $("piikki-voice").value,
        wpm: Number($("piikki-wpm").value || 20),
        passphrase: PASSPHRASE,
        dictionary: DICTIONARY,
        storageKey: "piikki-cheet",
        wasmUrl: new URL("../vendor/cricket/cricket.wasm", import.meta.url),
        workletUrl: new URL("../vendor/cricket/cricket-worklet.js", import.meta.url),
        onStatus: onStatus,
        onMessage: (message) => onHeard(message),
      });
      $("piikki-sound").textContent = "Sammuta ääni";
      $("piikki-sing").hidden = false;
      $("piikki-voice").disabled = true;
      $("piikki-wpm").disabled = true;
      singQueue();
    } catch (error) {
      cricket = null;
      status(`Ääni ei lähteny päälle: ${error.message}`);
    } finally {
      starting = false;
      $("piikki-sound").disabled = false;
    }
  });

  $("piikki-sing").addEventListener("click", singQueue);

  $("piikki-voice").addEventListener("change", () => {
    $("piikki-wpm-row").hidden = $("piikki-voice").value !== "morse";
  });

  app.onMade((change) => {
    if (cricket) {
      sing([change]);
    }
  });

  function showOff() {
    $("piikki-sound").textContent = "Laita ääni päälle";
    $("piikki-sing").hidden = true;
    $("piikki-voice").disabled = false;
    $("piikki-wpm").disabled = false;
    status("Ääni ei oo päällä.");
  }

  function singQueue() {
    const queue = app.ownQueue();
    if (queue.length === 0) {
      status(`${slotText()} Kuunnellaan. Sun jonossa ei oo mitään laulettavaa.`);
      return;
    }
    sing(queue);
  }

  function sing(changes) {
    let seconds = 0;
    for (const change of changes) {
      seconds += cricket.send(encode(change)).seconds;
    }
    status(`${slotText()} Lauletaan ${changes.length} muutosta, noin ${Math.ceil(seconds)} s. Pidä puhelin lähellä muita.`);
  }

  function slotText() {
    const [from, to] = cricket.slots[cricket.slot];
    return `Sun taajuus on ${Math.round(from)}–${Math.round(to)} Hz.`;
  }

  function onStatus(update) {
    if (update.sending === 0 && cricket) {
      status(`${slotText()} Laulettu. Kuunnellaan muita.`);
    }
    if (update.refused === "wrong-key" || update.refused === "no-key") {
      status("Kuultiin jonkun laulua, mut se oli salattu eri avaimella.");
    }
  }

  async function onHeard(message) {
    const change = decode(message.payload, app.seed.epoch);
    if (!change) {
      return;
    }
    if (await app.applyHeard(change)) {
      feedback(`Kuultiin äänellä: ${change.korso.split("\n").pop().slice(0, 80)}`);
    }
  }

  function status(text) {
    $("piikki-sound-status").textContent = text;
  }
}

function encode(change) {
  const korso = new TextEncoder().encode(change.korso);
  const out = new Uint8Array(HEADER_BYTES + korso.length);
  const view = new DataView(out.buffer);
  out[0] = FORMAT;
  view.setUint32(1, epochTag(change.epoch));
  out.set(fromHex(change.owner, 8), 5);
  view.setUint32(13, Math.floor(Date.parse(`${change.time.replace(" ", "T")}Z`) / 1000) >>> 0);
  out.set(fromHex(change.id, 8), 17);
  out.set(korso, HEADER_BYTES);
  return out;
}

function decode(payload, currentEpoch) {
  if (payload.length <= HEADER_BYTES || payload[0] !== FORMAT) {
    return null;
  }
  const view = new DataView(payload.buffer, payload.byteOffset, payload.byteLength);
  const owner = toHex(payload.slice(5, 13));
  const seconds = view.getUint32(13);
  return {
    id: toHex(payload.slice(17, 25)),
    epoch: view.getUint32(1) === epochTag(currentEpoch) ? currentEpoch : "toinen päivä",
    owner: /^0+$/.test(owner) ? null : owner,
    time: new Date(seconds * 1000).toISOString().slice(0, 19).replace("T", " "),
    korso: new TextDecoder().decode(payload.slice(HEADER_BYTES)),
  };
}

function epochTag(epoch) {
  let hash = 0x811c9dc5;
  for (const byte of new TextEncoder().encode(epoch || "")) {
    hash = Math.imul(hash ^ byte, 0x01000193) >>> 0;
  }
  return hash;
}

function fromHex(text, length) {
  const bytes = new Uint8Array(length);
  if (typeof text === "string" && /^[0-9a-f]+$/.test(text)) {
    for (let i = 0; i < Math.min(length, text.length / 2); i++) {
      bytes[i] = parseInt(text.slice(i * 2, i * 2 + 2), 16);
    }
  }
  return bytes;
}

function toHex(bytes) {
  return [...bytes].map((b) => b.toString(16).padStart(2, "0")).join("");
}
