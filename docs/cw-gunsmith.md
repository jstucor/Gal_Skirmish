# Cold War gunsmith: every attachment, exact numbers

Goal (Jacob, 2026-12-17): each blaster in [weapon-map.md](weapon-map.md)
gets exactly the attachment options its Cold War gun had, with the same
numbers, so it looks and feels the same as in Call of Duty.

This doc says where the exact data is, how to pull it, what one gun's full
gunsmith looks like, and which Cold War stats OpenBF's weapon sim still
needs to express. The data itself is pulled on Jacob's laptop (the cloud
session that wrote this couldn't reach the wiki).

## Sources

Use the **final-patch multiplayer** values. Attachment numbers changed
during Cold War's life: for example, Season 5 cut the Agency Suppressor's
bullet velocity penalty from −30% to −15%, and raised the Infantry
Compensator's vertical recoil control from +12% to +15%. Launch-era guides
are wrong for those.

| Source | What it has | Use it for |
|---|---|---|
| [Call of Duty Fandom wiki](https://callofduty.fandom.com/) (e.g. [Agency Suppressor](https://callofduty.fandom.com/wiki/Agency_Suppressor)) | One page per attachment, with a Cold War table giving every weapon that takes it, its unlock level, and its multiplayer and Zombies stats. Kept up to date. | **Primary source.** Pull it with the script below. CC BY-SA: credit the wiki. |
| GameWith Cold War weapon pages (e.g. [XM4](https://gamewith.net/cod-coldwar/article/show/21938), [KSP 45](https://gamewith.net/cod-coldwar/article/show/22398), [1911](https://gamewith.net/cod-coldwar/article/show/22123)), plus the [full attachment list](https://gamewith.net/cod-coldwar/article/show/24103) and [all weapons](https://gamewith.net/cod-coldwar/article/show/21943) | Per weapon: every compatible attachment by category, with effects and unlock levels | Cross-checking which attachments each gun has. Its numbers are launch-era in places. |
| [XclusiveAce's weapon stats sheet](https://mp1st.com/news/complete-black-ops-cold-war-weapon-stats) (via MP1st, which links the Google Sheet) and [games-guides.com's copy](https://games-guides.com/all-guide-list/black-ops-cold-war-all-weapon-stats-in-detail/) | Base damage per range band and shots to kill, per weapon | Base gun numbers (damage, ranges). Launch-era: check later seasons' patch notes. |
| [Tracker.gg Cold War database](https://tracker.gg/cold-war/db/weapons) | Weapon pages with attachment effects (`/cold-war/db/weapons/{id}-{slug}`) | Second check. No longer maintained. |
| [TrueGameData](https://truegamedata.com/) | Measured fire rate, ADS time, sprint-to-fire, recoil patterns (partly paid) | The hidden numbers the gunsmith doesn't show. |
| Season patch notes (e.g. [Season 5 summary](https://modsrussite.wordpress.com/2021/08/11/cod-black-ops-cold-wars-season-5-patch-notes-detail-weapon-balancing-and-more/)) | Every change to weapons and attachments | Bringing launch-era numbers up to final patch. |

## Pulling the data

On the laptop:

```
python3 scripts/cw_gunsmith/fetch_fandom.py ~/cw_gunsmith_data
```

It prints the wiki's Cold War categories, then saves every Cold War
attachment and weapon page as raw wikitext, plus an `index.json`. Check
the category names it prints against the two in the script, and fix them
if they differ. Keep the output **out of Git**.

Next, write `scripts/cw_gunsmith/parse_fandom.py`, which turns the raw
pages into one file:

```
cw_gunsmith.json
{ "<weapon>": {
    "base": { damage bands, fire rate, magazine, reload, ADS, sprint-to-fire, ... },
    "attachments": {
      "optic":       [ { "name", "unlock", "effects": { "<stat>": +/-% } } ... ],
      "muzzle": [...], "barrel": [...], "body": [...], "underbarrel": [...],
      "magazine": [...], "handle": [...], "stock": [...]
    } } }
```

Done when every gun in the weapon map has all its attachments, the counts
match GameWith's per-weapon pages, and spot checks against the wiki match
exactly.

## One gun in full: XM4 (DC-15A)

This is the shape every gun follows: 8 categories, up to 5 attachments
on at once (8 with Gunfighter). XM4 has 54 attachments. The number is the
unlock level.

| Category | Count | Attachments |
|---|---|---|
| Optic | 12 | Millstop Reflex (2), Visiontech 2X (7), Kobra Red Dot (12), Quickdot LED (17), Axial Arms 3X (22), Sillix Holoscout (27), Microflex LED (32), Hawksmoor (37), Royal & Kross 4X (42), SUSAT Multizoom (47), Diamondback Reflex (52), AN/PVS-4 Thermal (55) |
| Muzzle | 6 | Muzzle Brake 5.56 (3), Flashguard 5.56 (11), Suppressor (20), Infantry Compensator (29), SOCOM Eliminator (38), Agency Suppressor (46) |
| Barrel | 6 | 11.8" Extended (4), 12.5" Cavalry Lancer (13), 13.5" Reinforced Heavy (21), 13.7" Ranger (30), 13.7" Takedown (39), 13.5" Task Force (48) |
| Underbarrel | 6 | Foregrip (6), Infiltrator Grip (15), Patrol Grip (24), Bruiser Grip (33), Field Agent Grip (41), SFOD Speedgrip (50) |
| Body | 6 | Steady Aim Laser (5), Mounted Flashlight (14), SOF Target Designator (23), SWAT 5mw Laser Sight (31), Tiger Team Spotlight (40), Ember Sighting Point (49) |
| Stock | 6 | Tactical Stock (10), Wire Stock (19), Duster Stock (28), Buffer Tube (36), SAS Combat Stock (45), Raider Pad (54) |
| Magazine | 6 | 40 Rnd (8), Jungle-Style Mag (16), 35 Rnd Speed Mag (25), STANAG 50 Rnd (34), B-Ops Mini Clamp (43), Salvo 45 Rnd Fast Mag (51) |
| Handle | 6 | Speed Tape (9), Dropshot Wrap (18), Field Tape (26), SASR Jungle Grip (35), Serpent Wrap (44), Airborne Elastic Wrap (53) |

Effects come from the wiki pull. Final-patch example: XM4 Agency
Suppressor gives +100% muzzle flash concealment, +7% vertical recoil
control, −22% effective damage range, −15% bullet velocity.

The same attachment name can have different numbers on different guns
(Agency Suppressor on the Stoner 63: +12% vertical recoil control, −30%
range, −25% velocity). Always store effects per weapon, never per
attachment.

## Data status (2026-12-17 pull)

`fetch_fandom.py` then `parse_fandom.py ~/cw_gunsmith_data --report`
(225 pages; the wiki files weapons under per-class categories). Barrel
and magazine names above are corrected to the wiki. Checks pass: XM4 has
54 attachments (12/6/6/6/6/6/6/6), and both Agency Suppressor rows match.

Gaps the wiki leaves (filled from the other sources, not guessed):

- Optics: the wiki has no stats or unlock levels for them (zoom, ADS time).
- Base stats: the infobox lacks damage or fire rate for M16, RPD,
  LW3 Tundra, Hauer 77, Gallo SA12, 1911, Diamatti, Magnum and the
  launchers and specials. Reload, ADS and sprint-to-fire are often missing.
- About 50 attachment rows have blank unlock levels, plus a handful of
  missing rows (listed by `--report`). UGR shows 1 magazine; Marshal 6
  attachments in all.
- FFAR 1 SFOD Speedgrip has two rows (+15% / +12% horizontal recoil);
  the parser takes the first.

## Blaster names

Keep Cold War's structure and numbers; rename for Star Wars in the
catalog, one name per Cold War attachment (e.g. Agency Suppressor → "Bolt
dampener Mk II", 40 Rnd → "Power cell +10"). Make that table once the
data is pulled, so every name has a source row.

## What OpenBF needs to feel like Cold War

Cold War attachments change these stats. Here is what our weapon sim has
today (`core::weapon::WeaponClass`, `core::loadout::WeaponMods`):

| Cold War stat | OpenBF today | Work |
|---|---|---|
| Damage, effective damage range | Ordnance damage, falloff start | `WeaponMods` needs a damage factor |
| Bullet velocity | `ordnance.velocity` | Have (`range`) |
| Magazine size, reload quickness | `rounds_per_clip`, `reload_time` | Have |
| Max starting ammo | Clips in the slot | Add |
| Vertical and horizontal recoil control | BF2 has spread and bloom, no recoil kick | New sim feature. This is the "Cold War handling" step, held back per the playtest |
| ADS speed, aim walking speed | Zoom transition, soldier speed while zoomed | Add as soldier/weapon fields |
| Sprint-to-fire, sprint speed, move speed, shooting move speed | Soldier speeds; no sprint-to-fire delay | Add |
| Hip-fire accuracy | Hip `posture_spread` | Have (`spread`) |
| Aim stability (sway), flinch resistance | None | New sim feature |
| Muzzle flash concealment | `flash` | Have (`no_flash`) |
| Melee quickness, equipment drop chance | — | Skip (Zombies/melee) |
| Optic zoom (1x–4x, thermal) | `zoom_max` | Have; thermal skipped |

So "exactly like Cold War" needs the recoil, ADS, sprint-to-fire, sway and
flinch features in the sim first. Until then the catalog can carry every
attachment and its full effect list, and apply the effects the sim
supports.

## Order of work

1. Pull and parse the wiki data on the laptop (above).
2. Base guns: set each blaster's damage, fire rate, magazine and ranges
   from its Cold War gun.
3. Catalog: generate the loadout catalog from `cw_gunsmith.json`, with all
   attachments per gun and Star Wars names.
4. Sim features, one branch each: recoil, ADS time, sprint-to-fire, sway,
   flinch.
5. Gunsmith UI: 8 categories instead of 5, attachments per category in a
   scrolling list.
