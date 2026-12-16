# KorsoSQL

Moro! KorsoSQL on SQL:ää Korson murteella. Ei mitään jäykkää `SELECT`-legacyä, vaan `VALKKAA`. Ei `FROM`, vaan `TOST`. Ja `WHERE`? `TIETSÄ MISS`, tietty.

```
VALKKAA etunimi, velka
TOST velkalista
TIETSÄ MISS velka ON NIINKU AINASKI 100
JA NIINKO JÄRJESTYKSES velka ALAS
MUT VAA 10;
```

on iha sama ku

```sql
SELECT etunimi, velka
FROM velkalista
WHERE velka >= 100
ORDER BY velka DESC
LIMIT 10;
```

## Mitä tällä voi tehä

Iha kaikkee mitä oikeellaki kannalla: hakuja, liitoksia, porukoita, lisäyksiä, muutoksia, tauluja, oikoteitä, maisemia ja transaktioita. Plus oma virheenkäsittely, jota ei oo muilla: `YRITÄ … JOS KUSEE … HOMMA SELVÄ`, ja hätähuudot `OHO`, `VOI VITTU` ja `PERKELE`.

```
NY LÄHTEE;
VAIHA velat PISTÄ maksettu = JOO TIETSÄ MISS tunnus ON NIINKU 1;
SE ON SIIN;
```

## Arkkitehtuuri, tyyliin

- **Kääntäjä on Rustia**, käännetty WASMiks. Pyörii suoraan selaimessa, käytännössä rautaa vasten. Zero-cost abstraktioita, iha oikeesti.
- **Kanta on [Turso](https://github.com/tursodatabase/turso)**, SQLite-yhteensopiva kanta Rustilla. Sekin pyörii selaimessa WASMina, in-memory, webscale.
- **Muutokset liikkuu P2P:nä.** Samassa verkossa olevat selaimet löytää toisensa juoruamalla ja puhuu suoraan WebRTC:llä. Palvelin vaan allekirjottaa muutokset, ettei kukaan spede pääse sotkemaan. Täysin LEGACYLESS.

[Kokeile ite](/try/) selaimessa, siellä on valmiina Steissin piikki ja 1337 riviä dataa.

## Missä mennään

Spexi on **2.0-draftti** ja kaikki on vielä vähän beetaa. [Jutskista](/jutskat/) näkee, mille SQL-sanoille on jo Korso-sana ja mitkä puuttuu.

## Lisää luettavaa

- [Kokeile](/try/): oikee kanta selaimessa, esimerkit ja P2P-synkka.
- [Spexi](/spec/): koko kieli, esimerkit ja testit.
- [Jutskat](/jutskat/): kaikki SQL-sanat ja niiden Korso-vastineet.
- [Pystytys](/usage/): miten palvelin pystytetään omalle raudalle.
- [Fullstäk Spede](/fullstack-spede/): tarina siitä, miten seuraava alusta syntyy.
- [Meistä](/about/): mistä tää kaikki alko.
