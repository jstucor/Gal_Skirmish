//! `[ours]` The loadout catalog of one side (`docs/loadout-sync.md` §2): the
//! weapons, attachments and passives a custom soldier is built from, taken
//! from the classes the side already fields on the map, and the soldier
//! class each local player's loadout becomes at match setup (§4).
//!
//! The catalog is read off a [`FactionRoster`], so it holds whatever the
//! side's own classes carry on this map (its rifleman's rifle, its sniper's
//! rifle, its engineer's dispenser). A loadout is saved by NAME
//! ([`NamedLoadout`]): the indices of a [`Catalog`] are this map's, the names
//! are the same on every map of the side, and a name the map does not carry
//! falls back to the default pick.
//!
//! Every attachment and passive value here is PROVISIONAL (`docs/loadout-sync.md`
//! §2; replace: the weapon-variety mod's catalog, `loadout/content`).

use super::{ClassRoster, FactionRoster};
use core::loadout::{
    AttachSlot, AttachmentDef, Armed, Catalog, Loadout, PassiveDef, Pool, SoldierMods,
    WeaponDef, WeaponMods, WeaponRole,
};
use core::weapon::WeaponClass;
use serde::{Deserialize, Serialize};

/// The loadouts each player keeps per army (the screen's tabs).
pub const SAVED_LOADOUTS: usize = 5;

/// A weapon pick and its attachments, by name.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct NamedArmed {
    pub weapon: String,
    #[serde(default)]
    pub attachments: Vec<String>,
}

/// A [`Loadout`] by name, as the profile keeps it and the match setup
/// carries it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct NamedLoadout {
    pub name: String,
    pub primary: NamedArmed,
    #[serde(default)]
    pub secondary: Option<NamedArmed>,
    #[serde(default)]
    pub lethal: Option<String>,
    #[serde(default)]
    pub tactical: Option<String>,
    #[serde(default)]
    pub field: Option<String>,
    #[serde(default)]
    pub passives: Vec<String>,
}

/// One local player's loadout for each army of the match, by faction key
/// (`rep`, `cis`, `imp`, `all`): the side the player picks at the spawn
/// screen decides which one is worn.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SeatLoadouts {
    /// The player's sim slot (0 the first local player, 1.. splitscreen).
    pub slot: u8,
    pub armies: Vec<(String, NamedLoadout)>,
}

impl SeatLoadouts {
    pub fn for_faction(&self, faction: &str) -> Option<&NamedLoadout> {
        self.armies
            .iter()
            .find(|(f, _)| f.eq_ignore_ascii_case(faction))
            .map(|(_, l)| l)
    }
}

/// What a catalog weapon is drawn as: its HUD row, its third-person model
/// and its first-person one, and its animation bank.
#[derive(Clone, Debug, Default)]
pub struct WeaponLook {
    pub hud: crate::walk::WeaponHud,
    pub geometry: Option<String>,
    pub first_person: crate::first_person::FpWeapon,
    pub bank: Option<String>,
    pub fallback_bank: Option<String>,
}

/// One side's catalog. `catalog.weapons[i].class` is `i`: an index into
/// [`SideCatalog::weapons`], this catalog's own stock copies, until
/// [`SideCatalog::bind`] points them at `Sim::weapon_classes`.
#[derive(Clone, Debug)]
pub struct SideCatalog {
    pub faction: String,
    pub catalog: Catalog,
    pub weapons: Vec<WeaponClass>,
    pub looks: Vec<WeaponLook>,
    /// The display name of each catalog weapon.
    pub labels: Vec<String>,
    /// The soldier a loadout is worn by: the side's fill class.
    pub base_label: String,
    /// The fill class's health, run speed and energy regeneration: what the
    /// passives move.
    pub base_health: f32,
    pub base_speed: f32,
    pub base_energy_restore: f32,
    pub default: Loadout,
    /// The game whose side folders hold the models (`bf1`/`bf2`): the map's.
    pub game: String,
    /// The fill class's soldier model and animation family, for the
    /// screen's picture of the soldier (`crate::loadout_portrait`).
    pub base_geometry: Option<String>,
    pub base_family: String,
}

/// "rep_weap_inf_rocket_launcher" → "Rocket Launcher".
pub fn weapon_label(name: &str) -> String {
    let base = name.split('+').next().unwrap_or(name);
    let tail = base
        .rsplit_once("weap_")
        .map_or(base, |(_, t)| t)
        .trim_start_matches("inf_")
        .trim_start_matches("award_");
    // Words the disc runs together ("thermaldetonator").
    const JOINED: [(&str, &str); 8] = [
        ("thermaldetonator", "thermal_detonator"),
        ("fusioncutter", "fusion_cutter"),
        ("healthdispenser", "health_dispenser"),
        ("ammodispenser", "ammo_dispenser"),
        ("timebomb", "time_bomb"),
        ("landmine", "land_mine"),
        ("recondroid", "recon_droid"),
        ("autoturret", "auto_turret"),
    ];
    let mut tail = tail.to_ascii_lowercase();
    for (joined, split) in JOINED {
        tail = tail.replace(joined, split);
    }
    tail.split('_')
        .filter(|w| !w.is_empty())
        .map(|w| {
            let mut c = w.chars();
            c.next().map_or(String::new(), |f| {
                f.to_ascii_uppercase().to_string() + c.as_str()
            })
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// A weapon the catalog never offers: a hero's, an award's, a melee one.
fn excluded(w: &WeaponClass) -> bool {
    w.saber.is_some()
        || w.force.is_some()
        || w.saber_throw.is_some()
        || w.melee_class
        || w.unlock_medal().is_some()
}

/// A class the catalog never reads: a hero, a droideka.
fn excluded_class(c: &ClassRoster) -> bool {
    c.droideka.is_some() || c.class.contains("_hero_") || excluded(&c.weapon)
}

/// The attachments, the same for every side (`docs/loadout-sync.md` §2).
/// PROVISIONAL; replace: the weapon-variety mod's attachments
/// (`loadout/content`).
fn attachments() -> Vec<AttachmentDef> {
    let at = |name: &str, slot, mods| AttachmentDef {
        name: name.into(),
        slot,
        mods,
    };
    let m = WeaponMods::default;
    vec![
        at(
            "Reflex Sight",
            AttachSlot::Optic,
            WeaponMods {
                zoom: Some(1.25),
                ..m()
            },
        ),
        at(
            "3x Holoscope",
            AttachSlot::Optic,
            WeaponMods {
                zoom: Some(3.0),
                ..m()
            },
        ),
        at(
            "8x Macroscope",
            AttachSlot::Optic,
            WeaponMods {
                zoom: Some(8.0),
                ..m()
            },
        ),
        at(
            "Flash Hider",
            AttachSlot::Muzzle,
            WeaponMods {
                no_flash: true,
                ..m()
            },
        ),
        at(
            "Compensator",
            AttachSlot::Muzzle,
            WeaponMods {
                bloom: 0.85,
                ..m()
            },
        ),
        at(
            "Vertical Grip",
            AttachSlot::Grip,
            WeaponMods {
                bloom: 0.8,
                ..m()
            },
        ),
        at(
            "Padded Stock",
            AttachSlot::Stock,
            WeaponMods {
                spread: 0.9,
                ..m()
            },
        ),
        at(
            "Power Cell +20",
            AttachSlot::Magazine,
            WeaponMods {
                clip: 20,
                reload: 1.1,
                ..m()
            },
        ),
    ]
}

/// The passives. PROVISIONAL; replace: the Strike Team playtest tuning
/// pass (`core::loadout`).
fn passives() -> Vec<PassiveDef> {
    let p = |tier: u8, name: &str, mods| PassiveDef {
        name: name.into(),
        mods,
        tier,
    };
    let m = SoldierMods::default;
    // OURS (the maintainer, 2026-12-16): the armor perk (Perk 1) trades
    // something for what it gives, except the blast padding; Perks 2 and 3
    // are plain gains. Every value PROVISIONAL; replace: the loadout
    // playtest tuning pass.
    vec![
        p(1, "Heavy Plating", SoldierMods {
            max_health: 100.0,
            speed: 0.9,
            ..m()
        }),
        p(1, "Scout Armor", SoldierMods {
            max_health: -50.0,
            speed: 1.12,
            ..m()
        }),
        p(1, "Blast Padding", SoldierMods {
            blast_scale: 0.6,
            ..m()
        }),
        p(2, "Stim Regulator", SoldierMods {
            energy_restore: 1.5,
            ..m()
        }),
        p(2, "Long Stride", SoldierMods {
            sprint_energy: 0.6,
            ..m()
        }),
        p(2, "Mine Sense", SoldierMods {
            immune_to_mines: true,
            ..m()
        }),
        p(3, "Bandolier", SoldierMods {
            extra_clips: 1,
            ..m()
        }),
        p(3, "Power Cell", SoldierMods {
            energy_bar: 50.0,
            ..m()
        }),
    ]
}

/// The role a class's channel-1 item fills.
/// Field: what supports (a dispenser, an auto-turret, a recon droid, a
/// repair tool, an officer's buff). Tactical: a mine. Lethal: the rest that
/// is thrown (grenades, detpacks). Tactical too: anything else fired from
/// the item slot (the CIS wrist rocket).
fn item_role(w: &WeaponClass) -> WeaponRole {
    if w.dispenser.is_some()
        || w.turret.is_some()
        || w.remote.is_some()
        || w.repair.is_some()
        || w.ability.is_some()
    {
        WeaponRole::Field
    } else if w.mine.is_some() {
        WeaponRole::Tactical
    } else if w.thrown.is_some() {
        WeaponRole::Lethal
    } else {
        WeaponRole::Tactical
    }
}

/// The attachment slots of a weapon in `role`: five on a primary, three on
/// a secondary (no grip, no stock), none on an item.
fn slots(role: WeaponRole) -> Vec<AttachSlot> {
    match role {
        WeaponRole::Primary => AttachSlot::ALL.to_vec(),
        WeaponRole::Secondary => vec![AttachSlot::Optic, AttachSlot::Muzzle, AttachSlot::Magazine],
        _ => Vec::new(),
    }
}

impl SideCatalog {
    /// The catalog of `roster`'s side: every class's primary as a primary,
    /// its other channel-0 weapons as secondaries (a repair tool as a field
    /// ability), and its channel-1 items by what they do. Each weapon once,
    /// in roster order, so the fill class's picks come first.
    pub fn from_roster(roster: &FactionRoster) -> SideCatalog {
        let mut cat = SideCatalog {
            faction: roster.faction.clone(),
            catalog: Catalog {
                weapons: Vec::new(),
                attachments: attachments(),
                passives: passives(),
            },
            weapons: Vec::new(),
            looks: Vec::new(),
            labels: Vec::new(),
            base_label: roster.fill_class().label.clone(),
            base_health: roster.fill_class().max_health,
            base_speed: roster.fill_class().consts.max_speed,
            base_energy_restore: roster.fill_class().consts.energy_restore,
            default: Loadout::default(),
            game: crate::roster::faction_game(&roster.faction)
                .unwrap_or("bf2")
                .to_owned(),
            base_geometry: roster.fill_class().geometry.clone(),
            base_family: roster.fill_class().anim.family.clone(),
        };
        let bank = |c: &ClassRoster, w: &str| {
            let find = |list: &[(String, String)]| {
                list.iter()
                    .find(|(n, _)| n.eq_ignore_ascii_case(w))
                    .map(|(_, b)| b.clone())
            };
            (find(&c.anim.banks), find(&c.anim.fallback_banks))
        };
        let push = |cat: &mut SideCatalog, w: &WeaponClass, role, clips, look: WeaponLook| {
            if excluded(w) || cat.weapons.iter().any(|k| k.name == w.name) {
                return;
            }
            let i = cat.weapons.len();
            cat.catalog.weapons.push(WeaponDef {
                name: w.name.clone(),
                role,
                class: i,
                clips,
                slots: slots(role),
            });
            cat.labels.push(weapon_label(&w.name));
            cat.weapons.push(w.clone());
            cat.looks.push(look);
        };
        let classes: Vec<&ClassRoster> = roster.classes.iter().filter(|c| !excluded_class(c)).collect();
        // Primaries first, then the rest, so each list is in class order.
        for c in &classes {
            let (b, fb) = bank(c, &c.weapon.name);
            let look = WeaponLook {
                hud: c.weapon_hud.clone(),
                geometry: c.weapon_geometry.clone(),
                first_person: c.first_person_weapon.clone(),
                bank: b,
                fallback_bank: fb,
            };
            push(&mut cat, &c.weapon, WeaponRole::Primary, c.total_clips, look);
        }
        for c in &classes {
            for h in &c.held {
                let role = match h.channel {
                    0 if h.weapon.repair.is_some() => WeaponRole::Field,
                    0 => WeaponRole::Secondary,
                    _ => item_role(&h.weapon),
                };
                let (b, fb) = bank(c, &h.weapon.name);
                let look = WeaponLook {
                    hud: h.hud.clone(),
                    geometry: h.geometry.clone(),
                    first_person: h.first_person.clone(),
                    bank: b,
                    fallback_bank: fb,
                };
                push(&mut cat, &h.weapon, role, h.clips, look);
            }
        }
        cat.default = cat.default_loadout();
        cat
    }

    fn first(&self, role: WeaponRole) -> Option<u16> {
        self.catalog
            .weapons
            .iter()
            .position(|w| w.role == role)
            .map(|i| i as u16)
    }

    /// The fill class's primary, the first secondary and the first of each
    /// item, no attachments and no passives.
    fn default_loadout(&self) -> Loadout {
        Loadout {
            name: "Custom".into(),
            primary: Armed {
                weapon: self.first(WeaponRole::Primary).unwrap_or(0),
                attachments: Vec::new(),
            },
            secondary: self.first(WeaponRole::Secondary).map(|weapon| Armed {
                weapon,
                attachments: Vec::new(),
            }),
            lethal: self.first(WeaponRole::Lethal),
            tactical: self.first(WeaponRole::Tactical),
            field: self.first(WeaponRole::Field),
            passives: Vec::new(),
        }
    }

    /// Everything open, nothing locked (`docs/loadout-sync.md` §3).
    pub fn pool(&self) -> Pool {
        Pool::open(&self.catalog, self.default.clone())
    }

    pub fn has_primary(&self) -> bool {
        self.first(WeaponRole::Primary).is_some()
    }

    fn weapon(&self, name: &str, role: WeaponRole) -> Option<u16> {
        self.catalog
            .weapons
            .iter()
            .position(|w| w.role == role && w.name.eq_ignore_ascii_case(name))
            .map(|i| i as u16)
    }

    fn attachment(&self, name: &str) -> Option<u16> {
        self.catalog
            .attachments
            .iter()
            .position(|a| a.name.eq_ignore_ascii_case(name))
            .map(|i| i as u16)
    }

    fn passive(&self, name: &str) -> Option<u16> {
        self.catalog
            .passives
            .iter()
            .position(|p| p.name.eq_ignore_ascii_case(name))
            .map(|i| i as u16)
    }

    /// `named` in this catalog's indices: a weapon the map does not carry is
    /// the default pick, an attachment or a passive it does not know is
    /// dropped. The result is validated, so it always builds.
    pub fn resolve(&self, named: &NamedLoadout) -> Loadout {
        let d = &self.default;
        let armed = |a: &NamedArmed, role| {
            self.weapon(&a.weapon, role).map(|weapon| Armed {
                weapon,
                attachments: a
                    .attachments
                    .iter()
                    .filter_map(|n| self.attachment(n))
                    .collect(),
            })
        };
        let item = |n: &Option<String>, role, fallback: Option<u16>| match n {
            Some(n) => self.weapon(n, role).or(fallback),
            None => None,
        };
        let mut passives: Vec<u16> = Vec::new();
        for p in named.passives.iter().filter_map(|n| self.passive(n)) {
            if !passives.contains(&p) && passives.len() < core::loadout::PASSIVES {
                passives.push(p);
            }
        }
        let l = Loadout {
            name: named.name.clone(),
            primary: armed(&named.primary, WeaponRole::Primary).unwrap_or_else(|| d.primary.clone()),
            secondary: match &named.secondary {
                Some(s) => armed(s, WeaponRole::Secondary).or_else(|| d.secondary.clone()),
                None => None,
            },
            lethal: item(&named.lethal, WeaponRole::Lethal, d.lethal),
            tactical: item(&named.tactical, WeaponRole::Tactical, d.tactical),
            field: item(&named.field, WeaponRole::Field, d.field),
            passives,
        };
        let pool = self.pool();
        l.or_default(&self.catalog, &pool).clone()
    }

    /// `l` by name.
    pub fn name(&self, l: &Loadout) -> NamedLoadout {
        let w = |i: u16| {
            self.catalog
                .weapons
                .get(i as usize)
                .map_or_else(String::new, |w| w.name.clone())
        };
        let armed = |a: &Armed| NamedArmed {
            weapon: w(a.weapon),
            attachments: a
                .attachments
                .iter()
                .filter_map(|&i| self.catalog.attachments.get(i as usize))
                .map(|a| a.name.clone())
                .collect(),
        };
        NamedLoadout {
            name: l.name.clone(),
            primary: armed(&l.primary),
            secondary: l.secondary.as_ref().map(armed),
            lethal: l.lethal.map(w),
            tactical: l.tactical.map(w),
            field: l.field.map(w),
            passives: l
                .passives
                .iter()
                .filter_map(|&i| self.catalog.passives.get(i as usize))
                .map(|p| p.name.clone())
                .collect(),
        }
    }

    /// Point each catalog weapon at its `Sim::weapon_classes` index in the
    /// round's weapon-name table ([`ClassRoster::register`]); a weapon the
    /// round did not register is left out.
    pub fn bind(&mut self, names: &[(String, usize)]) {
        let mut keep = 0;
        for i in 0..self.weapons.len() {
            let name = &self.weapons[i].name;
            let Some(&(_, at)) = names.iter().find(|(n, _)| n == name) else {
                eprintln!("loadout: {name} is not registered; left out");
                continue;
            };
            self.weapons.swap(keep, i);
            self.looks.swap(keep, i);
            self.labels.swap(keep, i);
            self.catalog.weapons.swap(keep, i);
            self.catalog.weapons[keep].class = at;
            keep += 1;
        }
        self.weapons.truncate(keep);
        self.looks.truncate(keep);
        self.labels.truncate(keep);
        self.catalog.weapons.truncate(keep);
        self.default = self.default_loadout();
    }

    /// The catalog weapon `name` (a fitted clone's `base+att` name too).
    pub fn index_of(&self, name: &str) -> Option<usize> {
        let base = name.split('+').next().unwrap_or(name);
        self.weapons.iter().position(|w| w.name == base)
    }
}

/// Match setup (`docs/loadout-sync.md` §4): each seat's loadout for this
/// side becomes a class on `team`'s table that only the seat's slot takes
/// (`Sim::add_owned_class`), with its visual. `names` is the round's
/// weapon-name → `Sim::weapon_classes` index table
/// ([`ClassRoster::register`]); `visuals` the team's class visuals so far,
/// the fill class's first. Returns the classes added, by seat slot.
pub fn install(
    sim: &mut core::sim::Sim,
    roster: &FactionRoster,
    names: &[(String, usize)],
    team: u8,
    seats: &[SeatLoadouts],
    visuals: &mut Vec<crate::walk::ClassVisual>,
) -> Vec<(u8, usize)> {
    install_kits(sim, roster, names, team, seats, visuals)
        .into_iter()
        .map(|k| (k.slot, k.class))
        .collect()
}

/// One local player's loadout class on one team, and what it takes to build
/// it again: the in-battle loadout screen edits it at the spawn screens
/// (playtest 2026-12-16: pick the side, then the loadout) and
/// [`LoadoutKit::rebuild`] swaps the class.
#[derive(Clone, Debug)]
pub struct LoadoutKit {
    pub team: u8,
    /// The player's sim slot.
    pub slot: u8,
    /// The class the player takes now.
    pub class: usize,
    /// The loadout that class was built from.
    pub loadout: Loadout,
    /// The side's catalog, bound to the round's weapon classes.
    pub cat: SideCatalog,
    /// The side's fill class and its visual: what a loadout is worn by.
    pub base: core::unit::UnitClass,
    pub base_visual: crate::walk::ClassVisual,
}

impl LoadoutKit {
    /// Build `loadout` into a new class for the kit's player and retire the
    /// old one (`Sim::retire_owned_class`): the player's next spawn wears
    /// it. A loadout equal to the worn one changes nothing. Returns the new
    /// class's index and visual (index-aligned with `sim.classes[team]`),
    /// for the caller to add to the team's visuals and load its models.
    /// Never in a lockstep round.
    pub fn rebuild(
        &mut self,
        sim: &mut core::sim::Sim,
        loadout: Loadout,
    ) -> Option<(usize, crate::walk::ClassVisual)> {
        if loadout == self.loadout {
            return None;
        }
        let stock: Vec<WeaponClass> = sim.weapon_classes.to_vec();
        // The round's COD feel ran over every weapon class at setup
        // (`Sim::cod_feel`); a clone made now gets it the same way.
        let cod = sim.cod_assist;
        let built = core::loadout::build(&self.base, &loadout, &self.cat.catalog, &stock, |mut w| {
            if cod {
                w.cod_bolts();
            }
            sim.add_weapon_class(w)
        });
        let mut class = match built {
            Ok(c) => c,
            Err(e) => {
                eprintln!("loadout: slot {}'s {} did not build ({e:?})", self.slot, loadout.name);
                return None;
            }
        };
        class.min = 0;
        class.max = None;
        class.unlock_points = 0;
        let visual = loadout_visual(
            &self.base_visual,
            &class,
            &self.cat,
            &sim.weapon_classes,
            &loadout.name,
        );
        let index = sim.add_owned_class(self.team, class, self.slot);
        let blast = core::loadout::blast_scale(&self.cat.catalog, &loadout);
        if blast != 1.0 {
            sim.set_class_blast(self.team, index, blast);
        }
        sim.retire_owned_class(self.team, self.class);
        println!(
            "loadout: team {} slot {}: {} rebuilt as class {index} (was {})",
            self.cat.faction, self.slot, loadout.name, self.class
        );
        self.class = index;
        self.loadout = loadout;
        Some((index, visual))
    }
}

/// [`install`], keeping what each class was built from ([`LoadoutKit`]).
pub fn install_kits(
    sim: &mut core::sim::Sim,
    roster: &FactionRoster,
    names: &[(String, usize)],
    team: u8,
    seats: &[SeatLoadouts],
    visuals: &mut Vec<crate::walk::ClassVisual>,
) -> Vec<LoadoutKit> {
    let t = usize::from(team.min(1));
    let mut added = Vec::new();
    let wanted: Vec<(u8, &NamedLoadout)> = seats
        .iter()
        .filter_map(|s| Some((s.slot, s.for_faction(&roster.faction)?)))
        .collect();
    let (Some(base), Some(base_visual)) = (sim.classes[t].first().cloned(), visuals.first().cloned())
    else {
        return added;
    };
    if wanted.is_empty() {
        return added;
    }
    let mut cat = SideCatalog::from_roster(roster);
    if !cat.has_primary() {
        return added;
    }
    // The catalog's weapons as the round registered them.
    cat.bind(names);
    if !cat.has_primary() {
        return added;
    }
    for (slot, named) in wanted {
        let loadout = cat.resolve(named);
        let stock: Vec<WeaponClass> = sim.weapon_classes.to_vec();
        let built = core::loadout::build(&base, &loadout, &cat.catalog, &stock, |w| {
            sim.add_weapon_class(w)
        });
        let mut class = match built {
            Ok(c) => c,
            Err(e) => {
                eprintln!("loadout: slot {slot}'s {} did not build ({e:?})", named.name);
                continue;
            }
        };
        // A player's own class: no mission minimum, no cap, no cost.
        class.min = 0;
        class.max = None;
        class.unlock_points = 0;
        let visual = loadout_visual(&base_visual, &class, &cat, &sim.weapon_classes, &loadout.name);
        let index = sim.add_owned_class(team, class, slot);
        let blast = core::loadout::blast_scale(&cat.catalog, &loadout);
        if blast != 1.0 {
            sim.set_class_blast(team, index, blast);
        }
        visuals.resize(index, base_visual.clone());
        visuals.push(visual);
        println!(
            "loadout: team {} slot {slot}: {} as class {index}",
            roster.faction, loadout.name
        );
        added.push(LoadoutKit {
            team,
            slot,
            class: index,
            loadout,
            cat: cat.clone(),
            base: base.clone(),
            base_visual: base_visual.clone(),
        });
    }
    added
}

/// The class visual of a built loadout class: the fill class's soldier with
/// each slot's weapon drawn, shown in the HUD and animated as the catalog
/// weapon it came from.
fn loadout_visual(
    base: &crate::walk::ClassVisual,
    class: &core::unit::UnitClass,
    cat: &SideCatalog,
    weapons: &[WeaponClass],
    label: &str,
) -> crate::walk::ClassVisual {
    let look = |wc: usize| -> Option<(&str, &WeaponLook)> {
        let name = weapons.get(wc)?.name.as_str();
        Some((name, cat.looks.get(cat.index_of(name)?)?))
    };
    let mut v = base.clone();
    v.label = if label.is_empty() {
        cat.base_label.clone()
    } else {
        label.to_owned()
    };
    v.held_hud.clear();
    v.held_models.clear();
    v.first_person_held.clear();
    v.award_slots.clear();
    let mut banks = Vec::new();
    let mut fallback = Vec::new();
    let mut bank = |name: &str, l: &WeaponLook| {
        if let Some(b) = &l.bank {
            banks.push((name.to_owned(), b.clone()));
        }
        if let Some(b) = &l.fallback_bank {
            fallback.push((name.to_owned(), b.clone()));
        }
    };
    if let Some((name, l)) = look(class.weapon_class) {
        v.weapon_hud = l.hud.clone();
        v.weapon_geometry = l.geometry.clone();
        v.first_person_weapon = l.first_person.clone();
        bank(name, l);
    }
    for s in class.slots.iter() {
        if let Some((name, l)) = look(s.weapon_class) {
            v.held_hud.push((s.slot, l.hud.clone()));
            v.held_models.push((s.slot, l.geometry.clone()));
            v.first_person_held.push((s.slot, l.first_person.clone()));
            bank(name, l);
        }
    }
    // The primary's bank first: the still pose reads the first.
    banks.extend(base.anim.banks.iter().cloned());
    fallback.extend(base.anim.fallback_banks.iter().cloned());
    v.anim.banks = banks;
    v.anim.fallback_banks = fallback;
    v
}

/// The catalog's shared attachments and passives, for other modules' tests.
#[cfg(test)]
pub(crate) mod tests_support {
    pub fn catalog_parts() -> (Vec<core::loadout::AttachmentDef>, Vec<core::loadout::PassiveDef>) {
        (super::attachments(), super::passives())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_read_like_weapons() {
        assert_eq!(weapon_label("rep_weap_inf_rocket_launcher"), "Rocket Launcher");
        assert_eq!(weapon_label("cis_weap_inf_rifle+Reflex Sight"), "Rifle");
        assert_eq!(weapon_label("pistol"), "Pistol");
        assert_eq!(weapon_label("rep_weap_inf_thermaldetonator"), "Thermal Detonator");
        assert_eq!(weapon_label("rep_weap_inf_fusioncutter"), "Fusion Cutter");
    }

    // --- In-battle rebuild (`LoadoutKit::rebuild`), on in-memory classes. ---

    use crate::classdb::{fnv1a_lowercase, ClassDb, ClassDef};

    /// A class db from in-memory rows (name, base, props) through the real
    /// loader, the roster suite's way.
    fn fixture_db(rows: &[(&str, &str, &[(&str, &str)])]) -> ClassDb {
        let defs: Vec<ClassDef> = rows
            .iter()
            .map(|(name, base, props)| ClassDef {
                name: (*name).into(),
                kind: String::new(),
                base: (*base).into(),
                props: props
                    .iter()
                    .map(|(k, v)| (fnv1a_lowercase(k), (*v).into()))
                    .collect(),
            })
            .collect();
        let path = std::env::temp_dir().join(format!(
            "openbf-loadout-catalog-{}-{:?}.ron",
            std::process::id(),
            std::thread::current().id()
        ));
        std::fs::write(&path, ron::to_string(&defs).unwrap()).unwrap();
        let mut db = ClassDb::default();
        assert_eq!(db.load(&path).unwrap(), rows.len());
        std::fs::remove_file(&path).unwrap();
        db
    }

    /// Two plain infantry classes (a rifle and a carbine, both `_weap_inf_`
    /// blasters with a slow bolt), registered on team 0 of a fresh sim, with
    /// the loadout kit of slot 0 installed. The kit wears the rifle with no
    /// attachments.
    struct Round {
        sim: core::sim::Sim,
        kit: LoadoutKit,
        stock: usize,
        visuals: Vec<crate::walk::ClassVisual>,
    }

    fn round() -> Round {
        let db = fixture_db(&[
            ("rep_ord", "bolt", &[("MaxDamage", "30"), ("Velocity", "100"), ("LifeSpan", "1.0")]),
            (
                "rep_weap_inf_rifle",
                "cannon",
                &[("OrdnanceName", "rep_ord"), ("RoundsPerClip", "30"), ("ReloadTime", "2.0")],
            ),
            (
                "rep_weap_inf_carbine",
                "cannon",
                &[("OrdnanceName", "rep_ord"), ("RoundsPerClip", "20"), ("ReloadTime", "1.5")],
            ),
            (
                "rep_inf_rifleman",
                "soldier",
                &[("WeaponName1", "rep_weap_inf_rifle"), ("WeaponAmmo1", "5"), ("MaxHealth", "300")],
            ),
            (
                "rep_inf_scout",
                "soldier",
                &[("WeaponName1", "rep_weap_inf_carbine"), ("WeaponAmmo1", "5"), ("MaxHealth", "250")],
            ),
        ]);
        let roster = FactionRoster {
            faction: "rep".into(),
            classes: ["rep_inf_rifleman", "rep_inf_scout"]
                .iter()
                .map(|c| ClassRoster::build(&db, c, 1, None).unwrap())
                .collect(),
        };
        let mut sim = core::sim::Sim::empty(1);
        let mut names = Vec::new();
        let mut visuals = Vec::new();
        let mut table = Vec::new();
        for c in &roster.classes {
            table.push(c.register(&mut sim, &mut names));
            visuals.push(crate::walk::ClassVisual::from_roster_with_held(c));
        }
        sim.classes[0] = table;
        let stock = sim.classes[0].len();
        let mut cat = SideCatalog::from_roster(&roster);
        cat.bind(&names);
        let seats = [SeatLoadouts {
            slot: 0,
            armies: vec![(
                "rep".into(),
                NamedLoadout {
                    name: "Worn".into(),
                    primary: NamedArmed {
                        weapon: "rep_weap_inf_rifle".into(),
                        attachments: Vec::new(),
                    },
                    ..NamedLoadout::default()
                },
            )],
        }];
        let kit = install_kits(&mut sim, &roster, &names, 0, &seats, &mut visuals)
            .pop()
            .expect("the fixture's loadout installs");
        Round { sim, kit, stock, visuals }
    }

    /// `kit.loadout` with the given attachments on its primary.
    fn with_attachments(kit: &LoadoutKit, names: &[&str]) -> Loadout {
        let mut l = kit.loadout.clone();
        l.name = "Edited".into();
        l.primary.attachments = names
            .iter()
            .map(|n| kit.cat.attachment(n).unwrap_or_else(|| panic!("{n}")))
            .collect();
        l
    }

    #[test]
    fn rebuild_swaps_the_class_and_fits_the_new_primary() {
        let mut r = round();
        assert_eq!(r.kit.class, r.stock, "the install's class follows the stock table");
        let old = r.kit.class;
        let classes = r.sim.classes[0].len();
        let edited = with_attachments(&r.kit, &["3x Holoscope", "Power Cell +20"]);
        let (new, visual) = r.kit.rebuild(&mut r.sim, edited.clone()).expect("a changed loadout rebuilds");
        assert_eq!(new, classes, "the new class lands at the end of the table");
        assert_eq!(r.sim.classes[0].len(), classes + 1);
        assert_eq!(r.sim.class_owner(0, new), Some(0));
        assert_ne!(r.sim.class_owner(0, old), Some(0), "the old class is no longer slot 0's");
        assert_eq!(r.sim.spawn_class_indices(0, 0), vec![new]);
        assert_eq!(r.sim.spawn_class_indices(1, 0), (0..r.stock).collect::<Vec<_>>());
        assert_eq!(r.sim.ai_class_weights(0)[new], 0.0, "bots never draw it");
        assert_eq!(r.sim.ai_class_weights(0)[old], 0.0, "nor the retired one");
        assert_eq!((r.kit.class, &r.kit.loadout), (new, &edited));
        assert_eq!(visual.label, "Edited");
        let w = &r.sim.weapon_classes[r.sim.classes[0][new].weapon_class];
        assert_eq!(w.name, "rep_weap_inf_rifle+3x Holoscope+Power Cell +20");
        assert_eq!(w.rounds_per_clip, 50, "30 + 20");
        assert_eq!(w.zoom_max, 3.0);
        assert_eq!(core::ads::AdsClass::zoom_of(w), 3.0, "aiming down sights sees the optic");
        let stock = r.sim.weapon_classes.iter().find(|w| w.name == "rep_weap_inf_rifle").unwrap();
        assert_eq!(stock.rounds_per_clip, 30, "the stock weapon is untouched");
    }

    #[test]
    fn rebuild_again_retires_each_class_in_turn() {
        let mut r = round();
        let first = r.kit.rebuild(&mut r.sim, with_attachments(&r.kit, &["Power Cell +20"])).unwrap().0;
        let second = r.kit.rebuild(&mut r.sim, with_attachments(&r.kit, &["8x Macroscope"])).unwrap().0;
        assert_eq!(second, first + 1);
        assert_eq!(r.sim.spawn_class_indices(0, 0), vec![second]);
        assert_ne!(r.sim.class_owner(0, first), Some(0));
        // Going back to a loadout once worn builds a fresh class, never a revival.
        let third = r.kit.rebuild(&mut r.sim, with_attachments(&r.kit, &["Power Cell +20"])).unwrap().0;
        assert_eq!(third, second + 1);
        assert_eq!(r.sim.spawn_class_indices(0, 0), vec![third]);
    }

    #[test]
    fn rebuild_with_the_worn_loadout_changes_nothing() {
        let mut r = round();
        let (classes, weapons) = (r.sim.classes[0].len(), r.sim.weapon_classes.len());
        let (class, loadout) = (r.kit.class, r.kit.loadout.clone());
        assert!(r.kit.rebuild(&mut r.sim, loadout.clone()).is_none());
        assert_eq!(r.sim.classes[0].len(), classes);
        assert_eq!(r.sim.weapon_classes.len(), weapons);
        assert_eq!((r.kit.class, &r.kit.loadout), (class, &loadout));
        assert_eq!(r.sim.spawn_class_indices(0, 0), vec![class], "the worn class stays slot 0's");
    }

    #[test]
    fn rebuild_to_another_primary_uses_that_weapon() {
        let mut r = round();
        let carbine = r.kit.cat.weapon("rep_weap_inf_carbine", WeaponRole::Primary).unwrap();
        let mut l = r.kit.loadout.clone();
        l.primary = Armed { weapon: carbine, attachments: vec![r.kit.cat.attachment("Power Cell +20").unwrap()] };
        let (new, _) = r.kit.rebuild(&mut r.sim, l).unwrap();
        let w = &r.sim.weapon_classes[r.sim.classes[0][new].weapon_class];
        assert!(w.name.starts_with("rep_weap_inf_carbine+"), "{}", w.name);
        assert_eq!(w.rounds_per_clip, 40, "20 + 20");
        assert_eq!(r.visuals.len(), r.sim.classes[0].len() - 1, "the caller adds the new visual");
    }

    #[test]
    fn rebuild_clones_fly_cod_bolts_when_the_round_assists() {
        // The fixture's rifle is a `_weap_inf_` blaster with a plain 100 m/s
        // bolt, so it qualifies for `WeaponClass::cod_bolts`.
        for cod in [false, true] {
            let mut r = round();
            r.sim.cod_assist = cod;
            let (new, _) = r.kit.rebuild(&mut r.sim, with_attachments(&r.kit, &["Power Cell +20"])).unwrap();
            let w = &r.sim.weapon_classes[r.sim.classes[0][new].weapon_class];
            if cod {
                assert_eq!(w.ordnance.velocity, core::weapon::COD_BOLT_SPEED);
            } else {
                assert_eq!(w.ordnance.velocity, 100.0);
            }
        }
    }

    #[test]
    fn rebuild_passives_change_health_and_speed() {
        let mut r = round();
        let base = r.sim.classes[0][0].clone();
        let mut l = r.kit.loadout.clone();
        l.name = "Tank".into();
        l.passives = vec![r.kit.cat.passive("Heavy Plating").unwrap()];
        let (new, _) = r.kit.rebuild(&mut r.sim, l).unwrap();
        let c = &r.sim.classes[0][new];
        assert_eq!(c.max_health, base.max_health + 100.0);
        assert!(c.consts.max_speed < base.consts.max_speed, "{} vs {}", c.consts.max_speed, base.consts.max_speed);
        // A scout build goes the other way.
        let mut l = r.kit.loadout.clone();
        l.name = "Scout".into();
        l.passives = vec![r.kit.cat.passive("Scout Armor").unwrap()];
        let (new, _) = r.kit.rebuild(&mut r.sim, l).unwrap();
        let c = &r.sim.classes[0][new];
        assert_eq!(c.max_health, base.max_health - 50.0);
        assert!(c.consts.max_speed > base.consts.max_speed);
    }
}
