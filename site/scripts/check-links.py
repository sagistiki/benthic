"""Every link and source on the site's pages resolves to a file under site/, served at /benthic/.

Run from anywhere: python3 site/scripts/check-links.py. The mockups are not checked.
"""
import os
import re
import sys

SITE = os.path.normpath(os.path.join(os.path.dirname(__file__), ".."))
BASE = "/benthic/"


def pages():
    for root, dirs, files in os.walk(SITE):
        dirs[:] = [d for d in dirs if d not in ("mockups", "pkg")]
        for f in files:
            if f.endswith(".html"):
                yield os.path.join(root, f)


def target(page, url):
    url = url.split("#")[0].split("?")[0]
    if not url or "${" in url or url.startswith(("http://", "https://", "mailto:", "data:", "javascript:")):
        return None
    if url.startswith("/"):
        if not url.startswith(BASE):
            return ("outside the base", url)
        path = os.path.join(SITE, url[len(BASE):])
    else:
        path = os.path.normpath(os.path.join(os.path.dirname(page), url))
    if url.endswith("/") or os.path.isdir(path):
        path = os.path.join(path, "index.html")
    return path


def main():
    missing = []
    for page in pages():
        text = open(page, encoding="utf-8").read()
        for url in re.findall(r'(?:href|src|poster)="([^"]+)"', text) + re.findall(
            r'import\("([^"]+)"\)', text
        ):
            t = target(page, url)
            if t is None:
                continue
            if isinstance(t, tuple) or not os.path.exists(t):
                missing.append(f"{os.path.relpath(page, SITE)}: {url}")
    if missing:
        print("Links that lead nowhere:\n  " + "\n  ".join(sorted(set(missing))))
        sys.exit(1)
    print("Every link resolves.")


main()
