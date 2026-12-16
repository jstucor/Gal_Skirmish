# Loadout sync: first playtest in Instant Action Conquest

Brief for the `loadout/sync` branch. Read [AGENTS.md](../AGENTS.md) first; its
rules win over anything here. The game plan is [game-plan.md](game-plan.md).

## Goal

Make a custom loadout playable: a player builds a soldier on the loadout
screen, then spawns as that soldier in a normal **Instant Action Conquest**
match. Strike Team and the new Conquest mode don't exist yet, so this first
test uses stock IA Conquest (`"con"` in `game/src/assets.rs`).

Done when Jacob can launch the game, start IA Conquest on any map, build a
loadout and spawn with:

- the picked primary and secondary, with the attachments' stat changes
  (zoom, clip size, reload, spread);
- the lethal, tactical and field ability in the item slots;
- the passives' health, speed and energy changes.

Stock IA Conquest without the feature turned on must play exactly as on
`main`.

## What already exists

All three branches are pushed to `jstucor/Gal_Skirmish`. `loadout/sync` is
cut from `loadout/screen`, which is cut from `loadout/core`.

- **`core/src/loadout.rs`** (`loadout/core`) holds the data model.
  `Catalog` (weapons, attachments, passives), `Loadout` (catalog indices in
  the Cold War layout), `Pool` and `Locks` (what a mode allows), and
  `Loadout::validate` / `or_default`. `build(base, loadout, catalog,
  weapon_classes, add)` returns a `UnitClass`: weapons that carry
  attachments are cloned, modified and registered through `add`, and
  passives are applied to the class. It is setup data only, and `step`
  never reads it.
- **`ui/src/loadout.rs`** (`loadout/screen`) holds the screen.
  `LoadoutScreen` is a presentation-only model (strings and 0..1 stat
  bars). `navigate(model, LoadoutInput)` returns the new model and a list
  of `LoadoutAction`s (`Edit`, `OpenGunsmith`, `GunsmithSlot`, `Equip`,
  `Remove`, `CloseGunsmith`, `SelectTab`, `Back`), and
  `draw_loadout(ctx, model)` paints the whole window. `sample(gunsmith)`
  gives the mockup's Breacher. `cargo run --release -p ui --example
  loadout_shot -- shots` writes PNGs of it.
- **Text roles:** the screen uses `typography::{TITLE, ITEM, BODY, HELP,
  LIST, TAG}` and the `tint::LOADOUT_*` colors. Keep every new text going
  through `ui::typography` (the guard test
  `menu_modules_take_text_styles_from_typography` enforces it). That test
  already fails on `main` because of `hud_frame_identity.rs` and
  `front/galactic.rs`. Don't add to that list.

## The approach for this test

Keep it to one machine (local play and splitscreen). LAN comes later.

### 1. Opt-in switch

Add a setting, off by default, e.g. `openbf_data` profile flag or launch
arg `--loadouts`, that turns the feature on for IA Conquest only. With it
off nothing changes. Record it in the replay or match header so a replay
reproduces the classes it was played with.

### 2. A starter catalog (game layer, not core)

New module `game/src/roster/loadout_catalog.rs` that builds a
`core::loadout::Catalog` per side from weapon classes the map already
registered (look up `Sim::weapon_classes` by ODF name the way
`game/src/roster/weapon_db.rs` does).

- Republic: rep rifle / carbine / sniper / rocket as primaries, the pistol
  as secondary, thermal detonator lethal, a second grenade type as
  tactical, a dispenser or recon item as field.
- CIS: the cis_ equivalents.
- Attachments, the same set for both sides:

  | Slot | Option | Changes |
  |---|---|---|
  | Optic | Reflex | zoom 1.25 |
  | Optic | 3× holoscope | zoom 3 |
  | Optic | 8× macroscope | zoom 8 |
  | Muzzle | Flash hider | no_flash |
  | Muzzle | Compensator | bloom 0.85 |
  | Grip | Vertical grip | bloom 0.8 |
  | Stock | Padded stock | spread 0.9 |
  | Magazine | Power cell +20 | clip +20, reload 1.1 |

- Three or four passives: +health, +speed, faster energy regen, an extra
  clip.

Every number is PROVISIONAL: name the replacement with `replace:` per
AGENTS.md. The real weapon list comes later from Jacob's weapon-variety
mod. **Never commit game data** (ODFs, meshes, extracted scripts).

### 3. Pick the loadout before the match

Show the screen after the IA map/mode is chosen and before the battle
loads, one screen per local player (splitscreen: each player's
controller). Menu-side state, not sim state.

- Fill a `ui::loadout::LoadoutScreen` from the catalog: names, attachment
  counts, and stat bars from the stock vs. fitted `WeaponClass` (normalize
  each stat across the catalog's weapons).
- Feed pad and keyboard edges into `navigate`, apply its actions to a
  `core::loadout::Loadout`, and refill the model. `Edit` needs a simple
  picker list for the row (reuse the gunsmith's option list layout).
- Validate with `Pool::open(&catalog, default)` (nothing locked for this
  test).
- Save the player's five loadouts in their profile so they survive a
  restart.

### 4. Turn each loadout into a class at match setup

Where the roster registers classes for the match (`ClassRoster::register`
in `game/src/roster.rs` ~1633), after the stock classes:

1. For each local player with a loadout, call `core::loadout::build` with
   the side's stock soldier class (the rifleman) as `base` and
   `|w| sim.add_weapon_class(w)` (`core/src/sim/state.rs` ~1482) as `add`.
2. Append the resulting class to that team's `sim.classes[team]` and record
   its index for the player's slot.
3. Make that player spawn as it: set `sim.spawn_choice[slot]` to the index
   and hide it from the class carousel for everyone else (bots and other
   players). Check `spawn_class_indices` / `spawn_class_available` in
   `core/src/sim/spawn/runtime.rs` ~1686. The cleanest option is a
   per-slot owner on the class, so that only its owner sees and picks it.
   Bots must never spawn as a player's custom class.
4. The in-match class wheel should show that player only their loadout
   (changing loadout on respawn is the next step, not this one).

Because classes are built at setup, before tick 0, the sim stays
deterministic as long as the loadouts are part of the match setup that
replays record.

### 5. Things to check in the engine

- **Item slots.** `build` puts the lethal, tactical and field ability on
  channel 1, slots 0, 1 and 2. Check how many channel-1 slots a soldier
  supports and how the HUD and the switch-item input cycle them. If only
  two work, merge the field ability into channel 1 slot 1 for now and leave
  a note.
- **Muzzle flash.** `WeaponMods::no_flash` clears `WeaponClass::flash`.
  Confirm that the render and effects code tolerates `None` for a soldier
  weapon.
- **Weapon names.** Cloned weapons are named `base+att+att`. Make sure the
  HUD weapon name lookup falls back to the base name and doesn't show the
  `+` suffix.

## Checks before pushing

- `cargo test --release -p core --lib loadout` passes.
- `cargo test --release -p ui --lib loadout` passes.
- The determinism pin is unchanged:
  `cargo test --release -p core --lib original_hash_pins_without_tracing`.
- New tests: a catalog builds for each side on one map's weapon list; a
  loadout class spawns the owning player with the fitted weapon (clip and
  zoom checked); bots never pick it; with the switch off the class list is
  unchanged.
- GPU tests only through `scripts/gpu_tests.sh` with `--test-threads=1`.
- Stage files by name. Never force-push.

## Playtest script for Jacob

1. `git checkout loadout/sync && git pull`, then build and launch the game
   as usual, with the loadout switch on.
2. Instant Action → any map → Conquest → start.
3. Build a loadout: primary with all five attachments, a secondary, the
   items and three passives. Start.
4. Check in the match:
   - the optic zoom matches the pick;
   - the clip count shows +20;
   - the item slots hold the lethal, tactical and field ability;
   - health is higher with the health passive;
   - bots spawn as normal classes;
   - quitting and restarting keeps the loadout.
5. Splitscreen: two controllers, two different loadouts, and each player
   gets their own.
6. Note anything off (wrong weapon, missing item, crash) with the blackbox
   snapshot (`openbf_data/playtest/last.json`).

## Later branches (not this one)

- Change the loadout on respawn in Conquest (through the input log, so LAN
  and replays see it).
- LAN: send each player's loadout with the host's match setup.
- `loadout/content`: the real Republic and CIS catalog from the weapon
  mod; the Republic Commando and commando droid models in place of the
  placeholder soldier; the BF2 menu font in the screenshot tool.
- Strike Team mode (everything unlocked) and Conquest role pools (locked
  slots).
