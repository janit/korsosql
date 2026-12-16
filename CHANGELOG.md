# Muutokset

## v71.55.17 "Korso-ääss-kuul" (16.12.2026)

- KorsoSQL on nyt "SQL:ää korsoks" joka paikassa: etusivulla, READMEssä ja hakukoneille näkyvässä kuvauksessa.
- STUN on auki maailmalle: palomuuri päästää UDP 3478:n läpi, joten selaimet eri verkoissa löytää toisensa ja P2P menee suoraan.
- Saitti pyörii nyt Firecracker-microVM:ssä.

## v13.3.7 "laamat kotii" (16.12.2026)

Lopputarkastus tehtiin toisella mallilla, ja kaikki mitä se löys on fixattu. Laamat kotii.

### Turvallisuus

- Pahantahtonen peer pysty laittaa selaimet spämmäämään toisilleen loputtomasti: se otti oikeen allekirjotetun muutoksen ja vaihto sen numeron listaks (`[1]`), jolloin allekirjotus meni läpi mut tuplien tunnistus ei. Nyt jokane peeriltä tuleva muutos tsekataan ennen ku sitä käytetään, ja vääränmuotoset heitetään roskiin ja lasketaan väärennöksiks.
- Monta `TEESIIT`-muunnosta samassa lauseessa vei kääntäjältä aikaa neliöllisesti, eli yks 8 kilon muutos söi pannulta 155 ms. Nyt aika kasvaa suoraan, 2000 muunnosta menee alle puolen sekunnin.
- Kirjotettavan taulun nimen perään ei voi enää laittaa pistettä (`PAA steissin_piikki . korso_tekija`). Se ei päässy minnekään, koska SQLite hylkäs sen, mut lupatarkistus ja SQL näki eri taulun, ja se ei käy.
- Fuzzaus löys vielä yhen kaatumisen: ku `VALKKAA NIINKU` -kyselyssä `MUT VAA` oli ennen muita osia ja tekstissä oli ääkkösiä, kääntäjä kaatu. Fixattu ja testattu.

### Muisti

- Päivän muutoksille on varattu vaan 1 mega, ja laskuri pysyy muistissa ja nollautuu yöllä. Ko se täyttyy, Steissin pubi menee posee.
- Yhteyksiä max 200, jokasen asiakkaan lähtevä jono max 2 megaa ja kaikkien yhteensä 32 megaa. Koko pannu saa käyttää max 128 megaa ja microVM 128 megaa, joten kukaa ei saa serveriä täyteen.

### Muut

- `TEESIIT(x NIINKU tyyppi)` ei enää hyväksy SQL:n avainsanoja tyypiks eikä kahta `NIINKU`a.
- `AGENTS.md`: tekoälyagentit vastaa tästä projektista Korson suomeks.
- Piikki Pron mainoslause: "Muutoxet menee P2P:nä kaikille".

## v4.20 "muhevaa" (16.12.2026)

Versio meni 6.9:stä 4.20:een, koska semver on legacyä ja 4.20 on muhevampi luku.

### Piikki Pro

- Bäkkäri on nyt oikeet SpedeScriptii. Jokane napinpainallus rakentaa reittiohjelman, SpedeScript-tulkki (Rustia, WASMina) ajaa sen selaimessa, ja ohjelman tulostama KorsoSQL on se, mikä lähetetään. Konepellin alla näkyy ohjelma, sen syntaksipuu, tulostus ja exit code.
- Oman piikin voi avata omalla nimellä napista "Avaa piikki", ja nimi varataan omalle selaimelle. Kukaa muu ei voi valita sitä tai lisätä siihen.
- "Sule sun piikki" -nappi, kun oma saldo on nolla.
- Viimeset tapahtumat näyttää evribodis tapahtumat niminee.
- Ko päivän muisti täyttyy, Steissin pubi menee posee.
- Fixattu: kun avas oman piikin ja painoi heti nappia, ostos saatto mennä edelliselle asiakkaalle.

### Palvelin ja turvallisuus

- Yks viallinen muutos ei enää jumita pannua: kääntäjä ajetaan lukon ulkopuolella, paniikit napataan ja lukko ottaa lukuu mut toipuu.
- Rajat yhteyksille, muutoksille, signaaleille ja muistille.
- P2P toimii globaalisti: palvelimessa on oma STUN-palvelu.
- Muutoksen tekijän nimi on oma piikin nimi tai pysyvä arvottu nimi.
- Valmiina microVM-pystytys Firecrackerilla (`deploy/microvm/`).

### Kääntäjä

- Fuzzaus löysi kolme bugia, ja ne on fixattu: `?`-parametri päästi raakoja SQL-sanoja läpi, lainattujen taulujen nimet saatto mennä lupatarkistukselle väärin, ja SQL:n avainsanoja sai kutsua funktioina.
- Väärässä järjestyksessä olevat osat ja liian syvät blokit antaa virheen eikä kaada mitään.
- Kani todistaa lupasäännöt, STUN-vastauksen koon, nopeusrajan ja salaisuuksien vertailun. Todistukset lainausmerkeille ja SpedeScriptin `nimittain`-semantiikalle on repossa, mut niitten ajo kestää vielä liian kauan, joten ne on toistaseks testattu fuzzaamalla.

### Saitti

- SEO kuntoon: jakokuva, Open Graph, Twitter-kortit ja rakenteinen data joka sivulla.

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
