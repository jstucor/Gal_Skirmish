#!/usr/bin/env python3
"""Download the non-wiki sources for docs/cw-gunsmith.md, as raw files:

    python3 scripts/cw_gunsmith/fetch_extra.py [DATA_DIR]

Saves under DATA_DIR/extra/ (default ~/cw_gunsmith_data; keep it out of Git):
  sheet_stats.csv, sheet_patches.csv  XclusiveAce's stats sheet (Google Sheet
                                      linked from MP1st), CSV export
  mp1st.html, games_guides.html       the two pages that copy the sheet
  gw_weapons.html, gw_attachments.html, gw_<id>.html
                                      GameWith: all weapons, the attachment
                                      list, and one page per weapon
Skipped on purpose: tracker.gg and truegamedata.com answer automated
requests with 403, so they are not retried.

Standard library only. One request at a time, 1 s apart, generic UA.
"""
import pathlib
import re
import sys
import time
import urllib.request

UA = "gal-skirmish-cw-gunsmith/0.1 (personal mod research)"
PAUSE_S = 1.0
SHEET = "1YUU44esm-F1fTc8E265qZzg8RZmvnXTB7vcPIpHwwg0"
PAGES = {
    "mp1st.html": "https://mp1st.com/news/complete-black-ops-cold-war-weapon-stats",
    "games_guides.html": "https://games-guides.com/all-guide-list/black-ops-cold-war-all-weapon-stats-in-detail/",
    "sheet_stats.csv": f"https://docs.google.com/spreadsheets/d/{SHEET}/export?format=csv",
    "sheet_patches.csv": f"https://docs.google.com/spreadsheets/d/{SHEET}/export?format=csv&gid=290888685",
    "gw_weapons.html": "https://gamewith.net/cod-coldwar/article/show/21943",
    "gw_attachments.html": "https://gamewith.net/cod-coldwar/article/show/24103",
}
GW = "https://gamewith.net/cod-coldwar/article/show/"


def get(url):
    req = urllib.request.Request(url, headers={"User-Agent": UA})
    with urllib.request.urlopen(req, timeout=60) as r:
        data = r.read()
    time.sleep(PAUSE_S)
    return data


def gw_weapon_ids(html):
    """{weapon name: article id} from the 'All Weapons' tables."""
    out = {}
    for row in re.findall(r"<tr>\s*<td>(.*?)</td>", html, re.S):
        m = re.search(r"<a href='[^']*article/show/(\d+)'[^>]*>(.*?)</a>", row, re.S)
        if m and "<img" in m.group(2):
            name = re.sub(r"<[^>]+>", "", re.sub(r"(?s)<noscript>.*?</noscript>", "", m.group(2))).strip()
            out.setdefault(name, m.group(1))
    return out


def main():
    base = pathlib.Path(sys.argv[1] if len(sys.argv) > 1 else pathlib.Path.home() / "cw_gunsmith_data")
    out = base / "extra"
    out.mkdir(parents=True, exist_ok=True)
    for name, url in PAGES.items():
        try:
            (out / name).write_bytes(get(url))
            print("ok  ", name)
        except Exception as e:  # blocked or down: report, move on
            print("FAIL", name, e)
    wp = out / "gw_weapons.html"
    if wp.exists():
        for name, i in gw_weapon_ids(wp.read_text(encoding="utf-8", errors="ignore")).items():
            f = out / f"gw_{i}.html"
            if f.exists():
                continue
            try:
                f.write_bytes(get(GW + i))
                print("ok  ", f.name, name)
            except Exception as e:
                print("FAIL", f.name, name, e)


if __name__ == "__main__":
    main()
