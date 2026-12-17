#!/usr/bin/env python3 -I
"""Writes names_sw.json: one Star Wars in-game name per distinct Cold War
attachment name in cw_gunsmith.json (category -> {Cold War name: SW name}).

Rules: unique (case-insensitive), at most 22 characters, one word family per
role (suppressors are dampeners, magazines are power cells, barrels are
emitters, optics are scopes and sights). Cold War names never reach the game.

    python3 -I scripts/cw_gunsmith/build_names_sw.py [cw_gunsmith.json]

Standard library only.
"""
import json
import os
import re
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
DEFAULT_DATA = Path(os.environ.get("CW_GUNSMITH_JSON",
                                   Path.home() / "cw_gunsmith_data" / "cw_gunsmith.json"))
MAX_LEN = 22

OPTIC = {
    "Millstop Reflex": "Reflex sight", "Visiontech 2x": "Scope 2x",
    "Kobra Red Dot": "Red-dot sight", "Quickdot LED": "Quick-dot sight",
    "Axial Arms 3x": "Scope 3x", "Sillix Holoscout": "Holoscout",
    "Microflex LED": "Micro-dot sight", "Hawksmoor": "Holosight Mk II",
    "Royal & Kross 4x": "Scope 4x", "SUSAT Multizoom": "Variable scope 2-4x",
    "Diamondback Reflex": "Wide reflex sight", "Noch Sova Thermal": "Thermal scope Mk I",
    "Hangman RF": "Rangefinder sight", "AN/PVS-4 Thermal": "Thermal scope Mk II",
    "SnapPoint": "Snap sight", "Fastpoint Reflex": "Fast reflex sight",
    "Vulture Custom Zoom": "Raptor scope", "Iron Sight": "Iron sight",
    "Ultrazoom Custom": "Long-range scope", "Otero Mini Reflex": "Mini reflex sight",
}
# Calibre tags: the suffix of a muzzle device names its round, so it maps to a
# short blaster-class code, one per calibre.
CALIBRE = {"7.62": "R7", ".280": "R2", "5.56": "R5", "5.45": "R4", "5.66": "R6",
           "9": "P9", ".45 APC": "P4", ".308": "S3", ".50 BMG": "S5", "20": "S2",
           ".410 GA": "G4", "12 GA": "G12"}
MUZZLE = {
    "Suppressor": "Bolt dampener", "Agency Suppressor": "Bolt dampener Mk II",
    "GRU Suppressor": "Bolt dampener Mk III", "Sound Suppressor": "Sound dampener",
    "Wrapped Suppressor": "Wrapped dampener", "Silencer": "Dampener Type S",
    "Agency Silencer": "Dampener Type S II", "GRU Silencer": "Dampener Type S III",
    "Sound Moderator": "Pulse moderator",
    "Infantry Compensator": "Compensator Mk I", "Spetsnaz Compensator": "Compensator Mk II",
    "SOCOM Eliminator": "Muzzle eliminator", "KGB Eliminator": "Eliminator Mk II",
    "Burst Fire Repeater": "Burst repeater coil", "Full Auto Repeater": "Auto repeater coil",
    "Infantry Stabilizer": "Stabilizer", "Task Force Shroud": "Strike shroud",
    "Duckbill Choke": "Duckbill choke", "Infantry V-Choke": "V-choke",
    "SOCOM Blast Mitigator": "Blast mitigator", "Agency Choke": "Choke Mk II",
}
BODY = {
    "Steady Aim Laser": "Steady laser sight", "Mounted Flashlight": "Mounted lamp",
    "KGB Target Designator": "Target designator II", "SOF Target Designator": "Target designator",
    "GRU 5mw Laser Sight": "Laser sight 5mw II", "SWAT 5mw Laser Sight": "Laser sight 5mw",
    "Tiger Team Spotlight": "Spotlight", "Ember Sighting Point": "Ember aim point",
}
UNDERBARREL = {
    "Foregrip": "Vertical grip", "Infiltrator Grip": "Scout grip", "Patrol Grip": "Patrol grip",
    "Bruiser Grip": "Bruiser grip", "Spetsnaz Grip": "Trooper grip",
    "Spetsnaz Speedgrip": "Trooper speedgrip", "Field Agent Grip": "Agent grip",
    "SFOD Speedgrip": "Speedgrip", "Red Cell Foregrip": "Angled foregrip",
    "VDV Speedgrip": "Rapid speedgrip", "Front Grip": "Front grip",
    "Field Agent Foregrip": "Agent foregrip", "Bipod": "Bipod", "Patrol Bipod": "Patrol bipod",
    "SFOD Bipod": "Speed bipod",
}
HANDLE = {
    "Speed Tape": "Quick-draw tape", "Dropshot Wrap": "Steady wrap", "Field Tape": "Field tape",
    "Spetsnaz Field Grip": "Trooper field grip", "Serpent Wrap": "Serpent wrap",
    "GRU Elastic Wrap": "Elastic wrap II", "SASR Jungle Grip": "Jungle grip",
    "Airborne Elastic Wrap": "Elastic wrap", "Dropshot Handle": "Steady handle",
    "Airborne Pistol Wrap": "Pistol wrap", "Speed Grip": "Quick-draw grip",
    "Serpent Grip": "Serpent grip", "Airborne Lever Wrap": "Lever wrap",
}
STOCK = {
    "Tactical Stock": "Tactical stock", "Wire Stock": "Skeleton stock", "Duster Stock": "Padded stock",
    "No Stock": "No stock", "Spetsnaz PKM Stock": "Gunner stock", "KGB Skeletal Stock": "Skeleton stock II",
    "Marathon Stock": "Runner stock", "CQB Stock": "Close-quarters stock", "SAS Combat Stock": "Combat stock",
    "Raider Stock": "Raider stock", "Marathon Pad": "Runner pad", "CQB Pad": "Close-quarters pad",
    "Duster Pad": "Soft pad", "KGB Pad": "Rubber pad", "Spetsnaz Stock": "Trooper stock",
    "Buffer Tube": "Buffer tube", "Raider Pad": "Raider pad", "Collapsed Stock": "Collapsed stock",
    "Shotgun Stock": "Scatter stock", "Dual Wield": "Dual-wield kit",
}
BARREL_KIND = {
    "Cavalry Lancer": "Lancer", "Task Force": "Strike", "Extended": "Long", "Reinforced Heavy": "Heavy",
    "Ranger": "Scout", "Ultralight": "Light", "Takedown": "Modular", "Rifled": "Spiral",
    "Rapid Fire": "Rapid", "Match Grade": "Match", "VDV Reinforced": "Armored", "Liberator": "Rebel",
    "Hammer Forged": "Forged", "Strike Team": "Squad", "Titanium": "Steel", "Cut Down": "Short",
    "Combat Recon": "Recon", "Division": "Legion", "Tiger Team": "Hunter", "Chrome Lined": "Chrome",
    "Spetsnaz RPK Barrel": "Belt", "SOR Cut Down": "Compact", "Contour": "Tapered",
    "CMV Mil-Spec": "Mil-spec", "GRU Composite": "Plast", "Contour M2": "Taper II",
    "M03 Reinforced": "Braced", "Light Tactical": "Tac-light", "BR Compact": "Slim",
    "GRU Cut Down": "Short II", "Sigma Special": "Sigma", "Tac Ops": "Ops", "Tight Snub": "Snub",
}
MAG_SPECIAL = {
    "Taped Mags": "Twin-taped cells", "GRU Mag Clamp": "Cell clamp Mk II", "SAS Mag Clamp": "Cell clamp Mk I",
    "Jungle-Style Mag": "Twin-linked cells", "B-Ops Mini Clamp": "Compact cell clamp",
    "Explosive Flechettes": "Explosive bolt cells", "Fast Mag": "Quick cell",
    "Vandal Speed Loader": "Speed loader", "Fast Loader": "Fast loader",
    "AX Primer Short Mag": "Short primer cell", "Dragon's Breath": "Incendiary cells",
    "RK-7 30 Rnd Conversion": "Conversion cell 30", "Grav-F 45 Rnd Special": "Special cell 45",
}
# "<prefix> N Rnd <suffix>" -> format of the name; N is the round count.
MAG_PATTERNS = [
    (r"^(\d+) Rnd$", "Power cell {n}"),
    (r"^(\d+) Rnd Speed Mag$", "Quick cell {n}"),
    (r"^(\d+) Rnd Drum$", "Cell drum {n}"),
    (r"^(\d+) Rnd Tube$", "Scatter tube {n}"),
    (r"^STANAG (\d+) Rnd$", "Standard cell {n}"),
    (r"^STANAG (\d+) Rnd Drum$", "Standard drum {n}"),
    (r"^STANAG (\d+) Rnd Tube$", "Standard tube {n}"),
    (r"^Salvo (\d+) Rnd Fast Mag$", "Salvo cell {n}"),
    (r"^Spetsnaz (\d+) Rnd$", "Heavy cell {n}"),
    (r"^Spetsnaz (\d+) Rnd Drum$", "Heavy drum {n}"),
    (r"^VDV (\d+) Rnd Fast Mag$", "Rapid cell {n}"),
    (r"^Bakelite (\d+) Rnd$", "Plasteel cell {n}"),
]


def muzzle(name):
    if name in MUZZLE:
        return MUZZLE[name]
    for cw, word in (("Muzzle Brake", "Recoil brake"), ("Flash Guard", "Flash guard"),
                     ("Flash Hider", "Flash hider"), ("Stabilizer", "Stabilizer"),
                     ("Flash Cone", "Flash cone")):
        if name.startswith(cw + " ") and name[len(cw) + 1:] in CALIBRE:
            return f"{word} {CALIBRE[name[len(cw) + 1:]]}"
    return None


def barrel(name):
    m = re.match(r'^([\d.]+)"\s*(.*)$', name)
    if m and m.group(2) in BARREL_KIND:
        return f'{BARREL_KIND[m.group(2)]} emitter {m.group(1)}"'
    return None


def magazine(name):
    if name in MAG_SPECIAL:
        return MAG_SPECIAL[name]
    for pat, fmt in MAG_PATTERNS:
        m = re.match(pat, name)
        if m:
            return fmt.format(n=m.group(1))
    return None


def sw_name(cat, name):
    table = {"optic": OPTIC, "body": BODY, "underbarrel": UNDERBARREL,
             "handle": HANDLE, "stock": STOCK}.get(cat)
    if table is not None:
        return table.get(name)
    return {"muzzle": muzzle, "barrel": barrel, "magazine": magazine}[cat](name)


def main():
    path = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT_DATA
    data = json.loads(path.read_text(encoding="utf-8"))
    out, problems, seen = {}, [], {}
    for gun in data.values():
        for cat, rows in gun["attachments"].items():
            for a in rows:
                n = sw_name(cat, a["name"])
                if n is None:
                    problems.append(f"no name for {cat}: {a['name']!r}")
                    continue
                if len(n) > MAX_LEN:
                    problems.append(f"too long ({len(n)}): {n!r} <- {a['name']!r}")
                key = n.lower()
                if key in seen and seen[key] != (cat, a["name"]):
                    problems.append(f"duplicate {n!r}: {seen[key]} and {(cat, a['name'])}")
                seen[key] = (cat, a["name"])
                out.setdefault(cat, {})[a["name"]] = n
    if problems:
        print("\n".join(sorted(set(problems))), file=sys.stderr)
        sys.exit(1)
    out = {c: dict(sorted(out[c].items())) for c in sorted(out)}
    (HERE / "names_sw.json").write_text(
        json.dumps(out, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")
    print(f"{sum(len(v) for v in out.values())} names")


if __name__ == "__main__":
    main()
