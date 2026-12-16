//! `[ours]` Blaster recoil: each shot a human fires on foot kicks his aim up
//! and a little to the side; once he stops firing, his aim re-centres on the
//! point he aimed at. Modelled on how Call of Duty's recoil feels (public
//! descriptions, no code): a fixed pattern per weapon, harder kicks on the
//! first shots of a burst, a climb that builds while the trigger is held
//! and a full return after it, with BF2's spread cone as the random part. BF2 has none (its weapons only grow their spread cone,
//! `weapon.rs` `spread_per_shot`). A host option, off by default
//! ([`crate::sim::Sim::blaster_recoil`]); with it off nothing here runs and
//! [`Recoil`] stays at rest, so no hash moves.
//!
//! Each weapon class has its own kick ([`Recoil::kick_of`]), sway
//! ([`Recoil::sway_of`]) and return speed ([`Recoil::center_of`]): ODF keys
//! `RecoilKick`, `RecoilSway` (degrees) and `RecoilCenterSpeed` (degrees a
//! second) set them; a class without them gets the defaults here.
//!
//! Deterministic: the kick comes from the weapon class and the unit's own
//! shot count, never from an RNG, so it draws nothing from the sim's LCG.

use crate::fmath::FloatExt;
use crate::weapon::WeaponClass;

const DEG: f32 = std::f32::consts::PI / 180.0;

/// The smallest and largest damage-based upward kick of one trigger pull,
/// radians (a class's own `RecoilKick` is not held to them).
pub const MIN_KICK: f32 = 0.3 * DEG;
pub const MAX_KICK: f32 = 4.0 * DEG;
/// Extra kick per point of damage one trigger pull can deal.
pub const KICK_PER_DAMAGE: f32 = 0.006 * DEG;
/// The share of each kick that settles back on its own: all of it, so the
/// aim re-centres where he aimed (his own pull-down counts toward it).
pub const SETTLE_SHARE: f32 = 1.0;
/// How fast the aim re-centres once he stops firing, radians a second, for
/// a class without its own `RecoilCenterSpeed`.
pub const CENTER_SPEED: f32 = 12.0 * DEG;
/// The re-centring waits this long after the last shot, and at least
/// [`SETTLE_DELAY_SHOTS`] of the class's shot delays, so held fire climbs.
pub const MIN_SETTLE_DELAY: f32 = 0.1;
pub const SETTLE_DELAY_SHOTS: f32 = 1.25;
/// The first shots of a burst kick harder ("kick-off"), then it eases.
pub const KICK_OFF: [f32; 3] = [1.5, 1.25, 1.1];
/// A class without its own `RecoilSway` sways this share of its kick.
pub const DEFAULT_SWAY_SHARE: f32 = 0.45;
/// The sideways kick shot by shot, as a share of the class's sway: a small
/// pattern that wanders right then left, the same every burst.
pub const YAW_PATTERN: [f32; 8] = [0.67, -0.33, 1.0, -0.89, 0.44, -0.67, 0.89, -0.22];

/// One unit's recoil: the kick still to settle back, and where his aim was
/// left last tick (so his own pull against the kick counts as settling).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Recoil {
    /// Kick still to settle back (pitch up, yaw), radians.
    pub pitch: f32,
    pub yaw: f32,
    /// Shots in the current burst: which [`YAW_PATTERN`] step comes next.
    pub shots: u32,
    /// Seconds since the burst's last shot.
    pub quiet: f32,
    /// The aim (yaw, pitch) as this module left it last tick.
    pub last: (f32, f32),
}

impl Recoil {
    pub fn at_rest(&self) -> bool {
        *self == Recoil::default()
    }

    /// The upward kick of one trigger pull of class `c`, radians: its own
    /// `RecoilKick`, else one that grows with the damage the pull can deal.
    pub fn kick_of(c: &WeaponClass) -> f32 {
        c.recoil_kick.unwrap_or_else(|| {
            let damage = c.ordnance.max_damage.fmax(0.0) * c.shots_per_salvo.max(1) as f32;
            (MIN_KICK + damage * KICK_PER_DAMAGE).clamp(MIN_KICK, MAX_KICK)
        })
    }

    /// The largest sideways kick of one pull of class `c`, radians: its own
    /// `RecoilSway`, else [`DEFAULT_SWAY_SHARE`] of its kick.
    pub fn sway_of(c: &WeaponClass) -> f32 {
        c.recoil_sway
            .unwrap_or_else(|| Self::kick_of(c) * DEFAULT_SWAY_SHARE)
    }

    /// How fast class `c`'s aim re-centres, radians a second: its own
    /// `RecoilCenterSpeed`, else [`CENTER_SPEED`].
    pub fn center_of(c: &WeaponClass) -> f32 {
        c.recoil_center.unwrap_or(CENTER_SPEED)
    }

    /// How long after a shot class `c` starts to re-centre, seconds.
    pub fn settle_delay(c: &WeaponClass) -> f32 {
        (c.shot_delay[0] * SETTLE_DELAY_SHOTS).fmax(MIN_SETTLE_DELAY)
    }

    /// One tick for a human on foot holding class `c`: `aim` is his
    /// (yaw, pitch) now, `fired` the shots his weapon made this tick and
    /// `pitch_limits` his look limits. Returns his new aim.
    pub fn step(
        &mut self,
        c: &WeaponClass,
        aim: (f32, f32),
        fired: usize,
        dt: f32,
        pitch_limits: (f32, f32),
    ) -> (f32, f32) {
        self.step_scaled(c, aim, fired, dt, pitch_limits, 1.0)
    }

    /// [`Recoil::step`] with this tick's kicks times `scale`: aiming down
    /// the sights kicks less (`crate::ads::AdsClass::recoil_scale_of`).
    pub fn step_scaled(
        &mut self,
        c: &WeaponClass,
        aim: (f32, f32),
        fired: usize,
        dt: f32,
        pitch_limits: (f32, f32),
        scale: f32,
    ) -> (f32, f32) {
        let (mut yaw, mut pitch) = aim;
        // His own pull against the kick settles it: aim moved down (or back
        // across) since last tick takes that much off what is left.
        if !self.at_rest() {
            let dp = pitch - self.last.1;
            let dy = yaw - self.last.0;
            if dp < 0.0 && dp > -0.5 {
                self.pitch = (self.pitch + dp).fmax(0.0);
            }
            if dy.abs() < 0.5 && dy * self.yaw < 0.0 {
                self.yaw = if self.yaw > 0.0 {
                    (self.yaw + dy).fmax(0.0)
                } else {
                    (self.yaw + dy).fmin(0.0)
                };
            }
        }
        if fired > 0 {
            let (kick, sway) = (Self::kick_of(c) * scale, Self::sway_of(c) * scale);
            for _ in 0..fired {
                let n = self.shots as usize;
                let k = kick * KICK_OFF.get(n).copied().unwrap_or(1.0);
                let side = YAW_PATTERN[n % YAW_PATTERN.len()] * sway;
                pitch += k;
                yaw -= side; // positive yaw turns left: a positive step kicks right
                self.pitch += k * SETTLE_SHARE;
                self.yaw -= side * SETTLE_SHARE;
                self.shots = self.shots.wrapping_add(1);
            }
            self.quiet = 0.0;
        } else {
            self.quiet += dt;
            let total = (self.pitch * self.pitch + self.yaw * self.yaw).sqrt();
            if total > 0.0 && self.quiet >= Self::settle_delay(c) {
                let back = (Self::center_of(c) * dt).fmin(total) / total;
                let (bp, by) = (self.pitch * back, self.yaw * back);
                pitch -= bp;
                yaw -= by;
                self.pitch -= bp;
                self.yaw -= by;
                if self.pitch.abs() < 1e-5 && self.yaw.abs() < 1e-5 {
                    self.pitch = 0.0;
                    self.yaw = 0.0;
                }
            }
            if self.pitch == 0.0 && self.yaw == 0.0 {
                self.shots = 0;
                self.quiet = 0.0;
            }
        }
        let (lo, hi) = pitch_limits;
        pitch = pitch.clamp(lo, hi);
        self.last = (yaw, pitch);
        if self.pitch == 0.0 && self.yaw == 0.0 && self.shots == 0 {
            // At rest: forget the aim too, so a resting unit hashes nothing.
            self.last = (0.0, 0.0);
        }
        (yaw, pitch)
    }

    pub(crate) fn hash_into(&self, eat: &mut impl FnMut(&[u8])) {
        if self.at_rest() {
            return;
        }
        eat(b"RECOIL");
        for v in [self.pitch, self.yaw, self.last.0, self.last.1, self.quiet] {
            eat(&v.hash_bits().to_le_bytes());
        }
        eat(&self.shots.to_le_bytes());
    }
}

impl crate::sim::Sim {
    /// Unit `i`'s recoil for this tick, once his weapon (class `wc_idx`)
    /// has fired its `fired` shots, so those bolts left along the aim
    /// before the kick: only a human's, only with
    /// [`crate::sim::Sim::blaster_recoil`]. `turned` is the fire loop's
    /// lagged press: the rest of its turn, put back after, carries the kick.
    pub(crate) fn recoil_after_fire(
        &mut self,
        i: usize,
        wc_idx: usize,
        fired: usize,
        dt: f32,
        turned: &mut Option<(usize, (f32, f32))>,
    ) {
        if !self.blaster_recoil || !self.units[i].is_human() {
            return;
        }
        let wc = &self.weapon_classes[wc_idx];
        let u = &mut self.units[i];
        let limits = u.soldier.pitch_limits(&u.consts);
        let aim = (u.soldier.yaw, u.soldier.pitch);
        let scale = if u.aiming_down_sights() {
            crate::ads::AdsClass::recoil_scale_of(wc)
        } else {
            1.0
        };
        // A trigger pull's kick already counts all its pellets
        // ([`Recoil::kick_of`]): a shotgun's salvo kicks once.
        let pulls = fired.div_ceil(wc.shots_per_salvo.max(1) as usize);
        let kicked = u.recoil.step_scaled(wc, aim, pulls, dt, limits, scale);
        (u.soldier.yaw, u.soldier.pitch) = kicked;
        if let Some((_, to)) = turned.as_mut().filter(|(j, _)| *j == i) {
            to.0 += kicked.0 - aim.0;
            to.1 = (to.1 + kicked.1 - aim.1).clamp(limits.0, limits.1);
            if !u.recoil.at_rest() {
                u.recoil.last = *to;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rifle() -> WeaponClass {
        let mut c = WeaponClass::default();
        c.ordnance.max_damage = 30.0;
        c
    }

    const LIMITS: (f32, f32) = (-1.4, 1.4);

    #[test]
    fn a_shot_kicks_the_aim_up_harder_at_the_start_of_a_burst() {
        let mut r = Recoil::default();
        let c = rifle();
        let k = Recoil::kick_of(&c);
        let mut aim = (0.0, 0.0);
        let mut kicks = Vec::new();
        for _ in 0..5 {
            let next = r.step(&c, aim, 1, 1.0 / 30.0, LIMITS);
            kicks.push(next.1 - aim.1);
            aim = next;
        }
        for (got, want) in kicks.iter().zip([1.5 * k, 1.25 * k, 1.1 * k, k, k]) {
            assert!((got - want).abs() < 1e-6, "{kicks:?}");
        }
    }

    #[test]
    fn held_fire_climbs_then_the_aim_recentres_where_he_aimed() {
        let mut r = Recoil::default();
        let mut c = rifle();
        c.shot_delay[0] = 0.2;
        let dt = 1.0 / 30.0;
        let mut aim = (0.0, 0.0);
        // A shot every 6 ticks (0.2 s): no re-centring between them.
        let mut high = 0.0;
        for t in 0..60 {
            aim = r.step(&c, aim, usize::from(t % 6 == 0), dt, LIMITS);
            assert!(aim.1 >= high - 1e-6, "climbs while firing");
            high = aim.1;
        }
        assert!(high > 5.0 * Recoil::kick_of(&c));
        for _ in 0..300 {
            aim = r.step(&c, aim, 0, dt, LIMITS);
        }
        assert!(aim.0.abs() < 1e-4 && aim.1.abs() < 1e-4, "{aim:?}");
        assert!(r.at_rest());
    }

    #[test]
    fn pulling_down_settles_the_kick_himself() {
        let mut r = Recoil::default();
        let c = rifle();
        let (y, p) = r.step(&c, (0.0, 0.0), 1, 1.0 / 30.0, LIMITS);
        // He pulls all of it down at once: nothing is left to settle.
        let (_, p2) = r.step(&c, (y, p - 1.0 * DEG), 0, 1.0 / 30.0, LIMITS);
        assert_eq!(p2, p - 1.0 * DEG);
        assert_eq!(r.pitch, 0.0);
    }

    #[test]
    fn bigger_guns_kick_harder_within_the_limits() {
        let mut big = rifle();
        big.ordnance.max_damage = 5000.0;
        assert_eq!(Recoil::kick_of(&big), MAX_KICK);
        assert!(Recoil::kick_of(&rifle()) < Recoil::kick_of(&big));
        assert!(Recoil::kick_of(&WeaponClass::default()) >= MIN_KICK);
    }

    #[test]
    fn a_class_can_set_its_own_kick_and_sway() {
        let mut c = rifle();
        c.recoil_kick = Some(2.0 * DEG);
        c.recoil_sway = Some(0.0);
        assert_eq!(Recoil::kick_of(&c), 2.0 * DEG);
        let mut r = Recoil::default();
        let (y, p) = r.step(&c, (0.0, 0.0), 3, 1.0 / 30.0, LIMITS);
        assert_eq!(y, 0.0, "no sway");
        // Three shots, all inside the kick-off.
        let want: f32 = KICK_OFF.iter().map(|k| k * 2.0 * DEG).sum();
        assert!((p - want).abs() < 1e-6);
        // Without its own sway it sways a share of its kick.
        c.recoil_sway = None;
        assert_eq!(Recoil::sway_of(&c), 2.0 * DEG * DEFAULT_SWAY_SHARE);
    }

    #[test]
    fn the_kick_respects_the_look_limits() {
        let mut r = Recoil::default();
        let (_, p) = r.step(&rifle(), (0.0, 1.4), 3, 1.0 / 30.0, LIMITS);
        assert_eq!(p, 1.4);
    }

    #[test]
    fn aiming_down_the_sights_kicks_its_share() {
        let c = rifle();
        let (mut hip, mut ads) = (Recoil::default(), Recoil::default());
        let (_, p) = hip.step(&c, (0.0, 0.0), 1, 1.0 / 30.0, LIMITS);
        let (_, q) = ads.step_scaled(&c, (0.0, 0.0), 1, 1.0 / 30.0, LIMITS, 0.7);
        assert!((q - 0.7 * p).abs() < 1e-7, "{p} {q}");
    }
}
