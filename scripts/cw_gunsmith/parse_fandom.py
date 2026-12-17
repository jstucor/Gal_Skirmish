#!/usr/bin/env python3
"""Turn the raw Call of Duty Fandom wikitext from fetch_fandom.py into one
file, cw_gunsmith.json, for docs/cw-gunsmith.md:

    python3 scripts/cw_gunsmith/parse_fandom.py [DATA_DIR]

DATA_DIR defaults to ~/cw_gunsmith_data (it holds raw/ and index.json) and
receives cw_gunsmith.json. Keep the output out of Git. The wiki's text is
CC BY-SA; credit the wiki where its numbers are used.

Output:
    { "<weapon>": {
        "base": { fire, magazine, startammo, maxammo, damage, mult, rof,
                  reload, range, recoil (cleaned text, when the wiki has
                  them), plus rof_rpm and damage_bands as numbers },
        "attachments": { "optic": [ {name, unlock, effects}, ... ],
                         "muzzle": [...], "barrel": [...], "body": [...],
                         "underbarrel": [...], "magazine": [...],
                         "handle": [...], "stock": [...] } } }

Effects are {stat: value}: "+7" / "-22" for percentages, "+1" / "-1" when
the wiki names a stat with no number. Multiplayer values only (the Zombies
column is ignored). The wiki has no per-weapon table for optics, so optic
names come from each weapon page's attachment list, with unlock null and no
effects. Which attachments a gun has comes from its weapon page; unlock levels and
effects come from the attachment pages. Nothing is guessed. Run with --report for coverage counts and anything unparsed.

Standard library only.
"""

import json
import pathlib
import re
import sys
from collections import defaultdict

CATEGORIES = ["optic", "muzzle", "barrel", "body", "underbarrel",
              "magazine", "handle", "stock"]
BASE_FIELDS = ["fire", "magazine", "startammo", "maxammo", "damage", "mult",
               "rof", "reload", "range", "recoil"]

# Wiki page title -> the Cold War gun's in-game name, where they differ.
WEAPON_NAMES = {
    "FFAR": "FFAR 1", "Galil": "Grav", "Type 95": "QBZ-83",
    "Bizon": "Bullfrog", "Kiparis": "OTs 9", "PPSh-41": "PPSh-41",
    "APS Underwater Rifle": "UGR", "AUG (rifle)": "AUG", "M14": "DMR 14",
    "Ameli": "MG 82", "Barrett .50cal": "M82", "L96A1": "LW3 - Tundra",
    "R700": "Pelington 703", "Ithaca Model 37": "Hauer 77",
    "SPAS-12": "Gallo SA12", "Striker": "Streetsweeper",
    "M1911/Black Ops": "1911", "M93 Raffica": "Diamatti",
    "Magnum (Cold War)": "Magnum", "PM63": "AMP63", "Thumper (weapon)": "M79",
    "Crossbow": "R1 Shadowhunter",
}
SKIP_TITLES = {"M16A1", "User:Prof. Sugarcube/Sandbox2"}  # not MP guns


def safe(title):  # same as fetch_fandom.safe
    return "".join(c if c.isalnum() or c in "-_. " else "_" for c in title).strip()


def clean(s):
    s = re.sub(r"<br\s*/?>", "; ", s)
    s = re.sub(r"<[^>]+>", "", s)
    s = re.sub(r"\{\{[^{}]*\}\}", "", s)
    s = re.sub(r"\[\[(?:[^\]|]*\|)?([^\]]*)\]\]", r"\1", s)
    s = s.replace("'''", "").replace("''", "").replace("&nbsp;", " ")
    return re.sub(r"\s+", " ", s).strip(" ;")


def link_name(s):
    """Display text of the first [[wikilink]] in s, else cleaned text."""
    m = re.search(r"\[\[([^\]]*)\]\]", s)
    return clean(m.group(1).split("|")[-1]) if m else clean(s)


def sections(text):
    """Level-2 sections as (heading, body)."""
    parts = re.split(r"(?m)^(?===[^=])", text)
    out = []
    for p in parts:
        m = re.match(r"==\s*([^=\n]*?)\s*==", p)
        out.append((m.group(1) if m else "", p))
    return out


def cold_war_text(text, raw=None, title=""):
    """The Cold War part of a page, with {{/CoD17 ...}} subpages inlined.
    Pages about Cold War only have no game headings: use the whole page."""
    secs = sections(text)
    cw = [b for h, b in secs if "Black Ops Cold War" in h]
    if not cw and not any(h.startswith("Call of Duty") for h, _ in secs):
        cw = [text]
    body = "\n".join(cw)
    if raw is not None:
        def inline(m):
            f = raw / (safe(title + "/" + m.group(1)) + ".wiki")
            if not f.exists():  # reached through a redirect ("Extended Mag")
                f = next(iter(sorted(raw.glob(safe(title) + "*_" + m.group(1) + ".wiki"))), f)
            return f.read_text(encoding="utf-8") if f.exists() else m.group(0)
        body = re.sub(r"\{\{/(CoD17[^}|]*)\}\}", inline, body)
    return body


def infobox(text, kind):
    m = re.search(r"\{\{\s*Infobox/" + kind + r"\d*\s*\n(.*?)\n\}\}", text, re.S | re.I)
    return dict(re.findall(r"(?m)^\|\s*(\w+)[ \t]*=[ \t]*(.*)$", m.group(1))) if m else {}


def tables(text):
    """Yield each wikitable as (headers, rows of cell strings)."""
    for tb in re.findall(r"(?s)\{\|.*?\n\|\}", text):
        headers, rows, cur = [], [], None
        for line in tb.split("\n")[1:-1]:
            if line.startswith("!"):
                for h in line[1:].split("!!"):
                    headers.append(clean(h.split("|")[-1]))
            elif line.startswith("|-"):
                cur = []
                rows.append(cur)
            elif line.startswith("|") and cur is not None:
                cur += [c.strip() for c in line[1:].split("||")]
            elif cur:  # continuation of the previous cell
                cur[-1] += " " + line.strip()
        yield headers, [r for r in rows if r]


# The wiki spells a few stats two ways; keep one.
STAT_ALIASES = {"aim_down_sights_time": "aim_down_sight_time",
                "rate_of_fire": "fire_rate",
                "shooting_movement_speed": "shooting_move_speed"}


def parse_effects(cell):
    """'<span>+ 7%</span> Vertical Recoil Control<br/>...' -> {stat: '+7'}"""
    out = {}
    for part in re.split(r"<br\s*/?>", cell):
        m = re.match(r"([+\-−–])\s*(?:([\d.,]+)\s*%)?\s*(.*)", clean(part))
        if not m or not m.group(3):
            continue
        stat = re.sub(r"\W+", "_", m.group(3).lower()).strip("_")
        out[STAT_ALIASES.get(stat, stat)] = ("-" if m.group(1) in "-−–" else "+") + (
            m.group(2) or "1").replace(",", "")
    return out


def unlock_level(cell):
    m = re.search(r"Level\s*(\d+)", cell)
    return int(m.group(1)) if m else None


def key(name):
    """Spelling-proof match key: 'OTs-9' == 'OTs 9', 'AK-74U' == 'AK-74u'."""
    return re.sub(r"[^a-z0-9]", "", WEAPON_NAMES.get(name, name).lower())


def attachment_rows(title, text, raw, problems):
    """Every Cold War table row on an attachment page:
    {weapon key: [(row name, unlock, effects)]}."""
    body = cold_war_text(text, raw, title)
    base = clean(infobox(body, "attachment").get("name", "")) or re.sub(r" \(.*\)$", "", title)
    out = defaultdict(list)
    for headers, rows in tables(body):
        if "Weapon" not in headers:
            continue
        col = {h: i for i, h in enumerate(headers)}
        stats = col.get("Stats", col.get("Multiplayer Stats"))
        if stats is None:
            problems.append(f"{title}: table without Stats column {headers}")
            continue
        for r in rows:
            if len(r) <= stats:
                problems.append(f"{title}: short row {r[:2]}")
                continue
            name = clean(r[col["Attachment Name"]]) if "Attachment Name" in col else base
            if "Length" in col:
                name = f"{clean(r[col['Length']])} {name}"
            out[key(link_name(r[col["Weapon"]]))].append(
                (name, unlock_level(r[col["Unlock Level"]]), parse_effects(r[stats])))
    return out


def list_item(line):
    """'*[[Target#x|Shown]]' -> ('Shown', 'Target')."""
    m = re.search(r"\[\[([^\]]*)\]\]", line)
    target, _, shown = m.group(1).partition("|")
    return clean(shown or target), target.split("#")[0].replace("_", " ").strip()


def weapon_attachment_links(body):
    """{category: [(shown name, page title)]} from a weapon page's Cold War
    part. Lists sit under a category heading (===Muzzle===) or a Tabber tab
    (a line holding just |Muzzle)."""
    lists = defaultdict(list)
    cat = None
    for line in body.split("\n"):
        m = re.match(r"^=+\s*(\w+)\s*=+\s*$|^\|(\w+)\s*$", line)
        if m:
            cat = (m.group(1) or m.group(2)).lower()
        elif cat in CATEGORIES and re.match(r"^\*\s*\[\[", line):
            lists[cat].append(list_item(line))
        elif line.startswith("==") and not m:
            cat = None
    return lists


def parse_weapon_base(body):
    info = infobox(body, "Weapon")
    base = {k: clean(info[k]) for k in BASE_FIELDS if clean(info.get(k, ""))}
    if re.search(r"\d+", base.get("rof", "")):
        base["rof_rpm"] = int(re.search(r"\d+", base["rof"]).group())
    bands = [int(x) for x in re.findall(r"\d+", clean(info.get("damage", "").split("(")[0]))]
    if bands:
        base["damage_bands"] = bands
    return base


def main():
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    data = pathlib.Path(args[0] if args else pathlib.Path.home() / "cw_gunsmith_data")
    raw = data / "raw"
    index = json.loads((data / "index.json").read_text(encoding="utf-8"))
    problems, cache, guns = [], {}, {}

    def rows_of(target):
        if target not in cache:
            f = raw / (safe(target) + ".wiki")
            cache[target] = (attachment_rows(target, f.read_text(encoding="utf-8"), raw, problems)
                             if f.exists() else None)
        return cache[target]

    for e in index:
        if e["kind"] != "weapon" or e["title"] in SKIP_TITLES:
            continue
        gun = WEAPON_NAMES.get(e["title"], e["title"])
        body = cold_war_text((data / e["file"]).read_text(encoding="utf-8"))
        atts = {c: [] for c in CATEGORIES}
        for cat, items in weapon_attachment_links(body).items():
            for shown, target in items:
                rows = rows_of(target)
                if rows is None:
                    problems.append(f"{gun}: no page for {target!r} ({cat})")
                    rows = {}
                mine = rows.get(key(gun), [])
                pick = [r for r in mine if key(r[0]) == key(shown)] or mine
                if len(pick) > 1:
                    problems.append(f"{gun}: {len(pick)} rows for {shown!r} on {target!r}")
                if pick:
                    _, unlock, effects = pick[0]
                else:
                    unlock, effects = None, {}
                    if cat != "optic":  # optic pages carry no tables
                        problems.append(f"{gun}: no table row for {shown!r} on {target!r}")
                atts[cat].append({"name": shown, "unlock": unlock, "effects": effects})
        guns[gun] = {"base": parse_weapon_base(body), "attachments": atts}

    extra_stats = {}
    if (data / "extra").is_dir():  # non-wiki sources, see merge_extra.py
        sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
        import merge_extra
        extra_stats = merge_extra.merge(guns, data, raw, cold_war_text, problems)

    out = data / "cw_gunsmith.json"
    out.write_text(json.dumps(guns, indent=1, ensure_ascii=False), encoding="utf-8")
    print(f"{len(guns)} weapons -> {out}")
    if "--report" in sys.argv:
        for gun, g in sorted(guns.items()):
            counts = " ".join(f"{c[:3]}={len(g['attachments'][c])}" for c in CATEGORIES)
            print(f"{gun:22} {sum(len(v) for v in g['attachments'].values()):3} {counts} base={'y' if g['base'] else 'n'}")
        print("merged from other sources:", dict(extra_stats))
        print("\n".join(problems))


if __name__ == "__main__":
    main()
