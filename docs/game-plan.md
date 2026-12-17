# Gal Skirmish game plan

Last updated: Dec 15, 2026 · Owner: Jacob

Gal Skirmish builds three modes on OpenBF: Strike Team for small player-vs-player fights, Conquest for large battles that should feel like Battlefield in Star Wars, and Galaxy Control, a Helldivers-style campaign where your squad fights the AI. Republic vs CIS comes first.

## Modes at a glance

| Mode | Who plays | Size | Maps | Units |
| --- | --- | --- | --- | --- |
| **Strike Team** | Players against each other | 2v2, 4v4, 6v6 | Small | One fully customizable soldier, everything unlocked |
| **Conquest** (includes Galactic Assault) | Players, with bots filling | 16v16 to 32v32 | Large | Roster: four roles with a class selector |
| **Galaxy Control** | Your squad against the AI | Up to 4 players vs waves | Large (the Conquest maps) | Strike Team soldiers, upgraded with the squad bank |

## Strike Team

Small, fast player-vs-player matches among friends on small maps, with every weapon and ability unlocked from the start.

- **Players:** you and your friends against each other, 2v2, 4v4 or 6v6. No bots.
- **Game types:** Hardpoint, Capture the Flag, Search and Destroy.
- **Loadouts:** one soldier, customized however you want. Nothing is locked.
- **Maps:** small maps only (see Maps).

Build notes:

- **Hardpoint** can reuse each map's command-post positions as the rotating hills.
- **Capture the Flag** already exists in OpenBF.
- **Search and Destroy** is the most new work: rounds with no respawns, a planted objective, and two bomb sites per map. Command posts can stand in for sites A and B at first.
- Small modes may need tighter play boundaries or chosen spawn points per map, so 2v2 isn't mostly walking.

## Conquest

Large-scale battles that should feel like Battlefield set in Star Wars: big maps, vehicles and starfighters, and squads fighting over objectives. Galactic Assault is merged into this mode.

- **Players:** choose your team; bots fill the rest (16v16 or 32v32).
- **Game types:** Conquest and Hardpoint.
- **Units:** the roster (see Roster).
- **Starfighters:** ships parked near each team's spawn, as in the first Battlefront. They fly over the ground map, fight each other and strafe ground targets.
- **Maps:** the largest maps available (see Maps).
- **Stretch goal: ground-to-space.** Fly from the ground battle up into a space battle on the same map without a loading screen. This is a large engine feature, so it comes after large ground maps work well.

## Galaxy Control

A Helldivers-style campaign: your squad of up to four drops onto a planet, completes one or two small objectives against endless enemy waves, and extracts. Credits go into a shared squad bank that buys upgrades, not more units.

**Rules**

- Republic vs CIS only for now; other eras later.
- Friendly fire on.
- Failing a mission costs the credits earned and the planet's liberation progress.
- One shared squad bank: the team decides together what to buy.
- Played on the large Conquest maps.

**Mission loop**

1. Pick a planet on the galaxy map. Each planet has a liberation bar.
2. Read the briefing: one or two small objectives.
3. Drop in. The enemy keeps sending waves.
4. Complete the objectives.
5. Reach the extraction point and hold it until the gunship arrives.
6. Spend credits in the armory, then pick the next planet.

**Objectives**

| Objective | Example | Built from |
| --- | --- | --- |
| Destroy | The cannon, a shield generator, a comms tower | Destructible objects |
| Hold | Defend a zone for a few minutes | Command-post capture |
| Retrieve | Grab the intel and bring it back | Capture the Flag carry |
| Escort or rescue | Get a VIP or droid to a zone | Bot following plus a zone |
| Extract | Every mission ends here | Hold zone plus a timer |

**Enemy director**

- A spawn budget that grows over time and with each objective completed.
- Cheap units (B1s) come constantly; elites (B2s, droidekas, specials) cost more; tanks (AATs) arrive as heavy drops at set points.
- Patrols that spot the squad call in a dropship of reinforcements, so staying unseen matters.
- A cap on active enemies; dead units are recycled so waves feel endless. Start around 40 and measure the frame rate on the T480 with four splitscreen views before raising it.

**Economy**

- **Per soldier:** unlock slots (second gadget, ability slot, sidearm), then fill them with weapon swaps, damage and clip upgrades, and health and armor tiers.
- **Squad call-ins:** orbital bombardment, supply drop, turret drop, AT-TE drop, medic droid. Bought once, used on a cooldown each mission.
- **Reinforcements:** a limited pool of team respawns per mission, which upgrades can raise.

**Hazards and natives** (hostile to both sides)

- Geonosis: Geonosian swarms and the acklay (check that an acklay model exists in the game data or a mod).
- Tatooine: Tuskens and the Sarlacc pit.
- Mustafar: lava flows.
- Hoth: wampas and visibility-cutting blizzards.
- Naboo: the fambaas already in OpenBF.

## Roster

Conquest uses four roles, each with a class selector screen like the 2017 Battlefront II: pick a role, then swap its weapons and abilities from that role's own list.

| Role | Job |
| --- | --- |
| Infantry | Mid-range backbone; takes objectives |
| Heavy | Holds ground; stops infantry and vehicles |
| Specialist | Long range, recon and traps |
| Officer | Supports the squad: buffs, ammo, repair |

- **Specials and faction differences** stay in the plan and will be revisited later. The earlier versions are in the archived SWBF2 Roster Overhaul doc.
- The selector and Strike Team's customization should share one loadout system: Strike Team offers the full pool, while each Conquest role offers a smaller, role-specific list.

## Maps

Most Battlefront II maps are small, so Strike Team has plenty to choose from; the gap is large maps for Conquest and Galaxy Control.

| Size | Maps so far | Used by |
| --- | --- | --- |
| Small | Tantive IV, Death Star, Coruscant, and most other Battlefront II maps | Strike Team |
| Large | Mos Eisley, Kamino, Polis Massa | Conquest, Galaxy Control |

**Overhaul**

- Add more large maps, including community-made ones, and improve the visuals of existing maps using community work.
- Check what OpenBF's mod loader and visual packs already support before converting anything.
- Tag every map small or large as it's added, so each mode's list stays current.

**Large map candidates to test**

None of these has been tried in OpenBF yet. Drop each into `openbf_data/mods/` and check what the launcher's Mods tab says (Supported, Supported with warnings, or Unsupported) before playing.

| Map or pack | What it is | Why test it | Risk in OpenBF |
| --- | --- | --- | --- |
| [Battles of the Storm](https://www.moddb.com/mods/star-wars-battlefront-2-battles-of-the-storm) (lorul1, 2015) | 5 huge maps with planetary and space battles, about 1.75 GB | The biggest scale found; closest to the Battlefield feel | High: likely custom scripting; players report missing effects |
| [Classic Battlefront XL Map Pack](https://www.moddb.com/mods/the-battlefront-project/addons/classic-battlefront-xl-map-pack) (2010) | Six first-Battlefront maps combined into extra-large maps with flyers, about 122 MB | Large ground maps with starfighters, as Conquest wants | Medium: may depend on The Battlefront Project's own side mod |
| [Star Wars Battlefront II Demake](https://www.moddb.com/mods/star-wars-battlefront-ii-demake) (by the creator of Battles of the Storm) | Recreates the 2017 Battlefront II maps in the 2005 format, from scratch-built and 2005 assets (e.g. Tatooine: Mos Eisley) | 2017-style maps without porting Frostbite assets ourselves | High: early alpha; the author warns of pop-in, see-through walls, collision and AI problems, crashes |
| [Ground to Space Example Map](https://www.moddb.com/addons/ground-to-space-example-map) (lorul1) | A small Tatooine test of ground-to-space, with source files on GameToast | Shows how the stretch goal was done in the original engine | High: the trick may rely on scripting OpenBF doesn't translate |
| [Space to Ground Map Pack 1](https://www.moddb.com/addons/utapau-orbital-attack) (Redline) and [Capital Down](https://www.moddb.com/addons/capital-down-map-pack-20) (DarthDaddy) | Hoth, Naboo and Utapau with space and sky-to-ground play | More ground-to-space examples | High, as above |

Test the Classic Battlefront XL pack first as the safest large map, then Battles of the Storm as the biggest. Load one Demake map early to see if the mod loader reports it Supported: if it does, it is the cheap route to 2017-style maps (porting Frostbite maps ourselves is weeks per map, and EA's assets must stay private).

## Asset sources

Mods whose assets we plan to use later. Check each mod's permissions
before using its files, credit the authors, and keep the assets out of
Git (AGENTS.md).

| Mod | Link | For |
|---|---|---|
| HD Graphics Mod | https://www.moddb.com/mods/hd-graphics-mod | Higher-resolution textures and models (saved 2026-12-17) |
| Star Wars Battlefront II Demake | https://www.moddb.com/mods/star-wars-battlefront-ii-demake | 2017-style maps in the 2005 format; ask the author before using them in Gal Skirmish (saved 2026-12-17) |

## Cut from earlier plans

- Zombie mode attempts: removed.
- Two fixed variants per role: replaced by the class selector.
- Map-specific unit looks: left out for now.
- The earlier roster, specials and faction tables: archived in the SWBF2 Roster Overhaul doc for later.

## Open questions

- [ ] Final name for Galaxy Control.
- [ ] Which weapons and abilities each role's selector offers.
- [ ] Credit prices and how much a mission pays.
- [ ] Which large maps to add first.
- [ ] Build order: which mode to start with.
