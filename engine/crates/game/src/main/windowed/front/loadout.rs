//! `[ours]` The loadout screen between an Instant Action launch and its
//! loading (`docs/loadout-sync.md` §3): when the playlist holds a Conquest
//! row, each local player builds a soldier for each army of the match,
//! one screen after another (splitscreen: Player 1, then Player 2 ...).
//! Deploy saves them in each player's profile and starts the playlist with
//! them (`App::loadouts`); Back returns to Instant Action.
//!
//! Always on (the maintainer, 2026-12-16: new features go straight into the
//! game, no Settings rows); a launch with no Conquest row never shows it.

use super::{App, Camera, FrontShell};
use game::loadout_menu::{LoadoutMenu, Outcome};
use game::roster::loadout_catalog::SideCatalog;
use ui::shell_feel::MenuSound;

/// `[ours]` Input this soon after the screen opens is dropped, so the
/// launch's own press never edits a slot. measure: live play.
const SETTLE: f32 = 0.2;

pub(in crate::windowed) struct Session {
    rows: Vec<ui::shell::Launch>,
    options: ui::shell::SessionOptions,
    /// One screen per local player, in seat order.
    menus: Vec<LoadoutMenu>,
    /// The Players screen's seat of each menu (0 the host).
    seats: Vec<usize>,
    at: usize,
    age: f32,
    /// The weapon pictures still to draw, the soldier standing live, and
    /// the textures the pictures were loaded into (kept alive here).
    portraits: game::loadout_portrait::Portraits,
    stage: game::loadout_portrait::Stage,
    textures: Vec<ui::egui::TextureHandle>,
}

/// Each army's catalog over the playlist's Conquest rows (the first row
/// that fields an army builds its catalog), and the army the first row puts
/// the player in.
fn catalogs(
    app: &App,
    rows: &[ui::shell::Launch],
    options: &ui::shell::SessionOptions,
) -> (Vec<SideCatalog>, usize) {
    let mut cats: Vec<SideCatalog> = Vec::new();
    let mut start: Option<String> = None;
    for row in rows.iter().filter(|r| r.mode == ui::shell::Mode::Con) {
        let setup = match crate::round_setup::shell_setup(
            &app.missions_dir,
            &app.assets_dir,
            &row.key,
            "con",
            &row.armies,
            row.era.as_deref(),
            options,
            42u32.wrapping_add(app.profile.career.rounds),
            app.profile.settings.difficulty,
        ) {
            Ok(s) => s,
            Err(e) => {
                eprintln!("loadout: {} has no Conquest setup ({e:#})", row.key);
                continue;
            }
        };
        let game = match row.game {
            ui::shell::Game::Bf1 => "bf1",
            ui::shell::Game::Bf2 => "bf2",
        };
        let Some(teams) = setup.teams.clone() else {
            continue;
        };
        if start.is_none() {
            start = Some(teams[usize::from(setup.player_team.min(1))].clone());
        }
        let rosters = game::roster::FactionRoster::pair(
            &setup.classes_dir,
            game,
            [teams[0].as_str(), teams[1].as_str()],
            setup.mission.as_ref(),
        );
        match rosters {
            Ok((rosters, _)) => {
                for r in &rosters {
                    if cats.iter().any(|c| c.faction.eq_ignore_ascii_case(&r.faction)) {
                        continue;
                    }
                    let mut cat = SideCatalog::from_roster(r);
                    cat.game = game.to_owned();
                    if cat.has_primary() {
                        cats.push(cat);
                    }
                }
            }
            Err(e) => eprintln!("loadout: {}'s classes did not load ({e:#})", row.key),
        }
    }
    let start = start
        .and_then(|f| cats.iter().position(|c| c.faction.eq_ignore_ascii_case(&f)))
        .unwrap_or(0);
    (cats, start)
}

/// The screen's input from the shell's menu edges: Enter is the keyboard's
/// accept (it sets Start too), so Deploy is the pad's Start alone or Tab.
fn input(edges: u32) -> ui::loadout::LoadoutInput {
    let accept = edges & 16 != 0;
    ui::loadout::LoadoutInput {
        up: edges & 1 != 0,
        down: edges & 2 != 0,
        left: edges & 4 != 0,
        right: edges & 8 != 0,
        prev: edges & game::kbm::MENU_L1 != 0,
        next: edges & game::kbm::MENU_R1 != 0,
        accept,
        alt: edges & game::kbm::MENU_SQUARE != 0,
        back: edges & 32 != 0,
        start: (edges & 64 != 0 && !accept) || edges & game::kbm::MENU_MAP != 0,
    }
}

impl App {
    /// An Instant Action launch with a Conquest row: open the loadout
    /// screens over it. `false` when there is nothing to build (no
    /// Conquest row, a LAN session, no catalog), and the caller launches.
    pub(in crate::windowed) fn open_loadouts(
        &mut self,
        rows: &[ui::shell::Launch],
        options: ui::shell::SessionOptions,
    ) -> bool {
        self.loadouts.clear();
        if self.netplay.is_some() || !rows.iter().any(|r| r.mode == ui::shell::Mode::Con) {
            return false;
        }
        let (cats, start) = catalogs(self, rows, &options);
        if cats.is_empty() {
            eprintln!("loadout: no army has a catalog; the stock classes play");
            return false;
        }
        let Some(front) = self.front.as_mut() else {
            return false;
        };
        let seats: Vec<usize> = match self.split_party.as_ref() {
            Some(owners) => (0..input::owners::MAX_LOCAL_PLAYERS)
                .filter(|&i| owners.is_seated(i))
                .collect(),
            None => vec![0],
        };
        let split = seats.len() > 1;
        let menus = seats
            .iter()
            .map(|&seat| {
                let profile = match seat {
                    0 => Some(&self.profile),
                    _ => match front.party.profile(seat) {
                        game::local_seats::SeatProfile::Ready(p) => Some(p),
                        _ => None,
                    },
                };
                let fallback = game::profile::Profile::default();
                let player = if split {
                    format!("Player {}", seat + 1)
                } else {
                    String::new()
                };
                LoadoutMenu::new(
                    cats.clone(),
                    profile.unwrap_or(&fallback),
                    player,
                    start,
                )
            })
            .collect();
        println!(
            "loadout: screen open, {} armies, {} players",
            cats.len(),
            seats.len()
        );
        front.loadout = Some(Session {
            rows: rows.to_vec(),
            options,
            menus,
            seats,
            at: 0,
            age: 0.0,
            portraits: game::loadout_portrait::Portraits::new(),
            stage: game::loadout_portrait::Stage::new(),
            textures: Vec::new(),
        });
        true
    }

    /// One frame of the loadout screen: input, then the screen drawn alone.
    pub(in crate::windowed) fn step_loadout(&mut self, front: &mut FrontShell, edges: u32, dt: f32) {
        let Some(session) = front.loadout.as_mut() else {
            return;
        };
        session.age += dt;
        let edges = if session.age < SETTLE { 0 } else { edges };
        let menu = &mut session.menus[session.at];
        let before = menu.screen();
        let outcome = menu.step(input(edges));
        let after = menu.screen();
        let cue = match outcome {
            Outcome::Deploy => Some(MenuSound::Accept),
            Outcome::Back => Some(MenuSound::Exit),
            Outcome::Stay if after != before => Some(if edges & 16 != 0 {
                MenuSound::Accept
            } else {
                MenuSound::Select
            }),
            Outcome::Stay => None,
        };
        let mut launch = None;
        match outcome {
            Outcome::Stay => {}
            Outcome::Back if session.at > 0 => {
                session.at -= 1;
                session.age = 0.0;
            }
            Outcome::Back => {
                front.loadout = None;
            }
            Outcome::Deploy if session.at + 1 < session.menus.len() => {
                session.at += 1;
                session.age = 0.0;
            }
            Outcome::Deploy => launch = front.loadout.take(),
        }
        if let Some(s) = cue {
            front.cue(s);
        }
        if let Some(s) = launch {
            let mut seats = Vec::new();
            for (slot, (menu, &seat)) in s.menus.iter().zip(&s.seats).enumerate() {
                let profile = if seat == 0 {
                    Some(&mut self.profile)
                } else {
                    front.party.ready_profile_mut(seat)
                };
                if let Some(p) = profile {
                    menu.save_into(p);
                    if let Err(e) = p.save() {
                        eprintln!("loadout: profile save failed ({e:#})");
                    }
                }
                seats.push(menu.seat(slot as u8));
            }
            self.pending_loadout_launch = Some((s.rows, s.options, seats));
            return;
        }
        // Draw: the weapon pictures a frame at a time, the soldier live
        // in the 3-D pass, the screen over him.
        let (Some(session), Some(r), Some(overlay), Some(window)) = (
            front.loadout.as_mut(),
            &mut self.renderer,
            &mut self.overlay,
            &self.window,
        ) else {
            return;
        };
        let assets = self.assets_dir.clone();
        for job in session.menus[session.at].jobs(&assets) {
            if matches!(job, game::loadout_portrait::Job::Weapon { .. }) {
                session.portraits.ask(job);
            }
        }
        let shots = session.portraits.pump(r, 1);
        let mut model = session.menus[session.at].screen();
        model.stage = true;
        let live = model.picker.is_none() && model.gunsmith.is_none();
        let (w, h) = r.size();
        let aspect = w as f32 / h.max(1) as f32;
        let cam = Camera::default();
        let (statics, skinned) = match (live, session.menus[session.at].soldier_job(&assets)) {
            (true, Some(job)) => {
                let lighting = std::mem::replace(&mut r.lighting, game::icon::studio_light());
                let d = session.stage.draws(
                    r,
                    &job,
                    &cam,
                    aspect,
                    ui::loadout::stage_box(aspect),
                    dt,
                );
                r.lighting = lighting;
                d.unwrap_or_else(|e| {
                    eprintln!("loadout: soldier did not draw ({e:#})");
                    Default::default()
                })
            }
            _ => Default::default(),
        };
        let menu = &mut session.menus[session.at];
        let textures = &mut session.textures;
        let paint = overlay.begin(window, |ctx| {
            for s in &shots {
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
                textures.push(t);
            }
            ui::loadout::draw_loadout(ctx, &model);
        });
        let to_linear = |c: u8| (f64::from(c) / 255.0).powf(2.2);
        let [br, bg, bb] = ui::loadout::BACKDROP;
        let lighting = std::mem::replace(&mut r.lighting, game::icon::studio_light());
        let result = r.render_frame(
            &cam,
            &statics,
            &skinned,
            [to_linear(br), to_linear(bg), to_linear(bb), 1.0],
            Some(&mut |dev, q, enc, target, size| {
                overlay.paint(&paint, dev, q, enc, target, size);
            }),
        );
        r.lighting = lighting;
        if let Err(error) = result {
            eprintln!("render: {error:#}");
            self.request_close(super::super::CloseReason::Error);
        }
    }
}
