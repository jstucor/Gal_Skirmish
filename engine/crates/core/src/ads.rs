//! `[ours]` Aim down sights: in first person, holding ZOOM raises the
//! weapon to the eye, modelled on how Call of Duty's aiming is described
//! publicly (no code). BF2 has none: its zoom is a press that steps a
//! magnification with the gun hidden (`analysis/re-zoom.md` §3-§4). A
//! player option, off by default, carried on his pad as [`ADS`]
//! (`crate::sim::buttons::ADS`, stamped from his profile as the viewpoint
//! is); with the bit clear nothing here runs and no hash moves.
//!
//! While he aims ([`crate::unit::Unit::ads`] and a zoom): the zoom is held,
//! not stepped ([`crate::sim::Sim::tick_zoom`]); its magnification is the
//! class's [`AdsClass::zoom_of`]; he moves at [`AdsClass::move_scale_of`]
//! of his speed; his spread is [`AdsClass::spread_scale_of`] of the
//! weapon's ([`crate::weapon::WeaponState::ads_spread`]); and blaster recoil
//! kicks [`AdsClass::recoil_scale_of`] as hard (`crate::recoil`).
//!
//! Every value has a default by the kind of weapon ([`AdsKind`]), so every
//! stock weapon works with no data change; ODF keys override them:
//!
//! | key | meaning |
//! |---|---|
//! | `AdsType` | `rifle`, `pistol`, `sniper`, `shotgun`, `heavy`, `launcher` or `none` |
//! | `AdsZoom` | magnification while aiming |
//! | `AdsMoveScale` | share of his speed while aiming |
//! | `AdsSpreadScale` | share of the weapon's spread while aiming |
//! | `RecoilAdsScale` | share of the blaster recoil kick while aiming |
//! | `AdsTime` | seconds to raise the sights (presentation) |
//! | `AdsSightOffset` | `x y z` metres: the eye's place in the first-person gun model (presentation) |
//! | `AdsEyeDistance` | metres from the eye to that place (presentation) |
//! | `AdsScopeTint` | `r g b` (0..255): a rocket launcher's scope tint, or `none` for its iron sights (presentation) |
//!
//! The defaults are OURS: replace: the maintainer's play-test of the
//! `first-person-ads` branch.

use crate::fmath::FloatExt;
use crate::weapon::{pf, PropSource, WeaponClass};

/// A pad's held "aim down sights" option bit: the window stamps it from the
/// player's profile every tick, like `FIRST_PERSON`.
pub const ADS: u32 = 1 << 30;

/// `[ours]` A rocket launcher's scope magnification (`AdsZoom` overrides).
pub const ROCKET_SCOPE_ZOOM: f32 = 2.5;

/// What kind of weapon, for the defaults.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AdsKind {
    Rifle,
    Pistol,
    /// A `ZoomFirstPerson` weapon: the sights are BF2's scope view.
    Sniper,
    Shotgun,
    /// Chainguns, lascannons, bowcasters fired from the hip.
    Heavy,
    Launcher,
}

impl AdsKind {
    pub fn parse(s: &str) -> Option<Option<Self>> {
        Some(
            match s.trim().trim_matches('"').to_ascii_lowercase().as_str() {
                "rifle" => Some(Self::Rifle),
                "pistol" => Some(Self::Pistol),
                "sniper" => Some(Self::Sniper),
                "shotgun" => Some(Self::Shotgun),
                "heavy" => Some(Self::Heavy),
                "launcher" => Some(Self::Launcher),
                "none" => None,
                _ => return None,
            },
        )
    }

    /// (zoom, move scale, spread scale, recoil scale, raise seconds); a
    /// sniper's zoom is its own `ZoomMax` instead.
    pub fn defaults(self) -> (f32, f32, f32, f32, f32) {
        match self {
            Self::Rifle => (1.5, 0.65, 0.5, 0.7, 0.25),
            Self::Pistol => (1.25, 0.8, 0.6, 0.75, 0.18),
            Self::Sniper => (0.0, 0.45, 0.25, 0.6, 0.32),
            Self::Shotgun => (1.25, 0.7, 0.8, 0.8, 0.25),
            Self::Heavy => (1.3, 0.55, 0.6, 0.75, 0.3),
            Self::Launcher => (1.6, 0.5, 0.5, 0.8, 0.32),
        }
    }
}

/// The weapon's animation bank, as far as the defaults care.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AdsBank {
    #[default]
    Unknown,
    Rifle,
    Pistol,
    Bazooka,
    /// Grenades, tools, sabres, melee: no sights.
    NoSights,
}

impl AdsBank {
    /// From `AnimationBank` (BF2 `<prefix>_rifle` banks read as their tail).
    pub fn from_bank(bank: &str) -> Self {
        let b = bank
            .split_whitespace()
            .next()
            .unwrap_or("")
            .trim_matches('"')
            .to_ascii_lowercase();
        let tail = b.rsplit('_').next().unwrap_or("");
        match tail {
            "rifle" | "bdroid" | "sbdroid" => Self::Rifle,
            "pistol" => Self::Pistol,
            "bazooka" | "lascannon" => Self::Bazooka,
            "grenade" | "tool" | "sabre" | "lightsabre" | "melee" => Self::NoSights,
            _ => Self::Unknown,
        }
    }
}

/// A weapon class's aim-down-sights keys; `None` takes the kind's default.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AdsClass {
    /// `AdsType`: `Some(None)` = written `none`.
    pub kind: Option<Option<AdsKind>>,
    pub bank: AdsBank,
    pub zoom: Option<f32>,
    pub move_scale: Option<f32>,
    pub spread_scale: Option<f32>,
    pub recoil_scale: Option<f32>,
    /// Presentation only (the sim never reads these three).
    pub time: Option<f32>,
    pub sight: Option<[f32; 3]>,
    pub eye: Option<f32>,
    /// `AdsScopeTint` (r g b, 0..255): a launcher's scope tint; `none`
    /// turns its scope off (`Some(None)`). Presentation only.
    pub scope_tint: Option<Option<[f32; 3]>>,
}

impl AdsClass {
    pub fn from_props(src: &dyn PropSource) -> Self {
        let unit = |v: f32| v.clamp(0.0, 1.0);
        Self {
            kind: src.prop("AdsType").and_then(AdsKind::parse),
            bank: src
                .prop("AnimationBank")
                .map_or_else(Default::default, AdsBank::from_bank),
            zoom: pf(src, "AdsZoom").map(|v| v.fmax(1.0)),
            move_scale: pf(src, "AdsMoveScale").map(unit),
            spread_scale: pf(src, "AdsSpreadScale").map(|v| v.fmax(0.0)),
            recoil_scale: pf(src, "RecoilAdsScale").map(|v| v.fmax(0.0)),
            time: pf(src, "AdsTime").map(|v| v.fmax(0.0)),
            sight: src.prop("AdsSightOffset").and_then(|s| {
                let mut it = s.split_whitespace().filter_map(|v| v.parse::<f32>().ok());
                Some([it.next()?, it.next()?, it.next()?])
            }),
            eye: pf(src, "AdsEyeDistance").map(|v| v.fmax(0.0)),
            scope_tint: src.prop("AdsScopeTint").map(|s| {
                let mut it = s
                    .split_whitespace()
                    .filter_map(|v| v.trim_matches('"').parse::<f32>().ok())
                    .map(|v| v.clamp(0.0, 255.0));
                Some([it.next()?, it.next()?, it.next()?])
            }),
        }
    }

    /// `[ours]` Does class `c` aim through a scope (aim down sights)? A
    /// `ZoomFirstPerson` weapon's is BF2's; a rocket launcher's is ours,
    /// tinted the colour of its sight screen ([`Self::scope_tint_of`]).
    pub fn scoped(c: &WeaponClass) -> bool {
        c.zoom_first_person || Self::rocket_scope(c)
    }

    /// `[ours]` A rocket launcher (a missile, not a mortar's shell) aims
    /// through a scope unless `AdsScopeTint none`.
    pub fn rocket_scope(c: &WeaponClass) -> bool {
        let rocket = c.ordnance.missile.is_some()
            || c.ordnance.kind == crate::weapon::OrdKind::Missile
            || c.guided.is_some()
            || c.lock_time > 0.0;
        rocket
            && Self::kind_of(c) == Some(AdsKind::Launcher)
            && !matches!(c.ads.scope_tint, Some(None))
    }

    /// `[ours]` A rocket launcher's scope tint (r g b, 0..1): `AdsScopeTint`,
    /// else its army's sight screen (Republic green, CIS red); `None` is
    /// untinted (BF2's scope, the Empire's and the Rebels' launchers).
    pub fn scope_tint_of(c: &WeaponClass) -> Option<[f32; 3]> {
        if !Self::rocket_scope(c) {
            return None;
        }
        if let Some(Some(t)) = c.ads.scope_tint {
            return Some(t.map(|v| v / 255.0));
        }
        let name = c.name.to_ascii_lowercase();
        if name.starts_with("rep_") {
            Some([0.35, 1.0, 0.3])
        } else if name.starts_with("cis_") {
            Some([1.0, 0.25, 0.2])
        } else {
            None
        }
    }

    /// The kind of weapon class `c` is for its sights; `None` has none (a
    /// thrown weapon, a tool, a sabre, a dispenser): the zoom stays BF2's.
    pub fn kind_of(c: &WeaponClass) -> Option<AdsKind> {
        if let Some(k) = c.ads.kind {
            return k;
        }
        let no_sights = c.thrown.is_some()
            || c.mine.is_some()
            || c.dispenser.is_some()
            || c.repair.is_some()
            || c.ability.is_some()
            || c.force.is_some()
            || c.saber.is_some()
            || c.saber_throw.is_some()
            || c.melee_class
            || c.remote.is_some()
            || c.turret.is_some()
            || c.cloak.is_some()
            || c.offhand_weapon
            || c.ads.bank == AdsBank::NoSights;
        if no_sights {
            return None;
        }
        if c.zoom_first_person {
            return Some(AdsKind::Sniper);
        }
        let launcher = c.ordnance.missile.is_some()
            || c.ordnance.kind == crate::weapon::OrdKind::Missile
            || c.guided.is_some()
            || c.lock_time > 0.0
            || c.medals_type == Some(2);
        if launcher {
            return Some(AdsKind::Launcher);
        }
        Some(match c.ads.bank {
            AdsBank::Pistol => AdsKind::Pistol,
            AdsBank::Bazooka => AdsKind::Heavy,
            _ if c.shots_per_salvo > 1 => AdsKind::Shotgun,
            _ => AdsKind::Rifle,
        })
    }

    /// Class `c`'s magnification while aiming: `AdsZoom`, else its kind's; a
    /// scoped weapon's is its own `ZoomMax` (the scope's full power).
    pub fn zoom_of(c: &WeaponClass) -> f32 {
        c.ads.zoom.unwrap_or_else(|| match Self::kind_of(c) {
            Some(AdsKind::Sniper) => c.zoom_max.fmax(1.0),
            // `[ours]` A scoped rocket launcher magnifies like a light scope.
            Some(AdsKind::Launcher) if Self::rocket_scope(c) => ROCKET_SCOPE_ZOOM,
            Some(k) => k.defaults().0,
            None => 1.0,
        })
    }

    fn pick(
        c: &WeaponClass,
        own: Option<f32>,
        default: impl Fn((f32, f32, f32, f32, f32)) -> f32,
    ) -> f32 {
        own.unwrap_or_else(|| Self::kind_of(c).map_or(1.0, |k| default(k.defaults())))
    }

    pub fn move_scale_of(c: &WeaponClass) -> f32 {
        Self::pick(c, c.ads.move_scale, |d| d.1)
    }

    pub fn spread_scale_of(c: &WeaponClass) -> f32 {
        Self::pick(c, c.ads.spread_scale, |d| d.2)
    }

    pub fn recoil_scale_of(c: &WeaponClass) -> f32 {
        Self::pick(c, c.ads.recoil_scale, |d| d.3)
    }

    /// Seconds to raise the sights (presentation).
    pub fn time_of(c: &WeaponClass) -> f32 {
        Self::pick(c, c.ads.time, |d| d.4)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn banks_read_their_tail() {
        assert_eq!(AdsBank::from_bank("rifle"), AdsBank::Rifle);
        assert_eq!(AdsBank::from_bank("bdroid_pistol"), AdsBank::Pistol);
        assert_eq!(AdsBank::from_bank("\"bazooka\""), AdsBank::Bazooka);
        assert_eq!(AdsBank::from_bank("wookiee"), AdsBank::Unknown);
        assert_eq!(AdsBank::from_bank("tool"), AdsBank::NoSights);
    }

    #[test]
    fn every_kind_slows_and_tightens() {
        for k in [
            AdsKind::Rifle,
            AdsKind::Pistol,
            AdsKind::Sniper,
            AdsKind::Shotgun,
            AdsKind::Heavy,
            AdsKind::Launcher,
        ] {
            let (_, m, s, r, t) = k.defaults();
            assert!(m > 0.0 && m < 1.0 && s > 0.0 && s < 1.0 && r > 0.0 && r < 1.0 && t > 0.1);
        }
    }

    #[test]
    fn the_kind_comes_from_the_class() {
        let mut c = WeaponClass::default();
        c.ads.bank = AdsBank::Rifle;
        assert_eq!(AdsClass::kind_of(&c), Some(AdsKind::Rifle));
        c.shots_per_salvo = 6;
        assert_eq!(AdsClass::kind_of(&c), Some(AdsKind::Shotgun));
        c.zoom_first_person = true;
        c.zoom_max = 8.0;
        assert_eq!(AdsClass::kind_of(&c), Some(AdsKind::Sniper));
        assert_eq!(AdsClass::zoom_of(&c), 8.0);
        c.ads.kind = Some(None);
        assert_eq!(AdsClass::kind_of(&c), None);
        assert_eq!(AdsClass::move_scale_of(&c), 1.0);
        let mut p = WeaponClass::default();
        p.ads.bank = AdsBank::Pistol;
        assert_eq!(AdsClass::zoom_of(&p), 1.25);
        p.ads.zoom = Some(2.0);
        assert_eq!(AdsClass::zoom_of(&p), 2.0);
        let mut l = WeaponClass::default();
        l.ads.bank = AdsBank::Bazooka;
        assert_eq!(AdsClass::kind_of(&l), Some(AdsKind::Heavy));
        l.ordnance.kind = crate::weapon::OrdKind::Missile;
        assert_eq!(AdsClass::kind_of(&l), Some(AdsKind::Launcher));
    }

    #[test]
    fn rocket_launchers_aim_through_a_tinted_scope() {
        let mut l = WeaponClass::default();
        l.ads.bank = AdsBank::Bazooka;
        l.ordnance.kind = crate::weapon::OrdKind::Missile;
        l.name = "rep_weap_inf_rocket_launcher".into();
        assert!(AdsClass::scoped(&l));
        assert_eq!(AdsClass::zoom_of(&l), ROCKET_SCOPE_ZOOM);
        let green = AdsClass::scope_tint_of(&l).unwrap();
        assert!(green[1] > green[0] && green[1] > green[2]);
        l.name = "cis_weap_inf_rocket_launcher".into();
        let red = AdsClass::scope_tint_of(&l).unwrap();
        assert!(red[0] > red[1] && red[0] > red[2]);
        l.name = "imp_weap_inf_rocket_launcher".into();
        assert!(AdsClass::scoped(&l) && AdsClass::scope_tint_of(&l).is_none());
        l.ads.scope_tint = Some(Some([0.0, 0.0, 255.0]));
        assert_eq!(AdsClass::scope_tint_of(&l), Some([0.0, 0.0, 1.0]));
        l.ads.scope_tint = Some(None);
        assert!(!AdsClass::scoped(&l));
        // A mortar (a shell, BF2's medal type 2) keeps its iron sights.
        let mut m = WeaponClass::default();
        m.ads.bank = AdsBank::Bazooka;
        m.medals_type = Some(2);
        assert_eq!(AdsClass::kind_of(&m), Some(AdsKind::Launcher));
        assert!(!AdsClass::scoped(&m));
    }
}
