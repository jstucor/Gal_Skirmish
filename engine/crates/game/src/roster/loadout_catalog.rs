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
//! A weapon the Cold War table ([`super::cw_table`]) knows by its class name
//! takes that gun's own attachments, all eight categories with their exact
//! numbers; every other weapon takes the hand-written set below. Attachment
//! names repeat across guns with different numbers, so a saved name is
//! looked up among the weapon's own attachments, and one it does not offer
//! is dropped.
//!
//! The hand-written attachment and passive values are PROVISIONAL (`docs/loadout-sync.md`
//! §2; replace: the weapon-variety mod's catalog, `loadout/content`).

use super::{cw_table, ClassRoster, FactionRoster};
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
            AttachSlot::Underbarrel,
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
        WeaponRole::Primary => vec![
            AttachSlot::Optic,
            AttachSlot::Muzzle,
            AttachSlot::Underbarrel,
            AttachSlot::Stock,
            AttachSlot::Magazine,
        ],
        WeaponRole::Secondary => vec![AttachSlot::Optic, AttachSlot::Muzzle, AttachSlot::Magazine],
        _ => Vec::new(),
    }
}

/// Every one of the first `count` attachments of `catalog` (the
/// hand-written set) whose slot is in `slots`.
fn fitting(catalog: &Catalog, count: usize, slots: &[AttachSlot]) -> Vec<u16> {
    (0..count as u16)
        .filter(|&i| slots.contains(&catalog.attachments[i as usize].slot))
        .collect()
}

/// The catalog entry of weapon `name` in `role`. A primary or secondary the
/// Cold War table knows takes its own attachments, added to `catalog` after
/// the first `hand` (hand-written) ones; any other weapon takes the
/// hand-written ones that fit its slots.
fn weapon_def(
    catalog: &mut Catalog,
    hand: usize,
    name: &str,
    role: WeaponRole,
    class: usize,
    clips: u32,
) -> WeaponDef {
    let table = match role {
        WeaponRole::Primary | WeaponRole::Secondary => cw_table::find(name),
        _ => None,
    };
    let (slots, attachments) = match table {
        // Its own list: each entry is this gun's copy, numbers and all.
        Some(t) => {
            let first = catalog.attachments.len();
            catalog.attachments.extend(t.attachments.iter().map(|a| AttachmentDef {
                name: a.name.into(),
                slot: a.slot,
                mods: a.mods,
            }));
            (t.slots(), (first as u16..catalog.attachments.len() as u16).collect())
        }
        None => {
            let slots = slots(role);
            let attachments = fitting(catalog, hand, &slots);
            (slots, attachments)
        }
    };
    WeaponDef {
        name: name.to_owned(),
        role,
        class,
        clips,
        slots,
        attachments,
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
        let hand = cat.catalog.attachments.len();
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
            // A mapped Cold War gun starts with Cold War's ammo.
            let clips = match role {
                WeaponRole::Primary | WeaponRole::Secondary => {
                    super::cw_base::clips_for(w).unwrap_or(clips)
                }
                _ => clips,
            };
            let def = weapon_def(&mut cat.catalog, hand, &w.name, role, i, clips);
            cat.catalog.weapons.push(def);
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

    /// The attachment `name` among those catalog weapon `weapon` offers.
    fn attachment(&self, weapon: u16, name: &str) -> Option<u16> {
        self.catalog
            .weapons
            .get(weapon as usize)?
            .attachments
            .iter()
            .copied()
            .find(|&i| {
                self.catalog
                    .attachments
                    .get(i as usize)
                    .is_some_and(|a| a.name.eq_ignore_ascii_case(name))
            })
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
                    .filter_map(|n| self.attachment(weapon, n))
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
        added.push((slot, index));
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

    fn counts(w: &cw_table::CwWeapon) -> Vec<usize> {
        AttachSlot::ALL
            .iter()
            .map(|s| w.attachments.iter().filter(|a| a.slot == *s).count())
            .collect()
    }

    fn agency(w: &cw_table::CwWeapon) -> WeaponMods {
        w.attachments
            .iter()
            .find(|a| a.name == "Bolt dampener Mk II")
            .expect("Agency Suppressor's Star Wars name")
            .mods
    }

    #[test]
    fn xm4_has_its_54_attachments_and_exact_numbers() {
        let xm4 = cw_table::find("rep_weap_inf_rifle").expect("XM4 is the DC-15A");
        assert_eq!(xm4.attachments.len(), 54);
        assert_eq!(counts(xm4), [12, 6, 6, 6, 6, 6, 6, 6]);
        assert_eq!(xm4.slots(), AttachSlot::ALL.to_vec());
        // Final patch: -15% bullet velocity, -22% effective damage range, +100% flash concealment.
        let a = agency(xm4);
        assert!((a.range - 0.85).abs() < 1e-6 && (a.falloff - 0.78).abs() < 1e-6);
        assert!(a.no_flash);
        assert_eq!(a.extra, &[(core::loadout::Stat::VerticalRecoil, 7.0)]);
        // The Stoner 63's copy is its own: -25% / -30%, +12% vertical recoil control.
        let stoner = cw_table::find("DC-15 gunner repeater").expect("keyed by name");
        let b = agency(stoner);
        assert!((b.range - 0.75).abs() < 1e-6 && (b.falloff - 0.70).abs() < 1e-6);
        assert_ne!(a, b);
        // 40 Rnd on the XM4's 30: +10 rounds.
        let mag = xm4.attachments.iter().find(|a| a.name == "Power cell 40").unwrap();
        assert_eq!(mag.mods.clip, 10);
    }

    #[test]
    fn a_saved_name_is_looked_up_among_the_weapons_own_attachments() {
        let mut catalog = Catalog::default();
        let hand = catalog.attachments.len();
        let xm4 = weapon_def(&mut catalog, hand, "rep_weap_inf_rifle", WeaponRole::Primary, 0, 3);
        catalog.weapons.push(xm4);
        let other = weapon_def(&mut catalog, hand, "cis_weap_inf_rifle", WeaponRole::Primary, 1, 3);
        catalog.weapons.push(other);
        let unknown = weapon_def(&mut catalog, hand, "mod_weap_unknown", WeaponRole::Primary, 2, 3);
        assert!(unknown.attachments.is_empty(), "no hand-written set here");
        assert_eq!(catalog.weapons[0].attachments.len(), 54);
        assert_eq!(catalog.weapons[0].slots, AttachSlot::ALL.to_vec());
        let side = SideCatalog {
            faction: "rep".into(),
            catalog,
            weapons: Vec::new(),
            looks: Vec::new(),
            labels: Vec::new(),
            base_label: String::new(),
            base_health: 0.0,
            base_speed: 0.0,
            base_energy_restore: 0.0,
            default: Loadout::default(),
            game: "bf2".into(),
            base_geometry: None,
            base_family: String::new(),
        };
        let a = side.attachment(0, "Bolt dampener").unwrap();
        let b = side.attachment(1, "Bolt dampener").unwrap();
        assert_ne!(a, b);
        assert_ne!(
            side.catalog.attachments[a as usize].mods,
            side.catalog.attachments[b as usize].mods
        );
        assert!(side.catalog.weapons[0].attachments.contains(&a));
        assert!(side.catalog.weapons[1].attachments.contains(&b));
        // A name the weapon does not offer is dropped.
        assert_eq!(side.attachment(0, "3x Holoscope"), None);
        assert_eq!(side.attachment(0, "Nonsense"), None);
    }
}
