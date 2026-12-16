# Kokeile ite

Selaimessa pyörii oikee KorsoSQL-kanta: kääntäjä on Rustia käännettynä WASMiks ja kanta on Turso, sekin WASMina. Kannassa on Steissin piikki, kämpät, asukkaat, mestat, käynnit, ostokset, alkot ja safkat, yhteensä 1337 riviä kuvitteellista dataa.

## Mitä saa tehä

- **Hakea** saa iha mitä vaan, ne pyörii vaan sun selaimessa.
- **Lisätä** (`PAA`) ja **muuttaa** (`VAIHA`) saa kuka vaan, mut vaan sen verran ku [Piikki Pro](/piikki/) tekee: taulua `steissin_piikki` saa lisätä ja muuttaa, ja tauluun `asukkaat` saa lisätä ittensä ja sulkea oman piikin, kun saldo on nolla, muttei koskea muihin. Muutos menee kaikille muillekin.
- **Kaikki muu** vaatii kirjottajan avaimen: muiden taulujen muokkaus, uudet taulut, sarakkeet ja kaikki poistot (`VIE`, `HEIVAA TAULU`, `VEDÄ TAULU`, `KORJAA … VITTUU`, `RISTI UUSIX`).
- Kanta on **vaan muistissa**, sekä palvelimella että selaimissa. Joka yö kanta nollataan ja ladataan uusiks siemendumpista.
- Päivän muutoksille on varattu vaan 1 megatavu ja max 5000 muutosta, ja laskuri pysyy muistissa ja nollautuu yöllä. Koko pannu saa käyttää max 128 megaa, joten kukaa ei saa serveriä täyteen. Kun se täyttyy, **Steissin pubi menee kiinni**: muutoksia ei oteta vastaan ennen yön nollausta, mut hakea saa edelleen.

## Miten P2P-synkka toimii

1. **Palvelin pitää kirjaa.** Kun ajat muutoksen, se lähtee ensin palvelimelle. Palvelin kääntää sen samalla Rust-kääntäjällä, tsekkaa luvat, antaa järjestysnumeron ja allekirjottaa sen Ed25519-avaimella.
2. **Kaikki ajaa saman jonon.** Selaimet ajaa muutokset järjestysnumeron mukaan siemendatan päälle, joten jokaisella on sama kanta. `NYT()` saa palvelimen kellonajan, ettei kannat lähe eri suuntiin.
3. **Kaverit juoruaa, globaalisti.** Palvelin esittelee uudelle selaimelle pari kaveria, ekana samasta verkosta ja sit mistä vaan maailmalta. Selain selvittää oman julkisen osoitteensa palvelimen omalla STUN-palvelulla (UDP 3478), joten mitään kolmansia osapuolia ei tarvita. Kaverit avaa suoran WebRTC-yhteyden ja kertoo toisilleen ketä ne tuntee, ja niin verkko kasvaa juoruamalla. Muutokset kiertää kaverilta kaverille, ja selain kertoo kaverille mitä siltä puuttuu.
4. **Väärennöksiä ei syödä.** Selain ajaa vaan muutokset, joissa on palvelimen oikee allekirjotus. Jos kaveri yrittää ujuttaa omiaan, ne heitetään roskiin ja ruutuun tulee merkintä.

Kaverilistassa näkyy ketkä on suoraan yhteydessä sun selaimeen ja montako muutosta niiltä on tullu suoraan. Jos kavereita ei oo, kaikki menee vaan palvelimen kautta, ja sekin toimii.

## Omat piikit

Piikki Pro:ssa voi avata oman piikin omalla nimellä. Nimi varataan sun selaimelle: selain arpoo itelleen salaisen session-tunnuksen, ja palvelin leimaa jokaiseen muutokseen siitä lasketun omistajatunnuksen. KorsoSQL-toteutuksen lisäfunktio `MINÄ()` palauttaa tän tunnuksen. Jokaisen selaimen kannassa on triggerit, jotka estää lisäämästä tai muuttamasta toisen varaamaa piikkiä, varaamasta jo käytössä olevaa nimeä ja sulkemasta muuta ku omaa nollattua piikkiä. Palvelin allekirjottaa jokaiseen muutokseen myös tiedon, onko tekijä kirjottaja, ja kirjottajaa triggerit ei rajota.

## Rajotukset

- Suora yhteys näyttää kavereille toistensa julkisen IP-osoitteen.
- Osa verkoista (esim. tiukat mobiiliverkot) ei päästä suoria yhteyksiä läpi ilman välityspalvelinta. Silloin muutokset tulee vaan palvelimen kautta, ja sekin toimii.

- Selain tarvii jaettua muistia, joten sivu toimii vaan https:n tai localhostin kautta.
- `IHANSAMA()` arpoo eri luvun joka selaimessa, ja sarakkeen `TIETSÄ NYT()`-oletusarvo tulee selaimen omasta kellosta.
- `VALKKAA NIINKU` (pienet ja isot kirjaimet samana) toimii vaan uloimmassa haussa.
