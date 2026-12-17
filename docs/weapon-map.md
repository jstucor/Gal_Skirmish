# Weapon map: Battlefront II (2005) to Black Ops Cold War

Every infantry weapon for all four factions is matched to the Black Ops
Cold War gun that plays most like it. The match tells whoever tunes a
weapon (a person or an agent) what it should feel like and which Cold War
gunsmith options it should get.

It feeds the loadout catalog (`core/src/loadout.rs`, `docs/loadout-sync.md`).
It is a reference for feel, not a source of numbers. Tune from the BF2 ODF
values and playtest; never copy Cold War stats into the game.

## Where the weapons come from

- **Stock**: shipped with Battlefront II (2005).
- **Award**: the stock medal weapons (elite rifle, precision pistol, beam
  rifle, flechette shotgun). Each faction has its own copy.
- **Our mod**: the weapons we designed for the roster overhaul (Claude Doc
  "SWBF2 Roster Overhaul", Nov 2026): SMGs, burst rifles, semi-auto
  rifles, fast and slow LMGs, revolvers, burst pistols, grenade launchers,
  the full-auto shotgun and the chain guns. Their ODFs are in Jacob's mod
  folder on his laptop. Names here are design names until that agent fills
  in the real class names.
- **Other mods**: candidates to bring in later (see the end).

## How to read it

- **ODF**: the weapon class name. ✓ means OpenBF's own code uses the name.
  ? means it's expected but unconfirmed; check it in the faction's
  `side/*.lvl`. "mod" means it's our mod's class.
- **Cold War match**: the gun whose role and handling fit best. Within a
  faction each weapon gets its own match where possible, so the guns don't
  feel the same. Across factions, a match can repeat.
- **Our slots**: which of the five attachment slots in `core::loadout`
  (`AttachSlot`) the weapon takes: Optic, Muzzle, Grip, Stock, Magazine.
- **Heat weapons**: most BF2 pistols, chain guns and LMGs overheat instead
  of using clips. On those, the Magazine slot means heat capacity. Adding
  that to `WeaponMods` is still to do.

## Star Wars only (no match, kept as they are)

These have no real Cold War counterpart. Leave them unmapped and tune them
on their own.

| Weapon | ODF | Faction |
|---|---|---|
| Wrist blaster (Super Battle Droid) | `cis_weap_inf_wrist_blaster` ✓ | CIS |
| Wrist rocket | `cis_weap_inf_wrist_rocket` ✓, `imp_weap_inf_wrist_rocket` ✓ | CIS |
| Droideka twin repeaters | `cis_weap_inf_repeater` ✓ | CIS |
| Droideka shield | `cis_weap_inf_droideka_shield` ✓ | CIS |
| Arc caster (charged electric blast that chains between targets) | `imp_weap_inf_arccaster` ✓ | Empire |
| Incinerator (Bothan flame beam) | `all_weap_inf_incinerator` ✓ | Rebels |
| Electrostaff (MagnaGuard, our mod) | mod, from `cis_weap_inf_doublesabre` ✓ | CIS |
| Fusion cutter, jetpack, jump pack, stealth | tools and movement | All |

## Republic

| Weapon | Source | ODF | Role | Cold War match | Alt | Why | Our slots |
|---|---|---|---|---|---|---|---|
| DC-15A blaster rifle | Stock | `rep_weap_inf_rifle` ✓ | Infantry A | **XM4** | M16 | The balanced default AR | All five |
| DC-15S carbine (SMG) | Our mod | mod | Infantry B | **MP5** | Milano 821 | The balanced default SMG, for Brotherhood's "standard" | Optic, Muzzle, Grip, Stock, Magazine |
| Elite rifle | Award | `rep_weap_award_rifle` ✓ | Award | **FFAR 1** | Groza | Very fast fire, two bolts at a time | All five |
| DC-15x sniper rifle | Stock | `rep_weap_inf_sniperrifle` ✓ | Specialist A | **LW3 – Tundra** | Pelington 703 | Bolt-action, very fast projectile | Optic, Muzzle, Stock, Magazine |
| Semi-auto rifle (DMR) | Our mod | mod | Specialist B | **DMR 14** | Type 63 | Standard semi-auto marksman rifle | All five |
| Beam rifle | Award | `rep_weap_award_sniper_rifle` ✓ | Award | **Swiss K31** | M82 | Powerful, fast to aim, one zoom, short range | Optic, Muzzle, Magazine |
| Gunner LMG (fast) | Our mod | mod | Heavy A | **Stoner 63** | RPD | Light, fast-firing, accurate LMG | All five (heat) |
| Demolisher LMG (slow, small blast) | Our mod | mod | Heavy B | **M60** | MG 82 | Heavy, slow-firing hard hitter; the blast is ours | Optic, Grip, Stock, Magazine (heat) |
| Z-6 chain gun | Stock (Clone Commander), our mod (ARC Trooper) | `rep_weap_inf_chaingun` ✓ | Special | **Death Machine** (scorestreak minigun) | MG 82 | Spin-up then a wall of fire, overheats | Grip, Magazine (heat) |
| Shotgun | Stock | `rep_weap_inf_shotgun` ✓ | Heavy A (our mod) | **Hauer 77** | Gallo SA12 | Pump action, big damage per shot | Muzzle, Grip, Stock, Magazine |
| Flechette shotgun | Award | `rep_weap_award_shotgun` ✓ | Award | **Streetsweeper** | Gallo SA12 | Fast-firing for a shotgun, one-hit to the chest | Muzzle, Grip, Magazine |
| DC-15s blaster pistol | Stock | `rep_weap_inf_pistol` ✓ | Sidearm | **1911** | — | Plain semi-auto sidearm | Optic, Muzzle, Magazine (heat) |
| DC-17 long-range pistol | Our mod | mod | Infantry B | **1911** (long barrel) | Magnum | Precise sidearm that reaches further | Optic, Muzzle, Magazine |
| Commando pistol | Stock | `rep_weap_inf_commando_pistol` ✓ | Jet Trooper | **Magnum** | — | Heavier and slower than the DC-15s | Optic, Muzzle, Magazine (heat) |
| Revolver | Our mod | mod | Officer B | **Magnum** | — | A revolver | Optic, Muzzle |
| Precision pistol | Award | `rep_weap_award_pistol` ✓ | Award | **AMP63** | — | Fast-firing, very accurate pistol | Optic, Muzzle, Magazine |
| Dual pistols | Our mod | mod | Jump Trooper (Float) | **1911 with Akimbo** | AMP63 Akimbo | Cold War's dual-wield pistol attachment | Muzzle, Magazine |
| PLX rocket launcher | Stock | `rep_weap_inf_rocket_launcher` ✓ | Heavy B | **Cigma 2** | RPG-7 | Lock-on launcher | Optic only |
| Fast-firing rocket launcher | Our mod | mod | Jump Trooper (Float), Clone Commander | **Cigma 2** (fast reload) | RPG-7 | The PLX with a quicker reload | Optic, Magazine |
| Guided rocket launcher | Award | `rep_weap_award_rocket_launcher` ✓ | Award | **RPG-7** | Cigma 2 | Steered rocket | Optic only |
| Grenade launcher | Our mod | mod | Officer A | **M79** | — | Single-shot arcing explosive; 2× vehicle damage is ours | Optic, Magazine |
| EMP launcher | Stock | `rep_weap_inf_emp_launcher` ✓ | Jet Trooper | **R1 Shadowhunter** (explosive bolts) | M79 | Several explosive shots per clip | Optic, Magazine |
| V-1 thermal detonator | Stock | `rep_weap_inf_thermaldetonator` ✓ | Lethal | **Frag** | Semtex | | — |
| Mines | Stock | `rep_weap_inf_mine_dispenser` ✓ | Lethal | **Proximity Mine** | — | | — |
| Detpack | Stock | `rep_weap_inf_detpack` ✓ | Lethal | **C4** | — | | — |
| Auto-turret | Stock | `rep_weap_inf_autoturret_dispenser` ✓ | Field | **Sentry Turret** | — | | — |
| Health and ammo dispenser | Stock | `rep_weap_inf_equip_sm` ✓ | Field | **Assault Pack** | — | | — |
| Recon droid | Stock | `rep_weap_inf_remotedroid` ✓ | Field | **RC-XD** | — | Remote, shoots, self-destructs | — |

## CIS

| Weapon | Source | ODF | Role | Cold War match | Alt | Why | Our slots |
|---|---|---|---|---|---|---|---|
| E-5 blaster rifle (B1) | Stock | `cis_weap_inf_rifle` ✓ | Infantry A | **AK-47** | QBZ-83 | Endless Numbers' bigger-clip AR; the B1 placeholder's rifle | All five |
| 3-burst rifle | Our mod | mod | Infantry B | **M16** | CARV.2 | Three-round burst tactical rifle | All five |
| Elite rifle | Award | `cis_weap_award_rifle` ✓ | Award | **FFAR 1** | Groza | | All five |
| Sniper rifle | Stock | `cis_weap_inf_sniperrifle` ✓ | Specialist A | **Pelington 703** | LW3 – Tundra | Bolt-action; differs from the Republic | Optic, Muzzle, Stock, Magazine |
| Semi-auto rifle (larger magazine) | Our mod | mod | Specialist B | **CARV.2** | Type 63 | Tactical rifle with a very large magazine | All five |
| Beam rifle | Award | `cis_weap_award_sniper_rifle` ✓ | Award | **Swiss K31** | M82 | | Optic, Muzzle, Magazine |
| Gunner LMG (slow to overheat) | Our mod | mod | Heavy A | **RPD** | Stoner 63 | Long belt, keeps firing | All five (heat) |
| Demolisher LMG | Our mod | mod | Heavy B | **M60** | MG 82 | | Optic, Grip, Stock, Magazine (heat) |
| Shotgun | Stock | `cis_weap_inf_shotgun` ✓ | Heavy A (our mod) | **Gallo SA12** | Hauer 77 | Semi-auto shotgun; differs from the Republic | Muzzle, Grip, Stock, Magazine |
| Flechette shotgun | Award | `cis_weap_award_shotgun` ✓ | Award | **Streetsweeper** | Gallo SA12 | | Muzzle, Grip, Magazine |
| E-5 blaster pistol | Stock | `cis_weap_inf_pistol` ✓ | Sidearm | **1911** | — | | Optic, Muzzle, Magazine (heat) |
| 3-burst pistol | Our mod | mod | Infantry B, Officer B | **Diamatti** | — | Burst pistol | Optic, Muzzle, Magazine |
| Tri-shot | Stock | `cis_weap_inf_wrist_trishot` ✓ | Super Battle Droid | **Marshal** (shotgun pistol) | — | Three bolts in a spread per shot | Magazine (heat) |
| Precision pistol | Award | `cis_weap_award_pistol` ✓ | Award | **AMP63** | — | | Optic, Muzzle, Magazine |
| E-60R missile launcher | Stock | `cis_weap_inf_rocket_launcher` ✓ | Heavy B | **RPG-7** | Cigma 2 | | Optic only |
| Bulldog RLR (several curving rockets) | Stock | `cis_weap_inf_bulldog` ✓ | MagnaGuard | **RPG-7** | Cigma 2 | | Optic only |
| Guided rocket launcher | Award | `cis_weap_award_rocket_launcher` ✓ | Award | **RPG-7** | Cigma 2 | | Optic only |
| Grenade launcher (faster fire) | Our mod | mod | Officer A | **M79** | — | | Optic, Magazine |
| Radiation launcher (lingering blast) | Stock | `cis_weap_inf_mortar_launcher` ✓ | MagnaGuard | **M79** | Molotov | | Optic, Magazine |
| Thermal detonator | Stock | `cis_weap_inf_thermaldetonator` ✓ | Lethal | **Frag** | Semtex | | — |
| Mines | Stock | `cis_weap_inf_mine_dispenser` ✓ | Lethal | **Proximity Mine** | — | | — |
| Detpack | Stock | `cis_weap_inf_detpack` ✓ | Lethal | **C4** | — | | — |
| Neuro poison | Stock | `cis_weap_inf_debuff_poison` ✓ | Tactical | **Nova Gas** | Gas Mine | Damage over time in an area | — |
| Auto-turret | Stock | `cis_weap_inf_autoturret_dispenser` ✓ | Field | **Sentry Turret** | — | | — |
| Health and ammo dispenser | Stock | `cis_weap_inf_equip_med` ✓ | Field | **Assault Pack** | — | | — |
| Recon droid | Stock | `cis_weap_inf_remotedroid` ✓ | Field | **RC-XD** | — | | — |

## Empire

| Weapon | Source | ODF | Role | Cold War match | Alt | Why | Our slots |
|---|---|---|---|---|---|---|---|
| E-11 blaster rifle | Stock | `imp_weap_inf_rifle` ✓ | Infantry A | **Krig 6** | EM2 | Iron Discipline's most accurate AR | All five |
| 5-burst rifle | Our mod | mod | Infantry B | **M16** (5-round burst) | CARV.2 | Burst tactical rifle; five-round burst is ours | All five |
| Elite rifle | Award | `imp_weap_award_rifle` ✓ | Award | **FFAR 1** | Groza | | All five |
| Scout sniper rifle | Stock | `imp_weap_inf_sniperrifle` ✓ | Specialist A | **ZRG 20mm** | M82 | Longest zoom, heaviest hit | Optic, Muzzle, Stock, Magazine |
| Semi-auto rifle (highest damage) | Our mod | mod | Specialist B | **AUG** | DMR 14 | Hard-hitting semi-auto | All five |
| Beam rifle | Award | `imp_weap_award_sniper_rifle` ✓ | Award | **Swiss K31** | M82 | | Optic, Muzzle, Magazine |
| DLT-19 gunner LMG (fast) | Our mod | mod | Heavy A | **MG 82** | RPD | MG3-style fast LMG, like the film's MG 34-based DLT-19 | All five (heat) |
| Demolisher LMG | Our mod | mod | Heavy B | **M60** | MG 82 | | Optic, Grip, Stock, Magazine (heat) |
| Enforcer chain gun | Our mod | mod | Dark Trooper (Enforcer) | **Death Machine** | MG 82 | Faster fire, tighter spread than the Republic's | Grip, Magazine (heat) |
| Shotgun | Stock | `imp_weap_inf_shotgun` ✓ | Heavy A (our mod) | **Hauer 77** | Gallo SA12 | | Muzzle, Grip, Stock, Magazine |
| Full-auto shotgun | Our mod | mod | Officer (Regulator) | **Streetsweeper** | Gallo SA12 | Rapid-fire drum shotgun | Muzzle, Grip, Magazine |
| Flechette shotgun | Award | `imp_weap_award_shotgun` ✓ | Award | **Gallo SA12** | Streetsweeper | | Muzzle, Grip, Magazine |
| Blast cannon | Award | `imp_weap_award_blast_cannon` ✓ | Award | **.410 Ironhide** | Hauer 77 | Five or six bolts at once, short range | Muzzle, Grip, Magazine |
| Blaster pistol | Stock | `imp_weap_inf_pistol` ✓ | Sidearm | **1911** | — | | Optic, Muzzle, Magazine (heat) |
| 5-burst pistol | Our mod | mod | Infantry B, Officer B, Dark Troopers | **Diamatti** (5-round burst) | — | | Optic, Muzzle, Magazine |
| Commando pistol | Stock | `imp_weap_inf_commando_pistol` ✓ | Special | **Magnum** | — | | Optic, Muzzle, Magazine (heat) |
| Sonic blaster (short range, 7 per clip) | Stock | `imp_weap_inf_sonic_blaster` ✓ | Officer | **Marshal** (shotgun pistol) | — | Short-range spread sidearm | Magazine |
| Precision pistol | Award | `imp_weap_award_pistol` ✓ | Award | **AMP63** | — | | Optic, Muzzle, Magazine |
| Rocket launcher | Stock | `imp_weap_inf_rocket_launcher` ✓ | Heavy B, Striker | **RPG-7** | Cigma 2 | | Optic only |
| Guided rocket launcher | Award | `imp_weap_award_rocket_launcher` ✓ | Award | **Cigma 2** | RPG-7 | | Optic only |
| Mortar launcher (5 per clip) | Stock | `imp_weap_inf_mortar_launcher` ✓ | Officer A | **M79** | — | | Optic, Magazine |
| Thermal detonator | Stock | `imp_weap_inf_thermaldetonator` ✓ | Lethal | **Frag** | Semtex | | — |
| Mines | Stock | `imp_weap_inf_mine_dispenser` ✓ | Lethal | **Proximity Mine** | — | | — |
| Detpack | Stock | `imp_weap_inf_detpack` ✓ | Lethal | **C4** | — | | — |
| Time bomb | Stock | `imp_weap_inf_timebomb` ✓ | Lethal | **C4** (fused) | — | Fixed fuse instead of remote | — |
| Auto-turret | Stock | `imp_weap_inf_autoturret_dispenser` ✓ | Field | **Sentry Turret** | — | | — |
| Recon droid | Stock | `imp_weap_inf_remotedroid` ✓ | Field | **RC-XD** | — | | — |

## Rebels

| Weapon | Source | ODF | Role | Cold War match | Alt | Why | Our slots |
|---|---|---|---|---|---|---|---|
| Blaster rifle | Stock | `all_weap_inf_rifle` ✓ | Infantry A | **Groza** | QBZ-83 | Guerrilla's fastest-firing AR | All five |
| SMG | Our mod | mod | Infantry B | **MAC-10** | AK-74u | Very fast, close-range SMG | Optic, Muzzle, Grip, Stock, Magazine |
| Bothan SMG | Our mod | mod | Bothan Spy | **LC10** | MAC-10 | Second SMG so the spy differs from Infantry B | Optic, Muzzle, Grip, Stock, Magazine |
| Elite rifle | Award | `all_weap_award_rifle` ✓ | Award | **FFAR 1** | Groza | | All five |
| Sniper rifle | Stock | `all_weap_inf_sniperrifle` ✓ | Specialist A | **M82** | Pelington 703 | Semi-auto sniper: fastest follow-up | Optic, Muzzle, Stock, Magazine |
| Semi-auto rifle (fastest follow-up) | Our mod | mod | Specialist B | **Type 63** | DMR 14 | Quick semi-auto | All five |
| Beam rifle | Award | `all_weap_award_sniper_rifle` ✓ | Award | **Swiss K31** | — | | Optic, Muzzle, Magazine |
| Gunner LMG (fast) | Our mod | mod | Heavy A | **Stoner 63** | RPD | | All five (heat) |
| Demolisher LMG | Our mod | mod | Heavy B | **M60** | MG 82 | | Optic, Grip, Stock, Magazine (heat) |
| Wookiee chain gun (tight spread) | Our mod | mod | Wookiee Heavy | **Death Machine** | MG 82 | | Grip, Magazine (heat) |
| Shotgun | Stock | `all_weap_inf_shotgun` ✓ | Heavy A (our mod) | **.410 Ironhide** | Hauer 77 | Semi-auto tube shotgun; differs from the other three | Muzzle, Grip, Stock, Magazine |
| Flechette shotgun | Award | `all_weap_award_shotgun` ✓ | Award | **Streetsweeper** | Gallo SA12 | | Muzzle, Grip, Magazine |
| Blast cannon | Award | `all_weap_award_blast_cannon` ✓ | Award | **.410 Ironhide** | Hauer 77 | | Muzzle, Grip, Magazine |
| DL-44 blaster pistol | Stock | `all_weap_inf_pistol` ✓ | Sidearm | **Magnum** | 1911 | Heavy blaster pistol | Optic, Muzzle, Magazine (heat) |
| Long-range pistol | Our mod | mod | Infantry B | **1911** (long barrel) | — | | Optic, Muzzle, Magazine |
| Revolver | Our mod | mod | Officer B | **Magnum** | — | | Optic, Muzzle |
| Two fast pistols | Our mod | mod | Rebel Commander | **AMP63 with Akimbo** | — | | Muzzle, Magazine |
| Precision pistol | Award | `all_weap_award_pistol` ✓ | Award | **AMP63** | — | | Optic, Muzzle, Magazine |
| Bowcaster (charge for fewer, stronger bolts) | Stock | `all_weap_inf_bowcaster` ✓ | Wookiee | **R1 Shadowhunter** (crossbow) | — | Crossbow with a charged shot | Optic, Magazine |
| Rocket launcher | Stock | `all_weap_inf_rocket_launcher` ✓ | Heavy B | **Cigma 2** | RPG-7 | | Optic only |
| Guided rocket launcher | Award | `all_weap_award_rocket_launcher` ✓ | Award | **RPG-7** | Cigma 2 | | Optic only |
| Grenade launcher (5 per clip) | Stock (Wookiee), our mod (Officer A) | `all_weap_inf_mortar_launcher` ✓ | Officer A | **M79** | — | 2.5× vehicle damage is ours | Optic, Magazine |
| Thermal detonator | Stock | `all_weap_inf_thermaldetonator` ✓ | Lethal | **Frag** | Semtex | | — |
| Mines | Stock | `all_weap_inf_mine_dispenser` ✓ | Lethal | **Proximity Mine** | — | | — |
| Detpack | Stock | `all_weap_inf_detpack` ✓ | Lethal | **C4** | — | | — |
| Time bomb (5 s fuse) | Stock | `all_weap_inf_timebomb` ✓ | Lethal | **C4** (fused) | — | | — |
| Auto-turret | Stock | `all_weap_inf_autoturret_dispenser` ✓ | Field | **Sentry Turret** | — | | — |
| Health and ammo dispenser | Stock | `all_weap_inf_equip_med` ✓ | Field | **Assault Pack** | — | | — |
| Recon droid | Stock | `all_weap_inf_remotedroid` ✓ | Field | **RC-XD** | — | | — |

## Coverage

With our mod's weapons, every Cold War primary type has blasters on every
faction:

| Cold War type | Republic | CIS | Empire | Rebels |
|---|---|---|---|---|
| Assault rifle | DC-15A | E-5 | E-11 | Blaster rifle |
| SMG | DC-15S | — | — | SMG, Bothan SMG |
| Tactical rifle | DMR | 3-burst, DMR | 5-burst, DMR | DMR |
| LMG | Gunner, Demolisher | Gunner, Demolisher | Gunner, Demolisher | Gunner, Demolisher |
| Sniper | DC-15x, beam rifle | Sniper, beam rifle | Scout sniper, beam rifle | Sniper, beam rifle |
| Shotgun | Shotgun, flechette | Shotgun, flechette | Shotgun, full-auto, flechette, blast cannon | Shotgun, flechette, blast cannon |
| Pistol | 4 | 3 | 4 | 4 |
| Launcher | PLX, fast RPG, GL, EMP | E-60R, Bulldog, GL, radiation | Rocket, mortar | Rocket, GL, bowcaster |

Gaps: the CIS and the Empire have no SMG. By design they use burst rifles
in that slot. If Strike Team wants an SMG on every side, the first picks
from other mods are an E-5s-style compact for the CIS (Cold War match
**AK-74u**) and an E-11 carbine for the Empire (**KSP 45**, a burst SMG).

## Attachments

Cold War has eight attachment categories, and a gun takes up to five
attachments (eight with the Gunfighter wildcard). Ours has five slots.

| Cold War category | Our slot | What it changes in Cold War | Our fields | Status |
|---|---|---|---|---|
| Optic | Optic | Zoom level, aim speed | `zoom` | Have |
| Muzzle | Muzzle | Recoil, flash, sound, range | `no_flash`, `range` | Have (no new recoil for now) |
| Underbarrel | Grip | Recoil, aim stability | `bloom`, `recover` | Have |
| Stock | Stock | Aim stability, movement | `spread` | Have |
| Magazine | Magazine | Capacity, reload speed | `clip`, `reload` (heat: add) | Have; heat missing |
| Barrel | (proposed) | Damage range, velocity, aim speed | `range`, `falloff` | Not yet a slot |
| Body | (proposed) | Lasers, hip accuracy, sprint-to-fire | hip `spread` | Not yet a slot |
| Handle | (proposed) | Aim speed, sprint-to-fire, flinch | needs aim-time fields | Not yet a slot |

Recoil changes wait for the move to Cold War-style weapon handling
(playtest note, 2026-12-16).

Blaster names for the Cold War attachment roles:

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
| Heat sink | Cryo coil (more shots before overheat) |
| Foregrip | Vertical grip |
| Padded or raider stock | Padded stock / skeleton stock |
| Akimbo | Dual wield (pistols) |

## Cold War weapons for reference

This is the full Cold War multiplayer list. Bold marks a weapon used above.

- **Assault rifles:** **XM4**, **AK-47**, **Krig 6**, **QBZ-83**, **FFAR 1**, **Groza**, FARA 83, C58, **EM2**, Grav, Vargo 52
- **SMGs:** **MP5**, **Milano 821**, **AK-74u**, **KSP 45**, Bullfrog, **MAC-10**, **LC10**, PPSh-41, OTs 9, TEC-9, LAPA, UGR
- **Tactical rifles:** **Type 63**, **M16**, **AUG**, **DMR 14**, **CARV.2**
- **LMGs:** **Stoner 63**, **RPD**, **M60**, **MG 82**
- **Sniper rifles:** **Pelington 703**, **LW3 – Tundra**, **M82**, **ZRG 20mm**, **Swiss K31**
- **Pistols:** **1911**, **Magnum**, **Diamatti**, **AMP63**, **Marshal**
- **Shotguns:** **Hauer 77**, **Gallo SA12**, **Streetsweeper**, **.410 Ironhide**
- **Launchers:** **Cigma 2**, **RPG-7**
- **Special:** **M79**, **R1 Shadowhunter**, Ballistic Knife, Nail Gun
- **Scorestreak:** **Death Machine**, **RC-XD**

Not yet used, and free for new weapons: FARA 83, C58, Grav, Vargo 52,
Bullfrog, PPSh-41, OTs 9, TEC-9, LAPA, UGR.

## Next

1. Jacob's laptop agent lists our mod's real weapon ODF names and their
   key values (clip, fire rate, heat) from his mod folder. Replace "mod"
   in the ODF column with them.
2. Check the stock values (clip, heat, fire rate) against the ODFs; the
   behavior notes come from fan guides.
3. Look for BF2 classic mods with Clone Wars and Galactic Civil War
   blasters (DC-17m, E-5s, DC-15LE, E-11 carbine and others) that OpenBF's
   mod loader reports as Supported, for the gaps and the unused Cold War
   guns.

Sources: Cold War weapon list, Dot Esports; gunsmith categories, Charlie
Intel and the Call of Duty loadouts guide; BF2 kits and award weapons, the
Cyberly BF2 walkthrough and Giant Bomb; DLT-19 lineage, IMFDb. ODF names
from OpenBF's code.
