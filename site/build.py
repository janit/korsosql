import argparse
import hashlib
import html
import json
import re
import shutil
from datetime import date
from pathlib import Path
from urllib.parse import urlparse

import markdown

ROOT = Path(__file__).resolve().parent.parent
SITE = ROOT / "site"

PAGES = [
    {
        "slug": "",
        "source": SITE / "content" / "index.md",
        "nav": "Etusivu",
        "description": "KorsoSQL on SQL:ää korsoks: VALKKAA eikä SELECT, TOST eikä FROM. Rust, WASM, P2P ja LEGACYLESS.",
    },
    {
        "slug": "spec",
        "seo_title": "Spexi: KorsoSQL 2.0 -kielen määrittely",
        "source": ROOT / "specs" / "korsosql.md",
        "nav": "Spexi",
        "description": "KorsoSQL 2.0 -spexi: haut, liitokset, kirjotukset, taulut, funktiot, transaktiot, virheenkäsittely ja testit.",
    },
    {
        "slug": "jutskat",
        "source": ROOT / "specs" / "korsosql-terms.md",
        "nav": "Jutskat",
        "description": "Jutskat: kaikki SQL-sanat, niiden Korso-vastineet ja mitkä vielä puuttuu.",
    },
    {
        "slug": "usage",
        "source": SITE / "content" / "usage.md",
        "nav": "Pystytys",
        "description": "Miten KorsoSQL-palvelin buildataan ja pystytetään omalle raudalle Caddyn taakse.",
    },
    {
        "slug": "try",
        "source": SITE / "content" / "try.md",
        "html": SITE / "try" / "page.html",
        "script": "/try/try-page.js",
        "nav": "Kokeile",
        "description": "Kokeile KorsoSQL:ää selaimessa: oikee kanta, esimerkit ja muutokset jaetaan kavereille.",
    },
    {
        "slug": "piikki",
        "source": SITE / "content" / "piikki.md",
        "html": SITE / "try" / "piikki.html",
        "script": "/try/piikki.js",
        "nav": "Piikki Pro",
        "description": "Piikki Pro™: enterprise-grade piikinhallinta Steissille, rakennettu KorsoSQL:llä.",
    },
    {
        "slug": "fullstack-spede",
        "source": SITE / "content" / "fullstack-spede.md",
        "nav": "Fullstäk Spede",
        "description": "Keksitty tarina Fullstäk Spedestä, joka rakentaa seuraavan alustan SpedeScriptillä ja KorsoSQL:llä.",
    },
    {
        "slug": "about",
        "source": SITE / "content" / "about.md",
        "nav": "Meitseist",
        "description": "Mistä KorsoSQL tulee: Paul-Erik Törrösen alkuperäinen sivu vuodelta 2006, ja logo.",
    },
]

NAV_ORDER = ["", "try", "piikki", "spec", "jutskat", "usage", "fullstack-spede", "about"]
PAGES.sort(key=lambda page: NAV_ORDER.index(page["slug"]))

SITE_LINKS = {
    "`korsosql.md`": "[spexi](/spec/)",
    "`korsosql-terms.md`": "[jutskat](/jutskat/)",
}

REPO_URL = "https://github.com/janit/korsosql"
SITE_NAME = "KorsoSQL"
SHARE_IMAGE = "/og.webp"
SHARE_IMAGE_ALT = "KorsoSQL: SQL Korson murteella. VALKKAA, TOST, TIETSÄ MISS. Rust, WASM, P2P ja täysin LEGACYLESS."
ARTICLE_PAGES = ("fullstack-spede",)
ORIGINAL_URL = "https://janit.iki.fi/shit/korsosql.html"
CREST_WIDTH = 34
CREST_SHAPE = [(0, 33)] * 18 + [(1, 32), (2, 31), (4, 29), (7, 26), (11, 22)]
CREST_BAND_ROWS = (15, 16, 17)
CREST_WAVE_ROWS = (14, 18)


def main():
    parser = argparse.ArgumentParser(description="Build the KorsoSQL website.")
    parser.add_argument("--base-url", default="https://korsosql.256.fi")
    parser.add_argument("--out", default=str(ROOT / "_site"))
    parser.add_argument("--wasm", default=str(ROOT / "target" / "wasm32-unknown-unknown" / "release" / "korsosql_translate.wasm"))
    args = parser.parse_args()

    base_url = args.base_url.rstrip("/")
    prefix = urlparse(base_url).path.rstrip("/")
    out = Path(args.out)
    if out.exists():
        shutil.rmtree(out)
    out.mkdir(parents=True)

    for page in PAGES:
        page["markdown"] = korso_x(page["source"].read_text(encoding="utf-8"))
        page["title"] = first_heading(page["markdown"])
        page["html_path"] = f"/{page['slug']}/" if page["slug"] else "/"
        page["md_path"] = f"/{page['slug'] or 'index'}.md"

    crest = crest_html()
    for page in PAGES:
        write_page(out, page, base_url, prefix, crest)
        write(out / page["md_path"].lstrip("/"), absolute_links(page["markdown"], base_url))

    write(out / "404.html", render(not_found_page(), "<h1>Ei löytyny</h1><p>Tällasta sivua ei oo. Kokeile <a href=\"/\">etusivua</a>.</p>", base_url, prefix, crest))
    write(out / "crest.txt", crest_text())
    write(out / "llms.txt", llms_txt(base_url))
    write(out / "llms-full.txt", llms_full_txt(base_url))
    write(out / "sitemap.xml", sitemap(base_url))
    write(out / "robots.txt", f"User-agent: *\nAllow: /\n\nSitemap: {base_url}/sitemap.xml\n")
    for static in (SITE / "static").iterdir():
        shutil.copy(static, out / static.name)
    copy_try_files(out, Path(args.wasm))
    write_service_worker(out)

    print(f"Built {len(PAGES)} pages into {out} for {base_url}")


def copy_try_files(out, wasm):
    if not wasm.exists():
        raise SystemExit(f"{wasm} is missing: run cargo build --release --target wasm32-unknown-unknown -p korsosql-translate first")
    turso = SITE / "vendor" / "turso" / "turso.js"
    if not turso.exists():
        raise SystemExit(f"{turso} is missing: run site/fetch-vendor.sh first")
    for name in ("engine.js", "try-page.js", "piikki.js", "aani.js", "sync.js", "examples.js", "steissi.ksql", "steissi-1337.ksql"):
        shutil.copy(SITE / "try" / name, out / "try" / name)
    shutil.copy(wasm, out / "try" / "korsosql.wasm")
    (out / "vendor" / "turso").mkdir(parents=True, exist_ok=True)
    shutil.copy(turso, out / "vendor" / "turso" / "turso.js")
    cricket = SITE / "vendor" / "cricket"
    if not (cricket / "cricket.wasm").exists():
        raise SystemExit(f"{cricket} is missing: run site/fetch-vendor.sh first")
    (out / "vendor" / "cricket").mkdir(parents=True, exist_ok=True)
    for name in ("cricket.js", "cricket-worklet.js", "cricket.wasm", "LICENSE"):
        shutil.copy(cricket / name, out / "vendor" / "cricket" / name)


OFFLINE_SKIPPED = {"sw.js", "llms.txt", "llms-full.txt", "sitemap.xml", "robots.txt", "crest.txt"}


def write_service_worker(out):
    files = []
    digest = hashlib.sha256()
    for path in sorted(p for p in out.rglob("*") if p.is_file()):
        relative = path.relative_to(out).as_posix()
        if relative in OFFLINE_SKIPPED or relative.endswith(".md"):
            continue
        digest.update(relative.encode())
        digest.update(path.read_bytes())
        if relative == "index.html":
            files.append("/")
        elif relative.endswith("/index.html"):
            files.append("/" + relative[: -len("index.html")])
        else:
            files.append("/" + relative)
    template = (SITE / "sw.js").read_text(encoding="utf-8")
    worker = template.replace("__VERSION__", digest.hexdigest()[:16]).replace("__FILES__", json.dumps(files, indent=2))
    write(out / "sw.js", worker)


def korso_x(markdown):
    parts = re.split(r"(```.*?```)", markdown, flags=re.S)
    return "".join(part if part.startswith("```") else korso_x_prose(part) for part in parts)


def korso_x_prose(text):
    pieces = re.split(r"(`[^`]*`|\]\([^)]*\)|<[^>]*>|https?://\S+)", text)
    seen = 0
    out = []
    for piece in pieces:
        if re.fullmatch(r"`[^`]*`|\]\([^)]*\)|<[^>]*>|https?://\S+", piece or "x"):
            out.append(piece)
            continue

        def swap(match):
            nonlocal seen
            word = match.group(0)
            seen += 1
            if word.isupper():
                return word
            if "speks" in word.lower():
                return word.replace("speks", "spex").replace("Speks", "Spex")
            coin = hashlib.md5(f"{word}:{seen}".encode()).digest()[0]
            return word.replace("ks", "x") if coin % 2 == 0 else word

        out.append(re.sub(r"\w*ks\w*", swap, piece))
    return "".join(out)


def first_heading(text):
    match = re.search(r"^# (.+)$", text, re.MULTILINE)
    if not match:
        raise ValueError("every page needs a level-1 heading")
    return match.group(1).strip()


def write_page(out, page, base_url, prefix, crest):
    text = page["markdown"]
    for code, link in SITE_LINKS.items():
        text = text.replace(code, link)
    body = markdown.markdown(text, extensions=["tables", "fenced_code", "toc", "sane_lists"])
    body = body.replace("<table>", '<div class="table"><table>').replace("</table>", "</table></div>")
    if page.get("html"):
        body = page["html"].read_text(encoding="utf-8") + f'\n<script type="module" src="{page["script"]}"></script>'
    if not page["slug"]:
        body = f'<pre class="crest hero" role="img" aria-label="Vantaan vaakuna ASCII-merkeillä">{crest}</pre>\n{body}'
    target = out / page["html_path"].lstrip("/") / "index.html"
    write(target, render(page, body, base_url, prefix, crest))


def render(page, body, base_url, prefix, crest):
    title = page_title(page)
    nav = "\n".join(
        f'<a href="{p["html_path"]}"{" aria-current=\"page\"" if p is page else ""}>{p["nav"]}</a>'
        for p in PAGES
    )
    md_link = f'<link rel="alternate" type="text/markdown" href="{base_url}{page["md_path"]}">' if page.get("md_path") else ""
    canonical = f'<link rel="canonical" href="{base_url}{page["html_path"]}">' if page.get("html_path") else ""
    page_url = base_url + page.get("html_path", "/")
    document = TEMPLATE.format(
        robots="noindex, follow" if page["slug"] == "404" else "index, follow, max-image-preview:large",
        og_type="article" if page["slug"] in ARTICLE_PAGES else "website",
        share_image=html.escape(base_url + SHARE_IMAGE),
        share_image_alt=html.escape(SHARE_IMAGE_ALT),
        structured_data=structured_data(page, title, page_url, base_url),
        title=html.escape(title),
        description=html.escape(page["description"]),
        canonical=canonical,
        md_link=md_link,
        og_url=html.escape(base_url + page.get("html_path", "/")),
        nav=nav,
        body=body,
        repo=REPO_URL,
        original=ORIGINAL_URL,
        crest=crest,
        year=date.today().year,
    )
    return document.replace('href="/', f'href="{prefix}/').replace('src="/', f'src="{prefix}/')


def page_title(page):
    if page.get("seo_title"):
        return page["seo_title"]
    if not page["slug"]:
        return "KorsoSQL: SQL:ää korsoks"
    if SITE_NAME in page["title"]:
        return page["title"]
    return f"{page['title']} · {SITE_NAME}"


def structured_data(page, title, page_url, base_url):
    if page["slug"] == "404":
        return ""
    website = {"@type": "WebSite", "@id": f"{base_url}/#sivusto", "name": SITE_NAME, "url": f"{base_url}/", "inLanguage": "fi"}
    if not page["slug"]:
        graph = [
            {**website, "description": page["description"]},
            {
                "@type": "SoftwareSourceCode",
                "name": SITE_NAME,
                "description": page["description"],
                "codeRepository": REPO_URL,
                "programmingLanguage": ["Rust", "KorsoSQL"],
                "license": "https://opensource.org/licenses/MIT",
                "url": f"{base_url}/",
                "image": base_url + SHARE_IMAGE,
            },
        ]
    else:
        kind = "Article" if page["slug"] in ARTICLE_PAGES else "WebPage"
        entry = {
            "@type": kind,
            "name": title,
            "description": page["description"],
            "url": page_url,
            "inLanguage": "fi",
            "isPartOf": {"@id": f"{base_url}/#sivusto"},
            "image": base_url + SHARE_IMAGE,
        }
        if kind == "Article":
            entry["headline"] = page["title"]
        graph = [website, entry]
    data = json.dumps({"@context": "https://schema.org", "@graph": graph}, ensure_ascii=False).replace("</", "<\\/")
    return f'<script type="application/ld+json">{data}</script>'


def crest_cells():
    art = (SITE / "crest.txt").read_text(encoding="utf-8").split("\n")
    rows = []
    for y, (first, last) in enumerate(CREST_SHAPE):
        line = (art[y] if y < len(art) else "").ljust(CREST_WIDTH)[:CREST_WIDTH]
        row = []
        for x, ch in enumerate(line):
            row.append(crest_cell(y, x, ch, first, last))
        if y == len(CREST_SHAPE) - 1:
            row = [("edge", "_") if kind != "out" else (kind, ch) for kind, ch in row]
        rows.append(row)
    return rows


def crest_cell(y, x, ch, first, last):
    if not first <= x <= last:
        return ("out", " ")
    if y >= CREST_WAVE_ROWS[-1] and x in (first, last):
        return ("edge", "\\" if x == first else "/")
    if y in CREST_BAND_ROWS:
        return ("band", " ")
    if ch == " ":
        return ("field", " ")
    if y in CREST_WAVE_ROWS and ch in "~-._":
        return ("wave", ch)
    if ch in "/|\\x":
        return ("fan", ch)
    return ("fan-edge", ch)


def crest_html():
    lines = []
    for row in crest_cells():
        out, i = "", 0
        while i < len(row):
            j = i
            while j < len(row) and row[j][0] == row[i][0]:
                j += 1
            run = html.escape("".join(ch for _, ch in row[i:j]))
            out += run if row[i][0] == "out" else f'<span class="{row[i][0]}">{run}</span>'
            i = j
        lines.append(out.rstrip())
    return "\n".join(lines)


def crest_text():
    return "\n".join("".join(ch for _, ch in row).rstrip() for row in crest_cells()) + "\n"


def not_found_page():
    return {"slug": "404", "title": "Ei löytyny", "nav": "", "description": "Sivua ei löytyny."}


def absolute_links(text, base_url):
    return text.replace("](/", f"]({base_url}/")


def llms_txt(base_url):
    lines = [
        "# KorsoSQL",
        "",
        "> KorsoSQL on SQL-murre Korson slangilla (Vantaa). Esimerkkejä: VALKKAA = SELECT, TOST = FROM,",
        "> TIETSÄ MISS = WHERE, PAA = INSERT INTO, VAIHA = UPDATE, VIE = DELETE, DUUNAA TAULU = CREATE TABLE,",
        "> ON NIINKU = '=', EMT = NULL. KorsoSQL is an SQL dialect in Finnish slang. The English originals of the spec and",
        "> the term list are in the repository: specs/korsosql.en.md and specs/korsosql-terms.en.md.",
        "",
        "Spexi on 2.0-draftti. Ensimmäinen toteutus on Rustilla: kääntäjä KorsoSQL:stä SQLiteen (myös WASMina",
        "selaimessa) ja Turso-kanta. Kokeile-sivulla kanta pyörii selaimessa ja muutokset synkataan P2P:nä:",
        "palvelin allekirjottaa muutokset ja selaimet juoruaa ne toisilleen WebRTC:llä. Alkuperäinen idea ja",
        "sanat: Paul-Erik Törrönen (2006).",
        "",
        "## Docs",
        "",
    ]
    for page in PAGES:
        if page["slug"] in ("spec", "jutskat", "try", "usage"):
            lines.append(f"- [{page['title']}]({base_url}{page['md_path']}): {page['description']}")
    lines += [
        "",
        "## Optional",
        "",
        f"- [Etusivu]({base_url}/index.md): Lyhyt esittely ja esimerkki.",
        f"- [Piikki Pro]({base_url}/piikki.md): Vitsiäppi KorsoSQL:n päällä.",
        f"- [Fullstäk Spede]({base_url}/fullstack-spede.md): Keksitty tarina SpedeScriptistä ja KorsoSQL:stä.",
        f"- [Meitseist]({base_url}/about.md): Historia ja kiitokset.",
        f"- [Kaikki yhdessä]({base_url}/llms-full.txt): Kaikki sivut yhessä tiedostossa.",
        f"- [Lähdekoodi]({REPO_URL}): Spexi, kääntäjä, palvelin ja saitti.",
        "",
    ]
    return "\n".join(lines)


def llms_full_txt(base_url):
    parts = []
    for page in PAGES:
        parts.append(f"<!-- {base_url}{page['html_path']} -->\n\n{absolute_links(page['markdown'], base_url).strip()}\n")
    return "\n\n---\n\n".join(parts)


def sitemap(base_url):
    today = date.today().isoformat()
    urls = "\n".join(
        f"  <url><loc>{base_url}{p['html_path']}</loc><lastmod>{today}</lastmod></url>" for p in PAGES
    )
    return (
        '<?xml version="1.0" encoding="UTF-8"?>\n'
        '<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">\n'
        f"{urls}\n</urlset>\n"
    )


def write(path, text):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text, encoding="utf-8")


TEMPLATE = """<!doctype html>
<html lang="fi">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{title}</title>
<meta name="description" content="{description}">
<meta name="robots" content="{robots}">
{canonical}
{md_link}
<link rel="icon" href="/favicon.svg" type="image/svg+xml">
<link rel="stylesheet" href="/style.css">
<link rel="manifest" href="/manifest.webmanifest">
<link rel="apple-touch-icon" href="/apple-touch-icon.png">
<meta name="apple-mobile-web-app-capable" content="yes">
<meta name="apple-mobile-web-app-title" content="Piikki Pro">
<script src="/pwa.js" defer></script>
<meta name="theme-color" content="#006bb7">
<meta name="color-scheme" content="light">
<meta property="og:type" content="{og_type}">
<meta property="og:site_name" content="KorsoSQL">
<meta property="og:locale" content="fi_FI">
<meta property="og:title" content="{title}">
<meta property="og:description" content="{description}">
<meta property="og:url" content="{og_url}">
<meta property="og:image" content="{share_image}">
<meta property="og:image:secure_url" content="{share_image}">
<meta property="og:image:type" content="image/webp">
<meta property="og:image:width" content="1200">
<meta property="og:image:height" content="630">
<meta property="og:image:alt" content="{share_image_alt}">
<meta name="twitter:card" content="summary_large_image">
<meta name="twitter:title" content="{title}">
<meta name="twitter:description" content="{description}">
<meta name="twitter:image" content="{share_image}">
<meta name="twitter:image:alt" content="{share_image_alt}">
{structured_data}
</head>
<body>
<a class="skip" href="#main">Hyppää sisältöön</a>
<header class="site">
<a class="brand" href="/" aria-label="KorsoSQL etusivu"><pre class="crest mini" aria-hidden="true">{crest}</pre><span class="word">Korso<b>SQL</b></span></a>
<nav aria-label="Päävalikko">
{nav}
</nav>
</header>
<a class="sorsa" href="{repo}"><span aria-hidden="true">🦆</span> Kääntämätö sorsa</a>
<main id="main">
{body}
</main>
<footer class="site">
<p>KorsoSQL perustuu Paul-Erik Törrösen <a href="{original}">alkuperäiseen KorsoSQL-sivuun</a> vuodelta 2006. Iso kiitos ideasta ja sanoista!</p>
<p>Ei mitään tekemistä Vantaan kaupungin, Turson tai SQLiten kanssa. · <a href="{repo}">Lähdekoodi</a> · <a href="/llms.txt">llms.txt</a></p>
</footer>
</body>
</html>
"""


if __name__ == "__main__":
    main()
