"""Build the public site, reusing the repository's user-facing reference."""
import html
from html.parser import HTMLParser
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
import os
from pathlib import Path
import re
import shutil
import subprocess
import threading
from urllib.parse import urljoin, urlsplit
from urllib.request import urlopen

import mistune

ROOT = Path("target/site")
OUT = ROOT / "retto"
SITE = Path("site")
REPO = "https://github.com/" + os.environ.get("GITHUB_REPOSITORY", "n1snt/retto")
PAGES = {"index": "Home", "configuration": "Config", "downloads": "Downloads"}
MARKDOWN = mistune.create_markdown(plugins=["table"])


def reference():
    config = Path("docs/configuration.md").read_text().split("\n## ")
    sections = [("Config file & live reload", config[0].split("\n", 1)[1])]
    for section in config[1:] + Path("docs/actions.md").read_text().split("\n## ")[1:]:
        sections.append(section.split("\n", 1))
    links = {"../config.toml": "config.toml", "actions.md": "#actions",
             "configuration.md": "#general-and-behavior"}
    groups = []
    for title, content in sections:
        slug = re.sub("[^a-z0-9]+", "-", title.lower())
        for source, target in links.items():
            content = content.replace(f"]({source})", f"]({target})")
        groups.append(f'<details id="{slug}"><summary>{html.escape(title)}</summary>'
                      f'{MARKDOWN(content.strip())}</details>')
    return "\n".join(groups)


def shortcuts():
    bindings = subprocess.check_output(["target/release/examples/site", "list-bindings"],
                                       env=dict(os.environ, HOME=str(OUT.resolve())), text=True)
    keys = {}
    for binding in bindings.splitlines():
        chord, action = binding.split(" = ")
        keys[action] = chord.removeprefix("ctrl+alt+").upper()
    buttons = []
    order = ("left-half center-half right-half top-half bottom-half "
             "top-left top-right bottom-left bottom-right maximize")
    for action in order.split():
        label = action.replace("-", " ").capitalize()
        pressed = "true" if not buttons else "false"
        buttons.append(f'<button data-action="{action}" aria-pressed="{pressed}">'
                       f'<kbd>{html.escape(keys[action])}</kbd><span>{label}</span></button>')
    return "\n".join(buttons)


def page(current, title):
    nav = []
    for slug, label in PAGES.items():
        active = ' aria-current="page"' if slug == current else ""
        nav.append(f'<a href="{slug}.html"{active}>{label}</a>')
    repo = html.escape(REPO, quote=True)
    nav.append(f'<a href="{repo}">GitHub <span aria-hidden="true">↗</span></a>')
    content = (SITE / f"{current}.html").read_text()
    body = content.format(repo=repo, shortcuts=shortcuts() if current == "index" else "",
                          reference=reference() if current == "configuration" else "")
    return f"""<!doctype html>
<html lang="en"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{title} · Retto</title>
<meta name="description" content="Retto is a keyboard-first window manager for macOS. Choose your shortcuts, gaps and animations in one TOML file.">
<link rel="icon" href="icon.svg"><link rel="stylesheet" href="style.css"></head>
<body><a class="skip" href="#main">Skip to content</a>
<header><a class="brand" href="index.html"><img src="icon.svg" width="36" height="36" alt="">Retto</a>
<nav aria-label="Main">{''.join(nav)}</nav></header>
<main id="main">{body}</main>
<footer>Retto for macOS · <a href="LICENSE">MITNC-1.1</a></footer></body></html>"""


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
            targets = {base, base + "validator.wasm", base + "landscape.svg"}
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
            for url in targets:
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
    for filename in ["LICENSE", "config.toml", "site/style.css", "site/landscape.svg",
                     "site/icon.svg", "site/preview.js", "site/config.js",
                     "target/wasm32-unknown-unknown/release/examples/validator.wasm"]:
        shutil.copy(filename, OUT)
    (OUT / "schema.json").write_bytes(subprocess.check_output(["target/release/examples/site", "schema"]))
    for slug, label in PAGES.items():
        (OUT / f"{slug}.html").write_text(page(slug, label))
    test_site()
