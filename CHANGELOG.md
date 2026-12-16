# Muutokset

## v6.9 (16.12.2026)

Eka julkasu. Versio alkaa suoraan 6.9:stä, koska KorsoSQL on ollu kehityksessä vuodesta 2006 ja semver on legacyä.

### Kieli

- KorsoSQL 2.0 -spexi Korson murteella (`specs/korsosql.md`), englanninkielinen alkuperäinen tallessa (`specs/korsosql.en.md`).
- Jutskat: kaikki SQL-sanat, niiden Korso-vastineet ja mitkä vielä puuttuu (`specs/korsosql-terms.md`).
- Kääntäjä KorsoSQL:stä SQLiteen, Rustia (`translate/`). Hoitaa haut, liitokset, porukat, kirjotukset, taulut, transaktiot, `KATO`-ehdot, `YRITÄ … JOS KUSEE` -blokit ja `OHO`/`VOI VITTU`/`PERKELE`-huudot.
- Toteutuksen lisäfunktio `MINÄ()`, joka palauttaa selaimen omistajatunnuksen.

### Selain

- Kääntäjä WASMina ja Turso-kanta WASMina, kokonaan muistissa. Natiivisti rautaa vasten, tyyliin.
- Kokeile-sivu: editori, 18 esimerkkiä, taulut, tulokset ja mobiilituki.
- Piikki Pro™: enterprise-grade piikinhallinta Steissille. Oma piikki omalla nimellä, nimi varataan omalle selaimelle.
- Siemendata: Steissin piikki, kämpät, asukkaat, mestat, käynnit, ostokset, alkot ja safkat, 1337 riviä.

### P2P-synkka

- Palvelin tsekkaa luvat, numeroi ja allekirjottaa jokaisen muutoksen Ed25519:llä.
- Selaimet juoruaa toisilleen kaverilistoja ja muutoksia WebRTC:llä, ja ajaa vaan palvelimen allekirjottamat muutokset.
- Sisäänrakennettu STUN-palvelu (UDP 3478), ei kolmansia osapuolia.
- Vieraat saa tehä vaan sen, mitä Piikki Pro tekee. Kirjottajan avaimella saa kaiken.
- Kanta on vaan muistissa ja nollataan joka yö siemendumpista.

### Pystytys

- Yks Rust-binääri `korsosql-server`, jonka sisään koko saitti on leivottu.
- systemd-yksikkö, Caddy-konffi ja `deploy/deploy.sh`.

### Tiedossa olevat jutut

- `IHANSAMA()` arpoo eri luvun joka selaimessa, ja `TIETSÄ NYT()` -oletusarvo tulee selaimen omasta kellosta.
- Suorat yhteydet eri verkkojen välillä vaatii, että UDP 3478 on auki palvelimelle asti.
- `VIE`/`VAIHA` järjestyksellä ja rajauksella toimii vaan rowid-tauluissa, ja `TOHO`/`TÄHÄ`, `UUSIX`, `DUUNAA KANTA` ja `SELITÄ NY IHAN OIKEESTI` antaa virheen.
