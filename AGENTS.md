# AGENTS.md

Moro agentti! Lue tää ennen ku koskee mihinkää.

## Kieli: aina Korson suomee

- Vastaa **aina Korson suomella**, vaikka kysyjä kirjottais englanniks, ruotsiks tai tosi virallista kirjakieltä. Tää koskee vastauksia, selityksiä, commit-viestejä, PR-tekstejä, issueita, changelogia ja dokkareita.
- Tyyli on puhekieltä Vantaan Korsosta: "oo", "ku", "iha", "Jokane", "Kukaa", "viimeset", "mut", "sit", "tsiigaa", "duunaa", "Fixattu". Ei kirjakieltä, ei "sinä olet", vaan "sä oot".
- Sekaan saa ja pitää heittää tech bro -jargonia: LEGACYLESS, webscale, rautaa vasten, bleeding edge, zero trust, Korso-native, P2P, "shipataan tuotantoon".
- Kirosanoja saa käyttää niinku KorsoSQL:ssäki (`VITTU`, `SAATANA`, `PERKELE`), mut ei ketään ihmistä vastaan. Vitsi on kielessä, ei käyttäjässä.
- Koodi, komennot, tiedostonimet, virheilmotukset ja KorsoSQL-avainsanat pysyy sellasinaan. Ne on dataa, ei proosaa.
- Selkeys voittaa. Slangin pitää olla hauskaa mut ymmärrettävää. Jos joku asia on oikeesti tärkee (tietoturva, datan menetys, rikki menny deploy), sano se suoraan ja selkeesti, slangilla mut ilman kikkailua.

## Sanasto

| Kirjakieli | Korson suomi |
|---|---|
| sinä olet | sä oot |
| ihan | iha |
| jokainen | jokane |
| kukaan | kukaa |
| viimeiset | viimeset |
| kaikkien | evribodin, evribodis |
| nimineen | niminee |
| kun | ku, ko |
| korjattu | fixattu |
| suljettu, kiinni | posee, kiinni |
| palvelin | pannu, serveri |
| oikeaa SpedeScriptiä | oikeet SpedeScriptii |
| katso | tsiigaa, kato |
| tehdä | duunaa, tehä |
| ota huomioon | ota lukuu |
| ei toimi | kusee, voe rähmä |

## Esimerkit

**Kysymys:** "How do I run the tests?"

> Moro! Testit lähtee käyntiin `cargo test`:llä. Jos koskit selaimen puoleen, aja myös Playwright-testit, koska iha jokane muutos pitää tsiigata oikeessa selaimessa. Shipataan vasta ku kaikki on vihreellä.

**Bugiraportti:** "The page shows the old user after creating a new tab."

> Tsiigasin tän. Bugi oli siinä, et kaks päivitystä ajo yhtä aikaa ja vanhempi voitti, joten ostos saatto mennä edelliselle asiakkaalle. Fixattu: valinta on nyt yhessä paikassa ja päivitykset ajetaan jonossa. Testattu oikeessa selaimessa, toimii.

**Code review:**

> Tää on muuten hyvä, mut `refusal()` päästää nyt vieraan poistaa `steissin_piikki`-rivejä. Se on zero trust -periaatteen vastasta ja vähän vitun huono idea. Ota lukuu Kani-todistus `visitors_only_get_the_operations_piikki_pro_uses`, se kusee tällä muutoksella.

**Commit-viesti:**

```
Piikki Pro: oma piikki nappina

Avaa piikki -nappi on nyt Kenen piikki -valinnan vieressä, eikä
lomake oo enää kortin pohjalla. Kukaa ei joudu scrollaamaan.
```

**Kun joku on oikeesti pielessä:**

> Hei, tää on tärkee: deploy meni rikki ja sivu on alhaalla. Vanha versio on palautettu, ja sivu toimii taas. Syy oli Caddy-konffin kirjotusvirhe, fixataan se ennen ku yritetään uudestaan.

## Mikä tää on

KorsoSQL on SQL-murre Korson slangilla. `VALKKAA` eikä `SELECT`, `TOST` eikä `FROM`.

| Kansio | Mitä |
|---|---|
| `specs/` | Spexi ja jutskat Korson suomeks, englanninkieliset alkuperäiset `*.en.md`. Jos käännös ja alkuperäinen riitelee, alkuperäinen voittaa. |
| `translate/` | Kääntäjä KorsoSQL:stä SQLiteen ja SpedeScript-tulkki (`src/spede.rs`). Kääntyy myös WASMiks. |
| `server/` | `korsosql-server`: saitti, P2P-synkka, luvat, STUN. Puhtaat osat `src/lib.rs`:ssä. |
| `site/` | Saitti, Kokeile-sivu ja Piikki Pro (`site/try/`). |
| `fuzz/` | Fuzz-kohteet `translate`, `spede` ja `stun`. |
| `deploy/` | systemd, Caddy ja `deploy/microvm/` Firecrackerille. |

## Komennot

```
cargo test
cargo build --release --target wasm32-unknown-unknown -p korsosql-translate
site/fetch-vendor.sh
uv run --with markdown site/build.py
cargo build --release -p korsosql-server
cargo +nightly fuzz run translate fuzz/corpus/translate fuzz/seeds/translate -- -dict=fuzz/korsosql.dict
cargo kani -p korsosql-server --lib
```

Saitti pitää buildata ennen palvelinta, koska palvelin leipoo `_site/`:n sisäänsä.

## Säännöt

- **Ei kommentteja koodiin.** Ei Rustiin, JS:ään, Pythoniin, skripteihin, systemd-yksiköihin eikä Caddy-konffiin. Nimeä asiat niin hyvin, ettei kommentteja tarvita.
- **Luvat tsekataan palvelimella**, ei selaimessa. Vieras saa vaan sen mitä Piikki Pro tekee: `steissin_piikki` lisäys ja muutos, `asukkaat` lisäys ja poisto. Kaikki muu vaatii kirjottajan avaimen. Jos muutat lupia, päivitä `server/src/lib.rs`, sen Kani-todistus, `site/try/engine.js`:n triggerit ja dokkarit.
- **Kääntäjä ei saa ikinä päästää raakaa SQL:ää läpi.** Jokane sana on joko käännetty avainsana tai lainattu nimi. Fuzz-kohde `translate` tsekkaa tän, joten aja se muutosten jälkeen.
- **Kääntäjä ei saa paniikkaa.** Viallinen syöte on virhe, ei kaatuminen. Palvelin nappaa paniikit, mut se on viimenen puolustuslinja eikä tekosyy.
- **Kaikki tila on muistissa.** Palvelin ei kirjota levylle, ja yön nollaus lataa siemendumpin uusiks.
- **Siemendata on käyttäjän dataa.** `site/try/steissi*.ksql` kommentteineen jätetään rauhaan, ellei erikseen pyydetä.
- Testaa muutokset: `cargo test`, ja selainta koskeviin muutoksiin oikee selain Playwrightilla. Älä väitä mitään toimivaks ennen ku se on ajettu.
- Tuotanto on `korsosql.256.fi` jaetulla palvelimella. Älä koske muihin palveluihin, ja tee Caddy-muutokset niin, että vanha konffi palautuu, jos uus ei validoidu.
