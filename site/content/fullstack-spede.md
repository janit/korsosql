# Fullstäk Spede

*Tää on keksitty tarina. Spede on lempinimi, eikä sillä oo mitään tekemistä kenenkään oikeen ihmisen kanssa.*

## Maanantai: clear the decks

Spede tuli maanantaiaamuna duuniin Korson asemalta, Steissin pubin kautta, ja oli jo valmiiks vähän kuumana. Viikonloppuna se oli lukenu Mediumista, että koko stäkki pitää heittää roskiin ja aloittaa alusta. Ei Reactii, ei Kubernetesii, ei edes Dockerii. Ne on legacyä.

– Fak it, clear the decks, Spede sano daily standupissa. – Seuraava alusta on SpedeScript fronttiin ja KorsoSQL kantaan. Ei mitään muuta. LEGACYLESS.

Arkkitehti kysy, mikä on SpedeScript. Spede näytti läppäriltä (12-tuumanen, rosegold, kallein):

```
#include "spedescriptlib.hpp"

suottaapi x olla_vuan (2)

suattaapi uuno_turhapuro olla_vuan ("Uuno")
suattaapi kauppaneuvos_tuura olla_vuan ("Tuura")

suottaapi olla
  nimittain (x)
    suattaapi_olla_etta (1)
      helvata (uuno_turhapuro)
    suattaapi_olla_etta (2)
      helvata (kauppaneuvos_tuura)
    vuan_suattaapi_olla
      voe_rahma
  eheheh
eheheh
```

– Ensimmäinen kieli, jossa koodin oikeellisuus on kääntäjän vastuulla eikä mun, Spede selitti. – Zero-cost abstraktio. Se kääntyy suoraa 68k assyx, eli ajetaan rautaa vasten.

Arkkitehti ei tajunnu. Spede jatko konffausta paremmalla porukalla.

## Tiistai: backend on vaan yks switch

Tiistaina Spede rakensi bäkkärin. Spede ei usko mikropalveluihin, koska ne on vuoden 2k16 juttu. Koko API on yks `nimittain`, joka valitsee oikeen KorsoSQL-kyselyn:

```
#include "spedescriptlib.hpp"

suottaapi reitti olla_vuan (2)

suattaapi bisset olla_vuan ("VALKKAA merkki, määrä TOST alkot TIETSÄ MISS kylmä ON NIINKU JOO;")
suattaapi piikki olla_vuan ("VALKKAA asukas_id, PALJONKS(muutos_sentteinä) NIINKU sentit TOST steissin_piikki PISTÄ PORUKOIHIN asukas_id;")

suottaapi olla
  nimittain (reitti)
    suattaapi_olla_etta (1)
      helvata (bisset)
    suattaapi_olla_etta (2)
      helvata (piikki)
    vuan_suattaapi_olla
      voe_rahma
  eheheh
eheheh
```

– Tää on serverless, Spede sano. – Ei oo serveriä, on vaan switch. Kun reitti on väärä, tulee `voe_rahma` ja exit code 1. Siinä on koko error handling.

Ohjelma tulostaa KorsoSQL:ää, joka putkitetaan suoraan kantaan. Spede kutsu sitä nimellä *Korso-native pipeline*.

## Keskiviikko: webscale

Keskiviikkona asiakas halus, että Steissin piikkiin voi lisätä tuopin. Spede ei koskenu bäkkäriin ollenkaan, vaan lisäs uuden `suattaapi_olla_etta`-haaran:

```
#include "spedescriptlib.hpp"

suottaapi status olla_vuan (418)

suattaapi tuoppi olla_vuan ("PAA steissin_piikki (asukas_id, selite, muutos_sentteinä) NÄÄ VITUN (4, 'Talon tuoppi', 650);")
suattaapi lyhennys olla_vuan ("PAA steissin_piikki (asukas_id, selite, muutos_sentteinä) NÄÄ VITUN (4, 'Piikin lyhennys', -650);")

suottaapi olla
  nimittain (status)
    suattaapi_olla_etta (418)
      helvata (tuoppi)
    suattaapi_olla_etta (200)
      helvata (lyhennys)
    vuan_suattaapi_olla
      voe_rahma
  eheheh
eheheh
```

– Miks status on 418? arkkitehti kysy.

– Koska mä oon teekannu, Spede sano. – Ja koska KorsoSQL synkkaa muutokset P2P:nä kaikille selaimille, tää skaalautuu niin pitkälle ku Korson asemalla riittää wifiä. Webscale.

## Torstai: tuotantoon

Torstaina Spede vei koko roskan suoraan tuotantoon, koska bleeding edgessä ajetaan aina kuumimmat jutut ekana tuotannossa. Kanta pyöri muistissa ja nollautu joka yö neljältä, joten backupeja ei tarvinnu. Spede kutsu sitä *immutable infrastructureks*.

Yks junnudevaaja yritti ajaa `VIE TOST steissin_piikki;`, mut palvelin vastas `Ei lupaa: poistaminen vaatii kirjottajan avaimen`. Spede sano, että se on zero trust -arkkitehtuuri.

## Perjantai: retro

Perjantain retrossa arkkitehti kysy, mitä tällä viikolla oikeesti saatiin aikaan.

– Kaks kieltä, yks switch ja nolla legacyä, Spede sano. – Ensi viikolla porttaan Steissin kassajärjestelmän SpedeScriptiks. Siinä on vaan yks `nimittain`.

Sit se lähti Steissin pubiin bisselle. Piikkiin, tietty.

## Kokeile ite

Spede-stäkin kantapuoli pyörii [Kokeile](/try/)-sivulla. SpedeScriptin löytää osoitteesta [github.com/janit/spedescript](https://github.com/janit/spedescript).
