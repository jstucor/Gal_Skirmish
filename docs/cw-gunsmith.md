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

### Second pull: other sources (`fetch_extra.py`, merged by `merge_extra.py`)

`fetch_extra.py` saves raw pages to `~/cw_gunsmith_data/extra/`;
`parse_fandom.py` then merges them. The wiki wins when it has a value;
every filled value records its source (`sources` on an attachment,
`base_sources` on a gun's base) and a date flag.

| Source | Result |
|---|---|
| XclusiveAce's sheet (Google Sheet CSV export) | **Worked.** Per-gun damage tiers, range bands, RPM, bullet velocity, mag and start ammo, move and ADS move speed, ADS time, sprint-to-fire, reload (full and "add"), hip spread, headshot multiplier. Its patch log runs to 2021-08-12, so values are tagged "patched to 2021-08-12"; Season 5-6 changes after that are unchecked. |
| GameWith per-weapon pages (30 guns) | **Worked.** Unlock levels (incl. all optics) and attachment effects. Launch-era effects (e.g. Agency Suppressor -33% range) so they are used only where the wiki is blank, tagged `launch_era`. |
| Wiki optic pages | In-game descriptions give each optic's zoom (1.25x to 4x, SUSAT 2-4x, thermal 2.3x). |
| MP1st, games-guides.com | Fetched; copies of the sheet (MP1st is launch-era and incomplete), nothing new. |
| tracker.gg, truegamedata.com | Blocked (403). Not retried. |

Filled: 469 optic zooms, 323 unlock levels, 3 effect lists, base stats
for 46 of the 54 weapons (394 values, all the guns the wiki lacked: M16,
RPD, LW3 Tundra, Hauer 77, Gallo SA12, 1911, Diamatti, Magnum, Milano 821,
Swiss K31, Pelington, M82, ZRG, Streetsweeper). Spot checks that agree in
two sources: XM4 722 RPM and damage 30-28 (wiki and sheet), Stoner 63
damage 38 and 722 RPM, XM4 and Stoner Agency Suppressor (wiki's final-patch
-22%/-15% and -30%/-25%, not GameWith's launch -33%/-30%).

Where the wiki and sheet disagree the wiki is kept and `--report` prints
CONFLICT: TEC-9 (451 vs 652 RPM, 50 vs 41), Type 63 (327 vs 361 RPM),
DMR 14 (361 vs 400), CARV.2 (540 vs 909, burst-rate), FARA 83 and AUG
damage. Check these two against patch notes before use.

Decisions (Jacob, 2026-12-17):

- No unlock levels in this game: every attachment is open from the start.
  The data keeps the `unlock` field for reference; the catalog and the
  gunsmith ignore it.
- Where sources disagree (TEC-9, Type 63, DMR 14, CARV.2, FARA 83, AUG),
  the wiki wins for now. TrueGameData may be brought in later to validate.
- Optics change zoom only, as Cold War's own gunsmith shows no other optic
  stat. TrueGameData has no export, and no public source has optic
  penalties, recoil patterns, sway or flinch.
- Recoil, sway and flinch: each gun's base value is tuned by feel in
  playtest (no public Cold War data); attachments scale it by the wiki's
  exact percentages.

Still missing (left null, nothing guessed):

- Optic effects (ADS time penalty and the like): no source has them
  (wiki and GameWith show none; tracker.gg and TrueGameData blocked).
- Effects of 13 attachments the wiki has no table row for: C58 and EM2
  Ultralight barrels, FFAR 1 / QBZ-83 / Pelington Duster Stock, LAPA
  Salvo 45, CARV.2 Match Grade and Duster Pad, MG 82 Division, SOR Cut
  Down and Match Grade, Pelington Raider Stock, AMP63 Chrome Lined (the
  1911 Takedown is filled).
- Base stats still null: UGR, TEC-9 (no ADS, move, range data), EM2,
  Marshal, R1 Shadowhunter, Streetsweeper sprint-to-fire, headshot
  multiplier for snipers and shotguns (one-shot damage), Cigma 2, RPG-7,
  M79, Bow, Ballistic Knife, Tranquilizer Gun (specials and launchers: no
  stat in any source).
- Marshal (6 attachments) and UGR (1 magazine) are as the wiki lists them.
- FFAR 1 SFOD Speedgrip has two rows (+15% / +12%); the parser takes the
  first.
- Season 5-6 patches after 2021-08-12 are not applied to sheet values.

## Blaster names

Keep Cold War's structure and numbers; rename for Star Wars in the
catalog, one name per Cold War attachment (e.g. Agency Suppressor → "Bolt
dampener Mk II", 40 Rnd → "Power cell 40"). The table is
`scripts/cw_gunsmith/names_sw.json` (499 names, each keyed by its Cold War
name; built by `build_names_sw.py`). `gen_catalog.py` turns it, the data and
`weapon_map.json` into `game/src/roster/cw_table.rs`; the catalog gives each
weapon the table knows (by its BF2 class name) its own attachment list.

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
   from its Cold War gun. **Done**: see "Base guns" below.
3. Catalog: generate the loadout catalog from `cw_gunsmith.json`, with all
   attachments per gun and Star Wars names.
4. Sim features, one branch each: recoil, ADS time, sprint-to-fire, sway,
   flinch.
5. Gunsmith UI: 8 categories instead of 5, attachments per category in a
   scrolling list.

## Base guns (step 2)

`gen_catalog.py` now also writes, per mapped gun, a `CwBase` record in
`cw_table.rs` (`CwWeapon::base`): damage per range band with the band
distances in metres, headshot multiplier, RPM, magazine, reserve rounds,
reload seconds, bullet velocity, ADS ms and sprint-to-fire ms, and a
`source` string (the wiki wins; the sheet fills the rest and is named).
A value no source has is `None` and the BF2 value stays. Rows flagged
`keep_bf2` in `weapon_map.json` (Cigma 2, RPG-7, M79, R1 Shadowhunter:
launchers and specials) get no record.

`game::roster::cw_base::apply_cold_war_guns(sim)` is a setup pass, run once
per round (never per tick) right after `cod_feel()` and `cold_war_health()`
at both call sites, and once earlier in `main/battle.rs` before the
loadout classes are installed, so the attachment clones that the loadout
builder makes are built from the adjusted class and carry the base numbers.
Every value it sets is absolute, so the second run changes nothing.
Which stock classes take a base: the class name must be a mapped key, and
the weapon a plain infantry bolt (not a beam, emitter, fat ray, charge,
thrown or launched round).

What the pass sets:

| Cold War | Sim |
|---|---|
| Damage bands | `max_damage` = near band; `OrdnanceClass::bands` steps at `distance / velocity` flight time (new; the BF2 falloff is a ramp, Cold War's is a step). The BF2 falloff is dropped. Person and droid damage scales set to 1 so a soldier takes the exact number against 150 health; vehicle and building scales stay BF2. `set_cold_war(true)` stops the BF2 health rescale. |
| Bullet velocity | `WeaponClass::set_bolt_speed`: exact, overriding the 640 m/s COD feel; the bolt keeps its reach and the band distances keep their metres. A gun with no velocity (the Sonic blaster) keeps the COD feel's 640 m/s. |
| RPM | `shot_delay`, so one salvo cycle takes `rounds * 60 / rpm`. The BF2 trigger mode (auto, semi, bolt) stays. |
| Magazine, reload | `rounds_per_clip`, `reload_time`. A BF2 heat weapon (pistols) loses its heat so the magazine is its limit. |
| Starting ammo | one loaded magazine + `reserve / magazine` clips, in the classes' `total_clips` and slots and the loadout catalog's default. |
| Headshot multiplier | new `WeaponClass::head_scale` (BF2 was a flat x3 for every gun); Cold War's is x1.4 where a source has it. Guns without one (snipers, shotguns) keep BF2's x3. |
| Attachments | `WeaponMods::apply` shifts a Cold War gun's band times back by a velocity factor, so a velocity attachment changes speed only; effective damage range (`falloff`) moves the band distances. |
| ADS, sprint-to-fire | stored in the record, not read by the sim yet. |

Shotguns: the sheet's damage (Hauer 77 159, Gallo SA12 118, Ironhide 160)
is the total of one shot's pellets (a one-shot kill at 150 health), so each
of the BF2 class's `ShotsPerSalvo` pellets deals its share and a full hit
adds up to the Cold War number. Their distance bands are single (no far
damage in any source), so they deal flat damage.

Sheet start ammo is read as the total including the loaded magazine
(QBZ-83 90, AUG 90, DMR 14 60, M82 20: all whole numbers of magazines,
matching the wiki's `30+60` and `5+15` shapes), so reserve = total -
magazine; the `source` says so. This also gives their `max_starting_ammo`
attachments real clip counts.

Still BF2, and why:

- Launchers and specials (PLX, E-60R, Wookiee grenade launcher, Bowcaster):
  gear stays BF2 by rule.
- The Sonic blaster (Marshal): its BF2 damage is a fat-ray secondary, not a
  bolt, so the base is skipped for now.
- Guns with no data stay BF2 for that value only: headshot multiplier for
  snipers, shotguns and Marshal; velocity for Marshal, TEC-9, UGR; the base
  magazine and damage of any gun the sources lack.
- Flat damage where only one band is known, even where a range exists (Krig
  6, FFAR 1, AMP63, the shotguns): never invented.
- The new-blaster rows (class `null`) carry the record but have no BF2 class
  to apply it to yet; they take it when they are made.
- Burst fire: none of the mapped BF2 classes is a burst gun (the burst
  guns are all new blasters).
