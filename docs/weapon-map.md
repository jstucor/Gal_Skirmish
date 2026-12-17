# Weapon map: Battlefront II (2005) to Black Ops Cold War

Each stock Republic and CIS weapon from Battlefront II (2005) is matched to
the Black Ops Cold War weapon that plays most like it. The match tells
whoever tunes a weapon (a person or an agent) what it should feel like and
which Cold War gunsmith options it should get.

It feeds the loadout catalog (`core/src/loadout.rs`, `docs/loadout-sync.md`).
It is a reference for feel, not a source of numbers. Tune from the BF2 ODF
values on the disc and playtest; never copy Cold War stats into the game.

Scope so far is 2005 classic only, Republic and CIS. Weapons from the
earlier weapon-variety mod and from other mods are added later (see
[Later](#later-mod-weapons)).

## How to read it

- **ODF**: the weapon class name in the game files. Names marked ✓ appear
  in OpenBF's own code. Names marked ? are the expected stock name; check
  them in the `side/rep.lvl` and `side/cis.lvl` class lists before use.
- **BF2 behavior**: from the stock game and a fan guide. Check each value
  against the ODF (`RoundsPerClip`, `ShotDelay`, `HeatPerShot`, and so on)
  before tuning from it.
- **Cold War match**: the gun whose role and handling fit best. **Alt** is
  a second choice, useful as a variant in the catalog.
- **Our slots**: which of the five attachment slots in `core::loadout`
  (`AttachSlot`) the weapon takes. Cold War's extra slots are under
  [Attachments](#attachments).

## Republic

| BF2 weapon | ODF | Carried by | BF2 behavior | Cold War match | Alt | Why | Our slots |
|---|---|---|---|---|---|---|---|
| DC-15A blaster rifle | `rep_weap_inf_rifle` ✓ | Clone Trooper | Full-auto, 50-round clip, all-round | **XM4** | M16 | The balanced default AR; no extreme at any range | Optic, Muzzle, Grip, Stock, Magazine |
| DC-15s blaster pistol | `rep_weap_inf_pistol` ✓ | Most classes | Semi-auto, unlimited ammo, overheats, low damage | **1911** | — | Plain semi-auto sidearm | Optic, Muzzle, Magazine (magazine means heat capacity) |
| DC-15x sniper rifle | `rep_weap_inf_sniperrifle` ✓ | Clone Sharpshooter | About 7 shots, slow fire, one-shot headshot, poor up close | **LW3 – Tundra** | Pelington 703 | Bolt-action with a very fast projectile, like a blaster bolt | Optic, Muzzle, Stock, Magazine |
| PLX rocket launcher | `rep_weap_inf_rocket_launcher` ✓ | Heavy Trooper | 1 per clip, slow reload, locks on vehicles | **Cigma 2** | RPG-7 | Lock-on launcher | Optic only |
| Shotgun | `rep_weap_inf_shotgun` ? | Clone Engineer | 5 shells, pellet spread, slow between shots | **Hauer 77** | Gallo SA12 | Pump action, high damage per shot | Muzzle, Grip, Stock, Magazine |
| Z-6 chaingun | `rep_weap_inf_chaingun` ? | Clone Commander | About 1 s spin-up, very fast fire, overheats | **M60** | Death Machine (scorestreak) | Heavy sustained fire; Cold War's only spin-up gun is the Death Machine streak | Optic, Grip, Stock, Magazine (magazine means heat capacity) |
| Commando pistol | `rep_weap_inf_commando_pistol` ✓ | Jet Trooper | Stronger and slower than the DC-15s, overheats faster | **Magnum** | — | Heavy, slow sidearm | Optic, Muzzle, Magazine |
| EMP launcher | `rep_weap_inf_emp_launcher` ✓ | Jet Trooper | Several shots per clip; strong against shields and vehicles | **M79** | R1 Shadowhunter | Arcing explosive launcher; keep BF2's clip size | Optic, Magazine |
| V-1 thermal detonator | `rep_weap_inf_thermaldetonator` ✓ | Most classes | Thrown grenade | **Frag** (lethal) | Semtex | Lethal slot | — |
| Mine dispenser | `rep_weap_inf_mine_dispenser` ? | Heavy Trooper | Placed mines, kill light vehicles | **Proximity Mine** (lethal) | — | Lethal slot | — |
| Detpack | `rep_weap_inf_detpack` ? | Clone Engineer | Placed or thrown, remote detonation | **C4** (lethal) | — | Same remote charge | — |
| Auto-turret dispenser | `rep_weap_inf_autoturret_dispenser` ✓ | Clone Sharpshooter | Deployable turret | **Sentry Turret** (field upgrade) | — | Field ability slot | — |
| Health and ammo dispenser | `rep_weap_inf_equip_sm` ✓ | Clone Engineer | Drops health and ammo | **Assault Pack** (field upgrade) | — | Field ability slot | — |
| Fusion cutter | `rep_weap_inf_fusioncutter` ✓ | Clone Engineer | Repairs; hijacks vehicles | none | — | Keep as an engineer tool, not a loadout weapon | — |
| Recon droid | `rep_weap_inf_remotedroid` ? | Clone Commander | Remote-driven, shoots, self-destructs | **RC-XD** (scorestreak) | — | Remote vehicle that explodes | — |
| Rally | buff, not a weapon | Clone Commander | Raises nearby allies' defense | none | — | Officer field ability (game plan: aura) | — |
| Jetpack | `rep_weap_jetpack` ✓ | Jet Trooper | Movement | none | — | Movement, not a loadout pick | — |

## CIS

| BF2 weapon | ODF | Carried by | BF2 behavior | Cold War match | Alt | Why | Our slots |
|---|---|---|---|---|---|---|---|
| Wrist blaster | `cis_weap_inf_wrist_blaster` ✓ | Super Battle Droid | Full-auto, 50-round clip; slower, weaker and more accurate than the DC-15A | **Krig 6** | AK-47 | Controlled, steady AR that trades fire rate for accuracy | Optic, Muzzle, Grip, Magazine (no stock on a wrist gun) |
| Tri-shot | `cis_weap_inf_wrist_trishot` ✓ | Super Battle Droid | Three bolts in a triangle per shot, overheats | **Diamatti** | — | Burst pistol; the closest Cold War gets to a spread-burst sidearm | Optic, Magazine |
| Wrist rocket | `cis_weap_inf_wrist_rocket` ✓ | Super Battle Droid | Replaces grenades; direct-fire rocket | **R1 Shadowhunter** (explosive bolts) | Semtex | Aimed explosive shot from a slot other than the primary | — |
| E-5 blaster pistol | `cis_weap_inf_pistol` ✓ | Most classes | Same role as the DC-15s | **1911** | — | Plain semi-auto sidearm | Optic, Muzzle, Magazine |
| E-60R missile launcher | `cis_weap_inf_rocket_launcher` ✓ | Assault Droid | 1 per clip, locks on vehicles | **RPG-7** | Cigma 2 | Same job as the PLX; RPG-7 keeps the sides different | Optic only |
| Sniper rifle | `cis_weap_inf_sniperrifle` ✓ | Assassin Droid | Same role as the DC-15x | **Pelington 703** | LW3 – Tundra | Bolt-action; the Pelington keeps the sides different | Optic, Muzzle, Stock, Magazine |
| Shotgun | `cis_weap_inf_shotgun` ? | Engineer Droid | Same role as the Republic shotgun | **Gallo SA12** | Hauer 77 | Semi-auto shotgun keeps the sides different | Muzzle, Grip, Stock, Magazine |
| Bulldog RLR | `cis_weap_inf_launcher` ✓ (check) | MagnaGuard | Fires several curving rockets; usually a one-hit kill | **RPG-7** | Cigma 2 | No multi-rocket launcher in Cold War | Optic only |
| Radiation launcher | `cis_weap_inf_mortar_launcher` ? | MagnaGuard | Grenade launcher with a lingering blast | **M79** | Molotov (lethal) | Arcing launcher; the linger is like a Molotov | Optic, Magazine |
| Neuro poison | `cis_weap_inf_...` ? | MagnaGuard | Short-range stream that drains health | **Nova Gas** (tactical) | Gas Mine (field upgrade) | Damage over time in an area | — |
| Thermal detonator | `cis_weap_inf_thermaldetonator` ✓ | Most classes | Thrown grenade | **Frag** (lethal) | Semtex | Lethal slot | — |
| Mine dispenser | `cis_weap_inf_mine_dispenser` ? | Assault Droid | Placed mines | **Proximity Mine** (lethal) | — | Lethal slot | — |
| Detpack | `cis_weap_inf_detpack` ? | Engineer Droid | Remote charge | **C4** (lethal) | — | Same remote charge | — |
| Auto-turret dispenser | `cis_weap_inf_autoturret_dispenser` ? | Assassin Droid | Deployable turret | **Sentry Turret** (field upgrade) | — | Field ability slot | — |
| Health and ammo dispenser | `cis_weap_inf_equip_med` ✓ | Engineer Droid | Drops health and ammo | **Assault Pack** (field upgrade) | — | Field ability slot | — |
| Fusion cutter | `cis_weap_inf_fusioncutter` ✓ | Engineer Droid | Repairs; hijacks vehicles | none | — | Engineer tool | — |
| Recon droid | `cis_weap_inf_remotedroid` ✓ | MagnaGuard | Remote, shoots, self-destructs | **RC-XD** (scorestreak) | — | Remote vehicle that explodes | — |
| Droideka twin repeaters | `cis_weap_inf_repeater` ✓ | Droideka | Very fast, strong, no reload | **MG 82** | — | Fastest-firing Cold War LMG; Droideka only, not a loadout pick | — |
| Shield emitter | droideka ability | Droideka | Temporary personal shield | **Trophy System** (field upgrade) | — | Nearest projectile-blocking defence | — |

## What the map shows

1. **BF2 classic has no SMGs and no tactical rifles.** Cold War's SMGs
   (MP5, AK-74u, MAC-10, and others) and tactical rifles (M16, AUG, Type
   63, DMR 14, CARV.2) have nothing to match. Fill those gaps from mods: a
   DC-15S carbine as an SMG, a burst DC-15A as a tactical rifle, a B1's
   E-5 as the CIS SMG. These are the first things to take from the
   weapon-variety mod.
2. **The CIS basic soldier is the Super Battle Droid in 2005.** Its rifle
   is a wrist blaster, so it has no stock. The B1 placeholder in the game
   plan would carry an E-5 blaster rifle, which isn't a stock player weapon
   (a mod weapon, or a new class built from the B1 model).
3. **Most BF2 sidearms overheat instead of using clips.** For those, the
   Magazine slot means heat capacity (`heat_per_shot` / `heat_recover_rate`)
   instead of `rounds_per_clip`. `WeaponMods` does not do that yet. Add a
   `heat` factor before giving a heat weapon a Magazine attachment.
4. **Lock-on launchers take no barrel attachments.** Give them the Optic
   slot only (lock-on speed or zoom), as Cold War gives its launchers
   little.

## Attachments

Cold War has eight attachment categories, and a gun takes up to five
attachments (eight with the Gunfighter wildcard). Ours has five slots.
Here is how they line up, and what each one should change in our weapon
fields (`WeaponMods`).

| Cold War category | Our slot | What it changes in Cold War | Our fields | Status |
|---|---|---|---|---|
| Optic | Optic | Zoom level, aim speed | `zoom` (plus aim speed later) | Have |
| Muzzle | Muzzle | Recoil, flash, sound, range | `no_flash`, `bloom`, `range` | Have |
| Underbarrel | Grip | Recoil, aim stability | `bloom`, `recover` | Have |
| Stock | Stock | Aim stability, strafe and sprint speed | `spread` (plus movement later) | Have |
| Magazine | Magazine | Capacity, reload speed | `clip`, `reload` (heat for blasters: add) | Have; heat missing |
| Barrel | (proposed: Barrel) | Damage range, bullet velocity, aim speed | `range`, `falloff` | Not yet a slot |
| Body | (proposed: Body) | Laser sights, hip accuracy, sprint-to-fire | hip `spread` only | Not yet a slot |
| Handle | (proposed: Handle) | Aim speed, sprint-to-fire, flinch | needs aim-time fields | Not yet a slot |

To match Cold War more closely later: add Barrel, Body and Handle to
`AttachSlot`, keep the cap at five, and add the missing fields (aim speed,
sprint-to-fire, flinch) to `WeaponMods` as each becomes a real sim value.

For blasters, name attachments the Star Wars way while keeping the Cold
War role:

| Cold War idea | Blaster version |
|---|---|
| Red dot / reflex | Reflex sight |
| 3× / 4× scope | 3× holoscope |
| Sniper scope | 8× macroscope |
| Suppressor | Bolt dampener (less flash and noise, shorter range) |
| Compensator | Recoil compensator |
| Flash hider | Flash hider |
| Long barrel | Focusing lens (more range, slower aim) |
| Extended magazine | Power cell +20 |
| Fast magazine | Quick-swap cell |
| Heat sink | Cryo coil (more shots before overheat; for heat weapons) |
| Foregrip | Vertical grip |
| Padded or raider stock | Padded stock / skeleton stock |

## Cold War weapons for reference

This is the full Cold War multiplayer list, including seasonal weapons.
Bold marks a weapon used above.

- **Assault rifles:** **XM4**, **AK-47**, **Krig 6**, QBZ-83, FFAR 1, Groza, FARA 83, C58, EM2, Grav, Vargo 52
- **SMGs:** MP5, Milano 821, AK-74u, KSP 45, Bullfrog, MAC-10, LC10, PPSh-41, OTs 9, TEC-9, LAPA, UGR
- **Tactical rifles:** Type 63, M16, AUG, DMR 14, CARV.2
- **LMGs:** Stoner 63, RPD, **M60**, **MG 82**
- **Sniper rifles:** **Pelington 703**, **LW3 – Tundra**, M82, ZRG 20mm, Swiss K31
- **Pistols:** **1911**, **Magnum**, **Diamatti**, AMP63, Marshal
- **Shotguns:** **Hauer 77**, **Gallo SA12**, Streetsweeper, .410 Ironhide
- **Launchers:** **Cigma 2**, **RPG-7**
- **Special:** **M79**, **R1 Shadowhunter**, Ballistic Knife, Nail Gun

Sources: weapon list, Dot Esports (dotesports.com/?p=325821); gunsmith
categories, Charlie Intel and the Call of Duty loadouts guide
(callofduty.com/blog/2020/11/Black-Ops-Cold-War-Loadouts-Guide); BF2 class
kits, the Cyberly BF2 walkthrough (cyberly.org) and Giant Bomb. Check the
BF2 kits against the game's own class ODFs.

## Later: mod weapons

- Add the earlier weapon-variety mod's weapons here as rows (Jacob has the
  files on his laptop), mapping each to the SMG and tactical-rifle gaps
  first.
- Look for other BF2 classic mods with Clone Wars blasters (DC-15S,
  DC-17m, E-5, E-5s, DC-15LE and others) that OpenBF's mod loader reports
  as Supported.
