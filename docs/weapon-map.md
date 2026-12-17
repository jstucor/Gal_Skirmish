# Weapon map: Black Ops Cold War to Star Wars

Every Black Ops Cold War gun gets exactly one Star Wars blaster that plays
like it. The Cold War gun is the reference for that blaster's feel and its
gunsmith options. Players change range, zoom and the rest through
attachments, so each match is the base gun only.

Rules (Jacob, 2026-12-17):

- Map from Cold War to Star Wars: every Cold War gun is covered once.
- One Cold War gun per blaster, never "gun + attachment".
- No award weapons in this game.
- Don't map consumables or gear: grenades, mines, detpacks, turrets, recon
  droids, dispensers, jetpacks and the like stay as they are in BF2.
- Burst rifles only go where Cold War has a burst gun (M16, AUG, CARV.2,
  KSP 45, Diamatti), on the Republic and the CIS. The Empire and the Rebels
  take more SMGs instead.

It feeds the loadout catalog (`core/src/loadout.rs`). Each blaster takes
its Cold War gun's exact final-patch numbers and gunsmith (Jacob,
2026-12-17, superseding the earlier "feel only" rule): see
[cw-gunsmith.md](cw-gunsmith.md).

**Source** column: **Stock** means shipped with BF2 (2005), with its ODF.
**Our mod** means the roster-overhaul weapons in Jacob's mod folder (real
class names to fill in). **New** means a blaster to make, named after a
canon Star Wars weapon.

## Assault rifles

| Cold War | Plays like | Star Wars blaster | Faction | Source |
|---|---|---|---|---|
| XM4 | Balanced all-rounder | DC-15A blaster rifle | Republic | Stock `rep_weap_inf_rifle` |
| QBZ-83 | Low recoil, steady | DC-17m (rifle config) | Republic | New |
| AK-47 | Hard hitting, kicks | E-5 blaster rifle | CIS | Stock `cis_weap_inf_rifle` |
| FARA 83 | Fast fire, big mag | E-5 rapid rifle | CIS | New |
| EM2 | Heavy hitting, slower fire | E-5C heavy rifle | CIS | New |
| Krig 6 | Accurate, controlled | E-11 blaster rifle | Empire | Stock `imp_weap_inf_rifle` |
| C58 | Big damage, slow fire | E-22 blaster rifle | Empire | New |
| Vargo 52 | Steady mid-range | E-10 blaster rifle | Empire | New |
| FFAR 1 | Fastest fire, small mag | A280 blaster rifle | Rebels | Stock `all_weap_inf_rifle` |
| Groza | Compact, fast | A280-CFE (carbine config) | Rebels | New |
| Grav | Mid-range all-rounder | A295 blaster rifle | Rebels | New |

## SMGs

| Cold War | Plays like | Star Wars blaster | Faction | Source |
|---|---|---|---|---|
| MP5 | Balanced SMG | DC-15S carbine | Republic | Our mod (Infantry B) |
| Milano 821 | Slower fire, harder hits | DC-19 stealth carbine | Republic | New |
| KSP 45 | 3-round burst SMG | DC-15S burst carbine | Republic | New |
| AK-74u | Hard-hitting SMG | E-5 carbine | CIS | New |
| PPSh-41 | Huge drum, very fast | E-5 drum carbine | CIS | New |
| OTs 9 | Compact, fast | EC-17 compact blaster | Empire | New |
| TEC-9 | Light, quick | E-11D carbine | Empire | New |
| LAPA | Steady, mid-range SMG | RK-3 blaster carbine | Empire | New |
| UGR | Long-reach SMG | E-11 riot carbine | Empire | New |
| Bullfrog | Big mag, good range | DH-17 blaster carbine | Rebels | New |
| MAC-10 | Very fast, close range | A180 blaster | Rebels | Our mod (Infantry B SMG) |
| LC10 | Fast, mobile | Bothan spy SMG | Rebels | Our mod (Bothan Spy) |

## Tactical rifles

| Cold War | Plays like | Star Wars blaster | Faction | Source |
|---|---|---|---|---|
| M16 | 3-round burst | E-5 burst rifle | CIS | Our mod (Infantry B) |
| CARV.2 | Burst, very large mag | E-5 BX commando rifle | CIS | New |
| AUG | Burst, built-in scope | DC-15LE burst rifle | Republic | New |
| Type 63 | Semi-auto, high damage | E-11 marksman rifle | Empire | Our mod (Specialist B) |
| DMR 14 | Semi-auto, fast follow-up | A280 marksman rifle | Rebels | Our mod (Specialist B) |

## LMGs

| Cold War | Plays like | Star Wars blaster | Faction | Source |
|---|---|---|---|---|
| Stoner 63 | Light, accurate | DC-15 gunner repeater | Republic | Our mod (Gunner) |
| RPD | Long belt | E-5C repeater | CIS | Our mod (Gunner) |
| MG 82 | Fastest fire | DLT-19 heavy repeater | Empire | Our mod (Gunner) |
| M60 | Heavy, slow, hard hits | TL-50 heavy repeater | Rebels | Our mod (Gunner) |
| Death Machine (scorestreak) | Spin-up minigun | Z-6 rotary blaster | Republic | Stock `rep_weap_inf_chaingun` |

## Sniper rifles

| Cold War | Plays like | Star Wars blaster | Faction | Source |
|---|---|---|---|---|
| LW3 – Tundra | Bolt-action, very fast round | DC-15x sniper rifle | Republic | Stock `rep_weap_inf_sniperrifle` |
| Pelington 703 | Classic bolt-action | E-5s sniper rifle | CIS | Stock `cis_weap_inf_sniperrifle` |
| ZRG 20mm | Heaviest hit, longest zoom | DLT-19X sniper rifle | Empire | Stock `imp_weap_inf_sniperrifle` |
| Swiss K31 | Fast, light bolt-action | E-11s sniper rifle | Empire | New |
| M82 | Semi-auto sniper | DLT-20A longblaster | Rebels | Stock `all_weap_inf_sniperrifle` |

## Pistols

| Cold War | Plays like | Star Wars blaster | Faction | Source |
|---|---|---|---|---|
| 1911 | Plain semi-auto | DC-17 hand blaster | Republic | Stock `rep_weap_inf_pistol` |
| Diamatti | Burst pistol | E-5 burst pistol | CIS | Our mod (3-burst pistol) |
| AMP63 | Full-auto pistol | SE-14r repeating blaster | Empire | Stock `imp_weap_inf_pistol` |
| Marshal | Short-range spread | Sonic blaster | Empire | Stock `imp_weap_inf_sonic_blaster` |
| Magnum | Heavy, slow | DL-44 heavy blaster pistol | Rebels | Stock `all_weap_inf_pistol` |

## Shotguns

| Cold War | Plays like | Star Wars blaster | Faction | Source |
|---|---|---|---|---|
| Hauer 77 | Pump, big damage | DP-23 scatter blaster | Republic | Stock `rep_weap_inf_shotgun` |
| Gallo SA12 | Semi-auto | CIS scatter blaster | CIS | Stock `cis_weap_inf_shotgun` |
| Streetsweeper | Full-auto drum | Regulator full-auto scatter gun | Empire | Our mod (Regulator) |
| .410 Ironhide | Semi-auto tube | Rebel scatter blaster | Rebels | Stock `all_weap_inf_shotgun` |

## Launchers and specials

| Cold War | Plays like | Star Wars weapon | Faction | Source |
|---|---|---|---|---|
| Cigma 2 | Lock-on launcher | PLX rocket launcher | Republic | Stock `rep_weap_inf_rocket_launcher` |
| RPG-7 | Free-fire rocket | E-60R missile launcher | CIS | Stock `cis_weap_inf_rocket_launcher` |
| M79 | Single-shot grenade launcher | Wookiee grenade launcher | Rebels | Stock `all_weap_inf_mortar_launcher` |
| R1 Shadowhunter | Crossbow, explosive bolts | Bowcaster | Rebels | Stock `all_weap_inf_bowcaster` |
| Ballistic Knife | — | Not used | — | — |
| Nail Gun | — | Not used | — | — |

## What each faction ends up with

| | Republic | CIS | Empire | Rebels |
|---|---|---|---|---|
| Assault rifles | 2 | 3 | 3 | 3 |
| SMGs | 3 | 2 | 4 | 3 |
| Tactical | 1 burst | 2 burst | 1 semi | 1 semi |
| LMGs | 1 + Z-6 | 1 | 1 | 1 |
| Snipers | 1 | 1 | 2 | 1 |
| Pistols | 1 | 1 | 2 | 1 |
| Shotguns | 1 | 1 | 1 | 1 |
| Launchers and specials | 1 | 1 | 0 | 2 |
| **Total** | **12** | **12** | **14** | **13** |

## Star Wars weapons with no Cold War gun

These stay in the game and are tuned on their own.

- **Star Wars only:** Super Battle Droid wrist blaster, tri-shot and wrist
  rocket; Droideka repeaters; arc caster; Bothan incinerator; MagnaGuard
  electrostaff.
- **Stock, with the same profile as a mapped gun:** Empire and Rebel
  rocket launchers (tune like Cigma 2 / RPG-7); Imperial mortar launcher and
  our grenade launchers (like M79); Republic EMP launcher; Bulldog RLR;
  radiation launcher; Imperial shotgun; CIS E-5 pistol; commando pistols.
- **Our mod, left over:** the four Demolisher LMGs, the Republic and CIS
  semi-auto rifles, the revolvers, long-range pistols, dual pistols, the
  Imperial 5-burst pistol, and the Enforcer and Wookiee chain guns (like
  the Z-6).
- **Dropped:** the Empire's 5-burst rifle (no bursts for the Empire or the
  Rebels) and all award weapons.

## Attachments

Cold War has eight attachment categories, and a gun takes up to five
attachments. Ours has five slots, and their blaster names:

| Cold War category | Our slot | Blaster options |
|---|---|---|
| Optic | Optic | Reflex sight, 3× holoscope, 8× macroscope |
| Muzzle | Muzzle | Bolt dampener, recoil compensator, flash hider |
| Underbarrel | Grip | Vertical grip |
| Stock | Stock | Padded stock, skeleton stock |
| Magazine | Magazine | Power cell +20, quick-swap cell, cryo coil (heat weapons) |
| Barrel | proposed | Focusing lens (more range, slower aim) |
| Body | proposed | Laser sight |
| Handle | proposed | Grip wrap |

No new recoil until the move to Cold War-style handling (playtest note,
2026-12-16). Heat weapons (most pistols and every LMG) need a heat factor
in `WeaponMods` before their Magazine slot works.

## Next

1. Jacob's laptop agent lists our mod's weapon ODF names and key values,
   and fills in the "Our mod" rows.
2. Make the "New" blasters: clone the nearest stock ODF, rename it, and
   tune its fire rate, clip and damage toward the Cold War gun's feel.
3. New blasters need meshes. Until then they can reuse the nearest stock
   model.

Sources: Cold War weapon list, Dot Esports; fire modes and handling,
callofduty.com, Dot Esports, GameWith, Gamer Journalist, PCGamesN and
Gamers Decide. Star Wars weapon names are canon names; ODF names come from
OpenBF's code.
