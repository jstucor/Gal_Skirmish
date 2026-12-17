# Playtest: loadouts (2026-12-16)

Jacob's first playtest of the loadout selector on `loadout/sync`, in
Instant Action Conquest on his T480. These notes are the work list for the
next pass. Brief: [../loadout-sync.md](../loadout-sync.md).

## Build tested

His laptop agent's local work on `loadout/sync`. That work was not on
GitHub at the time (`origin/loadout/sync` ended at the brief, `ea29ab9`).
Push it before anyone else picks this up, so the fixes below land on the
code he played.

## What worked

- The weapon and gunsmith UI looks great. Keep the layout and style as
  they are.

## What to fix

1. **The loadout does nothing to the weapon.** Picking weapons and
   attachments had no effect in the match. The picks must really change
   the soldier: the weapons in their slots, and the attachments' stat
   changes (zoom, range, clip size, reload, accuracy). Passives must change
   health, speed and energy.
   - Likely causes to check first: the soldier still spawns from the stock
     class instead of the class `core::loadout::build` makes; the built
     class is never put in `sim.classes[team]` or never chosen through
     `spawn_choice[slot]`; or the loadout is built before the team is known
     and lands on the wrong side.
   - Test it: a fitted primary's clip count, zoom and reload time in the
     match must differ from the stock weapon's (a unit test on the spawned
     unit's weapon class, plus checking it in game).
2. **Pick the loadout after choosing a team.** The flow should be: choose a
   team, then the loadout screen opens with that side's soldier and that
   side's weapon catalog. Build the class from the chosen side's base
   soldier.
3. **No new recoil for now.** Don't add recoil changes to the attachments
   yet. Recoil comes with the move to Cold War-style weapon handling
   ([../weapon-map.md](../weapon-map.md)). Range and the other existing
   stats are in scope.

## Done when

- In IA Conquest, Jacob picks a team, builds a loadout, spawns, and can see
  and feel the difference: the picked weapons in hand, the bigger clip,
  the optic's zoom, the longer range, the passive's extra health.
- Bots still spawn as the stock classes.
- With the loadout switch off, the game plays as on `main` (determinism pin
  unchanged).
