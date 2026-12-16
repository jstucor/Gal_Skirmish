//! `[ours]` Aim down sights' viewmodel (`core::ads`): the first-person arms
//! and gun, moved as one rigid piece from the hip pose the BF2 clips give
//! to a pose where the gun's sight line runs down the middle of the screen.
//!
//! The stock first-person guns carry no sight node (their nodes are the
//! muzzle `hp_fire` and `hp_active`), so the sight line is found from the
//! mesh: it runs along the barrel just over the top of everything ahead of
//! the eye ([`SightProfile`]), so the tallest part (a front sight, a scope's
//! end) sits on the screen's centre. A weapon class can place the sight
//! itself with `AdsSightOffset` and move the eye with `AdsEyeDistance`.

use core::fmath::FloatExt;
use glam::{Mat4, Quat, Vec3};

/// Half the width of the gun's body around its barrel line, m (the
/// first-person models are drawn about twice life size).
pub const BODY: f32 = 0.06;
/// How far out from the barrel a launcher's side part must stand to be
/// taken for its side sight, m (the stock tubes' sight boxes stand 0.17 to
/// 0.22 out; the EMP launcher's torpedo tube has none).
pub const SIDE_SIGHT: f32 = 0.12;
/// The profile's slices along the barrel.
pub const SLICES: usize = 64;
/// Parts nearer the eye than this are behind the near plane or the cheek,
/// so they do not raise the sight line, m.
pub const NEAR: f32 = 0.12;
/// The viewmodel's kick per shot while aimed: back toward the eye (m) and
/// muzzle up (radians), easing out at [`KICK_DECAY`] a second.
pub const KICK_BACK: f32 = 0.03;
pub const KICK_PITCH: f32 = 1.6 * std::f32::consts::PI / 180.0;
pub const KICK_DECAY: f32 = 14.0;
/// The most kicks that stack.
pub const KICK_MAX: f32 = 2.0;

/// How far behind the grip the eye sits, m in the model's (twice life)
/// size, by kind (OURS; replace: the
/// maintainer's play-test).
pub fn eye_distance(kind: core::ads::AdsKind) -> f32 {
    use core::ads::AdsKind::*;
    match kind {
        Rifle => 0.45,
        Pistol => 0.55,
        Sniper => 0.3,
        Shotgun => 0.45,
        Heavy => 0.45,
        Launcher => 0.3,
    }
}

/// How far toward the sights the viewmodel moves, by kind: a chaingun's
/// model has no line to sight along (its drum stands over the barrel), so
/// it is only braced in toward the middle; the rest come all the way.
pub fn lift_share(kind: core::ads::AdsKind) -> f32 {
    match kind {
        core::ads::AdsKind::Heavy => 0.45,
        _ => 1.0,
    }
}

/// A first-person gun's top along its barrel: the highest point of its
/// body in each slice, so the sight line can run just over everything ahead
/// of the eye. The gun's frame: x across, y up, z along the barrel to the
/// muzzle; the barrel line is the muzzle `hp_fire`'s x.
#[derive(Clone, Debug, PartialEq)]
pub struct SightProfile {
    pub x: f32,
    pub z0: f32,
    pub dz: f32,
    pub top: Vec<Option<f32>>,
    /// The middle of the part furthest out on the gun's +x side: a
    /// shoulder launcher's side sight (every stock one has its sight box
    /// there, to the left of the tube as he holds it).
    pub side: Vec3,
}

impl SightProfile {
    /// The profile of a model's `positions`; `fire` its muzzle node.
    pub fn of(positions: &[[f32; 3]], fire: Option<Vec3>) -> Option<Self> {
        let pts: Vec<Vec3> = positions.iter().map(|p| Vec3::from(*p)).collect();
        let (lo, hi) = pts.iter().fold(None, |b: Option<(Vec3, Vec3)>, p| {
            Some(b.map_or((*p, *p), |(a, c)| (a.min(*p), c.max(*p))))
        })?;
        let x = fire.map_or((lo.x + hi.x) * 0.5, |f| f.x);
        let dz = ((hi.z - lo.z) / SLICES as f32).fmax(1e-4);
        let mut top = vec![None::<f32>; SLICES];
        for p in pts.iter().filter(|p| (p.x - x).abs() < BODY) {
            let k = (((p.z - lo.z) / dz) as usize).min(SLICES - 1);
            top[k] = Some(top[k].map_or(p.y, |t| t.fmax(p.y)));
        }
        let outer: Vec<Vec3> = pts.iter().filter(|p| p.x > hi.x - BODY).copied().collect();
        let side = outer.iter().copied().sum::<Vec3>() / outer.len().max(1) as f32;
        Some(Self {
            x,
            z0: lo.z,
            dz,
            top,
            side,
        })
    }

    /// The height of the sight line for an eye at `eye_z` along the barrel:
    /// the top of everything at least [`NEAR`] ahead of it.
    pub fn line(&self, eye_z: f32) -> Option<f32> {
        self.top
            .iter()
            .enumerate()
            .filter(|(k, _)| self.z0 + (*k as f32 + 1.0) * self.dz >= eye_z + NEAR)
            .filter_map(|(_, t)| *t)
            .reduce(f32::fmax)
    }

    /// The sight point at the grip (z 0) for an eye `eye` metres behind it.
    pub fn sight(&self, eye: f32) -> Vec3 {
        Vec3::new(self.x, self.line(-eye).unwrap_or(0.0), 0.0)
    }

    /// The sight point for a weapon of `kind` with the eye `eye` metres
    /// behind it: a launcher's side sight where it has one standing
    /// [`SIDE_SIGHT`] out from the barrel, else the line over the top.
    pub fn sight_for(&self, kind: core::ads::AdsKind, eye: f32) -> Vec3 {
        match kind {
            core::ads::AdsKind::Launcher if self.side.x - self.x > SIDE_SIGHT => self.side,
            _ => self.sight(eye),
        }
    }
}

/// The rigid move, in the eye's frame (x right, y up, looking down -z),
/// that takes the gun at `gun` (its frame in the eye's) to the aimed pose a
/// share `t` (0 the hip, 1 aimed) of the way: its sight point `sight` to
/// `eye` metres straight ahead, its barrel along the view, upright; then
/// `kick` shots' worth of kick about the sight point.
pub fn sight_move(gun: Mat4, sight: Vec3, eye: f32, t: f32, kick: f32) -> Mat4 {
    let (_, rot, _) = gun.to_scale_rotation_translation();
    // The gun's +z (muzzle) to the eye's -z, its +y to +y: a half turn.
    let aimed = Quat::from_rotation_y(std::f32::consts::PI);
    let full = (aimed * rot.inverse()).normalize();
    let turn = Quat::IDENTITY.slerp(full, t);
    let p = gun.transform_point3(sight);
    let goal = Vec3::new(0.0, 0.0, -eye);
    let to = p + (goal - p) * t;
    // Kick: the muzzle up (about the eye's x through the sight) and back.
    let k = kick * t;
    let kick_turn = Quat::from_rotation_x(k * KICK_PITCH);
    let kick_back = Vec3::new(0.0, 0.0, k * KICK_BACK);
    Mat4::from_translation(to + kick_back)
        * Mat4::from_quat(kick_turn * turn)
        * Mat4::from_translation(-p)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sight_line_runs_over_the_top_ahead_of_the_eye() {
        // A stock behind the eye, a receiver, a tall front sight, a part
        // off to the side.
        let pts = [
            [0.0, 0.3, -0.5],
            [0.0, 0.05, -0.2],
            [0.0, 0.08, 0.1],
            [0.0, 0.12, 0.6],
            [0.3, 0.5, 0.3],
            [0.0, 0.0, 0.7],
        ];
        let p = SightProfile::of(&pts, Some(Vec3::new(0.0, 0.03, 0.7))).unwrap();
        assert_eq!(p.sight(0.4), Vec3::new(0.0, 0.12, 0.0));
        assert_eq!(
            p.line(-0.8),
            Some(0.3),
            "the stock counts when the eye is behind it"
        );
        assert_eq!(
            p.sight_for(core::ads::AdsKind::Launcher, 0.4),
            Vec3::new(0.3, 0.5, 0.3)
        );
    }

    #[test]
    fn aimed_the_sight_sits_ahead_of_the_eye_and_the_barrel_runs_down_the_view() {
        // A gun low and right, its barrel pointing a little left of -z.
        let gun = Mat4::from_translation(Vec3::new(0.15, -0.2, -0.3))
            * Mat4::from_quat(Quat::from_rotation_y(std::f32::consts::PI + 0.1));
        let sight = Vec3::new(0.0, 0.08, 0.1);
        let m = sight_move(gun, sight, 0.2, 1.0, 0.0) * gun;
        assert!(m
            .transform_point3(sight)
            .abs_diff_eq(Vec3::new(0.0, 0.0, -0.2), 1e-5));
        let ahead = m.transform_vector3(Vec3::Z);
        assert!(ahead.abs_diff_eq(-Vec3::Z, 1e-5), "{ahead}");
        let up = m.transform_vector3(Vec3::Y);
        assert!(up.abs_diff_eq(Vec3::Y, 1e-5), "{up}");
        // At the hip nothing moves.
        assert!(sight_move(gun, sight, 0.2, 0.0, 1.0).abs_diff_eq(Mat4::IDENTITY, 1e-6));
    }
}
