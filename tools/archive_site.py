"""Saves the Wayback Machine copy of the old Sunstorm Interactive website (the game's
publisher) to orig/website, for the in-game help to open offline.

    python tools/archive_site.py [--start URL] [--max 400]

Pages are fetched in their original form (the "id_" Wayback address), links between
saved pages are rewritten to local files, and anything not archived is left pointing
at the Wayback Machine. Only sunstorm.net pages are followed. The result stays private
in orig/ like all game material.
"""

import argparse
import re
import subprocess
import time
import urllib.error
import urllib.parse
import urllib.request
from collections import deque
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "orig" / "website"
START = "https://web.archive.org/web/19980216084804/http://www.sunstorm.net/index.html"
STAMP_RE = re.compile(r"^https?://web\.archive\.org/web/(\d+)[a-z_]*/(.*)$")
LINK_RE = re.compile(r"""(?P<attr>\b(?:href|src|background|action)\s*=\s*)(?P<q>["']?)(?P<url>[^"'\s>]+)(?P=q)""", re.I)


def original(url):
    """The original address behind a Wayback address (or the address itself)."""
    m = STAMP_RE.match(url)
    u = m.group(2) if m else url
    if u.startswith("//"):
        u = "http:" + u
    if not re.match(r"^[a-z]+:", u, re.I):
        u = "http://" + u
    p = urllib.parse.urlsplit(u)
    host = p.netloc.lower().split(":")[0]
    return urllib.parse.urlunsplit(("http", host, p.path or "/", p.query, ""))


def local_path(orig):
    p = urllib.parse.urlsplit(orig)
    path = urllib.parse.unquote(p.path)
    if path.endswith("/"):
        path += "index.html"
    if p.query:
        stem, dot, ext = path.rpartition(".")
        path = f"{stem}_{re.sub(r'[^A-Za-z0-9]+', '_', p.query)}.{ext}" if dot else path + "_" + p.query
    return Path(p.netloc) / path.lstrip("/")


def fetch(stamp, orig):
    # Windows' curl.exe (system certificate store); Python's own TLS checks reject
    # some certificate chains on newer versions.
    url = f"https://web.archive.org/web/{stamp}id_/{orig}"
    for attempt in range(4):
        r = subprocess.run(["curl.exe", "-sSL", "--max-time", "60", "-A", "dh-archive/1.0 (personal offline copy)",
                            "-w", "\n%{http_code} %{content_type}", url], capture_output=True)
        body, _, tail = r.stdout.rpartition(b"\n")
        code, _, ctype = tail.decode(errors="replace").partition(" ")
        if r.returncode == 0 and code == "200":
            return body, ctype
        if code in ("404", "403"):
            return None, ""
        time.sleep(3 * 2 ** attempt)
    return None, ""

def main():
    a = argparse.ArgumentParser()
    a.add_argument("--start", default=START)
    a.add_argument("--max", type=int, default=400)
    args = a.parse_args()
    stamp = STAMP_RE.match(args.start).group(1)
    first = original(args.start)
    site = urllib.parse.urlsplit(first).netloc
    queue, seen, pages = deque([first]), {first}, {}
    while queue and len(pages) < args.max:
        u = queue.popleft()
        data, ctype = fetch(stamp, u)
        if data is None:
            print("missing", u)
            continue
        pages[u] = (data, ctype)
        print(f"{len(pages):4} {u}")
        if "html" in ctype or u.lower().endswith((".htm", ".html", "/")):
            text = data.decode("latin-1")
            for m in LINK_RE.finditer(text):
                link = m.group("url")
                if link.startswith(("mailto:", "javascript:", "#")):
                    continue
                o = original(urllib.parse.urljoin(u, link.split("#")[0]))
                if urllib.parse.urlsplit(o).netloc == site and o not in seen:
                    seen.add(o)
                    queue.append(o)
        time.sleep(0.5)  # be gentle with the archive
    for u, (data, ctype) in pages.items():
        dst = OUT / local_path(u)
        dst.parent.mkdir(parents=True, exist_ok=True)
        if "html" in ctype or u.lower().endswith((".htm", ".html", "/")):
            text = data.decode("latin-1")

            def fix(m, base=u, here=dst):
                link = m.group("url")
                if link.startswith(("mailto:", "javascript:", "#")):
                    return m.group(0)
                frag = "#" + link.split("#", 1)[1] if "#" in link else ""
                o = original(urllib.parse.urljoin(base, link.split("#")[0]))
                if o in pages:
                    rel = Path(*[".."] * (len(here.relative_to(OUT).parts) - 1), local_path(o))
                    new = rel.as_posix() + frag
                elif urllib.parse.urlsplit(o).netloc == site:
                    new = f"https://web.archive.org/web/{stamp}/{o}{frag}"
                else:
                    return m.group(0)
                return f'{m.group("attr")}"{new}"'

            data = LINK_RE.sub(fix, text).encode("latin-1")
        dst.write_bytes(data)
    index = OUT / local_path(first)
    print(f"{len(pages)} files saved; start page {index.relative_to(ROOT)}")


if __name__ == "__main__":
    main()
