# KorsoSQL 2.0

**Draftti murrespeksi · 16.12.2026 · UTF-8**

KorsoSQL:llä kirjotetaan SQL:ää iha tavallisella puhekielellä. Lyhimmillään kysely on tällanen:

```sql
VALKKAA 'Moro maailma' NIINKU tervehdys;
```

Tää draftti pohjautuu [alkuperäiseen KorsoSQL-sivuun](https://janit.iki.fi/shit/korsosql.html). Siellä määriteltiin neljä lauseperhettä, `VALKKAA`, `PAA`, `VIE` ja `KORJAA`, muutama ehto ja neljä funktiota. Kaikki muu syntaksi, tarkat ajosäännöt ja yhteensopivuusvalinnat on 2.0:n ehdotuksia. Speksi kuvaa kielen, eikä oleta mitään tiettyä kantamoottoria. Engine-agnostinen, tyyliin.

Englanninkielinen alkuperäinen löytyy repon tiedostosta `specs/korsosql.en.md`. Jos käännös ja alkuperäinen riitelee, alkuperäinen voittaa.

## 1. Toimiva esimerkki

Aja nää lauseet järjestyksessä tyhjään kantaan. Tuloksessa on yks rivi, jossa `nimi` on `Häkkinen` ja `yhteensä` on `25`.

```sql
DUUNAA TAULU käyttäjät (
    tunnus NUMERO PÄÄAVAIN,
    nimi LÄPPÄ(100) PAKKO OLLA,
    sähköposti LÄPPÄ(255) AINOO LAATUAAN,
    lisätty AIKALEIMA TIETSÄ NYT()
);

DUUNAA TAULU velat (
    tunnus NUMERO PÄÄAVAIN,
    käyttäjä NUMERO PAKKO OLLA VIITTAA TOHON käyttäjät(tunnus),
    määrä PILKKUNUMERO(10, 2) PAKKO OLLA KATO ET (määrä >= 0),
    maksettu JOO TAI EI TIETSÄ VITUT PAKKO OLLA
);

PAA käyttäjät (tunnus, nimi, sähköposti)
NÄÄ VITUN (1, 'Häkkinen', 'häkkinen@example.org'), (2, 'Mäkinen', EMT);

PAA velat (tunnus, käyttäjä, määrä)
NÄÄ VITUN (1, 1, 10), (2, 1, 15), (3, 2, 5);

VALKKAA k.nimi, PALJONKS(v.määrä) NIINKU yhteensä
TOST käyttäjät NIINKU k
OTTAA MESSIIN velat NIINKU v SILLEE ET v.käyttäjä ON NIINKU k.tunnus
TIETSÄ MISS v.maksettu ON NIINKU VITUT
PISTÄ PORUKOIHIN k.tunnus, k.nimi
MUT VAA NE PORUKAT JOIL PALJONKS(v.määrä) AINASKI 25
JA NIINKO JÄRJESTYKSES yhteensä ALAS, k.nimi YLÖS
MUT VAA 10;
```

## 2. Kielen lukeminen ja parsiminen

Kielioppiblokeissa hakasulut tarkottaa vapaaehtoista syntaksia, aaltosulut toistoa ja `|` erottaa vaihtoehdot. Pienellä kirjotetut nimet on kieliopin osia. Lista on yks tai useempi pilkulla erotettu juttu. Jokainen ylätason lause loppuu `;`-merkkiin. Interaktiivinen client saa hyväksyä syötteen lopun sen tilalla.

- Dekoodaa UTF-8 tiukasti. Avainsanat täsmätään kirjainkoosta välittämättä, Unicoden NFC-normalisoinnin jälkeen. Älä ikinä riisu ääkkösiä tai translitteroi. `lisätty` ja `lisatty` on eri nimet.
- Lainaamaton nimi alkaa Unicode-kirjaimella tai alaviivalla, ja jatkuu kirjaimilla, yhdistävillä merkeillä, numeroilla tai alaviivoilla. Normalisoi ne NFC:ksi ja pienaakkosiksi. Lainausmerkeissä olevat nimet säilytetään täsmälleen. Lainausmerkki nimen sisällä kirjotetaan tuplana.
- Heittomerkit rajaa merkkijonot. Kirjota `'Äijä''s'`, jos merkkijonossa on heittomerkki. Säilytä teksti sellasenaan, isot ja pienet kirjaimet ja välilyönnit mukaan lukien. Numeroissa on desimaalipiste. Parametrimerkit menee kohdekannan mukaan.
- Rivikommentti alkaa `--`. Blokkikommentti menee `/*`:stä seuraavaan `*/`:iin. Kommentit on whitespacea. Älä ikinä käännä sanoja kommenttien, merkkijonojen tai lainattujen nimien sisältä.
- Täsmää pisin kokonainen fraasi, joka käy kyseisessä kohdassa kielioppia, vaikka se jatkuis rivinvaihdon yli. Esimerkiks tunnista koko `MUT VAA NE PORUKAT JOIL` ennen ku kokeilet `MUT VAA`. Lainaa nimi, joka menee päällekkäin avainsanan kanssa.
- `NIINKO`, `NIINKU` ja `NIINKUN` käy toistensa tilalle avainsanoina. Tulosta kieliopissa näkyvät kirjotusasut. Mitään muuta sanaa ei saa heittää pois täytesanana.
- Sido parametrit arvoina. Laskutoimitukset, numerovertailut, tyyppimuunnokset ja SQL:n kolmiarvonen logiikka menee kohdekannalle sellasenaan. Tukematon ominaisuus antaa diagnostiikan ennen ajoa. Modifieria ei saa ikinä jättää hiljaa pois.

## 3. Kyselyt

```text
query      ::= [SOVITAA ET binding {, binding}] select {union select}
               [order] [limit]
binding    ::= name NIINKU (query)
union      ::= JA SIT VIEL [KAIKKI]
select     ::= VALKKAA [NIINKU [VITTU]] item {, item}
               [TOST source {join}]
               [TIETSÄ MISS predicate]
               [PISTÄ PORUKOIHIN expression-list]
               [MUT VAA NE PORUKAT JOIL predicate]
item       ::= * | name.* | expression [NIINKU name]
source     ::= table [NIINKU name] | (query) NIINKU name
order      ::= JA NIINKO JÄRJESTYKSES key {, key}
key        ::= expression [YLÖS | ALAS]
limit      ::= MUT VAA [offset,] count
```

`SOVITAA ET` aloittaa ei-rekursiiviset yhteiset taululausekkeet (CTE). Jokainen sidonta saa viitata aiempiin sidontoihin. `JA SIT VIEL` yhdistää yhteensopivat tulosjoukot ja karsii tuplarivit. `KAIKKI` perään, niin tuplat säilyy. Unionit lasketaan vasemmalta oikealle. Järjestys ja rajaus koskee yhdistettyä tulosta.

Heti `VALKKAA`:n perässä `NIINKU` karsii tuplarivit niin, että tekstit verrataan kirjainkoosta välittämättä (NFC ja sit Unicoden case folding). `NIINKU VITTU` vertaa kirjainkoon kanssa, NFC:nä. Molemmissa tiloissa EMT:t lasketaan samoiks tuplien karsinnassa. Jokaisesta porukasta palautetaan yks alkuperäinen edustaja. Sen kirjotusasu on määrittelemätön, jos useempi kirjotusasu täsmää. Muualla `NIINKU` voi aloittaa aliaksen tai olla osa ehtoa.

`TIETSÄ MISS` suodattaa rivit ennen porukoita. `PISTÄ PORUKOIHIN` tekee porukat. `MUT VAA NE PORUKAT JOIL` suodattaa porukat koostamisen jälkeen. `YLÖS` on nouseva järjestys ja oletus. `ALAS` on laskeva. Offsetin ja määrän pitää olla ei-negatiivisia kokonaislukuja. `MUT VAA 5, 10` hyppää viis riviä yli ja palauttaa max kymmenen. Pistä viimeseks järjestysavaimeks joku uniikki, niin sivutus toimii aina samalla lailla.

### Liitokset

```text
join      ::= join-kind source (SILLEE ET predicate | TÄN KAUTTA (name-list))
            | KAIKKI KAIKKIEN KANS source
```

| Fraasi | SQL-operaatio |
| --- | --- |
| `OTTAA MESSIIN` tai `OTTAA VAAN TUTUT MESSIIN` | INNER JOIN |
| `OTTAA VASEMMALT KAIKKI MESSIIN` | LEFT JOIN |
| `OTTAA OIKEELT KAIKKI MESSIIN` | RIGHT JOIN |
| `OTTAA IHAN KAIKKI MESSIIN` | FULL OUTER JOIN |
| `KAIKKI KAIKKIEN KANS` | CROSS JOIN |
| `SILLEE ET` | ON |
| `TÄN KAUTTA` | USING |

## 4. Lausekkeet

| KorsoSQL | Merkitys |
| --- | --- |
| `JOO`, `VITUT`, `EMT` | TRUE, FALSE, NULL |
| `ON NIINKU`, `EI NIINKU OO` | `=`, `<>` |
| `ENEMMÄ KU`, `VÄHEMMÄ KU` | `>`, `<` |
| `AINASKI`, `EI AINASKAA` | `>=`, `<=` |
| `ON NIINKU AINASKI`, `EI AINASKAA ENEMPÄÄ KU` | Pidemmät muodot: `>=`, `<=` |
| `VÄHÄ` tai `ON VÄHÄ NIINKU` | LIKE, jossa `%` on mikä tahansa pätkä ja `_` yks merkki |
| `EI OO MITÄÄ`, `ON JOTAI` | IS NULL, IS NOT NULL |
| `ON JOKU NÄIST`, `EI OO MIKÄÄ NÄIST` | IN, NOT IN, sulkeissa oleva lista tai kysely |
| `x ON JOSSAI VÄLIL a JA TIETSÄ b` | BETWEEN, päät mukaan lukien |
| `LÖYTYY (query)` | EXISTS |
| `EI KYL`, `JA TIETSÄ`, `TAI SIT` | NOT, AND, OR |

Tavalliset symbolivertailut toimii edelleen. Tiukimmasta löysimpään: sulut ja kutsut, etumerkit, kerto- ja jakolasku, yhteen- ja vähennyslasku, ehdot, NOT, AND, OR. Välin sisällä eka `JA TIETSÄ` erottaa päät. Vertailuja ei voi ketjuttaa. Yhtäsuuruus `EMT`:n kanssa on tuntematon. Suodattimesta pääsee läpi vaan tosi.

Ehtolauseke laskee ekan täsmäävän haaran. Varahaaran oletus on `EMT`.

```sql
VALKKAA määrä,
    KATO
        JOS maksettu NII 'Maksettu'
        JOS määrä AINASKI 100 NII 'Kusessa'
        MUUTE 'Vähän velkaa'
    HOMMA SELVÄ NIINKU tilanne
TOST velat;
```

## 5. Rivien kirjottaminen

```text
insert ::= PAA [VITTU] [SIT | NY] table [(name-list)]
           (NÄÄ VITUN row {, row} | query)
row    ::= (value {, value})
value  ::= expression | TIETSÄ
update ::= VAIHA table PISTÄ assignment {, assignment}
           [TIETSÄ MISS predicate] [order] [limit] [returning]
assignment ::= name = value
delete ::= VIE [NY] [VITTUUN] TOST table
           [TIETSÄ MISS predicate] [order] [limit] [returning]
returning ::= JA NÄYTÄ VIEL item {, item}
```

Myös lisäys saa loppua `returning`-osaan. Arvot menee sarakkeisiin järjestyksen mukaan. `TIETSÄ` pyytää sarakkeen oletusarvon. Pois jätetyt sarakkeet saa oletusarvon tai EMT:n, rajotusten puitteissa. Lisätyt ja muutetut rivit palautetaan muutoksen jälkeisinä, poistetut sellasina ku ne oli ennen poistoa.

Ilman suodatinta muutos tai poisto koskee jokaista riviä. Järjestys ja rajaus tehään kohderiveille ennen muutosta. Jos kanta ei pysty tunnistamaan niitä rivejä luotettavasti, lause hylätään.

```sql
VAIHA velat PISTÄ maksettu = JOO
TIETSÄ MISS tunnus ON NIINKU 1
JA NÄYTÄ VIEL tunnus, määrä;

VIE TOST velat TIETSÄ MISS maksettu ON NIINKU JOO;
```

### Alkuperäiset ajomodifierit

| Paikka | Pyydetty käytös |
| --- | --- |
| `PAA VITTU` | Hyppää yli rivit, jotka kaatuu data- tai rajotusvirheeseen, ilmota jokaisesta varotuksena ja jatka. Muut virheet keskeyttää lauseen. |
| `PAA NY` / `PAA SIT` | Aja heti / laita jonoon myöhempää ajoa varten. Jonossa oleva lisäys ei voi palauttaa rivejä. |
| `VIE NY` / `KORJAA NY` | Jatka, vaikka muut lukee samaan aikaan, jos kanta sen sallii. |
| `VIE VITTUUN` / `KORJAA SAATANA` | Pyydä kevyempää synkronointia just tälle operaatiolle. |

Oletuksena ajetaan tavallisesti transaktiona. Jonotus ja kevyempi synkronointi vaatii kannalta erillisen tuen ja erikseen päällekytkennän. Hylkää tukemattomat yhdistelmät ennen ku dataa muutetaan. Modifier ei ikinä muuta kannan yleisiä asetuksia.

## 6. Skeema ja ylläpito

```text
create ::= DUUNAA KANTA [JOS EI VIEL OO] name
         | DUUNAA TAULU [JOS EI VIEL OO] table (definition {, definition})
         | DUUNAA OIKOTIE name TOST table (name-list)
         | DUUNAA MAISEMA name NIINKU query
definition ::= name type {constraint}
             | LAINATTU AVAIN (name-list) VIITTAA TOHON table (name-list)
alter  ::= KORJAA [NY] [SAATANA] table TOTANOIN LAIT NIINKU name action
action ::= type {constraint} [(TOHO | TÄHÄ) name]
         | UUSIX type {constraint}
         | VITTUU
other  ::= HEIVAA TAULU [JOS LÖYTYY] table VITTUUN
         | VEDÄ TAULU table TYHJÄX
         | RISTI UUSIX table NIINKU name
         | SELITÄ NY [IHAN OIKEESTI] query
```

Neljä luontimuotoa tekee järjestyksessä kannan, taulun, oikotien (indeksin) ja maiseman (näkymän). `JOS EI VIEL OO` vaientaa vaan "on jo olemassa" -virheen. `JOS LÖYTYY` vaientaa vaan "puuttuu" -virheen. Viimeset neljä muotoa poistaa taulun, tyhjentää sen, nimeää sen uusiks ja selittää kyselyn. `IHAN OIKEESTI` ajaa kyselyn ja kerää oikeet ajotilastot.

`KORJAA` lisää oletuksena sarakkeen. `TOHO` laittaa sen nimetyn sarakkeen perään ja `TÄHÄ` sen eteen. `UUSIX` vaihtaa tyypin ja erikseen annetut ominaisuudet, ja pitää muut rajotukset. `VITTUU` poistaa sarakkeen.

```sql
KORJAA käyttäjät TOTANOIN LAIT NIINKU päivitetty AIKALEIMA;
DUUNAA OIKOTIE velat_käyttäjittäin TOST velat (käyttäjä);
DUUNAA MAISEMA avoimet NIINKU
    VALKKAA * TOST velat TIETSÄ MISS maksettu ON NIINKU VITUT;
```

| Tyyppi | SQL-vastine |
| --- | --- |
| `PISKUNEN NUMERO`, `NUMERO`, `VITUNISO NUMERO` | SMALLINT, INTEGER, BIGINT |
| `JOTAI SINNEPÄI`, `PILKKUNUMERO(p,s)` | FLOAT, DECIMAL(p,s) |
| `JOO TAI EI` | BOOLEAN |
| `LÄPPÄ(n)`, `SEPOSTUS`, `MÖNTTI` | VARCHAR(n), TEXT, BLOB |
| `PÄIVÄ`, `AIKALEIMA` | DATE, TIMESTAMP |

Kannan omat tyyppinimet käy myös. Tarkkuus, tallennusrajat ja aikavyöhykkeet menee kannan mukaan.

| Sarakerajotus | SQL-vastine |
| --- | --- |
| `PÄÄAVAIN` | PRIMARY KEY |
| `PAKKO OLLA` | NOT NULL |
| `AINOO LAATUAAN` | UNIQUE |
| `TIETSÄ expression` | DEFAULT |
| `KATO ET (predicate)` | CHECK |
| `AINA YKS LISÄÄ` | Kokonaisluku-identity, generoidaan oletuksena |
| `VIITTAA TOHON table (name)` | REFERENCES |

## 7. Funktiot

Tavalliset kutsut perii SQL-vastineen argumenttityypit, tulostyypin ja EMT-säännöt.

| KorsoSQL | SQL-vastine |
| --- | --- |
| `MONTAKS(*)`, `MONTAKS(x)` | COUNT kaikki rivit, COUNT ei-EMT-arvot |
| `PALJONKS(x)`, `SUUNNILLEE(x)` | SUM, AVG |
| `PIENIN(x)`, `ISOIN(x)` | MIN, MAX |
| `PYÖRISTÄ(x [, n])` | ROUND |
| `IHANSAMA()` | Satunnainen desimaaliluku väliltä [0, 1) |
| `NYT()` | CURRENT_TIMESTAMP |
| `KUINKAPITKÄ(s)` | CHAR_LENGTH |
| `HUUDA(s)`, `KUISKAA(s)` | UPPER, LOWER |
| `LIIMAA(a, b, …)` | CONCAT |
| `PÄTKÄ(s, alku [, määrä])` | SUBSTRING, alku ykkösestä |
| `SIISTI(s)` | TRIM |
| `KELPAA(a, b, …)` | COALESCE |
| `TEESIIT(x NIINKU type)` | CAST(x AS type) |

### KorsoSQL-originaalit

Alkuperäiset vitsit jättää numerorajat auki. Nää määritelmät tekee testituloksista toistettavia.

- `SAATANAST()` palauttaa suurimman etumerkillisen 64-bittisen kokonaisluvun, 9223372036854775807.
- `SIMOSTI()` palauttaa 100. Tää draftti antaa naapurin Simolle pyöreen luvun, mihin laskee.
- `TYHJII(x)` palauttaa kokonaisluvun 1, jos x on EMT, muuten 0.
- `FIKSAA(s)` korvaa pienet `ks`:t `x`:llä ja `ts`:t `z`:lla yhellä läpikäynnillä vasemmalta oikealle. Muut merkit pysyy ennallaan. EMT:stä tulee EMT.

## 8. Transaktiot

| Lause | Merkitys |
| --- | --- |
| `NY LÄHTEE` | BEGIN |
| `SE ON SIIN` | COMMIT |
| `EIKU` | ROLLBACK |
| `MUISTA TÄÄ name` | SAVEPOINT |
| `EIKU TAKAS TOHO name` | ROLLBACK TO SAVEPOINT |
| `UNOHA TÄÄ name` | RELEASE SAVEPOINT |

Peruutus savepointtiin pitää sen savepointin ja heittää myöhemmät pois. Vapautus jättää muutokset odottamaan committia. Eksplisiittisen transaktion ulkopuolella yksittäinen lause ajetaan atomisesti, paitsi jos se erikseen pyytää myöhempää ajoa.

## 9. Virheet ja ohjausrakenteet

```text
signal ::= OHO message | VOI VITTU message | PERKELE [message]
         | SAATANAN PERKELE message
block  ::= YRITÄ statements JOS KUSEE statements HOMMA SELVÄ
if     ::= JOS predicate NII statements [MUUTE statements] HOMMA SELVÄ
```

Viesti on tekstilauseke, joka ei oo EMT. Lausesarjassa on yks tai useempi puolipisteeseen loppuva lause. Koko blokki lopetetaan vielä yhellä puolipisteellä `HOMMA SELVÄ`:n perään. Proseduraalinen `JOS` menee ekaan haaraan vaan, jos ehto on tosi.

| Signaali | Vaikutus |
| --- | --- |
| `OHO` | Anna ilmotus ja jatka. |
| `VOI VITTU` | Anna varotus ja jatka. |
| `PERKELE` | Heitä kiinniotettava virhe. Uuden käyttäjävirheen SQLSTATE on `P0001`. |
| `SAATANAN PERKELE` | Keskeytä nykynen transaktio ja lopeta sessio. Käsittelijä ei voi ottaa tätä kiinni. |

`YRITÄ` tekee implisiittisen savepointin. Jos kaikki menee hyvin, käsittelijä hypätään yli. Kiinniotettavassa virheessä suojatut lauseet perutaan ennen ku mennään `JOS KUSEE`:een. Uusi virhe käsittelijässä menee ulospäin. Eksplisiittinen transaktionhallinta on blokin sisällä kielletty. Transaktion ulkopuolella blokki omistaa oman transaktionsa, ja kiinniottamaton virhe perii sen. Eksplisiittisen transaktion sisällä kiinniottamaton virhe jättää transaktion kaatuneeks, kunnes se perutaan tai palataan aiempaan savepointtiin.

Pelkkä `PERKELE;` käsittelijän sisällä heittää alkuperäisen virheen uudestaan, viesti ja SQLSTATE koskemattomina. Muualla se heittää `P0001`:n viestillä `Joku meni päin vittua.` Diagnostiikka näyttää tältä:

```text
PERKELE: Joku meni päin vittua.
```

Tää esimerkki käyttää osion 1 alkudataa. Käsittelijä nappaa virheen ja saldo jää kymppiin.

```sql
YRITÄ
    VAIHA velat PISTÄ määrä = määrä + 20
    TIETSÄ MISS tunnus ON NIINKU 1;
    JOS LÖYTYY (VALKKAA * TOST velat
                TIETSÄ MISS tunnus ON NIINKU 1 JA TIETSÄ määrä > 25) NII
        PERKELE 'Nyt meni yli!';
    HOMMA SELVÄ;
JOS KUSEE
    OHO 'Peruttiin koko säätö.';
HOMMA SELVÄ;
```

## 10. Yhteensopivuus ja hyväksymistestit

Alkuperäinen sivu sekotti kirjotusasuja ja lauseiden järjestystä. Hyväksy `TOTANOI` `TOTANOIN`:in tilalla, `TOHON` `TOHO`:n tilalla, `TÄHÄN` `TÄHÄ`:n tilalla ja `SAATANASTI()` `SAATANAST()`:n tilalla. Hyväksy järjestysosa rajauksen perässä yksinkertasessa kyselyssä, mut järjestä aina ennen rajausta. Hylkää tuplaosat. Tulosta osioiden 3 ja 6 kanoniset muodot.

Alkuperäisen suomenkieliset selitykset `AINASKI`:lle ja `EI AINASKAA`:lle sisältää yhtäsuuruuden, mut printatut symbolit ei. Tää draftti menee suomenkielisten selitysten mukaan. Käytä `>`:ää ja `<`:ää tiukkoihin vertailuihin, kun porttaat vanhoja kyselyitä.

Aja jokainen tapaus erikseen. Taulua tarvitsevat testit alkaa osion 1 datasta.

| Syöte | Odotettu tulos |
| --- | --- |
| `VALKKAA 5 AINASKI 5, 5 EI AINASKAA 5;` | Kaks tosiarvoa |
| `VALKKAA TYHJII(EMT), TYHJII(0), EMT ON NIINKU EMT;` | 1, 0, NULL |
| `VALKKAA FIKSAA('yksi'), FIKSAA('katso');` | `yxi` ja `kazo` |
| `VALKKAA 'PAA VITTU' NIINKU "TIETSÄ MISS";` | Teksti ja sarakkeen nimi ennallaan |
| `valkkaa 1 niinku lisätty, 2 niinku lisatty;` | Kaks eri saraketta |
| `VALKKAA tunnus TOST velat MUT VAA 1, 1 JA NIINKO JÄRJESTYKSES tunnus ALAS;` | 2 |
| `VALKKAA MONTAKS(*) TOST velat MUT VAA NE PORUKAT JOIL MONTAKS(*) > 2;` | 3 |
| `YRITÄ PERKELE 'Hups'; JOS KUSEE PERKELE; HOMMA SELVÄ;` | `P0001`, viesti `Hups` |
| `VALKKAA 1 MUT VAA -1;` | Virhe ennen ajoa |
