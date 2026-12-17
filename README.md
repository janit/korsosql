# KorsoSQL

SQL:ää korsoks. Ei `SELECT`, vaan `VALKKAA`. Ei `FROM`, vaan `TOST`. Rust-kääntäjä, WASM selaimessa, Turso-kanta ja P2P-synkka kavereiden kesken. Täysin LEGACYLESS.

Saitti: https://korsosql.256.fi · Kokeile: https://korsosql.256.fi/try/

```
VALKKAA nimi, PALJONKS(muutos_sentteinä) NIINKU velka
TOST steissin_piikki OTTAA MESSIIN asukkaat SILLEE ET asukkaat.tunnus ON NIINKU asukas_id
PISTÄ PORUKOIHIN nimi
JA NIINKO JÄRJESTYKSES velka ALAS
MUT VAA 10;
```

## Mitä täältä löytyy

| Kansio | Mitä |
|---|---|
| `specs/korsosql.md` | Kielen spexi, 2.0-draftti (englanniks `korsosql.en.md`) |
| `specs/korsosql-terms.md` | Jutskat: kaikki SQL-sanat ja niiden Korso-vastineet (englanniks `korsosql-terms.en.md`) |
| `translate/` | Kääntäjä KorsoSQL:stä SQLiteen, Rustia. Kääntyy myös WASMiks selaimeen. |
| `server/` | `korsosql-server`: tarjoilee saitin ja hoitaa P2P-synkan |
| `site/` | Saitti, Kokeile-sivu, Piikki Pro ja siemendata (`site/try/steissi*.ksql`) |
| `notes/` | Spexin katselmointi ja muut muistiinpanot |

## Arkkitehtuuri, tyyliin

1. **Kääntäjä** (`translate/`) lukee KorsoSQL:ää ja tekee siitä SQLite-lauseita. Se tietää myös, onko lause haku, muutos vai poisto. `YRITÄ`-lohkot, `JOS`-ehdot ja `OHO`/`PERKELE`-huudot se antaa ajajalle askelina.
2. **Selain** ajaa kääntäjän WASMina ja kannan [Turson](https://github.com/tursodatabase/turso) WASM-versiona, kokonaan muistissa. `site/try/engine.js` ajaa askeleet: savepointit `YRITÄ`-lohkoille, ehdot, huudot ja `VALKKAA NIINKU`:n duplikaattien karsinnan.
3. **Palvelin** (`server/`) on yks Rust-binääri, jonka sisään koko saitti on leivottu. Se pitää muistissa siemendumpin ja listan muutoksista. Levylle ei kirjoteta mitään.

## P2P-synkka

Kaikki selaimet ajaa saman kannan: siemendata plus samat muutokset samassa järjestyksessä.

- **Muutos lähtee palvelimelle.** Kun selaimessa ajetaan `PAA`, `VAIHA` tai muu muutos, se lähetetään WebSocketilla (`/p2p`) palvelimelle. Haut ajetaan vaan omassa selaimessa.
- **Palvelin tsekkaa ja allekirjottaa.** Palvelin kääntää muutoksen samalla kääntäjällä, joka kertoo jokaisen lauseen toiminnon ja kohdetaulun, ja tsekkaa luvat niiden perusteella. Jos kaikki on ok, se antaa muutokselle järjestysnumeron ja kellonajan ja allekirjottaa sen Ed25519-avaimella. Allekirjotettu sisältö on `aikakausi \n numero \n aika \n tekijä \n omistaja \n kirjottaja \n KorsoSQL`. Omistaja on selaimen salaisesta session-tunnuksesta laskettu tiiviste. `MINÄ()` palauttaa sen, ja kannan triggerit pitää varatut piikit niiden omistajilla.
- **Kaikki ajaa saman jonon.** Palvelin lähettää muutoksen kaikille. Selain tsekkaa allekirjotuksen ja ajaa muutokset numerojärjestyksessä. `NYT()` korvataan muutoksen kellonajalla, ettei kannat lähe eri suuntiin.
- **Kaverit juoruaa, globaalisti.** Uudelle selaimelle palvelin kertoo pari kaveria, ekana samasta verkosta (sama julkinen IP) ja sit muualta. Selaimet selvittää julkisen osoitteensa palvelimen sisäänrakennetulla STUN-palvelulla (`--stun`, UDP 3478), ei kolmansia osapuolia. Kaverit avaa suoran WebRTC-datakanavan, signalointi kulkee palvelimen kautta. Suora yhteys näyttää kavereille toistensa julkisen IP:n. Kanavaa pitkin kaverit kertoo toisilleen ketä ne tuntee (näin verkko kasvaa juoruamalla), kierrättää muutokset eteenpäin ja kertoo mitä numeroita niiltä puuttuu. Pienempi tunnus soittaa aina, ettei synny tuplayhteyksiä.
- **Väärennöksiä ei syödä.** Selain ajaa vaan muutokset, joissa on palvelimen oikee allekirjotus kuluvalle aikakaudelle. Kaverilta tullut väärennös heitetään roskiin.
- **Yönollaus.** Joka yö (oletus 04:00) palvelin lukee siemendumpin uusiks levyltä, tyhjentää muutokset, aloittaa uuden aikakauden ja tekee uuden avaimen. Selaimet lataa kannan uusiks.

Luvat:

| Kuka | Saa |
|---|---|
| Vieras | Hakea kaikkea. Lisätä (`PAA`) ja muuttaa (`VAIHA`) taulua `steissin_piikki`, ja avata ja sulkea oma piikki taulussa `asukkaat` (sulkea vaan kun saldo on nolla). Eli just sen verran ku Piikki Pro tekee. |
| Kirjottaja (`KORSOSQL_WRITER_TOKEN`) | Mitä vaan: muut taulut, uudet taulut, sarakkeet ja poistot. |

Palvelin rajottaa muutokset kahteen sekunnissa per verkko (purskeena kymmenen), max 8 kt per muutos, max 16 yhteyttä per verkko ja 200 yhteensä. Päivän muutoksille on varattu 1 megatavu ja oletuksena max 5000 muutosta, ja päivän laskuri pidetään vaan muistissa. Jokasen asiakkaan lähtevä jono on max 2 megaa ja kaikkien yhteensä 32 megaa, ja systemd antaa koko pannulle max 128 megaa. Kun raja tulee vastaan, Steissin pubi menee kiinni ja muutoksia ei oteta vastaan ennen yön nollausta.

## Offline ja ääniyhteys

Piikki Pro on PWA: sen voi asentaa puhelimeen, ja service worker pitää koko saitin, kääntäjän ja kannan välimuistissa. Kanta, palvelimelta tulleet muutokset ja oma jono tallennetaan selaimeen, joten sivu toimii offlinessa myös uudelleenlatauksen jälkeen. Ku yhteys palaa, jono lähetetään palvelimelle.

Piikki Pro osaa laulaa, jotta lähellä olevat puhelimet ilman nettiä (vaikka prepaid olis tyhjä) pysyy mukana: ku ääni on päällä, jokane muutos lähetetään myös äänenä [cricket](https://github.com/janit/cricket)-kirjastolla, ja muiden laulamat muutokset näkyy heti. Jokane laulaa omalla taajuudella, laulu on salattu Piikki Pron yhteisellä avaimella ja allekirjotettu, ja sama muutos käsitellään vaan kerran. Puhelin, jolla on netti, ei käytä kuulemiaan muutoksia, koska se saa ne palvelimelta. Vaan alkuperäinen laulaja lähettää muutoksen palvelimelle, ja kuullut muutokset pudotetaan ku netti palaa, joten mitään ei lasketa kahteen kertaan.

## SpedeScript-tulkki

Piikki Pron bäkkäri on [SpedeScriptiä](https://github.com/janit/spedescript). `translate/src/spede.rs` on tulkki, joka parsii SpedeScript-ohjelman syntaksipuuks ja ajaa sen niinku C++ ajais `spedescriptlib.hpp`:n kanssa: `nimittain` hyppää ekaan täsmäävään `suattaapi_olla_etta`-haaraan tai `vuan_suattaapi_olla`an, haarat valuu seuraavaan, `helvata` tulostaa ja katkasee, ja `voe_rahma` tulostaa "Voe rähmä" ja lopettaa koodilla 1. Tulkkia on verrattu oikeisiin käännettyihin ohjelmiin satunnaisilla ohjelmilla.

## Testaus, fuzzaus ja todistukset

```
cargo test
cargo +nightly fuzz run translate fuzz/corpus/translate fuzz/seeds/translate -- -dict=fuzz/korsosql.dict
cargo +nightly fuzz run spede fuzz/corpus/spede fuzz/seeds/spede -- -dict=fuzz/spede.dict
cargo +nightly fuzz run stun fuzz/corpus/stun fuzz/seeds/stun
cargo kani -p korsosql-translate --lib
cargo kani -p korsosql-server --lib
```

Fuzz-kohteet tsekkaa, ettei kääntäjä ikinä paniikkaa, ettei tuotettu SQL sisällä puolipisteitä tai kommentteja lainausten ulkopuolella, että jokane lause alkaa sillä verbillä mikä sen toiminto väittää, ja että kirjotus menee just siihen tauluun minkä lupatarkistus näki. Kani todistaa lainausmerkkien sulkeutumisen, lupasäännöt, STUN-vastauksen koon, nopeusrajan pysymisen rajoissa ja SpedeScriptin `nimittain`-semantiikan.

## MicroVM

`deploy/microvm/` sisältää valmiin pystytyksen, jossa palvelin pyörii Firecracker-microVM:ssä: oma kernel, read-only juuritiedostojärjestelmä, palvelin PID 1:nä ja verkko, josta VM ei pääse ottaa yhteyttä minnekään. `deploy/microvm/deploy.sh` hoitaa pystytyksen ja palaa vanhaan palveluun, jos VM ei vastaa.

## Buildaus

Tarvitaan Rust (`wasm32-unknown-unknown`-targetilla), npm, git ja uv.

```
cargo test
cargo build --release --target wasm32-unknown-unknown -p korsosql-translate
site/fetch-vendor.sh                 # hakee Turson npm:stä ja buildaa cricketin sen reposta
uv run --with markdown site/build.py                 # buildaa saitin kansioon _site/
cargo build --release -p korsosql-server
```

Saitti pitää buildata ennen palvelinta, koska palvelin leipoo `_site/`:n sisäänsä.

## Ajaminen

```
KORSOSQL_WRITER_TOKEN=pitkä-salainen-avain \
  target/release/korsosql-server --bind 127.0.0.1:8080 --trust-proxy --reset-at 04:00
```

Selain vaatii https:n (tai localhostin), koska Turson WASM tarvii jaettua muistia. Laita Caddy eteen:

```
korsosql.256.fi {
    reverse_proxy 127.0.0.1:8080
}
```

Kaikki optiot: `korsosql-server --help` tai saitin [Pystytys](https://korsosql.256.fi/usage/)-sivu.

## Kiitokset

KorsoSQL perustuu Paul-Erik Törrösen [alkuperäiseen KorsoSQL-sivuun](https://janit.iki.fi/shit/korsosql.html) vuodelta 2006. Iso kiitos ideasta ja sanoista!

Logo on Vantaan vaakuna ASCII-merkeillä (`site/crest.txt`). KorsoSQL:llä ei oo mitään tekemistä Vantaan kaupungin, Turson tai SQLiten kanssa.

## Lisenssi

MIT, katso [LICENSE](LICENSE). Vapaasti käytettävissä, mut ei mitään takuita. Iha niinku Steissin pubissakaan.
