//! `[ours]` The loadout editor in the battle (the Cold War way: pick the
//! team, then build the loadout at the class step, every time you spawn).
//!
//! It opens over the sim's class screen (`SpawnStage::Class`) for the single
//! local player, takes the menu edges and a neutral sim pad while open, and
//! is drawn full screen in place of the battle's frame. Deploy rebuilds the
//! player's loadout class (`LoadoutKit::rebuild`) and then ACCEPTS the spawn
//! through the sim's own input (`SPAWN_ACCEPT`, held until the stage leaves
//! Class); Back presses `SPAWN_BACK` the same way. The sim never pauses.
//!
//! Not in split screen (one screen for one player) and never in a netplay
//! round. Always on (the maintainer, 2026-12-16: no Settings rows).

use super::front::loadout::input;
use super::{App, Camera, PadState};
use core::sim::buttons;
use core::sim::SpawnStage;
use game::loadout_menu::{LoadoutMenu, Outcome};
use game::walk::ClassAssetRequest;
use ui::shell_feel::MenuSound;

/// `[ours]` Input this soon after the editor opens is dropped, so the press
/// that reached the class screen never edits a slot. measure: live play.
const SETTLE: f32 = 0.2;

/// The open editor: the menu over the player's kit, what it draws with.
pub(in crate::windowed) struct Editor {
    menu: LoadoutMenu,
    /// The kit's index in `WalkSim::loadout_kits`.
    kit: usize,
    age: f32,
    /// The weapon pictures still to draw, the soldier standing live, and
    /// the textures the pictures were loaded into (kept alive here).
    portraits: game::loadout_portrait::Portraits,
    stage: game::loadout_portrait::Stage,
    textures: Vec<ui::egui::TextureHandle>,
}

impl Editor {
    /// One frame of the screen drawn alone: the weapon pictures a frame at a
    /// time, the soldier live in the 3-D pass, the screen over him.
    pub(in crate::windowed) fn draw(
        &mut self,
        r: &mut render::Renderer,
        overlay: &mut ui::overlay::EguiOverlay,
        window: &winit::window::Window,
        assets: &std::path::Path,
        dt: f32,
    ) -> Result<(), render::RenderError> {
        for job in self.menu.jobs(assets) {
            if matches!(job, game::loadout_portrait::Job::Weapon { .. }) {
                self.portraits.ask(job);
            }
        }
        let shots = self.portraits.pump(r, 1);
        let mut model = self.menu.screen();
        model.stage = true;
        let live = model.picker.is_none() && model.gunsmith.is_none();
        let (w, h) = r.size();
        let aspect = w as f32 / h.max(1) as f32;
        let cam = Camera::default();
        let (statics, skinned) = match (live, self.menu.soldier_job(assets)) {
            (true, Some(job)) => {
                let lighting = std::mem::replace(&mut r.lighting, game::icon::studio_light());
                let d = self.stage.draws(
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
        let menu = &mut self.menu;
        let textures = &mut self.textures;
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
        result
    }
}

impl App {
    /// Whether the editor is up this frame (draw it instead of the battle).
    pub(in crate::windowed) fn loadout_editor_open(&self) -> bool {
        self.battle_loadout.is_some()
    }

    /// Draw the editor's frame; the battle's own draw is skipped.
    pub(in crate::windowed) fn draw_loadout_editor(&mut self, dt: f32) {
        let (Some(editor), Some(r), Some(overlay), Some(window)) = (
            self.battle_loadout.as_mut(),
            self.renderer.as_mut(),
            self.overlay.as_mut(),
            self.window.as_ref(),
        ) else {
            return;
        };
        if let Err(error) = editor.draw(r, overlay, window, &self.assets_dir, dt) {
            eprintln!("render: {error:#}");
            self.failure = Some(error.into());
            self.request_close(super::CloseReason::Error);
        }
    }

    /// One frame of the in-battle editor, before the frame's menu edges are
    /// used: opens it on the transition into the player's class screen,
    /// steps it, closes it when the screen goes. Returns the edges the rest
    /// of the frame sees (none while the editor is open, so Start never
    /// opens the pause menu behind it).
    pub(in crate::windowed) fn step_battle_loadout(
        &mut self,
        edges: u32,
        dt: f32,
        split_on: bool,
    ) -> u32 {
        let Some((walk, _)) = self.walk.as_mut() else {
            self.battle_loadout = None;
            self.loadout_press = 0;
            self.loadout_class_seen = false;
            return edges;
        };
        let in_class = !split_on
            && self.netplay.is_none()
            && walk.sim.outcome.is_none()
            && walk.sim.spawn_screens
            && walk.sim.spawn_stage.first() == Some(&SpawnStage::Class);
        if !in_class {
            self.battle_loadout = None;
            self.loadout_press = 0;
            self.loadout_class_seen = false;
            return edges;
        }
        if !self.loadout_class_seen {
            self.loadout_class_seen = true;
            let team = walk.player_team();
            let kit = walk
                .loadout_kits
                .iter()
                .position(|k| k.slot == 0 && k.team == team);
            if let Some(kit) = kit {
                let menu = LoadoutMenu::new(
                    vec![walk.loadout_kits[kit].cat.clone()],
                    &self.profile,
                    String::new(),
                    0,
                );
                if !menu.is_empty() {
                    self.battle_loadout = Some(Editor {
                        menu,
                        kit,
                        age: 0.0,
                        portraits: game::loadout_portrait::Portraits::new(),
                        stage: game::loadout_portrait::Stage::new(),
                        textures: Vec::new(),
                    });
                }
            }
        }
        let Some(editor) = self.battle_loadout.as_mut() else {
            return edges;
        };
        editor.age += dt;
        let used = if editor.age < SETTLE { 0 } else { edges };
        let before = editor.menu.screen();
        let outcome = editor.menu.step(input(used));
        let after = editor.menu.screen();
        let cue = match outcome {
            Outcome::Deploy => Some(MenuSound::Accept),
            Outcome::Back => Some(MenuSound::Exit),
            Outcome::Stay if after != before => Some(if used & 16 != 0 {
                MenuSound::Accept
            } else {
                MenuSound::Select
            }),
            Outcome::Stay => None,
        };
        if let Some(cue) = cue {
            if let Some(sl) = self.sounds.as_mut() {
                sl.play_2d(self.audio.as_mut(), cue.name());
            }
        }
        match outcome {
            Outcome::Stay => {}
            Outcome::Back => {
                self.loadout_press = buttons::SPAWN_BACK;
                self.battle_loadout = None;
            }
            Outcome::Deploy => {
                let editor = self.battle_loadout.take().expect("editor open");
                self.deploy_loadout(editor);
            }
        }
        0
    }

    /// Deploy: build the worn loadout into the player's class, save the
    /// screen into the profile, and accept the spawn through the sim's input.
    fn deploy_loadout(&mut self, editor: Editor) {
        let Some((walk, _)) = self.walk.as_mut() else {
            return;
        };
        let Editor { menu, kit, .. } = editor;
        let seat = menu.seat(0);
        let team = usize::from(walk.loadout_kits[kit].team);
        if let Some((_, named)) = seat.armies.first() {
            let k = &mut walk.loadout_kits[kit];
            let loadout = k.cat.resolve(named);
            let game = if k.cat.game == "bf1" { "bf1" } else { "bf2" };
            let base_visual = k.base_visual.clone();
            if let Some((index, visual)) = k.rebuild(&mut walk.sim, loadout) {
                walk.teams[team].classes.resize(index, base_visual);
                walk.teams[team].classes.push(visual);
                walk.pending_class_assets.push(ClassAssetRequest {
                    team,
                    class: index,
                    game,
                });
            }
        }
        menu.save_into(&mut self.profile);
        if let Err(e) = self.profile.save() {
            eprintln!("loadout: profile save failed ({e:#})");
        }
        let class = walk.loadout_kits[kit].class;
        if let Some(choice) = walk.sim.spawn_choice.first_mut() {
            *choice = class as u8;
        }
        self.loadout_press = buttons::SPAWN_ACCEPT;
    }

    /// The player's sim pad: neutral while the editor is up (held buttons
    /// wait for their release), the accept/back press OR-ed in after it.
    pub(in crate::windowed) fn battle_loadout_pad(
        &mut self,
        mut pad: PadState,
    ) -> PadState {
        if self.battle_loadout.is_some() {
            game::pause::hold_for_resume(&mut self.resume_gate);
            return PadState::default();
        }
        if self.loadout_press != 0 {
            pad.buttons |= self.loadout_press;
        }
        pad
    }
}
