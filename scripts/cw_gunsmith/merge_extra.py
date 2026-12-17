"""Merge the non-wiki sources (fetch_extra.py's DATA_DIR/extra/) into the
guns dict that parse_fandom.py builds. Called from parse_fandom.main.

Rules: the wiki wins when it has a value; a value from another source is
added only where the wiki has none, and its source is recorded:
  base["base_sources"]: {stat: "sheet:<row> (patched to 2021-08-12)"}
  attachment["sources"]: {field: "fandom:<page>" | "gamewith:<id> (launch_era)"}
GameWith dates from Season 1 (Dec 2020): flagged "launch_era". The stats
sheet's patch log runs to 2021-08-12 (Season 4 Reloaded/5 era), so its rows
carry "(patched to 2021-08-12)"; Season 5-6 changes after that are unchecked. Nothing is invented: a value no source has
stays absent/null and --report lists it.

Standard library only.
"""
import csv
import difflib
import re
from collections import defaultdict

CATEGORIES = ["optic", "muzzle", "barrel", "body", "underbarrel",
              "magazine", "handle", "stock"]

# Sheet row name -> our weapon name, where nk() of the row name is not enough.
SHEET_NAMES = {"groza": "Groza", "ppsh": "PPSh-41", "nailgunspecial": "Nail Gun",
               "tec9fullauto": "TEC-9"}
GW_PAGES = {  # GameWith article id -> weapon (ids from its All Weapons page)
    "21938": "XM4", "22111": "AK-47", "21939": "Krig 6", "22397": "QBZ-83",
    "23226": "FFAR 1", "23090": "Groza", "22042": "MP5", "22112": "Milano 821",
    "22113": "AK-74u", "22398": "KSP 45", "23225": "Bullfrog", "23490": "MAC-10",
    "22116": "Type 63", "22115": "M16", "23224": "AUG", "23223": "DMR 14",
    "22121": "Stoner 63", "22117": "RPD", "23222": "M60", "22122": "Pelington 703",
    "22120": "LW3 - Tundra", "23221": "M82", "22123": "1911", "22124": "Diamatti",
    "22399": "Magnum", "22125": "Hauer 77", "22127": "Gallo SA12",
    "23798": "Streetsweeper", "22129": "Cigma 2", "22400": "RPG-7",
}


def nk(s):
    return re.sub(r"[^a-z0-9]", "", s.lower())


def num(s):
    s = s.strip()
    try:
        return float(s) if "." in s else int(s)
    except ValueError:
        return None


def optic_zoom(raw, cold_war_text):
    """{nk(name): ([zoom...], page title)} from each optic page's Cold War
    in-game description ('...1.75x magnification...', 'variable 2.0x-4.0x')."""
    out = {}
    for f in sorted(raw.glob("*.wiki")):
        body = cold_war_text(f.read_text(encoding="utf-8"), raw, f.stem)
        m = re.search(r"\|\s*name\s*=\s*([^\n|]+)", body)
        if not m or not re.search(r"\|\s*type\s*=\s*Optic", body):
            continue
        q = re.search(r"(?is)\{\{\s*quote\s*\|(.*?)\|\s*(?:\[\[)?(?:Gunsmith|In-game)", body)
        desc = q.group(1) if q else ""
        z = re.search(r"(\d(?:\.\d+)?)x\s*-\s*(\d(?:\.\d+)?)x", desc)
        zooms = [float(z.group(1)), float(z.group(2))] if z else [
            float(x) for x in re.findall(r"(\d(?:\.\d+)?)x", desc)[:1]]
        if zooms:
            out[nk(m.group(1).strip())] = (zooms, f.stem)
    return out


def gw_attachments(html):
    """{category: [(name, unlock, effects text)]} from the first (Cold War)
    set of tables on a GameWith weapon page."""
    t = re.sub(r"(?s)<(script|style|noscript).*?</\1>", "", html)
    t = re.sub(r"</(tr|p|li|h\d|div|td|th)>", "\n", t)
    t = re.sub(r"<[^>]+>", " ", t)
    t = re.sub(r"[ \t]+", " ", t)
    lines = [l.strip() for l in t.split("\n") if l.strip()]
    out, cat, seen = defaultdict(list), None, set()
    start = next((i for i, l in enumerate(lines) if "Compatible Attachments" in l and "(" in l), 0)
    for i in range(start, len(lines)):
        l = lines[i]
        if l.lower() in CATEGORIES and i + 1 < len(lines) and lines[i + 1] == "Attachment":
            cat = l.lower()
            if cat in seen:
                break  # the Warzone copy begins: stop
            seen.add(cat)
        elif cat and l.startswith("【Effects】"):
            m = re.match(r"【Effects】(.*?)【Unlock Requirements】\s*(?:Level\s*(\d+))?", l)
            if m:
                out[cat].append((lines[i - 1].strip(), int(m.group(2)) if m.group(2) else None,
                                 m.group(1).strip()))
    return out


EFFECT_ALIASES = {"muzzle_velocity": "bullet_velocity",
                  "aim_down_sights_time": "aim_down_sight_time",
                  "aiming_walking_movement_speed": "aim_walking_movement_speed",
                  "aiming_move_speed": "aim_walking_movement_speed"}


def gw_effects(text):
    """'+ 12% Vertical Recoil Control - 8% Horizontal...' -> {stat: '+12'}"""
    out = {}
    for sign, n, stat in re.findall(
            r"([+\-])\s*(\d+(?:\.\d+)?)\s*%\s*([A-Za-z' ()]+?)(?=\s*[+\-]\s*\d|$)", text):
        s = re.sub(r"\W+", "_", stat.lower()).strip("_")
        out[EFFECT_ALIASES.get(s, s)] = sign + n
    return out


def strip_len(name):
    return nk(re.sub(r'^[\d.]+"?\s*', "", name))


def pair_rows(mine, rows):
    """Pair each GameWith row with at most one wiki row: same name, then same
    name minus barrel length, then (among the wiki rows still unpaired) the
    same unlock level or a close spelling. Returns [(gw row, wiki row|None)]."""
    free = list(mine)
    out = []

    def take(row, test):
        hit = [a for a in free if test(a)]
        if len(hit) == 1:
            free.remove(hit[0])
            return hit[0]
    left = []
    for row in rows:
        a = take(row, lambda a: nk(a["name"]) == nk(row[0])) or \
            take(row, lambda a: strip_len(a["name"]) == strip_len(row[0]))
        (out.append((row, a)) if a else left.append(row))
    for r in left:
        a = take(r, lambda a: a["unlock"] is not None and a["unlock"] == r[1]) or \
            take(r, lambda a: difflib.SequenceMatcher(None, nk(a["name"]), nk(r[0])).ratio() > 0.75)
        out.append((r, a))
    return out


def merge_gamewith(guns, extra, problems, stats):
    for gid, gun in GW_PAGES.items():
        f = extra / f"gw_{gid}.html"
        if gun not in guns or not f.exists():
            continue
        src = f"gamewith:{gid} (launch_era)"
        gw = gw_attachments(f.read_text(encoding="utf-8", errors="ignore"))
        for cat in CATEGORIES:
            mine = guns[gun]["attachments"][cat]
            for (name, unlock, eff), a in pair_rows(mine, gw.get(cat, [])):
                if a is None:  # a row the wiki's weapon page lacks
                    if len(mine) >= len(gw[cat]):
                        problems.append(f"{gun}: GameWith {cat} {name!r} unmatched (category full)")
                        continue
                    mine.append({"name": name, "unlock": unlock, "effects": gw_effects(eff),
                                 "sources": {"row": src}})
                    stats["rows_added"] += 1
                    continue
                srcs = a.setdefault("sources", {})
                if a["unlock"] is None and unlock is not None:
                    a["unlock"], srcs["unlock"] = unlock, src
                    stats["unlocks_filled"] += 1
                if not a["effects"] and eff:
                    a["effects"], srcs["effects"] = gw_effects(eff), src
                    stats["effects_filled"] += 1
                if not srcs:
                    del a["sources"]


# our key -> the wiki base field that already covers the same concept
BASE_CONCEPT = {"damage_bands": "damage_bands", "rof_rpm": "rof_rpm",
                "magazine_size": "magazine", "start_ammo": "startammo",
                "headshot_mult": "mult", "reload_in_game_s": "reload",
                "reload_add_s": "reload"}


def merge_sheet(guns, extra, problems, stats):
    f = extra / "sheet_stats.csv"
    if not f.exists():
        return {}
    sheet = {}
    for r in list(csv.reader(f.open(encoding="utf-8")))[2:]:
        if len(r) < 33 or not r[0].strip() or r[0].strip() == "Averages" or not r[1].strip():
            continue
        name = r[0].strip()
        gun = SHEET_NAMES.get(nk(name)) or next((g for g in guns if nk(g) == nk(name)), None)
        if gun is None:
            problems.append(f"sheet row {name!r}: no matching weapon")
            continue
        v = {
            "damage": {k: num(r[i]) for k, i in zip(("max", "mid1", "mid2", "mid3", "min"), range(1, 6))},
            "damage_bands": [x for x in (num(r[i]) for i in range(1, 6)) if x is not None],
            "range_m": {k: num(r[i]) for k, i in zip(("r2", "r3", "r4", "r5"), range(11, 15))},
            "rof_rpm": num(r[15]), "bullet_velocity_ms": num(r[16]),
            "magazine_size": num(r[22]), "start_ammo": num(r[23]),
            "move_speed_mph": num(r[24]), "ads_move_speed_mph": num(r[25]),
            "ads_time_ms": num(r[26]), "sprint_to_fire_ms": num(r[27]),
            "reload_in_game_s": num(r[28]), "reload_add_s": num(r[29]),
            "hipfire_mils": num(r[30]), "headshot_mult": num(r[31]),
        }
        sheet[gun] = v
        base = guns[gun]["base"]
        srcs = base.setdefault("base_sources", {})
        for k, val in v.items():
            if val in (None, [], {}) or (isinstance(val, dict) and all(x is None for x in val.values())):
                continue
            if k in base or BASE_CONCEPT.get(k) in base:
                continue  # the wiki wins
            base[k] = val
            srcs[k] = f"sheet:{name} (patched to 2021-08-12)"
            stats["base_filled"] += 1
    return sheet


def merge(guns, data, raw, cold_war_text, problems):
    extra = data / "extra"
    stats = defaultdict(int)
    if not extra.is_dir():
        return stats
    merge_gamewith(guns, extra, problems, stats)  # also gives optic unlocks
    zooms = optic_zoom(raw, cold_war_text)
    for g in guns.values():
        for a in g["attachments"]["optic"]:
            z = zooms.get(nk(a["name"]))
            if z:
                a["zoom"] = z[0] if len(z[0]) > 1 else z[0][0]
                a.setdefault("sources", {})["zoom"] = f"fandom:{z[1]} (in-game description)"
                stats["zoom_filled"] += 1
    sheet = merge_sheet(guns, extra, problems, stats)
    for gun, s in sheet.items():
        b = guns[gun]["base"]
        if b.get("rof_rpm") and s.get("rof_rpm") and b["rof_rpm"] != s["rof_rpm"]:
            problems.append(f"CONFLICT {gun}: rpm wiki {b['rof_rpm']} vs sheet {s['rof_rpm']}")
        if b.get("damage_bands") and s["damage_bands"] and b["damage_bands"][:1] != s["damage_bands"][:1]:
            problems.append(f"CONFLICT {gun}: damage wiki {b['damage_bands']} vs sheet {s['damage_bands']}")
    return stats
