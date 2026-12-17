//! `[ours]` The loadout screen as the game draws it, from the player's own
//! bake: each army's catalog, the soldier and weapon pictures
//! (`game::loadout_portrait`), and the screen written to PNGs.
//!
//! Run from `engine/`:
//!
//! ```text
//! cargo run --release -p game --example loadout_preview -- --pak ../dist/openbf.pak bf2_geo1 rep cis OUT_DIR
//! ```
//!
//! Writes, per army, `<army>_loadout.png` (the soldier live, idling),
//! `<army>_ready.png` and `<army>_launcher.png` (another primary picked:
//! the soldier readying it, then standing in its stance),
//! `<army>_primary.png` (the primary picker) and `<army>_perk1.png` (the
//! armor perk picker).

use anyhow::{bail, Context, Result};
use game::loadout_menu::LoadoutMenu;
use game::loadout_portrait::{Portraits, Stage};
use game::roster::loadout_catalog::SideCatalog;
use game::roster::FactionRoster;
use std::path::{Path, PathBuf};

fn main() -> Result<()> {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let pak = args
        .iter()
        .position(|a| a == "--pak")
        .map(|i| {
            args.remove(i);
            args.remove(i)
        });
    let map = args.first().cloned().unwrap_or_else(|| "bf2_geo1".into());
    let armies = [
        args.get(1).cloned().unwrap_or_else(|| "rep".into()),
        args.get(2).cloned().unwrap_or_else(|| "cis".into()),
    ];
    let out = PathBuf::from(args.get(3).cloned().unwrap_or_else(|| "shots".into()));
    std::fs::create_dir_all(&out)?;

    match &pak {
        Some(p) => {
            if !pak::mount_pak(Path::new(p), Path::new("assets_baked"), "assets_baked")? {
                bail!("{p} carries no assets_baked/");
            }
        }
        None => {
            pak::mount(Path::new("assets_baked"), "assets_baked");
        }
    }
    pak::mount(Path::new("missions"), "missions");
    let game_key = if map.starts_with("bf2_") { "bf2" } else { "bf1" };
    let pick = game::mission::pick_for_era(
        Path::new("missions"),
        &map,
        "con",
        [armies[0].as_str(), armies[1].as_str()],
        None,
    )
    .with_context(|| format!("no Conquest mission for {map} {armies:?}"))?;
    let (rosters, _) = FactionRoster::pair(
        Path::new("assets_baked/classes"),
        game_key,
        [armies[0].as_str(), armies[1].as_str()],
        Some(&pick.mission),
    )?;
    let cats: Vec<SideCatalog> = rosters
        .iter()
        .map(|r| {
            let mut c = SideCatalog::from_roster(r);
            c.game = game_key.to_owned();
            c
        })
        .filter(SideCatalog::has_primary)
        .collect();
    let assets = Path::new("assets_baked");

    let (w, h) = (1920u32, 1080u32);
    let mut r = render::Renderer::new_headless(w, h).map_err(|e| anyhow::anyhow!("{e}"))?;
    let mut overlay = ui::overlay::EguiOverlay::headless(r.device(), r.surface_format());
    let mut portraits = Portraits::new();
    let mut handles = Vec::new();

    for army in 0..cats.len() {
        let profile = game::profile::Profile::default();
        let mut menu = LoadoutMenu::new(cats.clone(), &profile, String::new(), army);
        let jobs = menu.jobs(assets);
        let want = jobs.len();
        for j in jobs {
            portraits.ask(j);
        }
        // Gather the pictures (each drawn once; a failed one never comes).
        let mut shots = Vec::new();
        while !portraits.idle() {
            shots.extend(portraits.pump(&mut r, 1));
        }
        println!("{}: {} of {want} pictures", cats[army].faction, shots.len());
        let mut pending = Some(shots);
        let faction = cats[army].faction.clone();
        let press = |m: &mut LoadoutMenu, f: &dyn Fn(&mut ui::loadout::LoadoutInput)| {
            let mut i = ui::loadout::LoadoutInput::default();
            f(&mut i);
            m.step(i);
        };
        // (name, what to press first, seconds to run before the shot)
        let pages: [(&str, &dyn Fn(&mut LoadoutMenu), f32); 5] = [
            ("loadout", &|_| {}, 1.0),
            ("ready", &|m| {
                // The primary picker, the last primary (a launcher, most
                // armies), chosen.
                press(m, &|i| i.accept = true);
                press(m, &|i| i.up = true);
                press(m, &|i| i.accept = true);
            }, 0.5),
            ("launcher", &|_| {}, 2.5),
            ("primary", &|m| press(m, &|i| i.accept = true), 0.1),
            ("perk1", &|m| {
                press(m, &|i| i.back = true);
                for _ in 0..5 {
                    press(m, &|i| i.down = true);
                }
                press(m, &|i| i.accept = true);
            }, 0.1),
        ];
        let mut stage = Stage::new();
        let cam = render::Camera::default();
        let aspect = w as f32 / h as f32;
        let to_linear = |c: u8| (f64::from(c) / 255.0).powf(2.2);
        let [br, bg, bb] = ui::loadout::BACKDROP;
        let clear = [to_linear(br), to_linear(bg), to_linear(bb), 1.0];
        for (name, act, secs) in pages {
            act(&mut menu);
            let dt = 1.0 / 30.0;
            let frames = (secs / dt).ceil() as usize;
            for _ in 0..frames.max(2) {
                let mut model = menu.screen();
                model.stage = true;
                let live = model.picker.is_none() && model.gunsmith.is_none();
                let (statics, skinned) = match (live, menu.soldier_job(assets)) {
                    (true, Some(job)) => {
                        let lighting =
                            std::mem::replace(&mut r.lighting, game::icon::studio_light());
                        let d = stage.draws(&mut r, &job, &cam, aspect, ui::loadout::stage_box(aspect), dt);
                        r.lighting = lighting;
                        d.unwrap_or_else(|e| {
                            eprintln!("stage: {e:#}");
                            Default::default()
                        })
                    }
                    _ => Default::default(),
                };
                let paint = overlay.begin_headless([w, h], 1.0, |ctx| {
                    if let Some(shots) = pending.take() {
                        for s in shots {
                            let img = ui::egui::ColorImage::from_rgba_unmultiplied(
                                [s.w as usize, s.h as usize],
                                &s.rgba,
                            );
                            let t = ctx.load_texture(&s.key, img, ui::egui::TextureOptions::LINEAR);
                            menu.pictures.insert(
                                s.key.clone(),
                                ui::loadout::Picture {
                                    id: t.id(),
                                    size: [s.w as f32, s.h as f32],
                                },
                            );
                            handles.push(t);
                        }
                    }
                    ui::loadout::draw_loadout(ctx, &model);
                });
                let lighting = std::mem::replace(&mut r.lighting, game::icon::studio_light());
                r.render_frame(
                    &cam,
                    &statics,
                    &skinned,
                    clear,
                    Some(&mut |dev, q, enc, target, size| {
                        overlay.paint(&paint, dev, q, enc, target, size);
                    }),
                )
                .map_err(|e| anyhow::anyhow!("{e}"))?;
                r.lighting = lighting;
            }
            let (rgba, cw, ch) = r.capture_rgba().map_err(|e| anyhow::anyhow!("{e}"))?;
            let png = render::encode_png(&rgba, cw, ch).map_err(|e| anyhow::anyhow!("{e}"))?;
            let path = out.join(format!("{faction}_{name}.png"));
            std::fs::write(&path, png)?;
            println!("wrote {}", path.display());
        }
    }
    Ok(())
}
