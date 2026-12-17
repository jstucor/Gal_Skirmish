//! `[ours]` The Cold War base guns (`docs/cw-gunsmith.md`, step 2): every BF2
//! blaster the weapon map pairs with a Cold War gun takes that gun's exact
//! final-patch base numbers from [`super::cw_table`]: damage per range band,
//! fire rate, magazine, reload, bullet velocity, headshot multiplier and
//! starting ammo. A value the table lacks keeps its BF2 value. Launchers and
//! specials (`base: None`) and anything that is not a plain bolt stay BF2.
//!
//! Setup data, like `Sim::cod_feel`: [`apply_cold_war_guns`] runs once when a
//! round is built (never per tick), over the weapon classes the roster
//! registered. Every value it sets is absolute, so running it twice changes
//! nothing; a loadout's attachment clones are built from the adjusted class
//! and so carry the base numbers (`core::loadout::build`).
//!
//! How each number lands in the weapon sim:
//! - damage: `OrdnanceClass::max_damage` is the near band; the farther bands
//!   are `OrdnanceClass::bands` steps at `distance / velocity` flight time
//!   (the sim's falloff is by bolt age), replacing the BF2 falloff. Person and
//!   droid damage scales are 1, so a soldier takes the exact number against
//!   the Cold War health of 150; vehicles and buildings keep BF2's scales.
//!   The class is flagged `cold_war` so the damage is not rescaled.
//! - a shotgun's Cold War damage is the total of one shot's pellets (the
//!   sheet's 159 is a one-shot kill at 150 health); each of the class's
//!   `shots_per_salvo` pellets deals its share.
//! - fire rate: `shot_delay` so one cycle of the class's salvo takes
//!   `rounds * 60 / rpm` seconds; the BF2 trigger mode stays.
//! - magazine and reload: `rounds_per_clip`, `reload_time`. A heat weapon
//!   (the BF2 pistols) drops its heat so the magazine is what limits it.
//! - velocity: `WeaponClass::set_bolt_speed`, which keeps the bolt's reach.
//!   The COD feel's 640 m/s stays only on a gun with no velocity data.
//! - starting ammo: one loaded magazine plus `reserve / magazine` clips, in
//!   the classes' `total_clips` and slots.
//! - headshot multiplier: `WeaponClass::head_scale`.
//! - ADS and sprint-to-fire times are in the table for the later sim work;
//!   nothing reads them yet.

use super::cw_table::{self, CwBase};
use core::sim::Sim;
use core::unit::SlotSpec;
use core::weapon::{DamageBand, WeaponClass};

/// The BF2 class this base applies to: a plain infantry bolt weapon. Beams,
/// emitters, fat rays (the sonic blaster's secondary), launchers, thrown and
/// charge weapons keep their BF2 numbers.
fn plain_bolt(w: &WeaponClass) -> bool {
    let o = &w.ordnance;
    o.kind == core::weapon::OrdKind::Other
        && w.thrown.is_none()
        && o.sticky.is_none()
        && o.missile.is_none()
        && o.beam.is_none()
        && o.fat_ray.is_none()
        && o.min_damage.is_none()
        && o.knots.is_empty()
        && w.emitter.is_none()
        && w.stages.is_empty()
        && w.secondary.as_ref().is_none_or(|s| s.ordnance.fat_ray.is_none())
        && o.max_damage > 0.0
        && w.name.to_ascii_lowercase().contains("_weap_inf_")
}

/// The base a stock weapon class takes, if any.
fn base_of(w: &WeaponClass) -> Option<&'static CwBase> {
    let cw = cw_table::find(&w.name)?;
    if !cw.key.eq_ignore_ascii_case(&w.name) || !plain_bolt(w) {
        return None;
    }
    cw.base.as_ref()
}

/// Clips a soldier starts with for a gun: the loaded magazine plus its
/// reserve in magazines (`WeaponState::with_clips`: clips counts the loaded
/// one). `None` when the table has no reserve or magazine.
pub fn start_clips(b: &CwBase) -> Option<u32> {
    let (mag, reserve) = (b.magazine?, b.reserve?);
    (mag > 0).then(|| 1 + (reserve as f32 / mag as f32).round() as u32)
}

/// The starting clips weapon `w` takes (see [`start_clips`]) if it is a
/// mapped Cold War gun; the loadout catalog's default for it.
pub fn clips_for(w: &WeaponClass) -> Option<u32> {
    base_of(w).and_then(start_clips)
}

fn apply(w: &mut WeaponClass, b: &CwBase) {
    match b.velocity_ms {
        Some(v) => w.set_bolt_speed(v),
        None => w.cod_bolts(),
    }
    let speed = w.ordnance.velocity;
    let shotgun = w.name.to_ascii_lowercase().contains("shotgun") && w.shots_per_salvo > 1;
    let pellets = if shotgun { w.shots_per_salvo as f32 } else { 1.0 };
    let o = &mut w.ordnance;
    o.max_damage = b.damage[0] / pellets;
    o.falloff = None;
    o.bands = b
        .band_end_m
        .iter()
        .zip(&b.damage[1..])
        .map(|(end, dmg)| DamageBand {
            from_age: end / speed,
            damage: dmg / pellets,
        })
        .collect();
    // Person and droid: the exact number. Animals, vehicles and buildings
    // keep BF2's scales.
    o.scales[0] = 1.0;
    o.scales[2] = 1.0;
    if let Some(rpm) = b.rpm.filter(|r| *r > 0.0) {
        let salvos = w.salvo_count.max(1) as f32;
        let rounds = if shotgun { 1 } else { w.shots_per_salvo.max(1) };
        let cycle = salvos * rounds as f32 * 60.0 / rpm;
        let extra = w.initial_salvo_delay
            + (salvos - 1.0) * 0.5 * (w.salvo_delay[0] + w.salvo_delay[1]);
        let delay = (cycle - extra).max(0.01);
        w.shot_delay = [delay, delay];
    }
    if let Some(mag) = b.magazine.filter(|m| *m > 0) {
        w.rounds_per_clip = mag;
        w.heat_per_shot = 0.0;
    }
    if let Some(r) = b.reload_s {
        w.reload_time = r;
    }
    if let Some(h) = b.head_mult {
        w.head_scale = Some(h);
    }
    w.set_cold_war(true);
}

/// Give every mapped BF2 weapon class its Cold War base, and the classes
/// that carry one their Cold War starting ammo. Call once on a round's built
/// sim, before the first step (and before loadout clones are built, so they
/// inherit it). Returns how many weapon classes changed.
pub fn apply_cold_war_guns(sim: &mut Sim) -> usize {
    let mut clips: Vec<Option<u32>> = Vec::with_capacity(sim.weapon_classes.len());
    let mut changed = 0;
    for w in &mut sim.weapon_classes {
        match base_of(w) {
            Some(b) => {
                apply(w, b);
                clips.push(start_clips(b));
                changed += 1;
            }
            None => clips.push(None),
        }
    }
    let of = |wc: usize| clips.get(wc).copied().flatten();
    for table in &mut sim.classes {
        for c in table.iter_mut() {
            if let Some(n) = of(c.weapon_class) {
                c.total_clips = n;
            }
            if c.slots.iter().any(|s| of(s.weapon_class).is_some()) {
                let slots: Vec<SlotSpec> = c
                    .slots
                    .iter()
                    .map(|s| SlotSpec {
                        clips: of(s.weapon_class).unwrap_or(s.clips),
                        ..*s
                    })
                    .collect();
                c.slots = slots.into();
            }
        }
    }
    changed
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::weapon::{Health, HealthType, WeaponState};

    /// A BF2-like rifle: 160 m/s bolt, falloff, 0.1 s shot delay, 100 health
    /// scale, heat and no magazine.
    fn stock(name: &str) -> WeaponClass {
        let mut w = WeaponClass::default();
        w.name = name.into();
        w.shot_delay = [0.1, 0.1];
        w.ordnance.velocity = 160.0;
        w.ordnance.life_span = 1.25;
        w.ordnance.max_damage = 60.0;
        w.ordnance.scales = [0.9, 1.0, 0.8, 1.0, 1.0, 1.0, 1.0];
        w.ordnance.falloff = Some(core::weapon::Falloff {
            start_time: 0.2,
            duration: 0.3,
            end_damage: 30.0,
        });
        w
    }

    /// A sim holding only `ws` as its weapon classes (`Sim::empty` brings
    /// a stock rifle of its own, which is a mapped name).
    fn sim_with(ws: Vec<WeaponClass>) -> Sim {
        let mut s = Sim::empty(1);
        s.weapon_classes.clear();
        for w in ws {
            s.add_weapon_class(w);
        }
        s
    }

    #[test]
    fn xm4_takes_its_cold_war_numbers() {
        let mut s = sim_with(vec![stock("rep_weap_inf_rifle")]);
        assert_eq!(apply_cold_war_guns(&mut s), 1);
        let w = &s.weapon_classes[0];
        assert!(w.cold_war && w.ordnance.cold_war);
        assert_eq!(w.ordnance.max_damage, 30.0);
        assert!(w.ordnance.falloff.is_none());
        assert_eq!(w.ordnance.velocity, 657.0);
        // 45.72 m at 657 m/s: past it, 28.
        let near = w.ordnance.damage_desc(45.0 / 657.0, false);
        let far = w.ordnance.damage_desc(46.0 / 657.0, false);
        assert_eq!((near.damage, far.damage), (30.0, 28.0));
        assert!(near.cold_war);
        assert_eq!(w.ordnance.scales[0], 1.0);
        // The reach is kept: 160 x 1.25 = 200 m.
        assert!((w.ordnance.velocity * w.ordnance.life_span - 200.0).abs() < 0.01);
        assert_eq!(w.rounds_per_clip, 30);
        assert_eq!(w.reload_time, 2.1);
        assert_eq!(w.head_scale, Some(1.4));
        assert!((w.shot_delay[0] - 60.0 / 722.0).abs() < 1e-6);
        // Idempotent.
        let before = s.weapon_classes[0].clone();
        apply_cold_war_guns(&mut s);
        assert_eq!(s.weapon_classes[0], before);
    }

    #[test]
    fn xm4_fires_722_rounds_a_minute() {
        let mut s = sim_with(vec![stock("rep_weap_inf_rifle")]);
        apply_cold_war_guns(&mut s);
        let c = &s.weapon_classes[0];
        let mut w = WeaponState::new(c, false, 3);
        let mut lcg = core::lcg::GameLcg::new(1);
        let mut shots = Vec::new();
        let fi = core::weapon::FireInput {
            held: true,
            blocked: false,
            infinite_ammo: true,
            no_reload: true,
            ai_dispersion: None,
        };
        let ticks = 30 * 20;
        for _ in 0..ticks {
            w.update(core::TICK_DT, c, fi, &mut lcg, &mut shots);
        }
        let rpm = shots.len() as f32 * 3.0; // 20 s
        assert!((rpm - 722.0).abs() < 8.0, "{rpm} rpm");
    }

    #[test]
    fn five_hits_kill_a_cold_war_soldier() {
        let mut s = sim_with(vec![stock("rep_weap_inf_rifle")]);
        apply_cold_war_guns(&mut s);
        let desc = s.weapon_classes[0].ordnance.damage_desc(0.0, false);
        let mut h = Health::new(150.0, HealthType::Person);
        let mut n = 0;
        while h.alive() {
            h.take_damage(&desc, 1.0, false, 1.0);
            n += 1;
        }
        assert_eq!(n, 5);
    }

    #[test]
    fn a_gun_missing_data_keeps_its_bf2_values_and_unmapped_guns_are_untouched() {
        // The Sonic blaster has no velocity, headshot or ADS data: its bolt
        // keeps the COD feel's speed. (A plain-bolt stand-in: the real one
        // has a fat-ray secondary and is skipped.)
        let mut s = sim_with(vec![
            stock("imp_weap_inf_sonic_blaster"),
            stock("rep_weap_inf_pistol"),
            stock("rep_weap_inf_rocket_launcher"),
            stock("rep_weap_inf_made_up"),
        ]);
        apply_cold_war_guns(&mut s);
        let m = &s.weapon_classes[0];
        assert_eq!(m.ordnance.max_damage, 150.0);
        assert_eq!(m.ordnance.velocity, core::weapon::COD_BOLT_SPEED);
        assert_eq!(m.head_scale, None);
        // 1911: three data points of its own.
        let p = &s.weapon_classes[1];
        assert_eq!((p.ordnance.max_damage, p.ordnance.velocity), (50.0, 200.0));
        assert_eq!(p.ordnance.damage_desc(30.0 / 200.0, false).damage, 40.0);
        // A launcher and a gun with no entry are as stocked.
        assert_eq!(s.weapon_classes[2], stock("rep_weap_inf_rocket_launcher"));
        assert_eq!(s.weapon_classes[3], stock("rep_weap_inf_made_up"));
    }

    #[test]
    fn a_non_plain_bolt_stays_bf2() {
        let mut fat = stock("imp_weap_inf_sonic_blaster");
        fat.secondary = Some(core::weapon::Secondary {
            name: "x".into(),
            ordnance: core::weapon::OrdnanceClass {
                fat_ray: Some(Default::default()),
                ..Default::default()
            },
            period: 1,
            index: usize::MAX,
        });
        let mut s = sim_with(vec![]);
        let i = s.add_weapon_class(fat);
        assert_eq!(apply_cold_war_guns(&mut s), 0);
        assert_eq!(s.weapon_classes[i].ordnance.max_damage, 60.0);
        assert!(!s.weapon_classes[i].cold_war);
    }

    #[test]
    fn a_shotgun_splits_its_total_over_its_pellets() {
        let mut g = stock("rep_weap_inf_shotgun");
        g.shots_per_salvo = 8;
        g.heat_per_shot = 0.3;
        let mut s = sim_with(vec![g]);
        apply_cold_war_guns(&mut s);
        let w = &s.weapon_classes[0];
        assert_eq!(w.ordnance.max_damage * 8.0, 159.0);
        assert_eq!(w.heat_per_shot, 0.0);
        // 66 rpm per pump: one cycle of 8 pellets.
        assert!((w.shot_delay[0] - 60.0 / 66.0).abs() < 1e-5);
    }

    #[test]
    fn a_three_band_gun_steps_twice() {
        let mut s = sim_with(vec![stock("all_weap_inf_pistol")]);
        apply_cold_war_guns(&mut s);
        let o = &s.weapon_classes[0].ordnance;
        let at = |m: f32| o.damage_desc(m / 300.0, false).damage;
        assert_eq!((at(10.0), at(27.0), at(40.0)), (75.0, 54.0, 49.0));
    }

    #[test]
    fn classes_start_with_cold_war_ammo() {
        let mut s = sim_with(vec![stock("rep_weap_inf_rifle"), stock("rep_weap_inf_rocket_launcher")]);
        let mut uc = core::unit::UnitClass {
            consts: Default::default(),
            max_health: 300.0,
            health_type: HealthType::Person,
            weapon_class: 0,
            total_clips: 9,
            weapon_slot: 0,
            slots: std::sync::Arc::new([SlotSpec { slot: 1, channel: 0, weapon_class: 1, clips: 4 }]),
            jet: false,
            capture_posts: true,
            drops: Default::default(),
            chunk: None,
            min: 0,
            max: None,
            unlock_points: 0,
            droideka: None,
        };
        uc.total_clips = 9;
        s.classes[0] = vec![uc];
        apply_cold_war_guns(&mut s);
        assert_eq!(s.classes[0][0].total_clips, 3); // 30+60
        assert_eq!(s.classes[0][0].slots[0].clips, 4); // launcher stays
    }
}
