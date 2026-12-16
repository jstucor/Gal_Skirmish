//! `[ours]` Aim down sights pictures (`core::ads`, `game::first_person::ads`):
//! every on-foot weapon of the playable BF2 sides, held in first person
//! with the Aim Down Sights option on, captured at the hip, fully aimed
//! and aimed a few shots into a burst (blaster recoil on).
//!
//! Usage: `ads_shots <out_dir> [side ...] [--only <substring>] [--map <map>]`
//! (sides default to rep cis all imp; the map to bf2_nab2). Reads the baked
//! data from `engine/assets_baked`, or from `openbf.pak` beside this
//! executable. Writes `<side>_<weapon>_{hip,ads,recoil}.png` and prints one
//! line per weapon (its kind, sights magnification and sight point).
#![allow(clippy::disallowed_methods)] // f32::max/min: a harness, not the LAN sim

use anyhow::{anyhow, Context, Result};
use core::sim::{buttons, PadState};
use glam::Vec3;
use std::path::{Path, PathBuf};

const SIZE: [u32; 2] = [1280, 720];
const HELD: u32 = buttons::FIRST_PERSON | buttons::ADS;

fn classes(side: &str) -> &'static [&'static str] {
    match side {
        "rep" => &[
            "rep_inf_ep3_rifleman",
            "rep_inf_ep3_rocketeer",
            "rep_inf_ep3_sniper",
            "rep_inf_ep3_engineer",
            "rep_inf_ep3_officer",
            "rep_inf_ep3_jettrooper",
            "rep_inf_ep2_rocketeer_chaingun",
            "rep_inf_ep3_marine",
        ],
        "cis" => &[
            "cis_inf_rifleman",
            "cis_inf_rocketeer",
            "cis_inf_sniper",
            "cis_inf_engineer",
            "cis_inf_officer",
            "cis_inf_marine",
        ],
        "all" => &[
            "all_inf_rifleman",
            "all_inf_rocketeer",
            "all_inf_sniper",
            "all_inf_engineer",
            "all_inf_officer",
            "all_inf_wookiee",
            "all_inf_marine",
        ],
        "imp" => &[
            "imp_inf_rifleman",
            "imp_inf_rocketeer",
            "imp_inf_sniper",
            "imp_inf_engineer",
            "imp_inf_officer",
            "imp_inf_dark_trooper",
            "imp_inf_marine",
        ],
        _ => &[],
    }
}

fn enemy(side: &str) -> &'static str {
    match side {
        "rep" => "cis",
        "cis" => "rep",
        "all" => "imp",
        _ => "all",
    }
}

struct Stage<'a> {
    root: &'a Path,
    out: &'a Path,
    scene: game::assets::Scene,
    r: render::Renderer,
    gpu: game::viewer::SceneGpu,
    hud: game::hud_feed::HudView,
}

fn walk_for(stage: &Stage, side: &str, class: &str) -> Result<game::walk::WalkSim> {
    let sides = [side, enemy(side)];
    let db = game::roster::load_classdb(&stage.root.join("classes"), "bf2", &sides)?;
    let roster = game::roster::ClassRoster::build(&db, class, 1, None)?;
    let mut sim = core::sim::Sim::empty(42);
    sim.ground_rules = core::soldier::GroundRules::Bf2;
    sim.blaster_recoil = true;
    stage.scene.install_collision(&mut sim);
    let uc = roster.register(&mut sim, &mut Vec::new());
    let visual = game::walk::ClassVisual::from_roster_with_held(&roster);
    let faction = game::roster::FactionRoster {
        faction: side.into(),
        classes: vec![roster.clone()],
    };
    let t = game::walk::TeamTemplate::from_roster(&faction, &uc, vec![visual]);
    let mut enemy_t = t.clone();
    enemy_t.faction = sides[1].into();
    let layout = game::layout::MapLayout::from_manifest(&stage.scene.manifest);
    let at = layout.cps.first().map_or(Vec3::ZERO, |p| p.pos) + Vec3::new(8.0, 1.0, 8.0);
    let mut walk =
        game::walk::WalkSim::with_teams(sim, stage.scene.heightfield(), at, [t, enemy_t], None);
    // Tuning: ADS_EYE=<m> moves every weapon's eye.
    if let Some(eye) = std::env::var("ADS_EYE").ok().and_then(|v| v.parse().ok()) {
        for c in &mut walk.sim.weapon_classes {
            c.ads.eye = Some(eye);
        }
    }
    let pi = walk.player.index as usize;
    walk.sim.units[pi].first_person = true;
    walk.sim.units[pi].soldier.pitch = 0.0;
    if let Ok(yaw) = std::env::var("ADS_YAW") {
        walk.sim.units[pi].soldier.yaw = yaw.parse().context("ADS_YAW")?;
    }
    Ok(walk)
}

fn model(w: &game::walk::WalkSim, side: &str) -> ui::hud::HudModel {
    let me = &w.sim.units[w.player.index as usize];
    let [weapon, weapon2] = game::hud_feed::weapon_rows(w);
    ui::hud::HudModel {
        team_names: [side.to_owned(), enemy(side).to_owned()],
        tickets: [150, 150],
        hp: me.health.cur,
        hp_max: me.health.max,
        energy: me.soldier.energy,
        energy_max: me.consts.energy_bar,
        weapon,
        weapon2,
        reticle: (!w.ads_hides_reticle()).then(|| game::hud_feed::reticle_relation(&w.sim, 0)),
        reticle_y: w.reticle_y(),
        stats: Some(ui::hud::HudStats::default()),
        player_team: me.team,
        scope: game::hud_feed::scope_view(w),
        ..Default::default()
    }
}

fn picture(
    stage: &mut Stage,
    walk: &game::walk::WalkSim,
    vis: &mut game::soldier_vis::SoldierVisuals,
    side: &str,
    path: &Path,
) -> Result<()> {
    let m = model(walk, side);
    stage.hud.update(&m, 0.0, SIZE);
    stage.hud.update(&m, 1.0, SIZE);
    let cam = walk.camera();
    let mut draws = stage.gpu.view_draws(&walk.sim, walk.player);
    vis.prepare_view(walk, &cam, SIZE[0] as f32 / SIZE[1] as f32);
    let mut skinned = vis.draws(walk);
    draws.extend(vis.weapon_draws(walk));
    let (arms, gun) = vis.first_person_draws(walk, &cam);
    skinned.extend(arms);
    draws.extend(gun);
    let hud = &mut stage.hud;
    stage
        .r
        .render_frame(
            &cam,
            &draws,
            &skinned,
            stage.gpu.clear,
            Some(&mut |dev, q, enc, view, size| hud.paint(dev, q, enc, view, size)),
        )
        .map_err(|e| anyhow!("render: {e}"))?;
    let (rgba, w, h) = stage
        .r
        .capture_rgba()
        .map_err(|e| anyhow!("capture: {e}"))?;
    let png = render::encode_png_rgb(&rgba, w, h).map_err(|e| anyhow!("png: {e}"))?;
    std::fs::write(path, png)?;
    Ok(())
}

fn step(walk: &mut game::walk::WalkSim, vis: &mut game::soldier_vis::SoldierVisuals, b: u32) {
    walk.step_tick(&[PadState {
        buttons: b | HELD,
        ..Default::default()
    }]);
    vis.update(walk, core::TICK_DT);
}

fn main() -> Result<()> {
    let mut args = std::env::args().skip(1);
    let out = PathBuf::from(args.next().context("ads_shots <out_dir> [side ...]")?);
    let mut sides = Vec::new();
    let mut only = None;
    let mut map = "bf2_nab2".to_owned();
    while let Some(a) = args.next() {
        match a.as_str() {
            "--only" => only = args.next(),
            "--map" => map = args.next().context("--map <map>")?,
            _ => sides.push(a),
        }
    }
    if sides.is_empty() {
        sides = ["rep", "cis", "all", "imp"].map(String::from).to_vec();
    }
    std::fs::create_dir_all(&out)?;
    let root = game::assets::baked_root();
    pak::mount(&root, "assets_baked");
    let mut scene = game::assets::load_scene(&root.join(&map))?;
    scene.apply_mode_layer("con");
    let mut r =
        render::Renderer::new_headless(SIZE[0], SIZE[1]).map_err(|e| anyhow!("renderer: {e}"))?;
    let gpu = game::viewer::upload_scene(&mut r, &scene)?;
    let hud = game::hud_feed::HudView::for_renderer(&root, &r)?;
    let mut stage = Stage {
        root: &root,
        out: &out,
        scene,
        r,
        gpu,
        hud,
    };
    let mut index = Vec::new();
    for side in &sides {
        let mut seen = std::collections::BTreeSet::new();
        for class in classes(side) {
            let mut walk = match walk_for(&stage, side, class) {
                Ok(w) => w,
                Err(e) => {
                    eprintln!("{class}: {e:#}");
                    continue;
                }
            };
            let mut vis = game::soldier_vis::SoldierVisuals::for_walk(
                &mut stage.r,
                stage.root,
                &stage.scene,
                &walk,
            );
            let pi = walk.player.index as usize;
            for _ in 0..45 {
                step(&mut walk, &mut vis, 0);
            }
            let first = walk.sim.units[pi].weapon_class;
            loop {
                let wc_idx = walk.sim.units[pi].weapon_class;
                let wc = walk.sim.weapon_classes[wc_idx].clone();
                let kind = core::ads::AdsClass::kind_of(&wc);
                let wanted = only.as_deref().is_none_or(|o| wc.name.contains(o));
                if kind.is_some() && wanted && seen.insert(wc.name.clone()) {
                    shoot_weapon(
                        &mut stage, &mut walk, &mut vis, side, class, &wc, &mut index,
                    )?;
                }
                // The next weapon in channel 0.
                step(&mut walk, &mut vis, buttons::SWITCH_WEAPON);
                for _ in 0..40 {
                    step(&mut walk, &mut vis, 0);
                }
                if walk.sim.units[pi].weapon_class == first || !walk.sim.units[pi].alive {
                    break;
                }
            }
        }
    }
    let mut md = String::from(
        "# Aim down sights screenshots\n\nEvery on-foot weapon of the playable BF2 sides, first person with Aim Down Sights and Blaster Recoil on. `hip` is the weapon lowered, `raise` half way up, `ads` fully aimed, `recoil` aimed a few shots into a burst.\n\n| side | class | weapon | kind | sights zoom | hip | half raised | aimed | recoil |\n|---|---|---|---|---|---|---|---|---|\n",
    );
    for line in &index {
        md.push_str(line);
        md.push('\n');
    }
    std::fs::write(out.join("index.md"), md)?;
    println!("{} weapons -> {}", index.len(), out.display());
    Ok(())
}

fn shoot_weapon(
    stage: &mut Stage,
    walk: &mut game::walk::WalkSim,
    vis: &mut game::soldier_vis::SoldierVisuals,
    side: &str,
    class: &str,
    wc: &core::weapon::WeaponClass,
    index: &mut Vec<String>,
) -> Result<()> {
    let pi = walk.player.index as usize;
    let kind = core::ads::AdsClass::kind_of(wc);
    let zoom = core::ads::AdsClass::zoom_of(wc);
    let name = |tag: &str| format!("{side}_{}_{tag}.png", wc.name);
    // Hip.
    for _ in 0..30 {
        step(walk, vis, 0);
    }
    let aim0 = (
        walk.sim.units[pi].soldier.yaw,
        walk.sim.units[pi].soldier.pitch,
    );
    picture(stage, walk, vis, side, &stage.out.join(name("hip")))?;
    // Half raised, then aimed: ZOOM held past the raise.
    let time = core::ads::AdsClass::time_of(wc);
    let half = ((time * 0.5) / core::TICK_DT).round().max(1.0) as u32;
    for _ in 0..half {
        step(walk, vis, buttons::ZOOM);
    }
    picture(stage, walk, vis, side, &stage.out.join(name("raise")))?;
    for _ in half..20 {
        step(walk, vis, buttons::ZOOM);
    }
    picture(stage, walk, vis, side, &stage.out.join(name("ads")))?;
    let ads_ok = walk.sim.units[pi].aiming_down_sights();
    // A burst: held (or tapped, for a single-shot or charge trigger) until
    // a few shots have left, captured the tick the last one did.
    let want = if wc.rounds_per_clip == 0 {
        4
    } else {
        wc.rounds_per_clip.clamp(1, 4)
    } as u64;
    let start = walk.sim.units[pi].weapon.shots_fired;
    let tap = wc.trigger_single || wc.max_pressed_time > 0.0;
    let mut k = 0u32;
    let mut fired = 0;
    while k < 150 {
        let fire = if tap { k % 4 < 2 } else { true };
        step(
            walk,
            vis,
            buttons::ZOOM | if fire { buttons::FIRE } else { 0 },
        );
        k += 1;
        fired = walk.sim.units[pi].weapon.shots_fired - start;
        if fired >= want {
            break;
        }
    }
    let kicked = (
        walk.sim.units[pi].soldier.yaw,
        walk.sim.units[pi].soldier.pitch,
    );
    picture(stage, walk, vis, side, &stage.out.join(name("recoil")))?;
    // Back to the hip and let the aim settle.
    for _ in 0..60 {
        step(walk, vis, 0);
    }
    let eye = wc
        .ads
        .eye
        .or_else(|| kind.map(game::first_person::ads::eye_distance))
        .unwrap_or(0.0);
    let fp = vis
        .fp
        .weapons
        .iter()
        .map(|w| w.sight.as_ref().zip(kind).map(|(p, k)| p.sight_for(k, eye)))
        .collect::<Vec<_>>();
    println!(
        "{side} {class} {}: kind {kind:?} zoom {zoom:.2} aimed {ads_ok} fired {fired} kick {:.2}/{:.2} deg fov {:.1} sights {fp:?}",
        wc.name,
        (kicked.1 - aim0.1).to_degrees(),
        (kicked.0 - aim0.0).to_degrees(),
        walk.camera().fov_y.to_degrees(),
    );
    index.push(format!(
        "| {side} | {class} | {} | {kind:?} | {zoom:.2}x | [hip]({}) | [raise]({}) | [aimed]({}) | [recoil]({}) |",
        wc.name,
        name("hip"),
        name("raise"),
        name("ads"),
        name("recoil")
    ));
    Ok(())
}
