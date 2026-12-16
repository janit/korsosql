export const EXAMPLES = [
  {
    title: "Kaikki jäbät listaan",
    korso: `VALKKAA * TOST asukkaat MUT VAA 10;`,
  },
  {
    title: "Hae nimen alulla (VÄHÄ)",
    korso: `VALKKAA nimi
TOST asukkaat
TIETSÄ MISS nimi VÄHÄ 'P%'
JA NIINKO JÄRJESTYKSES nimi;`,
  },
  {
    title: "Kuka asuu Läävässä (liitos)",
    korso: `VALKKAA a.nimi, k.lempinimi, k.osoite
TOST asukkaat NIINKU a
OTTAA MESSIIN kämppä NIINKU k SILLEE ET k.tunnus ON NIINKU a.kämppä_id
TIETSÄ MISS k.lempinimi ON NIINKU 'Läävä';`,
  },
  {
    title: "Isoimmat piikit (porukat ja järjestys)",
    korso: `VALKKAA a.nimi, PYÖRISTÄ(PALJONKS(p.muutos_sentteinä) / 100.0, 2) NIINKU velka_euroina
TOST steissin_piikki NIINKU p
OTTAA MESSIIN asukkaat NIINKU a SILLEE ET a.tunnus ON NIINKU p.asukas_id
PISTÄ PORUKOIHIN a.tunnus, a.nimi
MUT VAA NE PORUKAT JOIL PALJONKS(p.muutos_sentteinä) ENEMMÄ KU 0
JA NIINKO JÄRJESTYKSES velka_euroina ALAS
MUT VAA 10;`,
  },
  {
    title: "Missä mestassa hengataan eniten",
    korso: `VALKKAA paikka, MONTAKS(*) NIINKU käyntejä
TOST käynnit
PISTÄ PORUKOIHIN paikka
JA NIINKO JÄRJESTYKSES käyntejä ALAS;`,
  },
  {
    title: "Kylmät alkot kämpittäin",
    korso: `VALKKAA k.lempinimi, PALJONKS(b.määrä) NIINKU kylmiä
TOST alkot NIINKU b
OTTAA MESSIIN kämppä NIINKU k SILLEE ET k.tunnus ON NIINKU b.kämppä_id
TIETSÄ MISS b.kylmä ON NIINKU JOO
PISTÄ PORUKOIHIN k.tunnus, k.lempinimi
JA NIINKO JÄRJESTYKSES kylmiä ALAS;`,
  },
  {
    title: "Joulukuussa pilaantuvat safkat",
    korso: `VALKKAA laji, määrä, viimeinen_käyttöpäivä
TOST safkat
TIETSÄ MISS viimeinen_käyttöpäivä ON JOSSAI VÄLIL '2026-12-01' JA TIETSÄ '2026-12-31'
JA NIINKO JÄRJESTYKSES viimeinen_käyttöpäivä;`,
  },
  {
    title: "Kuka on kusessa (KATO)",
    korso: `SOVITAA ET velat NIINKU (
    VALKKAA asukas_id, PALJONKS(muutos_sentteinä) NIINKU sentit
    TOST steissin_piikki
    PISTÄ PORUKOIHIN asukas_id
)
VALKKAA a.nimi, v.sentit,
    KATO
        JOS v.sentit EI AINASKAA 0 NII 'Puhtaat paperit'
        JOS v.sentit VÄHEMMÄ KU 3000 NII 'Vähän velkaa'
        MUUTE 'Kusessa'
    HOMMA SELVÄ NIINKU tilanne
TOST velat NIINKU v
OTTAA MESSIIN asukkaat NIINKU a SILLEE ET a.tunnus ON NIINKU v.asukas_id
JA NIINKO JÄRJESTYKSES v.sentit ALAS;`,
  },
  {
    title: "Ei oo käyny uimahallissa (EI KYL LÖYTYY)",
    korso: `VALKKAA a.nimi
TOST asukkaat NIINKU a
TIETSÄ MISS EI KYL LÖYTYY (
    VALKKAA 1 TOST käynnit NIINKU k
    TIETSÄ MISS k.asukas_id ON NIINKU a.tunnus
    JA TIETSÄ k.paikka ON NIINKU 'Uimahalli'
)
JA NIINKO JÄRJESTYKSES a.nimi;`,
  },
  {
    title: "Mitä kaikkee on ostettu (NIINKU)",
    korso: `VALKKAA NIINKU tuote
TOST ostokset
JA NIINKO JÄRJESTYKSES tuote;`,
  },
  {
    title: "Mestat ja kämpät samaan läjään (JA SIT VIEL)",
    korso: `VALKKAA nimi NIINKU paikka, osoite TOST mestat
JA SIT VIEL
VALKKAA lempinimi, osoite TOST kämppä
JA NIINKO JÄRJESTYKSES osoite;`,
  },
  {
    title: "Funktiot ja muut kikat",
    korso: `VALKKAA HUUDA('moro') NIINKU huuto,
    KUISKAA('MORO') NIINKU kuiskaus,
    PÄTKÄ('Steissi', 1, 4) NIINKU pätkä,
    FIKSAA('katso, safka ja alko ei kelpaa yksin') NIINKU fiksattu,
    KUINKAPITKÄ('Häkkinen') NIINKU pituus,
    SAATANAST() NIINKU saatanasti,
    SIMOSTI() NIINKU simosti,
    NYT() NIINKU nyt;`,
  },
  {
    title: "Lisää piikkiin (PAA, menee kaikille)",
    korso: `PAA steissin_piikki (asukas_id, selite, muutos_sentteinä)
NÄÄ VITUN (1, 'Talon tuoppi', 650)
JA NÄYTÄ VIEL *;`,
  },
  {
    title: "Alkot jäähdytykseen (vain kirjottajille)",
    korso: `VAIHA alkot PISTÄ kylmä = JOO
TIETSÄ MISS kämppä_id ON NIINKU 1
JA NÄYTÄ VIEL merkki, määrä, kylmä;`,
  },
  {
    title: "Koko säätö kerralla (NY LÄHTEE)",
    korso: `NY LÄHTEE;
PAA steissin_piikki (asukas_id, selite, muutos_sentteinä)
NÄÄ VITUN (2, 'Kahvi ja sämpylä', 550);
PAA steissin_piikki (asukas_id, selite, muutos_sentteinä)
NÄÄ VITUN (2, 'Piikin lyhennys', -550);
SE ON SIIN;`,
  },
  {
    title: "Liian iso kierros (YRITÄ ja PERKELE)",
    korso: `YRITÄ
    PAA steissin_piikki (asukas_id, selite, muutos_sentteinä)
    NÄÄ VITUN (1, 'Koko baarin kierros', 50000);
    JOS LÖYTYY (VALKKAA asukas_id TOST steissin_piikki
                TIETSÄ MISS asukas_id ON NIINKU 1
                PISTÄ PORUKOIHIN asukas_id
                MUT VAA NE PORUKAT JOIL PALJONKS(muutos_sentteinä) ENEMMÄ KU 20000) NII
        PERKELE 'Piikki täynnä!';
    HOMMA SELVÄ;
JOS KUSEE
    OHO 'Kierros peruttiin, piikki ei kasvanut.';
HOMMA SELVÄ;`,
  },
  {
    title: "Poisto (vain kirjottajille)",
    korso: `VIE TOST steissin_piikki TIETSÄ MISS tunnus ON NIINKU 1;`,
  },
  {
    title: "Miten kanta tän hoitaa (SELITÄ NY)",
    korso: `SELITÄ NY VALKKAA * TOST asukkaat TIETSÄ MISS tunnus ON NIINKU 1;`,
  },
];
