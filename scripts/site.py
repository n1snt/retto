"""Render repository Markdown to a relocatable, script-free Pages site."""
import html
from html.parser import HTMLParser
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
import os
from pathlib import Path
import shutil
import subprocess
import threading
from urllib.parse import urljoin, urlsplit
from urllib.request import urlopen

import mistune

ROOT = Path("target/site")
OUT = ROOT / "retto"
PAGES = {
    "README.md": ("index", "Start"),
    "docs/configuration.md": ("configuration", "Configuration"),
    "docs/actions.md": ("actions", "Actions & CLI"),
    "docs/performance.md": ("performance", "Performance"),
    "docs/architecture.md": ("architecture", "Architecture"),
    "CONTRIBUTING.md": ("contributing", "Development"),
    "docs/release.md": ("release", "Release guide"),
    "CHANGELOG.md": ("changelog", "Changes"),
    "docs/acceptance.md": ("acceptance", "Verification"),
}


class Renderer(mistune.HTMLRenderer):
    def __init__(self, source):
        super().__init__()
        self.source = source

    def link(self, text, url, title=None):
        if not urlsplit(url).scheme:
            path = urljoin(self.source, url)
            url = PAGES[path][0] + ".html" if path in PAGES else path
        return super().link(text, url, title)


def page(source, current, title):
    render = mistune.create_markdown(renderer=Renderer(source), plugins=["table"])
    nav = []
    for slug, label in PAGES.values():
        active = ' aria-current="page"' if slug == current else ""
        nav.append(f'<a href="{slug}.html"{active}>{label}</a>')
    if os.environ.get("GITHUB_REPOSITORY"):
        repo = html.escape(os.environ["GITHUB_REPOSITORY"], quote=True)
        nav.append(f'<a href="https://github.com/{repo}/releases">Downloads ↗</a>')
    body = render(Path(source).read_text())
    demo = ""
    if current == "index":
        demo = """<figure><div class="desktop" aria-hidden="true"><i></i><b></b></div>
        <figcaption>⌃ ⌥ A &nbsp; / &nbsp; Left half &nbsp; · &nbsp; 8 pt gaps</figcaption></figure>"""
    return f"""<!doctype html>
<html lang="en"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{title} · Retto</title><link rel="stylesheet" href="style.css"></head>
<body><a class="skip" href="#main">Skip to content</a>
<header><strong>◧ Retto</strong><nav>{''.join(nav)}</nav></header>
<main id="main">{demo}{body}</main>
<footer>Retto · macOS 14+ · <a href="LICENSE">MITNC-1.1</a>
 · <a href="schema.json">JSON Schema</a></footer></body></html>"""


class Links(HTMLParser):
    def __init__(self):
        super().__init__()
        self.links = []
        self.ids = set()

    def handle_starttag(self, tag, attrs):
        data = dict(attrs)
        self.ids.add(data.get("id"))
        self.links.extend(data[k] for k in ("href", "src") if k in data)


class Handler(SimpleHTTPRequestHandler):
    def __init__(self, *args, **kwargs):
        super().__init__(*args, directory=str(ROOT), **kwargs)

    def log_message(self, *args):
        pass


def test_site():
    with ThreadingHTTPServer(("127.0.0.1", 0), Handler) as server:
        threading.Thread(target=server.serve_forever, daemon=True).start()
        base = f"http://127.0.0.1:{server.server_port}/retto/"
        try:
            targets = set()
            for file in OUT.glob("*.html"):
                parser = Links()
                address = urljoin(base, file.name)
                with urlopen(address) as response:
                    parser.feed(response.read().decode())
                for link in parser.links:
                    if link.startswith("https://"):
                        continue
                    target = urljoin(address, link)
                    if not target.startswith(base) or (link.startswith("#") and link[1:] not in parser.ids):
                        raise ValueError(f"{file}: invalid link {link}")
                    targets.add(target)
            for url in targets | {base}:
                with urlopen(url) as response:
                    if not response.read():
                        raise ValueError(f"Empty response at {url}")
        finally:
            server.shutdown()
    print(f"{len(PAGES)} pages, {len(targets)} links served under /retto/")


if __name__ == "__main__":
    if OUT.exists():
        shutil.rmtree(OUT)
    OUT.mkdir(parents=True)
    for filename in ["LICENSE", "config.toml", "scripts/style.css"]:
        shutil.copy(filename, OUT)
    (OUT / "schema.json").write_bytes(subprocess.check_output(["target/release/retto", "schema"]))
    for source, (slug, label) in PAGES.items():
        (OUT / f"{slug}.html").write_text(page(source, slug, label))
    test_site()
