# Pystytys

Koko roska on yks Rust-binääri: `korsosql-server`. Se sisältää koko saitin, kääntäjän WASMina ja Turson selainversion, ja hoitaa P2P-synkan. Ei Dockeria, ei Vagranttia, ei Ansiblee. Kopioi binääri serverille ja aja. Jos ei kelpaa ni forkkaa ja tuunaa: [github.com/janit/korsosql](https://github.com/janit/korsosql)

## Buildaus

```
cargo build --release --target wasm32-unknown-unknown -p korsosql-translate
site/fetch-vendor.sh
uv run --with markdown site/build.py
cargo build --release -p korsosql-server
```

Järjestys on tärkee: saitti pitää buildata ennen palvelinta, koska palvelin leipoo sen sisäänsä.

## Ajaminen

```
KORSOSQL_WRITER_TOKEN=pitkä-salainen-avain \
  korsosql-server --bind 127.0.0.1:8080 --trust-proxy --reset-at 04:00
```

| Optio | Mitä tekee |
|---|---|
| `--bind OSOITE` | Missä kuunnellaan. Oletus `127.0.0.1:8080`. |
| `--seed TIEDOSTO` | KorsoSQL-tiedosto, joka ladataan joka nollauksessa. Voi antaa monta, ne ajetaan järjestyksessä. Oletuksena sisäänrakennettu Steissi-data. |
| `--reset-at HH:MM` | Yönollauksen kellonaika palvelimen paikallista aikaa. Oletus `04:00`. |
| `--trust-proxy` | Asiakkaan osoite otetaan `X-Forwarded-For`-otsakkeesta. Pakollinen Caddyn takana, muuten kaikki näyttää olevan samassa verkossa. |
| `--max-changes N` | Montako jaettua muutosta sallitaan nollausten välissä. Oletus 5000. |
| `--stun OSOITE` | Vastaa myös STUN-pyyntöihin tässä UDP-osoitteessa, esim. `[::]:3478`. Tällä selaimet löytää suorat yhteydet myös eri verkkojen välillä. |
| `--stun-url URL` | STUN-osoite, joka kerrotaan selaimille, esim. `stun:korsosql.256.fi:3478`. |
| `KORSOSQL_WRITER_TOKEN` | Kirjottajan avain. Ilman avainta selain saa vaan sen, mitä Piikki Pro tekee: lisätä ja muuttaa taulua `steissin_piikki`, ja avata ja sulkea oma piikki taulussa `asukkaat`. Avaimella saa tehä mitä vaan. |

Palvelin pitää kaiken muistissa. Levylle ei kirjoteta mitään. Joka nollauksessa siemendumppi luetaan levyltä uusiks, eli siemenen voi vaihtaa lennosta ja se tulee voimaan seuraavassa nollauksessa.

## Caddy eteen

Selain vaatii https:n, joten laita Caddy eteen:

```
korsosql.256.fi {
    reverse_proxy 127.0.0.1:8080
}
```

Jos käytät `--stun`:ia, avaa palomuurista UDP-portti 3478. Caddy hoitaa sertit ja WebSocketit ite. Palvelin lähettää tarvittavat `Cross-Origin-Opener-Policy`- ja `Cross-Origin-Embedder-Policy`-otsakkeet, joten Caddyyn ei tarvii lisätä mitään.

## Lähdekoodi

[github.com/janit/korsosql](https://github.com/janit/korsosql). Kääntäjä on `translate/`, palvelin `server/` ja saitti `site/`.
