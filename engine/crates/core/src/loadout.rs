//! Custom soldier loadouts (Strike Team and Conquest, `docs/game-plan.md`).
//!
//! OURS, not a disc system: a player builds one soldier from a pool of
//! weapons, attachments and passives, in the Cold War layout — a primary with
//! up to five attachments, a secondary with up to three, a lethal, a tactical,
//! a field ability and three passives.
//!
//! Everything here is SETUP data, like `Sim::weapon_classes`: a loadout is
//! turned into a [`UnitClass`] and a few attachment-modified
//! [`WeaponClass`] clones before the round (Strike Team) or at a spawn
//! (Conquest), and `step` never reads this module. A unit built from a
//! loadout is an ordinary unit; what it took is hashed through its
//! `UnitSpec` like any other. With no loadout nothing changes, so the stock
//! game and its determinism pins are untouched.
//!
//! Attachments and passives are stats only for now (the maintainer,
//! 2026-12-16: "Stats only for now"): every one is a set of factors and
//! offsets on existing weapon and soldier fields, with no new behavior and
//! no models. Every value they carry is content (`game` builds the catalog)
//! and is PROVISIONAL until playtested; replace: the Strike Team playtest
//! tuning pass.

use crate::fmath::FloatExt;
use crate::unit::{SlotSpec, UnitClass};
use crate::weapon::WeaponClass;

/// The primary's attachment slots, in the gunsmith's order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum AttachSlot {
    Optic,
    Muzzle,
    Barrel,
    Body,
    Underbarrel,
    Magazine,
    Handle,
    Stock,
}

impl AttachSlot {
    /// Cold War's eight gunsmith categories, in its order.
    pub const ALL: [AttachSlot; 8] = [
        AttachSlot::Optic,
        AttachSlot::Muzzle,
        AttachSlot::Barrel,
        AttachSlot::Body,
        AttachSlot::Underbarrel,
        AttachSlot::Magazine,
        AttachSlot::Handle,
        AttachSlot::Stock,
    ];
}

/// A Cold War attachment effect the sim cannot express yet. Kept on
/// [`WeaponMods::extra`] for display and later sim work.
/// OURS, INTERIM: replace: the sim features in docs/cw-gunsmith.md "Order of
/// work" step 4 (recoil, ADS time, sprint-to-fire, sway, flinch).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Stat {
    AdsSpeed,
    SprintToFire,
    AimWalkSpeed,
    MoveSpeed,
    SprintSpeed,
    ShootingMoveSpeed,
    VerticalRecoil,
    HorizontalRecoil,
    AimStability,
    FlinchResistance,
    CenteringSpeed,
    HipAccuracy,
    BulletVelocity,
    DamageRange,
    MeleeSpeed,
    EquipmentDropChance,
    BulletPenetration,
    FireRate,
    AdsSpread,
    PelletSpread,
    SlideSpeed,
    StrafeSpeed,
    RevealDistance,
    RevealDistanceAds,
    ProneAim,
    VehicleDamage,
    /// Partial muzzle flash concealment (under 100%; a full one is
    /// [`WeaponMods::no_flash`]).
    FlashConcealment,
}

impl Stat {
    pub fn label(self) -> &'static str {
        match self {
            Stat::AdsSpeed => "Aim down sight speed",
            Stat::SprintToFire => "Sprint to fire speed",
            Stat::AimWalkSpeed => "Aim walking speed",
            Stat::MoveSpeed => "Movement speed",
            Stat::SprintSpeed => "Sprint speed",
            Stat::ShootingMoveSpeed => "Shooting movement speed",
            Stat::VerticalRecoil => "Vertical recoil control",
            Stat::HorizontalRecoil => "Horizontal recoil control",
            Stat::AimStability => "Aim stability",
            Stat::FlinchResistance => "Flinch resistance",
            Stat::CenteringSpeed => "Recoil centering speed",
            Stat::HipAccuracy => "Hip fire accuracy",
            Stat::BulletVelocity => "Bullet velocity",
            Stat::DamageRange => "Damage range",
            Stat::MeleeSpeed => "Melee quickness",
            Stat::EquipmentDropChance => "Equipment drop chance",
            Stat::BulletPenetration => "Bullet penetration",
            Stat::FireRate => "Fire rate",
            Stat::AdsSpread => "ADS spread",
            Stat::PelletSpread => "Pellet spread",
            Stat::SlideSpeed => "Slide speed",
            Stat::StrafeSpeed => "Strafe speed",
            Stat::RevealDistance => "Reveal distance",
            Stat::RevealDistanceAds => "Reveal distance (aimed)",
            Stat::ProneAim => "Aim while going prone",
            Stat::VehicleDamage => "Vehicle damage",
            Stat::FlashConcealment => "Muzzle flash concealment",
        }
    }
}

/// The most attachments each weapon takes (Cold War: five on the primary,
/// three on the secondary).
pub const PRIMARY_ATTACHMENTS: usize = 5;
pub const SECONDARY_ATTACHMENTS: usize = 3;
/// The passive slots.
pub const PASSIVES: usize = 3;

/// What an attachment does to the weapon it is fitted to. Factors are
/// multiplied in (1.0 = no change), offsets added; `None` leaves the field.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WeaponMods {
    /// The optic's magnification: sets `zoom_max` (and `zoom_min` to the
    /// same, a single step) and the turn divisors with them.
    pub zoom: Option<f32>,
    /// Every `posture_spread` entry (hip and aimed accuracy).
    pub spread: f32,
    /// `spread_per_shot` (recoil bloom).
    pub bloom: f32,
    /// `spread_recover_rate` (recoil recovery).
    pub recover: f32,
    /// `rounds_per_clip`, added; the result is kept at one or more.
    pub clip: i32,
    /// `reload_time`.
    pub reload: f32,
    /// The round's `velocity` and `life_span` together: effective range.
    pub range: f32,
    /// The falloff's start (damage range); no effect on a round without one.
    pub falloff: f32,
    /// `ai_bubble_size`: how hard a bot that carries the weapon finds aiming.
    pub ai_bubble: f32,
    /// Removes the muzzle flash (suppressor, flash hider).
    pub no_flash: bool,
    /// Factor on the ordnance's `max_damage` (1.0 = none).
    pub damage: f32,
    /// Extra starting clips (Cold War "max starting ammo"); added by
    /// [`build`] to the weapon's clips, never to an unlimited weapon.
    pub clips: i32,
    /// Effects the sim cannot express yet, signed percent as on the wiki
    /// (+7.0 = "+7% vertical recoil control"). Display only.
    pub extra: &'static [(Stat, f32)],
}

impl WeaponMods {
    /// No change.
    pub const NONE: WeaponMods = WeaponMods {
        zoom: None,
        spread: 1.0,
        bloom: 1.0,
        recover: 1.0,
        clip: 0,
        reload: 1.0,
        range: 1.0,
        falloff: 1.0,
        ai_bubble: 1.0,
        no_flash: false,
        damage: 1.0,
        clips: 0,
        extra: &[],
    };
}

impl Default for WeaponMods {
    fn default() -> Self {
        Self::NONE
    }
}

impl WeaponMods {
    /// Fit these mods to `w`. Order-independent between attachments except
    /// `zoom`, which the last optic sets (a weapon has one optic).
    pub fn apply(&self, w: &mut WeaponClass) {
        if let Some(z) = self.zoom {
            let z = z.fmax(1.0);
            w.zoom_max = z;
            w.zoom_min = z;
            w.zoom_turn_div = [z, z];
        }
        for row in &mut w.posture_spread {
            for s in row {
                *s *= self.spread;
            }
        }
        w.spread_per_shot *= self.bloom;
        w.spread_recover_rate *= self.recover;
        if w.rounds_per_clip > 0 {
            // A clip of zero is unlimited; an attachment never makes one.
            let clip = w.rounds_per_clip as i64 + self.clip as i64;
            w.rounds_per_clip = clip.max(1) as u32;
        }
        w.reload_time *= self.reload;
        w.ordnance.velocity *= self.range;
        w.ordnance.max_damage *= self.damage;
        // A flight-time falloff reaches `velocity x time` metres: a faster
        // bolt would stretch it. Cold War's damage distances do not follow
        // bullet velocity (only `falloff` moves them), so a Cold War gun
        // shifts its times back by the velocity factor.
        let reach = if w.cold_war && self.range > 0.0 {
            self.falloff / self.range
        } else {
            self.falloff
        };
        for b in &mut w.ordnance.bands {
            b.from_age *= reach;
            b.damage *= self.damage;
        }
        if let Some(f) = &mut w.ordnance.falloff {
            f.start_time *= reach;
            // The end damage is a damage too (negative: no falloff).
            if f.end_damage >= 0.0 {
                f.end_damage *= self.damage;
            }
        }
        w.ai_bubble_size *= self.ai_bubble;
        if self.no_flash {
            w.flash = None;
        }
    }
}

/// What a passive does to the soldier. Factors multiply, offsets add.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SoldierMods {
    pub max_health: f32,
    pub speed: f32,
    pub sprint_energy: f32,
    pub energy_restore: f32,
    pub energy_bar: f32,
    /// Extra clips for every weapon the soldier carries (0 leaves an
    /// unlimited weapon unlimited).
    pub extra_clips: u32,
    pub immune_to_mines: bool,
    /// Scales the damage explosions deal the soldier (blast padding): not
    /// a class field, the game layer hands it to
    /// [`crate::sim::Sim::set_class_blast`] ([`blast_scale`]).
    pub blast_scale: f32,
}

impl Default for SoldierMods {
    fn default() -> Self {
        Self {
            max_health: 0.0,
            speed: 1.0,
            sprint_energy: 1.0,
            energy_restore: 1.0,
            energy_bar: 0.0,
            extra_clips: 0,
            immune_to_mines: false,
            blast_scale: 1.0,
        }
    }
}

impl SoldierMods {
    pub fn apply(&self, c: &mut UnitClass) {
        c.max_health = (c.max_health + self.max_health).fmax(1.0);
        let k = &mut c.consts;
        k.max_speed *= self.speed;
        k.max_strafe_speed *= self.speed;
        k.energy_drain_sprint *= self.sprint_energy;
        k.energy_restore *= self.energy_restore;
        k.energy_restore_idle *= self.energy_restore;
        k.energy_bar = (k.energy_bar + self.energy_bar).fmax(0.0);
        k.immune_to_mines |= self.immune_to_mines;
        if self.extra_clips > 0 {
            if c.total_clips > 0 {
                c.total_clips += self.extra_clips;
            }
            let slots: Vec<SlotSpec> = c
                .slots
                .iter()
                .map(|s| SlotSpec {
                    clips: if s.clips > 0 {
                        s.clips + self.extra_clips
                    } else {
                        0
                    },
                    ..*s
                })
                .collect();
            c.slots = slots.into();
        }
    }
}

/// One attachment in the catalog.
#[derive(Clone, Debug, PartialEq)]
pub struct AttachmentDef {
    pub name: String,
    pub slot: AttachSlot,
    pub mods: WeaponMods,
}

/// One passive in the catalog.
#[derive(Clone, Debug, PartialEq)]
pub struct PassiveDef {
    pub name: String,
    pub mods: SoldierMods,
    /// The perk slot it fills (1-3, the screen's Perk 1-3); 0 fits any. A
    /// loadout holds at most one passive of each tier.
    pub tier: u8,
}

/// The product of the loadout's passives' [`SoldierMods::blast_scale`]
/// (1 with none, or an unknown passive).
pub fn blast_scale(catalog: &Catalog, loadout: &Loadout) -> f32 {
    loadout
        .passives
        .iter()
        .filter_map(|&p| catalog.passives.get(p as usize))
        .map(|p| p.mods.blast_scale)
        .product()
}

/// What a weapon in the catalog is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WeaponRole {
    Primary,
    Secondary,
    Lethal,
    Tactical,
    Field,
}

/// One weapon in the catalog: a `Sim::weapon_classes` entry the game layer
/// registered, the slots it takes attachments in, and its clips.
#[derive(Clone, Debug, PartialEq)]
pub struct WeaponDef {
    pub name: String,
    pub role: WeaponRole,
    /// Index into `Sim::weapon_classes`.
    pub class: usize,
    pub clips: u32,
    /// The attachment slots this weapon has (a pistol has no stock).
    pub slots: Vec<AttachSlot>,
    /// Indices into [`Catalog::attachments`] this weapon may take. Explicit:
    /// empty means none, not everything.
    pub attachments: Vec<u16>,
}

/// Everything a side's soldiers can be built from. Indices in a
/// [`Loadout`] point into these lists.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Catalog {
    pub weapons: Vec<WeaponDef>,
    pub attachments: Vec<AttachmentDef>,
    pub passives: Vec<PassiveDef>,
}

/// A weapon pick and the attachments on it (catalog indices).
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct Armed {
    pub weapon: u16,
    pub attachments: Vec<u16>,
}

/// One soldier as the player built it: catalog indices only, so it is
/// small enough to send with the match setup or in the input log.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct Loadout {
    pub name: String,
    pub primary: Armed,
    pub secondary: Option<Armed>,
    pub lethal: Option<u16>,
    pub tactical: Option<u16>,
    pub field: Option<u16>,
    pub passives: Vec<u16>,
}

/// The slots a pool lets the player change. A locked slot keeps the
/// pool's default (Conquest's base units).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Locks {
    pub primary: bool,
    pub attachments: bool,
    pub secondary: bool,
    pub lethal: bool,
    pub tactical: bool,
    pub field: bool,
    pub passives: bool,
}

impl Locks {
    pub const NONE: Locks = Locks {
        primary: false,
        attachments: false,
        secondary: false,
        lethal: false,
        tactical: false,
        field: false,
        passives: false,
    };
}

/// What one mode (or one Conquest role) offers: the catalog entries a
/// player may take, the default soldier and which slots are locked.
/// Strike Team: the whole catalog, nothing locked. Conquest: a role's
/// short list, more locked.
#[derive(Clone, Debug, PartialEq)]
pub struct Pool {
    pub weapons: Vec<u16>,
    pub attachments: Vec<u16>,
    pub passives: Vec<u16>,
    /// Attachments allowed per weapon; at most [`PRIMARY_ATTACHMENTS`].
    pub max_attachments: usize,
    /// Passive slots open; at most [`PASSIVES`].
    pub max_passives: usize,
    pub locks: Locks,
    pub default: Loadout,
}

impl Pool {
    /// Every entry of `catalog`, nothing locked.
    pub fn open(catalog: &Catalog, default: Loadout) -> Pool {
        Pool {
            weapons: (0..catalog.weapons.len() as u16).collect(),
            attachments: (0..catalog.attachments.len() as u16).collect(),
            passives: (0..catalog.passives.len() as u16).collect(),
            max_attachments: PRIMARY_ATTACHMENTS,
            max_passives: PASSIVES,
            locks: Locks::NONE,
            default,
        }
    }
}

/// Why a loadout was refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LoadoutError {
    /// A catalog index past the end of its list.
    Unknown,
    /// The pool does not offer the pick.
    NotInPool,
    /// A weapon in a slot of another role (a grenade as the primary).
    WrongRole,
    /// An attachment for a slot the weapon does not have.
    NoSuchSlot,
    /// An attachment not in the weapon's own list.
    NotForWeapon,
    /// Two attachments in one slot.
    SlotTaken,
    TooManyAttachments,
    TooManyPassives,
    DuplicatePassive,
    /// A locked slot that differs from the pool's default.
    Locked,
}

impl Loadout {
    /// Check `self` against `catalog` and `pool`.
    pub fn validate(&self, catalog: &Catalog, pool: &Pool) -> Result<(), LoadoutError> {
        let d = &pool.default;
        let locks = pool.locks;
        let weapon = |i: u16, role: WeaponRole| -> Result<&WeaponDef, LoadoutError> {
            let w = catalog
                .weapons
                .get(i as usize)
                .ok_or(LoadoutError::Unknown)?;
            if w.role != role {
                return Err(LoadoutError::WrongRole);
            }
            if !pool.weapons.contains(&i) {
                return Err(LoadoutError::NotInPool);
            }
            Ok(w)
        };
        let armed = |a: &Armed, role: WeaponRole, cap: usize| -> Result<(), LoadoutError> {
            let w = weapon(a.weapon, role)?;
            if a.attachments.len() > cap.min(pool.max_attachments) {
                return Err(LoadoutError::TooManyAttachments);
            }
            let mut taken: Vec<AttachSlot> = Vec::with_capacity(a.attachments.len());
            for &i in &a.attachments {
                let at = catalog
                    .attachments
                    .get(i as usize)
                    .ok_or(LoadoutError::Unknown)?;
                if !pool.attachments.contains(&i) {
                    return Err(LoadoutError::NotInPool);
                }
                if !w.slots.contains(&at.slot) {
                    return Err(LoadoutError::NoSuchSlot);
                }
                if !w.attachments.contains(&i) {
                    return Err(LoadoutError::NotForWeapon);
                }
                if taken.contains(&at.slot) {
                    return Err(LoadoutError::SlotTaken);
                }
                taken.push(at.slot);
            }
            Ok(())
        };
        let item = |i: Option<u16>, role: WeaponRole| -> Result<(), LoadoutError> {
            match i {
                Some(i) => weapon(i, role).map(|_| ()),
                None => Ok(()),
            }
        };

        armed(&self.primary, WeaponRole::Primary, PRIMARY_ATTACHMENTS)?;
        if let Some(s) = &self.secondary {
            armed(s, WeaponRole::Secondary, SECONDARY_ATTACHMENTS)?;
        }
        item(self.lethal, WeaponRole::Lethal)?;
        item(self.tactical, WeaponRole::Tactical)?;
        item(self.field, WeaponRole::Field)?;
        if self.passives.len() > pool.max_passives.min(PASSIVES) {
            return Err(LoadoutError::TooManyPassives);
        }
        for (n, &p) in self.passives.iter().enumerate() {
            if catalog.passives.get(p as usize).is_none() {
                return Err(LoadoutError::Unknown);
            }
            if !pool.passives.contains(&p) {
                return Err(LoadoutError::NotInPool);
            }
            if self.passives[..n].contains(&p) {
                return Err(LoadoutError::DuplicatePassive);
            }
            let tier = catalog.passives[p as usize].tier;
            if tier != 0
                && self.passives[..n]
                    .iter()
                    .any(|&q| catalog.passives.get(q as usize).is_some_and(|d| d.tier == tier))
            {
                return Err(LoadoutError::DuplicatePassive);
            }
        }

        fn attach(a: &Armed) -> &[u16] {
            &a.attachments
        }
        let locked = (locks.primary && self.primary.weapon != d.primary.weapon)
            || (locks.attachments
                && (attach(&self.primary) != attach(&d.primary)
                    || self.secondary.as_ref().map(attach) != d.secondary.as_ref().map(attach)))
            || (locks.secondary
                && self.secondary.as_ref().map(|s| s.weapon)
                    != d.secondary.as_ref().map(|s| s.weapon))
            || (locks.lethal && self.lethal != d.lethal)
            || (locks.tactical && self.tactical != d.tactical)
            || (locks.field && self.field != d.field)
            || (locks.passives && self.passives != d.passives);
        if locked {
            return Err(LoadoutError::Locked);
        }
        Ok(())
    }

    /// The loadout, or the pool's default when it is refused: a player who
    /// sent a bad loadout still spawns.
    pub fn or_default<'a>(&'a self, catalog: &Catalog, pool: &'a Pool) -> &'a Loadout {
        match self.validate(catalog, pool) {
            Ok(()) => self,
            Err(_) => &pool.default,
        }
    }
}

/// The class slots a loadout's weapons go in. A slot number is the class's
/// own, across both channels, as an ODF's `WEAPONSECTION` numbers them (the
/// game layer keys each slot's HUD row and model by it): channel 0 holds the
/// primary (slot 0) and the secondary (slot 1); channel 1 the lethal,
/// tactical and field ability (slots 2, 3, 4) in that order, the first
/// current (`UnitSpec::build`), cycled by the switch-item input like a stock
/// class's grenades and mines.
/// OURS, PROVISIONAL: replace: the field ability's own input when it gets
/// one (loadout/screen).
pub const PRIMARY_SLOT: u8 = 0;
pub const SECONDARY_SLOT: u8 = 1;
/// The first channel-1 slot (the lethal's, or the first item taken).
pub const ITEM_SLOT: u8 = 2;

/// Build the soldier class for `loadout` on `base` (the side's soldier: its
/// model, locomotion, health and drops). Weapons with attachments are
/// cloned, modified and registered through `add` (`Sim::add_weapon_class`);
/// a weapon with none is used as registered. `classes` is
/// `Sim::weapon_classes`. The loadout must have passed
/// [`Loadout::validate`].
pub fn build(
    base: &UnitClass,
    loadout: &Loadout,
    catalog: &Catalog,
    classes: &[WeaponClass],
    mut add: impl FnMut(WeaponClass) -> usize,
) -> Result<UnitClass, LoadoutError> {
    let def = |i: u16| catalog.weapons.get(i as usize).ok_or(LoadoutError::Unknown);
    let mut fit = |a: &Armed| -> Result<(usize, u32), LoadoutError> {
        let w = def(a.weapon)?;
        if a.attachments.is_empty() {
            return Ok((w.class, w.clips));
        }
        let mut wc = classes.get(w.class).ok_or(LoadoutError::Unknown)?.clone();
        // Attachments in slot order, so the same set fits the same way
        // whatever order the player picked them in.
        let mut ats: Vec<&AttachmentDef> = a
            .attachments
            .iter()
            .map(|&i| {
                catalog
                    .attachments
                    .get(i as usize)
                    .ok_or(LoadoutError::Unknown)
            })
            .collect::<Result<_, _>>()?;
        ats.sort_by_key(|at| at.slot);
        let mut name = wc.name.clone();
        let mut clips = w.clips;
        for at in ats {
            at.mods.apply(&mut wc);
            if clips > 0 {
                clips = (clips as i64 + at.mods.clips as i64).max(1) as u32;
            }
            name.push('+');
            name.push_str(&at.name);
        }
        wc.name = name;
        Ok((add(wc), clips))
    };

    let (primary, primary_clips) = fit(&loadout.primary)?;
    let mut slots = vec![SlotSpec {
        slot: PRIMARY_SLOT,
        channel: 0,
        weapon_class: primary,
        clips: primary_clips,
    }];
    if let Some(s) = &loadout.secondary {
        let (class, clips) = fit(s)?;
        slots.push(SlotSpec {
            slot: SECONDARY_SLOT,
            channel: 0,
            weapon_class: class,
            clips,
        });
    }
    for (ch1, i) in [loadout.lethal, loadout.tactical, loadout.field]
        .into_iter()
        .flatten()
        .enumerate()
    {
        let w = def(i)?;
        slots.push(SlotSpec {
            slot: ITEM_SLOT + ch1 as u8,
            channel: 1,
            weapon_class: w.class,
            clips: w.clips,
        });
    }

    let mut class = base.clone();
    class.weapon_class = primary;
    class.total_clips = primary_clips;
    class.weapon_slot = PRIMARY_SLOT;
    // The class's held list excludes the weapon in its hands
    // (`ClassRoster::register`).
    class.slots = slots.into_iter().skip(1).collect::<Vec<_>>().into();
    for &p in &loadout.passives {
        let p = catalog
            .passives
            .get(p as usize)
            .ok_or(LoadoutError::Unknown)?;
        p.mods.apply(&mut class);
    }
    Ok(class)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn weapon(name: &str) -> WeaponClass {
        let mut w = WeaponClass {
            name: name.into(),
            rounds_per_clip: 30,
            reload_time: 2.0,
            spread_per_shot: 0.01,
            spread_recover_rate: 0.1,
            ..WeaponClass::default()
        };
        w.posture_spread = [[0.02; 3]; 3];
        w.ordnance.velocity = 100.0;
        w
    }

    fn wdef(name: &str, role: WeaponRole, class: usize, slots: &[AttachSlot]) -> WeaponDef {
        WeaponDef {
            name: name.into(),
            role,
            class,
            clips: 4,
            slots: slots.to_vec(),
            attachments: Vec::new(),
        }
    }

    fn catalog() -> Catalog {
        use AttachSlot::*;
        let at = |name: &str, slot, mods| AttachmentDef {
            name: name.into(),
            slot,
            mods,
        };
        let mut c = Catalog {
            weapons: vec![
                wdef("carbine", WeaponRole::Primary, 0, &AttachSlot::ALL),
                wdef(
                    "pistol",
                    WeaponRole::Secondary,
                    1,
                    &[Optic, Muzzle, Magazine],
                ),
                wdef("thermal", WeaponRole::Lethal, 2, &[]),
                wdef("flash", WeaponRole::Tactical, 3, &[]),
                wdef("recon", WeaponRole::Field, 4, &[]),
                wdef("rifle", WeaponRole::Primary, 5, &AttachSlot::ALL),
            ],
            attachments: vec![
                at(
                    "holo3x",
                    Optic,
                    WeaponMods {
                        zoom: Some(3.0),
                        ..Default::default()
                    },
                ),
                at(
                    "hider",
                    Muzzle,
                    WeaponMods {
                        no_flash: true,
                        ..Default::default()
                    },
                ),
                at(
                    "grip",
                    Underbarrel,
                    WeaponMods {
                        bloom: 0.8,
                        ..Default::default()
                    },
                ),
                at(
                    "stock",
                    Stock,
                    WeaponMods {
                        spread: 0.9,
                        ..Default::default()
                    },
                ),
                at(
                    "cell",
                    Magazine,
                    WeaponMods {
                        clip: 20,
                        reload: 1.1,
                        ..Default::default()
                    },
                ),
                at(
                    "reflex",
                    Optic,
                    WeaponMods {
                        zoom: Some(1.25),
                        ..Default::default()
                    },
                ),
            ],
            passives: vec![
                PassiveDef {
                    name: "plating".into(),
                    tier: 0,
                    mods: SoldierMods {
                        max_health: 50.0,
                        ..Default::default()
                    },
                },
                PassiveDef {
                    name: "scavenger".into(),
                    tier: 0,
                    mods: SoldierMods {
                        extra_clips: 1,
                        ..Default::default()
                    },
                },
                PassiveDef {
                    name: "light".into(),
                    tier: 0,
                    mods: SoldierMods {
                        speed: 1.1,
                        ..Default::default()
                    },
                },
                PassiveDef {
                    name: "spare".into(),
                    tier: 0,
                    mods: SoldierMods::default(),
                },
            ],
        };
        // Each weapon takes every attachment whose slot it has.
        for w in &mut c.weapons {
            w.attachments = (0..c.attachments.len() as u16)
                .filter(|&i| w.slots.contains(&c.attachments[i as usize].slot))
                .collect();
        }
        c
    }

    fn classes() -> Vec<WeaponClass> {
        ["carbine", "pistol", "thermal", "flash", "recon", "rifle"]
            .into_iter()
            .map(weapon)
            .collect()
    }

    fn breacher() -> Loadout {
        Loadout {
            name: "Breacher".into(),
            primary: Armed {
                weapon: 0,
                attachments: vec![4, 0, 1, 2, 3],
            },
            secondary: Some(Armed {
                weapon: 1,
                attachments: vec![1],
            }),
            lethal: Some(2),
            tactical: Some(3),
            field: Some(4),
            passives: vec![0, 1, 2],
        }
    }

    fn base() -> UnitClass {
        UnitClass {
            consts: crate::soldier::SoldierConstants::default(),
            max_health: 300.0,
            health_type: crate::weapon::HealthType::Person,
            weapon_class: 0,
            total_clips: 4,
            weapon_slot: 0,
            slots: Vec::new().into(),
            jet: false,
            capture_posts: true,
            drops: crate::sim::DropTable::default(),
            chunk: None,
            min: 0,
            max: None,
            unlock_points: 0,
            droideka: None,
        }
    }

    #[test]
    fn strike_team_loadout_validates_and_builds() {
        let cat = catalog();
        let pool = Pool::open(&cat, breacher());
        let l = breacher();
        assert_eq!(l.validate(&cat, &pool), Ok(()));

        let mut reg = classes();
        let base = base();
        let c = build(&base, &l, &cat, &classes(), |w| {
            reg.push(w);
            reg.len() - 1
        })
        .unwrap();

        // Two clones: the primary and the secondary had attachments.
        assert_eq!(reg.len(), 8);
        let p = &reg[c.weapon_class];
        assert_eq!(p.name, "carbine+holo3x+hider+grip+cell+stock");
        assert_eq!(p.zoom_max, 3.0);
        assert_eq!(p.rounds_per_clip, 50);
        assert!((p.reload_time - 2.2).abs() < 1e-6);
        assert!((p.spread_per_shot - 0.008).abs() < 1e-6);
        assert!((p.posture_spread[0][0] - 0.018).abs() < 1e-6);
        assert!(p.flash.is_none());
        // The stock carbine is unchanged.
        assert_eq!(reg[0], weapon("carbine"));

        // Held: the secondary on channel 0, three items on channel 1.
        let held: Vec<(u8, u8)> = c.slots.iter().map(|s| (s.channel, s.slot)).collect();
        assert_eq!(held, vec![(0, 1), (1, 2), (1, 3), (1, 4)]);
        assert_eq!(c.slots[1].weapon_class, 2);

        // Passives: +50 health, +1 clip everywhere, 10% faster.
        assert_eq!(c.max_health, 350.0);
        assert_eq!(c.total_clips, 5);
        assert!(c.slots.iter().all(|s| s.clips == 5));
        assert!((c.consts.max_speed - base.consts.max_speed * 1.1).abs() < 1e-4);
    }

    #[test]
    fn attachment_order_does_not_matter() {
        let cat = catalog();
        let mut a = breacher();
        let mut b = breacher();
        a.primary.attachments = vec![0, 1, 2, 3, 4];
        b.primary.attachments = vec![4, 3, 2, 1, 0];
        let mut wa = Vec::new();
        let mut wb = Vec::new();
        build(&base(), &a, &cat, &classes(), |w| {
            wa.push(w);
            wa.len()
        })
        .unwrap();
        build(&base(), &b, &cat, &classes(), |w| {
            wb.push(w);
            wb.len()
        })
        .unwrap();
        assert_eq!(wa, wb);
    }

    #[test]
    fn weapon_refuses_attachment_outside_its_list() {
        let mut cat = catalog();
        cat.weapons[5].attachments.retain(|&i| i != 0);
        let pool = Pool::open(&cat, breacher());
        let mut l = breacher();
        l.primary = Armed {
            weapon: 5,
            attachments: vec![0],
        };
        assert_eq!(l.validate(&cat, &pool), Err(LoadoutError::NotForWeapon));
        l.primary.attachments = vec![5];
        assert_eq!(l.validate(&cat, &pool), Ok(()));
        // An empty list means none, not everything.
        cat.weapons[5].attachments.clear();
        assert_eq!(l.validate(&cat, &pool), Err(LoadoutError::NotForWeapon));
    }

    #[test]
    fn same_name_different_numbers_per_weapon() {
        let mut cat = catalog();
        cat.attachments.push(AttachmentDef {
            name: "cell".into(),
            slot: AttachSlot::Magazine,
            mods: WeaponMods {
                clip: 40,
                ..Default::default()
            },
        });
        // carbine takes cell (4), rifle takes the second "cell" (6).
        cat.weapons[5].attachments.retain(|&i| i != 4);
        cat.weapons[5].attachments.push(6);
        let pool = Pool::open(&cat, breacher());
        let mk = |weapon, at| Loadout {
            primary: Armed {
                weapon,
                attachments: vec![at],
            },
            ..Default::default()
        };
        let (a, b) = (mk(0, 4), mk(5, 6));
        assert_eq!(a.validate(&cat, &pool), Ok(()));
        assert_eq!(b.validate(&cat, &pool), Ok(()));
        assert_eq!(mk(0, 6).validate(&cat, &pool), Err(LoadoutError::NotForWeapon));
        let mut reg = classes();
        let ca = build(&base(), &a, &cat, &classes(), |w| {
            reg.push(w);
            reg.len() - 1
        })
        .unwrap();
        let cb = build(&base(), &b, &cat, &classes(), |w| {
            reg.push(w);
            reg.len() - 1
        })
        .unwrap();
        assert_eq!(reg[ca.weapon_class].rounds_per_clip, 50);
        assert_eq!(reg[cb.weapon_class].rounds_per_clip, 70);
    }

    #[test]
    fn damage_and_clips_apply() {
        let mut cat = catalog();
        cat.attachments.push(AttachmentDef {
            name: "overcharge".into(),
            slot: AttachSlot::Barrel,
            mods: WeaponMods {
                damage: 1.25,
                clips: 2,
                extra: &[(Stat::VerticalRecoil, 7.0)],
                ..Default::default()
            },
        });
        cat.weapons[0].slots.push(AttachSlot::Barrel);
        cat.weapons[0].attachments.push(6);
        let mut w = weapon("x");
        w.ordnance.max_damage = 40.0;
        WeaponMods {
            damage: 1.25,
            ..Default::default()
        }
        .apply(&mut w);
        assert_eq!(w.ordnance.max_damage, 50.0);
        assert_eq!(Stat::VerticalRecoil.label(), "Vertical recoil control");
        let l = Loadout {
            primary: Armed {
                weapon: 0,
                attachments: vec![6],
            },
            ..Default::default()
        };
        let c = build(&base(), &l, &cat, &classes(), |_| 9).unwrap();
        assert_eq!(c.total_clips, 6);
    }

    #[test]
    fn damage_scales_the_falloff_end_damage_too() {
        use crate::weapon::Falloff;
        let m = WeaponMods {
            damage: 1.5,
            ..Default::default()
        };
        let mut w = weapon("x");
        w.ordnance.max_damage = 30.0;
        w.ordnance.falloff = Some(Falloff {
            start_time: 1.0,
            duration: 1.0,
            end_damage: 20.0,
        });
        m.apply(&mut w);
        let f = w.ordnance.falloff.unwrap();
        assert_eq!((w.ordnance.max_damage, f.end_damage), (45.0, 30.0));
        // A disabled falloff (negative end damage) stays disabled.
        w.ordnance.falloff = Some(Falloff {
            start_time: 1.0,
            duration: 1.0,
            end_damage: -1.0,
        });
        m.apply(&mut w);
        assert_eq!(w.ordnance.falloff.unwrap().end_damage, -1.0);
    }

    #[test]
    fn bare_loadout_reuses_registered_classes() {
        let cat = catalog();
        let l = Loadout {
            primary: Armed {
                weapon: 5,
                attachments: vec![],
            },
            ..Default::default()
        };
        let mut added = 0;
        let c = build(&base(), &l, &cat, &classes(), |_| {
            added += 1;
            99
        })
        .unwrap();
        assert_eq!(added, 0);
        assert_eq!(c.weapon_class, 5);
        assert!(c.slots.is_empty());
    }

    #[test]
    fn refusals() {
        let cat = catalog();
        let pool = Pool::open(&cat, breacher());
        let check = |f: &dyn Fn(&mut Loadout)| {
            let mut l = breacher();
            f(&mut l);
            l.validate(&cat, &pool)
        };
        assert_eq!(
            check(&|l| l.primary.weapon = 2),
            Err(LoadoutError::WrongRole)
        );
        assert_eq!(
            check(&|l| l.primary.weapon = 77),
            Err(LoadoutError::Unknown)
        );
        assert_eq!(
            check(&|l| l.primary.attachments = vec![0, 5]),
            Err(LoadoutError::SlotTaken)
        );
        assert_eq!(
            check(&|l| l.secondary = Some(Armed {
                weapon: 1,
                attachments: vec![2]
            })),
            Err(LoadoutError::NoSuchSlot)
        );
        assert_eq!(
            check(&|l| l.secondary = Some(Armed {
                weapon: 1,
                attachments: vec![0, 1, 4, 2]
            })),
            Err(LoadoutError::TooManyAttachments)
        );
        assert_eq!(
            check(&|l| l.passives = vec![0, 1, 2, 3]),
            Err(LoadoutError::TooManyPassives)
        );
        assert_eq!(
            check(&|l| l.passives = vec![0, 0]),
            Err(LoadoutError::DuplicatePassive)
        );
    }

    #[test]
    fn conquest_pool_locks_and_limits() {
        let cat = catalog();
        // A Conquest trooper: carbine or rifle, two attachments, one
        // passive, grenades locked.
        let default = Loadout {
            name: "Trooper".into(),
            primary: Armed {
                weapon: 0,
                attachments: vec![],
            },
            secondary: Some(Armed {
                weapon: 1,
                attachments: vec![],
            }),
            lethal: Some(2),
            tactical: None,
            field: None,
            passives: vec![],
        };
        let pool = Pool {
            weapons: vec![0, 1, 2, 5],
            attachments: vec![0, 2, 5],
            passives: vec![0],
            max_attachments: 2,
            max_passives: 1,
            locks: Locks {
                lethal: true,
                tactical: true,
                field: true,
                secondary: true,
                ..Locks::NONE
            },
            default: default.clone(),
        };
        let mut l = default.clone();
        l.primary = Armed {
            weapon: 5,
            attachments: vec![5, 2],
        };
        l.passives = vec![0];
        assert_eq!(l.validate(&cat, &pool), Ok(()));

        let mut bad = l.clone();
        bad.primary.attachments = vec![0, 2, 3];
        assert_eq!(
            bad.validate(&cat, &pool),
            Err(LoadoutError::TooManyAttachments)
        );
        let mut bad = l.clone();
        bad.primary.attachments = vec![1];
        assert_eq!(bad.validate(&cat, &pool), Err(LoadoutError::NotInPool));
        let mut bad = l.clone();
        bad.tactical = Some(3);
        assert_eq!(bad.validate(&cat, &pool), Err(LoadoutError::NotInPool));
        let mut bad = l.clone();
        bad.lethal = None;
        assert_eq!(bad.validate(&cat, &pool), Err(LoadoutError::Locked));
        assert_eq!(bad.or_default(&cat, &pool), &default);
        let mut bad = l.clone();
        bad.passives = vec![0, 1];
        assert_eq!(
            bad.validate(&cat, &pool),
            Err(LoadoutError::TooManyPassives)
        );
    }
}
