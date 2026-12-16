# Jutskat

Kaikki SQL-sanat, joita KorsoSQL tarvii täyteen kattavuuteen, tsekattuna 2.0-drafttia vasten. Sana **on**, jos speksi antaa sille Korso-sanan, ja **puuttuu**, jos ei vielä anna. **Vaan Korsossa** tarkottaa sanaa, jolla ei oo SQL-vastinetta.

SQL-sanat on otettu Turson SQL-parserin 151 avainsanasta ja SQLite-murteen sisäänrakennetuista funktioista. Englanninkielinen alkuperäinen on repossa tiedostossa `specs/korsosql-terms.en.md`.

## Säännöt, ettei sanat mene päällekkäin

1. **Tsekkaa alla oleva taulukko "Korso-sanat, jotka on jo käytössä"** ennen ku valitset sanan. Sanaa saa käyttää uudestaan vaan, jos kielioppi ei ikinä voi sekottaa kahta käyttöä keskenään, esim. modifier, joka tulee vaan heti `PAA`:n perään.
2. **Fraasit täsmätään kielioppipaikan mukaan** (spexi, osio 2). Sanan saa käyttää uudessa fraasissa, jos uus fraasi ei voi tulla samaan kohtaan ku vanha.
3. **Ääkkösiä ei riisuta.** `PAA` ja `PÄÄ` on eri sanat, samoin `lisätty` ja `lisatty`.
4. **Tavalliset suomen sanat pakottaa lainausmerkit.** Taulu tai sarake, jonka nimi on avainsana, pitää lainata. Valitse mieluummin sanoja, joita kukaan ei käytä niminä. `NUMERO` ja `PÄIVÄ` on jo tällasia.
5. **Sana, joka voi lopettaa lausekkeen, ei saa aloittaa lauseketta.** Esimerkiks uus avainsana ei saa olla myös funktion nimi.

## Korso-sanat, jotka on jo käytössä

| Korso | Tarkottaa | Missä |
|---|---|---|
| `AIKALEIMA` | TIMESTAMP | tyyppi |
| `AINA YKS LISÄÄ` | automaattisesti juokseva kokonaisluku | sarakerajotus |
| `AINASKI`, `ON NIINKU AINASKI` | `>=` | vertailu |
| `AINOO LAATUAAN` | UNIQUE | sarakerajotus |
| `ALAS` | DESC | järjestys |
| `DUUNAA` | CREATE | lause |
| `EI AINASKAA`, `EI AINASKAA ENEMPÄÄ KU` | `<=` | vertailu |
| `EI KYL` | NOT | lauseke |
| `EI NIINKU OO` | `<>` | vertailu |
| `EI OO MIKÄÄ NÄIST` | NOT IN | lauseke |
| `EI OO MITÄÄ` | IS NULL | lauseke |
| `EIKU` | ROLLBACK | transaktio |
| `EIKU TAKAS TOHO` | ROLLBACK TO SAVEPOINT | transaktio |
| `EMT` | NULL | literaali |
| `ENEMMÄ KU` | `>` | vertailu |
| `FIKSAA()` | slangikorjaus | funktio |
| `HEIVAA TAULU ... VITTUUN` | DROP TABLE | lause |
| `HOMMA SELVÄ` | `KATO`:n, `JOS`:n ja `YRITÄ`:n loppu | lauseke, ohjausrakenne |
| `HUUDA()` | UPPER | funktio |
| `IHAN OIKEESTI` | EXPLAIN ANALYZE | `SELITÄ NY`:n perässä |
| `IHANSAMA()` | satunnaisluku väliltä [0, 1) | funktio |
| `ISOIN()` | MAX | funktio |
| `JA NIINKO JÄRJESTYKSES` | ORDER BY | kysely |
| `JA NÄYTÄ VIEL` | RETURNING | INSERT, UPDATE, DELETE |
| `JA SIT VIEL`, `JA SIT VIEL KAIKKI` | UNION, UNION ALL | kysely |
| `JA TIETSÄ` | AND, erottaa myös BETWEENin päät | lauseke |
| `JOO` | TRUE | literaali |
| `JOO TAI EI` | BOOLEAN | tyyppi |
| `JOS` | WHEN-haara `KATO`:ssa; proseduraalinen IF | lauseke, ohjausrakenne |
| `JOS EI VIEL OO` | IF NOT EXISTS | CREATE |
| `JOS KUSEE` | virheenkäsittelijä | `YRITÄ`-blokki |
| `JOS LÖYTYY` | IF EXISTS | DROP |
| `JOTAI SINNEPÄI` | FLOAT | tyyppi |
| `KAIKKI KAIKKIEN KANS` | CROSS JOIN | kysely |
| `KANTA` | kanta | `DUUNAA KANTA` |
| `KATO` | CASE | lauseke |
| `KATO ET` | CHECK | sarakerajotus |
| `KELPAA()` | COALESCE | funktio |
| `KORJAA` | ALTER TABLE | lause |
| `KUINKAPITKÄ()` | CHAR_LENGTH | funktio |
| `KUISKAA()` | LOWER | funktio |
| `LAINATTU AVAIN` | FOREIGN KEY | taulurajotus |
| `LIIMAA()` | CONCAT | funktio |
| `LÄPPÄ(n)` | VARCHAR(n) | tyyppi |
| `LÖYTYY` | EXISTS | lauseke |
| `MAISEMA` | VIEW | `DUUNAA MAISEMA` |
| `MONTAKS()` | COUNT | funktio |
| `MUISTA TÄÄ` | SAVEPOINT | transaktio |
| `MUT VAA` | LIMIT | kysely, UPDATE, DELETE |
| `MUT VAA NE PORUKAT JOIL` | HAVING | kysely |
| `MUUTE` | ELSE | lauseke, ohjausrakenne |
| `MÖNTTI` | BLOB | tyyppi |
| `NII` | THEN | lauseke, ohjausrakenne |
| `NIINKU`, `NIINKO`, `NIINKUN` | DISTINCT `VALKKAA`:n perässä; AS; osa monta fraasia | joka paikassa |
| `NIINKU VITTU` | DISTINCT kirjainkoon kanssa | kysely |
| `NUMERO` | INTEGER | tyyppi |
| `NY` | modifier `PAA`:n, `VIE`:n ja `KORJAA`:n perässä; osa `NY LÄHTEE`:tä ja `SELITÄ NY`:tä | lause |
| `NY LÄHTEE` | BEGIN | transaktio |
| `NYT()` | CURRENT_TIMESTAMP | funktio |
| `NÄÄ VITUN` | VALUES | INSERT |
| `OHO` | ilmotus | ohjausrakenne |
| `OIKOTIE` | INDEX | `DUUNAA OIKOTIE` |
| `ON JOKU NÄIST` | IN | lauseke |
| `ON JOSSAI VÄLIL` | BETWEEN | lauseke |
| `ON JOTAI` | IS NOT NULL | lauseke |
| `ON NIINKU` | `=` | vertailu |
| `ON VÄHÄ NIINKU`, `VÄHÄ` | LIKE | vertailu |
| `OTTAA MESSIIN`, `OTTAA VAAN TUTUT MESSIIN` | INNER JOIN | kysely |
| `OTTAA VASEMMALT KAIKKI MESSIIN` | LEFT JOIN | kysely |
| `OTTAA OIKEELT KAIKKI MESSIIN` | RIGHT JOIN | kysely |
| `OTTAA IHAN KAIKKI MESSIIN` | FULL OUTER JOIN | kysely |
| `PAA` | INSERT INTO | lause |
| `PAKKO OLLA` | NOT NULL | sarakerajotus |
| `PALJONKS()` | SUM | funktio |
| `PERKELE` | heittää virheen | ohjausrakenne |
| `PIENIN()` | MIN | funktio |
| `PILKKUNUMERO(p,s)` | DECIMAL(p,s) | tyyppi |
| `PISKUNEN NUMERO` | SMALLINT | tyyppi |
| `PISTÄ` | SET | UPDATE |
| `PISTÄ PORUKOIHIN` | GROUP BY | kysely |
| `PYÖRISTÄ()` | ROUND | funktio |
| `PÄIVÄ` | DATE | tyyppi |
| `PÄTKÄ()` | SUBSTRING | funktio |
| `PÄÄAVAIN` | PRIMARY KEY | sarakerajotus |
| `RISTI UUSIX ... NIINKU` | RENAME TABLE | lause |
| `SAATANA` | modifier `KORJAA`:n perässä | ALTER TABLE |
| `SAATANAN PERKELE` | keskeyttää transaktion ja lopettaa session | ohjausrakenne |
| `SAATANAST()`, `SAATANASTI()` | suurin 64-bittinen kokonaisluku | funktio |
| `SE ON SIIN` | COMMIT | transaktio |
| `SELITÄ NY` | EXPLAIN | lause |
| `SEPOSTUS` | TEXT | tyyppi |
| `SIISTI()` | TRIM | funktio |
| `SILLEE ET` | ON (liitosehto) | kysely |
| `SIMOSTI()` | 100 | funktio |
| `SIT` | modifier `PAA`:n perässä; osa `JA SIT VIEL`:iä ja `TAI SIT`:iä | lause |
| `SOVITAA ET` | WITH | kysely |
| `SUUNNILLEE()` | AVG | funktio |
| `TAI SIT` | OR | lauseke |
| `TAULU` | TABLE | `DUUNAA`, `HEIVAA`, `VEDÄ` |
| `TEESIIT(x NIINKU type)` | CAST | funktio |
| `TIETSÄ` | DEFAULT | INSERTin arvot, sarakerajotus |
| `TIETSÄ MISS` | WHERE | kysely, UPDATE, DELETE |
| `TOHO`, `TOHON` | sarakkeen perään (ALTER); osa `VIITTAA TOHON`:ia ja `EIKU TAKAS TOHO`:a | ALTER TABLE |
| `TOST` | FROM | kysely, DELETE, `DUUNAA OIKOTIE` |
| `TOTANOIN`, `TOTANOI` | osa `TOTANOIN LAIT NIINKU`:ta | ALTER TABLE |
| `TYHJII()` | 1 jos NULL, muuten 0 | funktio |
| `TÄHÄ`, `TÄHÄN` | sarakkeen eteen | ALTER TABLE |
| `TÄN KAUTTA` | USING | kysely |
| `UNOHA TÄÄ` | RELEASE SAVEPOINT | transaktio |
| `UUSIX` | vaihtaa sarakkeen tyypin; osa `RISTI UUSIX`:ää | ALTER TABLE |
| `VAIHA` | UPDATE | lause |
| `VALKKAA` | SELECT | lause |
| `VEDÄ TAULU ... TYHJÄX` | TRUNCATE | lause |
| `VIE` | DELETE | lause |
| `VIITTAA TOHON` | REFERENCES | sarakerajotus |
| `VITTU` | `PAA`:n perässä: hyppää viallisten rivien yli; `VALKKAA NIINKU`:n perässä: kirjainkoolla on väliä | INSERT, kysely |
| `VITTUU` | DROP COLUMN | ALTER TABLE |
| `VITTUUN` | modifier `VIE`:n perässä; `HEIVAA TAULU`:n pakollinen loppusana | DELETE, DROP |
| `VITUNISO NUMERO` | BIGINT | tyyppi |
| `VITUT` | FALSE | literaali |
| `VOI VITTU` | varotus | ohjausrakenne |
| `VÄHEMMÄ KU` | `<` | vertailu |
| `YLÖS` | ASC | järjestys |
| `YRITÄ` | try-blokin alku | ohjausrakenne |

## Lauseet

| SQL | Korso | Tilanne | Selitys |
|---|---|---|---|
| `SELECT` | `VALKKAA` | on | Lukee rivejä. |
| `INSERT INTO` | `PAA` | on | Lisää rivejä. |
| `UPDATE ... SET` | `VAIHA ... PISTÄ` | on | Muuttaa olemassa olevien rivien arvoja. |
| `DELETE FROM` | `VIE ... TOST` | on | Poistaa rivejä. |
| `ALTER TABLE` | `KORJAA` | on | Muuttaa taulun sarakkeita. |
| `CREATE TABLE` | `DUUNAA TAULU` | on | Tekee taulun. |
| `CREATE INDEX` | `DUUNAA OIKOTIE name TOST table (cols)` | on | Tekee oikotien eli indeksin: järjestetyn hakurakenteen, joka nopeuttaa hakuja. |
| `CREATE VIEW` | `DUUNAA MAISEMA` | on | Tallennettu kysely, jota voi lukea ku taulua. |
| `CREATE DATABASE` | `DUUNAA KANTA` | on | Tekee kannan. SQLitessä ei oo tätä. |
| `DROP TABLE` | `HEIVAA TAULU ... VITTUUN` | on | Poistaa taulun. |
| `TRUNCATE` | `VEDÄ TAULU ... TYHJÄX` | on | Poistaa kaikki rivit. SQLitessä ei oo, mut toimii `DELETE FROM t`:nä. |
| `ALTER TABLE ... RENAME TO` | `RISTI UUSIX ... NIINKU` | on | Nimeää taulun uusiks. |
| `EXPLAIN` | `SELITÄ NY` | on | Näyttää miten kysely ajettais, ajamatta sitä. |
| `EXPLAIN ANALYZE` | `SELITÄ NY IHAN OIKEESTI` | on | Ajaa kyselyn ja näyttää oikeet ajat. SQLitessä tai Tursossa ei oo. |
| `IF NOT EXISTS` | `JOS EI VIEL OO` | on | Ei virhettä, jos juttu on jo olemassa. |
| `IF EXISTS` | `JOS LÖYTYY` | on | Ei virhettä, jos juttua ei oo. |
| `DROP INDEX` | | puuttuu | Poistaa indeksin. |
| `DROP VIEW` | | puuttuu | Poistaa näkymän. |
| `UNIQUE INDEX` | | puuttuu | Indeksi, joka kieltää myös tuplat. |
| osittainen indeksi (`CREATE INDEX ... WHERE`) | | puuttuu | Indeksi vaan ehtoon täsmääville riveille. |
| `ALTER TABLE ... RENAME COLUMN` | | puuttuu | Nimeää sarakkeen uusiks. |
| `CREATE TRIGGER` / `DROP TRIGGER` | | puuttuu | Koodia, joka ajetaan ite, kun rivit muuttuu. |
| `BEFORE`, `AFTER`, `INSTEAD OF`, `FOR EACH ROW`, `UPDATE OF` | | puuttuu | Milloin triggeri laukee. |
| `RAISE()` | | puuttuu | Pysäyttää triggerin virheeseen. `PERKELE` vois hoitaa tän. |
| `CREATE MATERIALIZED VIEW` | | puuttuu | Turso: näkymä, jonka tulos tallennetaan ja pidetään ajan tasalla. |
| `CREATE TYPE` / `DROP TYPE` | | puuttuu | Turso: omat saraketyypit. |
| `CREATE VIRTUAL TABLE` | | puuttuu | Taulu, jonka rivit tulee laajennuksesta (tekstihaku, CSV, …). |
| `TEMP`, `TEMPORARY` | | puuttuu | Juttu, joka katoo ku yhteys suljetaan. |
| `REPLACE INTO` | | puuttuu | Lisää rivin ja poistaa ensin vanhan samalla avaimella. |
| `INSERT ... DEFAULT VALUES` | | puuttuu | Lisää yhen rivin, jossa jokainen sarake on oletusarvossa. |
| `PRAGMA` | | puuttuu | Lukee tai muuttaa kannan asetuksen. |
| `ANALYZE` | | puuttuu | Kerää tilastoja, jotka auttaa valitsemaan indeksit. |
| `VACUUM` | | puuttuu | Rakentaa kantatiedoston uusiks ja vapauttaa tyhjän tilan. |
| `REINDEX` | | puuttuu | Rakentaa indeksit uusiks. |
| `OPTIMIZE` | | puuttuu | Turso: optimoi indeksin. |
| `ATTACH DATABASE` / `DETACH DATABASE` | | puuttuu | Avaa tai sulkee toisen kantatiedoston samaan yhteyteen. |
| `EXPLAIN QUERY PLAN` | | puuttuu | Näyttää mitä indeksejä kysely käyttää. Lyhyempi ku `SELITÄ NY`. |

## Kyselyt

| SQL | Korso | Tilanne | Selitys |
|---|---|---|---|
| `DISTINCT` | `NIINKU` / `NIINKU VITTU` | on | Karsii tuplarivit. Vaan heti `VALKKAA`:n perässä. |
| `DISTINCT` koostefunktion sisällä | | puuttuu | `count(DISTINCT x)`: laskee jokaisen arvon kerran. |
| `ALL` | | puuttuu | `SELECT ALL`: tuplat pidetään (oletus). `UNION ALL` on jo olemassa. |
| `*` | `*` | on | Kaikki sarakkeet. |
| `AS` | `NIINKU` | on | Sarakkeen tai taulun toinen nimi. |
| `FROM` | `TOST` | on | Taulut, joista luetaan. |
| `WHERE` | `TIETSÄ MISS` | on | Pitää vaan täsmäävät rivit. |
| `GROUP BY` | `PISTÄ PORUKOIHIN` | on | Laittaa samanarvoiset rivit samaan porukkaan. |
| `HAVING` | `MUT VAA NE PORUKAT JOIL` | on | Pitää vaan täsmäävät porukat. |
| `ORDER BY` | `JA NIINKO JÄRJESTYKSES` | on | Järjestää tuloksen. |
| `ASC`, `DESC` | `YLÖS`, `ALAS` | on | Pienin ekana, isoin ekana. |
| `NULLS FIRST`, `NULLS LAST` | | puuttuu | Mihin NULLit menee järjestyksessä. |
| `COLLATE` | | puuttuu | Valitsee miten tekstejä verrataan, esim. kirjainkoosta välittämättä. |
| `LIMIT` | `MUT VAA` | on | Max näin monta riviä. |
| `OFFSET` | `MUT VAA offset, count` | on | Vaan pilkkumuoto. Omaa sanaa ei oo. |
| `UNION`, `UNION ALL` | `JA SIT VIEL`, `JA SIT VIEL KAIKKI` | on | Yhdistää kaks kyselyä. |
| `INTERSECT` | | puuttuu | Rivit, jotka löytyy molemmista kyselyistä. |
| `EXCEPT` | | puuttuu | Ekan kyselyn rivit, joita ei oo tokassa. |
| `WITH` | `SOVITAA ET` | on | Nimetyt alikyselyt ennen pääkyselyä. |
| `WITH RECURSIVE` | | puuttuu | Nimetty alikysely, joka viittaa itteensä. Speksi sanoo vaan ei-rekursiiviset. |
| `MATERIALIZED` / `NOT MATERIALIZED` | | puuttuu | Lasketaanko WITH-alikysely kerran. |
| `RETURNING` | `JA NÄYTÄ VIEL` | on | INSERT/UPDATE/DELETE palauttaa myös muuttuneet rivit. |
| `INDEXED BY`, `NOT INDEXED` | | puuttuu | Pakottaa tai kieltää indeksin. |
| `VALUES` | `NÄÄ VITUN` | on | Käsin kirjotetut rivit. |
| `DEFAULT` | `TIETSÄ` | on | Sarakkeen oletusarvo. |

## Liitokset

| SQL | Korso | Tilanne | Selitys |
|---|---|---|---|
| `JOIN`, `INNER JOIN` | `OTTAA MESSIIN`, `OTTAA VAAN TUTUT MESSIIN` | on | Rivit, jotka täsmää molemmissa tauluissa. |
| `LEFT JOIN` | `OTTAA VASEMMALT KAIKKI MESSIIN` | on | Vasemman taulun kaikki rivit. |
| `RIGHT JOIN` | `OTTAA OIKEELT KAIKKI MESSIIN` | on | Oikeen taulun kaikki rivit. |
| `FULL OUTER JOIN` | `OTTAA IHAN KAIKKI MESSIIN` | on | Molempien taulujen kaikki rivit. |
| `CROSS JOIN` | `KAIKKI KAIKKIEN KANS` | on | Jokainen rivi jokaisen toisen taulun rivin kanssa. |
| `ON` | `SILLEE ET` | on | Liitosehto. |
| `USING` | `TÄN KAUTTA` | on | Liitos samannimisten sarakkeiden kautta. |
| `NATURAL JOIN` | | puuttuu | Liitos kaikkien yhteisten sarakenimien kautta. |

## Ehdot ja operaattorit

| SQL | Korso | Tilanne | Selitys |
|---|---|---|---|
| `=` | `ON NIINKU` | on | Yhtäsuuri. |
| `<>` | `EI NIINKU OO` | on | Erisuuri. |
| `>`, `<` | `ENEMMÄ KU`, `VÄHEMMÄ KU` | on | Isompi ku, pienempi ku. |
| `>=`, `<=` | `AINASKI`, `EI AINASKAA` | on | Vähintään, enintään. |
| `AND` | `JA TIETSÄ` | on | Molemmat tosia. |
| `OR` | `TAI SIT` | on | Ainaski yks on tosi. |
| `NOT` | `EI KYL` | on | Kääntää toden epätodeks. |
| `IS NULL`, `IS NOT NULL` | `EI OO MITÄÄ`, `ON JOTAI` | on | Ei oo arvoa, on arvo. |
| `IS`, `IS NOT` (yleinen) | | puuttuu | Yhtäsuuri niin, että NULL on arvo: `a IS b`. |
| `IS DISTINCT FROM` | | puuttuu | Sama ku `IS NOT`. |
| `IN`, `NOT IN` | `ON JOKU NÄIST`, `EI OO MIKÄÄ NÄIST` | on | Joku listasta tai alikyselystä. |
| `BETWEEN` | `ON JOSSAI VÄLIL a JA TIETSÄ b` | on | Välillä, päät mukaan lukien. |
| `NOT BETWEEN` | | puuttuu | Välin ulkopuolella. Sillä aikaa toimii `EI KYL (x ON JOSSAI VÄLIL …)`. |
| `EXISTS` | `LÖYTYY (query)` | on | Alikysely palauttaa rivin. |
| `LIKE` | `VÄHÄ`, `ON VÄHÄ NIINKU` | on | Täsmää kuvioon, jossa on `%` ja `_`. |
| `NOT LIKE` | | puuttuu | Ei täsmää kuvioon. |
| `ESCAPE` | | puuttuu | LIKEssä merkki, jonka jälkeen `%` tai `_` tarkottaa itteään. |
| `GLOB` | | puuttuu | Unix-tyylinen kuvio `*`:llä ja `?`:llä, kirjainkoolla on väliä. |
| `REGEXP` | | puuttuu | Säännöllisen lausekkeen täsmäys. |
| `MATCH` | | puuttuu | Tekstihaun täsmäys. |
| `CASE WHEN ... THEN ... ELSE ... END` | `KATO JOS ... NII ... MUUTE ... HOMMA SELVÄ` | on | Valitsee arvon ehdon mukaan. |
| `CASE x WHEN v THEN ...` | | puuttuu | Lyhyt muoto: vertaa yhtä arvoa moneen. |
| `CAST(x AS t)` | `TEESIIT(x NIINKU t)` | on | Muuttaa arvon toiseen tyyppiin. |
| `\ | \ | ` | `LIIMAA()` | on | Liimaa tekstit yhteen (funktiona). |
| `+ - * / %`, `& \ | ~ << >>`, `->`, `->>` | symbolit | on | Symbolit pysyy ennallaan. |

## Literaalit

| SQL | Korso | Tilanne | Selitys |
|---|---|---|---|
| `TRUE`, `FALSE`, `NULL` | `JOO`, `VITUT`, `EMT` | on | |
| `CURRENT_TIMESTAMP` | `NYT()` | on | Nykynen päivä ja kellonaika. |
| `CURRENT_DATE` | | puuttuu | Tämä päivä. |
| `CURRENT_TIME` | | puuttuu | Kellonaika nyt. |

## Tyypit

| SQL | Korso | Tilanne | Selitys |
|---|---|---|---|
| `SMALLINT`, `INTEGER`, `BIGINT` | `PISKUNEN NUMERO`, `NUMERO`, `VITUNISO NUMERO` | on | Kokonaisluvut. |
| `FLOAT`, `DECIMAL(p,s)` | `JOTAI SINNEPÄI`, `PILKKUNUMERO(p,s)` | on | Desimaaliluvut. |
| `BOOLEAN` | `JOO TAI EI` | on | Tosi tai epätosi. |
| `VARCHAR(n)`, `TEXT`, `BLOB` | `LÄPPÄ(n)`, `SEPOSTUS`, `MÖNTTI` | on | Teksti ja raakatavut. |
| `DATE`, `TIMESTAMP` | `PÄIVÄ`, `AIKALEIMA` | on | Päivä, päivä ja kellonaika. |
| `TIME` | | puuttuu | Kellonaika. |
| `REAL` | | puuttuu | SQLiten oma nimi desimaaliluvulle. Kannan omat nimet käy, joten vapaaehtoinen. |

## Sarakkeiden ja taulujen määritykset

| SQL | Korso | Tilanne | Selitys |
|---|---|---|---|
| `PRIMARY KEY` | `PÄÄAVAIN` | on | Tunnistaa jokaisen rivin. |
| `NOT NULL` | `PAKKO OLLA` | on | Pakko olla arvo. |
| `UNIQUE` | `AINOO LAATUAAN` | on | Ei tuplia. |
| `DEFAULT` | `TIETSÄ` | on | Arvo, jota käytetään ku mitään ei anneta. |
| `CHECK` | `KATO ET (...)` | on | Ehto, joka jokaisen rivin pitää täyttää. |
| `REFERENCES` | `VIITTAA TOHON` | on | Arvon pitää löytyä toisesta taulusta. |
| `FOREIGN KEY` (taulutasolla) | `LAINATTU AVAIN` | on | Sama usealle sarakkeelle. |
| identity / `AUTOINCREMENT` | `AINA YKS LISÄÄ` | on | Numeroi uudet rivit automaattisesti. |
| taulutason `PRIMARY KEY (a, b)` | | puuttuu | Usean sarakkeen avain. |
| taulutason `UNIQUE (a, b)` | | puuttuu | Ei tuplayhdistelmiä. |
| taulutason `CHECK` | | puuttuu | Ehto usealle sarakkeelle. |
| `CONSTRAINT name` | | puuttuu | Antaa säännölle nimen. |
| `ON DELETE` / `ON UPDATE` | | puuttuu | Mitä lapsiriveille tapahtuu, ku vanhempi muuttuu. |
| `CASCADE`, `RESTRICT`, `SET NULL`, `SET DEFAULT`, `NO ACTION` | | puuttuu | Mahdolliset toiminnot. |
| `DEFERRABLE INITIALLY DEFERRED` | | puuttuu | Tsekkaa viiteavaimen commitissa eikä heti. |
| `COLLATE` (sarake) | | puuttuu | Sarakkeen oletustekstivertailu. |
| `GENERATED ALWAYS AS` | | puuttuu | Sarake, joka lasketaan muista sarakkeista. |
| `WITHOUT ROWID` | | puuttuu | Taulu, joka tallennetaan pääavaimen mukaan. |

## Konfliktien hoito

| SQL | Korso | Tilanne | Selitys |
|---|---|---|---|
| `INSERT OR IGNORE` | `PAA VITTU` | on | Hyppää sääntöä rikkovien rivien yli. Speksi pyytää myös varotuksen per rivi. |
| `ON CONFLICT DO NOTHING` | | puuttuu | Upsert: konfliktissa rivi hypätään yli. |
| `ON CONFLICT DO UPDATE SET` | | puuttuu | Upsert: päivittää olemassa olevan rivin. |
| `OR REPLACE`, `OR ABORT`, `OR FAIL`, `OR ROLLBACK` | | puuttuu | Muut tavat hoitaa konflikti. |

## Transaktiot

| SQL | Korso | Tilanne | Selitys |
|---|---|---|---|
| `BEGIN` | `NY LÄHTEE` | on | Aloittaa transaktion. |
| `COMMIT` | `SE ON SIIN` | on | Tallentaa sen. |
| `ROLLBACK` | `EIKU` | on | Perii sen. |
| `SAVEPOINT` | `MUISTA TÄÄ` | on | Kohta, johon voi palata. |
| `ROLLBACK TO` | `EIKU TAKAS TOHO` | on | Peruu savepointtiin asti. |
| `RELEASE` | `UNOHA TÄÄ` | on | Unohtaa savepointin, muutokset jää. |
| `BEGIN DEFERRED / IMMEDIATE / EXCLUSIVE` | | puuttuu | Milloin kirjotuslukko otetaan. |
| `BEGIN CONCURRENT` | | puuttuu | Turso: transaktiot, jotka kirjottaa yhtä aikaa (MVCC). |

## Ikkunafunktiot

Kaikki puuttuu. Turso tukee perusjuttuja: `row_number`, `rank`, `dense_rank`, `first_value`, `last_value`, `nth_value` ja koostefunktiot `OVER`:in kanssa.

| SQL | Selitys |
|---|---|
| `OVER (...)` | Ajaa funktion nykysen rivin lähellä oleville riveille, ilman porukoita. |
| `PARTITION BY` | Jakaa rivit erillisiin joukkoihin. |
| `WINDOW name AS (...)` | Nimetty ikkunan määritys. |
| `FILTER (WHERE ...)` | Koostefunktio laskee vaan täsmäävät rivit. |
| `ROWS`, `RANGE`, `GROUPS`, `UNBOUNDED`, `PRECEDING`, `FOLLOWING`, `CURRENT ROW`, `EXCLUDE` | Ikkunan koko. Turso ei tue vielä. |
| `WITHIN GROUP (ORDER BY ...)` | Järjestys, jossa koostefunktio lukee rivit. |
| `row_number()`, `rank()`, `dense_rank()` | Rivin sijainti ikkunassa. |
| `first_value()`, `last_value()`, `nth_value()` | Arvo ikkunan tietystä rivistä. |
| `lag()`, `lead()`, `ntile()`, `percent_rank()`, `cume_dist()` | Turso ei tue vielä. |

## Funktiot

### Jo olemassa

| SQL | Korso |
|---|---|
| `count` | `MONTAKS` |
| `sum`, `avg` | `PALJONKS`, `SUUNNILLEE` |
| `min`, `max` | `PIENIN`, `ISOIN` |
| `round` | `PYÖRISTÄ` |
| satunnaisluku | `IHANSAMA` |
| `CURRENT_TIMESTAMP` | `NYT` |
| `length` / `char_length` | `KUINKAPITKÄ` |
| `upper`, `lower` | `HUUDA`, `KUISKAA` |
| `concat` | `LIIMAA` |
| `substr` / `substring` | `PÄTKÄ` |
| `trim` | `SIISTI` |
| `coalesce` | `KELPAA` |
| `CAST` | `TEESIIT` |
| (vaan Korsossa) | `SAATANAST`, `SIMOSTI`, `TYHJII`, `FIKSAA` |

### Puuttuu

| SQL | Selitys |
|---|---|
| `total(x)` | Summa desimaalina, 0.0 jos rivejä ei oo. |
| `group_concat(x, sep)`, `string_agg` | Liimaa monen rivin arvot yheks tekstiks. |
| `ltrim`, `rtrim` | Poistaa välilyönnit toisesta päästä. |
| `replace(t, a, b)` | Korvaa jokaisen `a`:n `b`:llä. |
| `instr(t, part)` | `part`:in kohta tekstissä. |
| `concat_ws(sep, ...)` | Liimaa tekstit erottimen kanssa. |
| `printf` / `format` | Muotoiltu teksti. |
| `quote`, `hex`, `unhex`, `char`, `unicode` | Muuntaa arvojen, tekstien ja koodien välillä. |
| `lpad`, `rpad`, `repeat`, `reverse` | Täyttää, toistaa tai kääntää tekstin. |
| `abs`, `sign`, `ceil`, `floor`, `trunc` | Numeroapurit. |
| `sqrt`, `pow`, `exp`, `ln`, `log`, `mod`, `pi` | Matikka. |
| `ifnull(a, b)`, `nullif(a, b)`, `iif(c, a, b)` | NULL- ja ehtoapurit. |
| `date`, `time`, `datetime`, `strftime`, `julianday`, `unixepoch`, `timediff` | Päivät ja ajat. |
| `typeof(x)` | Arvon tyyppi. |
| `last_insert_rowid()`, `changes()`, `total_changes()` | Tietoa viimesestä muutoksesta. |
| `randomblob(n)`, `zeroblob(n)` | Satunnaisia tai nollatavuja. |

Funktioperheet, jotka voi jäädä englanniks: `json_*` (28), `vector*` (13), `array*` (18), `fts_*` (3) ja trigonometria.
