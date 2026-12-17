#!/usr/bin/env python3
"""Download Black Ops Cold War weapon and attachment pages from the Call of
Duty Fandom wiki, as raw wikitext, for docs/cw-gunsmith.md.

Run it on a machine that can reach callofduty.fandom.com:

    python3 scripts/cw_gunsmith/fetch_fandom.py [OUT_DIR]

OUT_DIR defaults to ~/cw_gunsmith_data. It is reference data for tuning:
keep it out of Git (AGENTS.md: no game data in the repo). The wiki's text
is CC BY-SA; credit the wiki where its numbers are used.

What it does:
1. Lists the Cold War attachment and weapon categories the wiki has
   (so you can check the names below are right).
2. Downloads every page in ATTACHMENT_CATEGORIES and WEAPON_CATEGORIES as
   raw wikitext to OUT_DIR/raw/<title>.wiki, plus attachments the weapon pages list that the
   category lacks, plus any transcluded
   {{/CoD17 ...}} table subpages those attachment pages use.
3. Writes OUT_DIR/index.json: every title fetched and its category.

Parsing the wikitext into per-weapon tables is the next step
(parse_fandom.py, to write once you've looked at a few raw files: the Cold
War section of each attachment page is a table of weapon, unlock level,
multiplayer stats, Zombies stats).

Standard library only. Polite: one request at a time with a short pause.
"""

import json
import pathlib
import re
import sys
import time
import urllib.parse
import urllib.request

from parse_fandom import cold_war_text, weapon_attachment_links

API = "https://callofduty.fandom.com/api.php"
UA = "gal-skirmish-cw-gunsmith/0.1 (personal mod research)"
PAUSE_S = 0.5

# Check these against step 1's printout and fix them if the wiki names
# them differently.
ATTACHMENT_CATEGORIES = [
    "Category:Call of Duty: Black Ops Cold War Attachments",
]
WEAPON_CATEGORIES = [  # the plain "...Weapons" category is empty; weapons sit by class
    "Category:Call of Duty: Black Ops Cold War " + c for c in (
        "Assault Rifles", "Submachine Guns", "Tactical Rifles",
        "Light Machine Guns", "Sniper Rifles", "Shotguns",
        "Handguns", "Launchers", "Specials")
]


def api(**params):
    params.setdefault("format", "json")
    url = API + "?" + urllib.parse.urlencode(params)
    req = urllib.request.Request(url, headers={"User-Agent": UA})
    with urllib.request.urlopen(req, timeout=30) as r:
        data = json.load(r)
    time.sleep(PAUSE_S)
    return data


def cold_war_categories():
    out, cont = [], {}
    while True:
        d = api(action="query", list="allcategories",
                acprefix="Call of Duty: Black Ops Cold War", aclimit="500", **cont)
        out += [c["*"] for c in d["query"]["allcategories"]]
        if "continue" not in d:
            return out
        cont = d["continue"]


def members(category):
    out, cont = [], {}
    while True:
        d = api(action="query", list="categorymembers", cmtitle=category,
                cmlimit="500", cmtype="page", **cont)
        out += [m["title"] for m in d["query"]["categorymembers"]]
        if "continue" not in d:
            return out
        cont = d["continue"]


def wikitext(title):
    d = api(action="parse", page=title, prop="wikitext", redirects="1")
    if "error" in d:
        raise RuntimeError(d["error"].get("info", "parse error"))
    return d["parse"]["wikitext"]["*"]


def safe(title):
    return "".join(c if c.isalnum() or c in "-_. " else "_" for c in title).strip()


def fetch_linked(out, raw, index):
    """Attachments a weapon page lists but the category doesn't hold (e.g.
    Suppressor, Wire Stock, redirects). Saved as raw/<link target>.wiki."""
    for e in [e for e in index if e["kind"] == "weapon"]:
        body = cold_war_text((out / e["file"]).read_text(encoding="utf-8"))
        for items in weapon_attachment_links(body).values():
            for _, target in items:
                path = raw / (safe(target) + ".wiki")
                if not path.exists():
                    try:
                        path.write_text(wikitext(target), encoding="utf-8")
                        print(f"  linked: {target}")
                    except Exception as ex:
                        print(f"  failed: {target}: {ex}")
                        continue
                if not any(i["title"] == target for i in index):
                    index.append({"title": target, "kind": "attachment",
                                  "category": "linked", "file": str(path.relative_to(out))})


def fetch_subpages(raw, titles):
    """Some attachment pages keep their Cold War table in a transcluded
    subpage ({{/CoD17 Table}}). Fetch those as raw/<title>_<sub>.wiki."""
    for t in titles:
        text = (raw / (safe(t) + ".wiki")).read_text(encoding="utf-8")
        for sub in re.findall(r"\{\{/(CoD17[^}|]*)\}\}", text):
            path = raw / (safe(t + "/" + sub) + ".wiki")
            if not path.exists():
                try:
                    path.write_text(wikitext(t + "/" + sub), encoding="utf-8")
                    print(f"  subpage: {t}/{sub}")
                except RuntimeError:  # a redirect page: its target has the table
                    print(f"  no subpage for {t}/{sub}")


def main():
    out = pathlib.Path(sys.argv[1] if len(sys.argv) > 1 else
                       pathlib.Path.home() / "cw_gunsmith_data")
    raw = out / "raw"
    raw.mkdir(parents=True, exist_ok=True)

    print("Cold War categories on the wiki:")
    for c in cold_war_categories():
        print("  Category:" + c)

    index = []
    for kind, cats in (("attachment", ATTACHMENT_CATEGORIES),
                       ("weapon", WEAPON_CATEGORIES)):
        for cat in cats:
            titles = members(cat)
            print(f"{cat}: {len(titles)} pages")
            for t in titles:
                path = raw / (safe(t) + ".wiki")
                if not path.exists():
                    try:
                        path.write_text(wikitext(t), encoding="utf-8")
                    except Exception as e:  # keep going; report at the end
                        print(f"  failed: {t}: {e}")
                        continue
                index.append({"title": t, "kind": kind, "category": cat,
                              "file": str(path.relative_to(out))})
    fetch_linked(out, raw, index)
    fetch_subpages(raw, [e["title"] for e in index if e["kind"] == "attachment"])
    (out / "index.json").write_text(json.dumps(index, indent=1), encoding="utf-8")
    print(f"{len(index)} pages in {out}")


if __name__ == "__main__":
    main()
