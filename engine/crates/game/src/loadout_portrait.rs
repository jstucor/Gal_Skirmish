//! `[ours]` The loadout screen's pictures: the soldier a loadout is worn by,
//! standing with its primary in hand, and each weapon on its own, drawn from
//! the player's own bake (`side_<game>/soldiers/<model>.glb`,
//! `side_<game>/weapons/<model>.glb`) by the shell's own renderer into an
//! offscreen target, a picture a frame, so the menu never waits on one.
//!
//! Each picture is drawn twice, over black and over white, to recover its
//! coverage ([`crate::icon::unblend`]), then cropped to what drew: the
//! screen fits it in its box with a transparent background.

use crate::assets::{load_glb, load_skinned_glb};
use crate::gallery::UnitSet;
use crate::viewer::{look_at, upload_skinned, upload_submeshes, upload_texture_file};
use anyhow::{anyhow, Context, Result};
use glam::{Mat4, Vec3};
use render::{DrawCmd, Renderer, SkinnedDrawCmd};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// The worker's frame edge, pixels: square, cropped after.
pub const FRAME: u32 = 768;

/// What to draw.
#[derive(Clone, Debug, PartialEq)]
pub enum Job {
    /// A soldier standing, three-quarter on, its weapon in hand.
    Soldier {
        key: String,
        glb: PathBuf,
        weapon: Option<PathBuf>,
        set: UnitSet,
    },
    /// A weapon alone, side on.
    Weapon { key: String, glb: PathBuf },
}

impl Job {
    pub fn key(&self) -> &str {
        match self {
            Job::Soldier { key, .. } | Job::Weapon { key, .. } => key,
        }
    }
}

/// A drawn picture: straight-alpha RGBA8, `w` x `h`.
pub struct Shot {
    pub key: String,
    pub rgba: Vec<u8>,
    pub w: u32,
    pub h: u32,
}

/// The pictures still to draw and the studio that draws them on the
/// caller's renderer (no second device: the shell's renderer draws each
/// into an offscreen target, [`Portraits::pump`]).
#[derive(Default)]
pub struct Portraits {
    queue: std::collections::VecDeque<Job>,
    asked: std::collections::HashSet<String>,
    studio: Option<Studio>,
}

impl Portraits {
    pub fn new() -> Portraits {
        Portraits::default()
    }

    /// Queue `job` unless its key was asked before.
    pub fn ask(&mut self, job: Job) {
        if self.asked.insert(job.key().to_owned()) {
            self.queue.push_back(job);
        }
    }

    /// Whether every picture asked for is drawn (or failed).
    pub fn idle(&self) -> bool {
        self.queue.is_empty()
    }

    /// Draw up to `budget` queued pictures on `r`. A picture that fails
    /// is reported once and dropped.
    pub fn pump(&mut self, r: &mut Renderer, budget: usize) -> Vec<Shot> {
        let mut out = Vec::new();
        for _ in 0..budget {
            let Some(job) = self.queue.pop_front() else {
                break;
            };
            if self.studio.is_none() {
                match r.frame_target([FRAME, FRAME]) {
                    Ok(target) => self.studio = Some(Studio::new(Some(target))),
                    Err(e) => {
                        eprintln!("loadout: no portrait target ({e})");
                        self.queue.clear();
                        break;
                    }
                }
            }
            let studio = self.studio.as_mut().unwrap();
            let lighting = std::mem::replace(&mut r.lighting, crate::icon::studio_light());
            let shot = studio.draw(r, &job);
            r.lighting = lighting;
            match shot {
                Ok(s) => out.push(s),
                Err(e) => eprintln!("loadout: {} did not draw ({e:#})", job.key()),
            }
        }
        out
    }
}

/// The soldier model of a class, under the assets root.
pub fn soldier_glb(assets: &Path, game: &str, geometry: &str) -> Option<PathBuf> {
    let p = assets
        .join(format!("side_{game}"))
        .join("soldiers")
        .join(format!("{geometry}.glb"));
    pak::is_file(&p).then_some(p)
}

/// A weapon model, under the assets root.
pub fn weapon_glb(assets: &Path, game: &str, geometry: &str) -> Option<PathBuf> {
    let p = assets
        .join(format!("side_{game}"))
        .join("weapons")
        .join(format!("{geometry}.glb"));
    pak::exists(&p).then_some(p)
}

/// The offscreen target and what has been uploaded to the renderer.
struct Studio {
    target: Option<render::FrameTarget>,
    /// Spec tables installed, by assets root and game.
    spec: Option<(PathBuf, String)>,
    textures: HashMap<(PathBuf, String), Option<render::TextureHandle>>,
    /// Uploaded soldiers and weapons by path: the renderer frees no mesh,
    /// so each model is uploaded once and drawn again from here.
    soldiers: HashMap<PathBuf, std::sync::Arc<SoldierParts>>,
    weapons: HashMap<PathBuf, std::sync::Arc<WeaponParts>>,
}

struct SoldierParts {
    asset: crate::assets::SkinnedAsset,
    rig: Option<crate::animator::Rig>,
    parts: Vec<(render::SkinnedMeshHandle, Option<render::TextureHandle>, render::DrawLayer, Option<([f32; 3], u32)>)>,
}

struct WeaponParts {
    lo: Vec3,
    hi: Vec3,
    parts: Vec<(render::MeshHandle, Option<render::TextureHandle>, render::DrawLayer, Option<([f32; 3], u32)>, bool)>,
}

impl Studio {
    fn new(target: Option<render::FrameTarget>) -> Studio {
        Studio {
            target,
            spec: None,
            textures: HashMap::new(),
            soldiers: HashMap::new(),
            weapons: HashMap::new(),
        }
    }

    fn texture(&mut self, r: &mut Renderer, dir: &Path, mat: Option<&str>) -> Option<render::TextureHandle> {
        let name = mat?.to_ascii_lowercase();
        let k = (dir.to_owned(), name);
        if let Some(t) = self.textures.get(&k) {
            return *t;
        }
        let t = upload_texture_file(r, dir, &k.1).unwrap_or(None);
        self.textures.insert(k, t);
        t
    }

    /// `glb`'s side folder (`<assets>/side_<game>`), its game, and its
    /// textures folder; installs the side's specular table once.
    fn side(&mut self, r: &mut Renderer, glb: &Path) -> Result<PathBuf> {
        let side = glb
            .parent()
            .and_then(Path::parent)
            .context("the model's side folder")?
            .to_owned();
        let game = side
            .file_name()
            .and_then(|n| n.to_str())
            .and_then(|n| n.strip_prefix("side_"))
            .unwrap_or("bf2")
            .to_owned();
        let assets = side.parent().unwrap_or(&side).to_owned();
        if self.spec.as_ref() != Some(&(assets.clone(), game.clone())) {
            crate::viewer::install_spec_table(r, &assets, &game)?;
            self.spec = Some((assets, game));
        }
        Ok(side.join("textures"))
    }

    fn draw(&mut self, r: &mut Renderer, job: &Job) -> Result<Shot> {
        let target = self.target.take().ok_or_else(|| anyhow!("no target"))?;
        let shot = self.draw_into(r, job, &target);
        self.target = Some(target);
        shot
    }

    fn draw_into(&mut self, r: &mut Renderer, job: &Job, target: &render::FrameTarget) -> Result<Shot> {
        let (statics, skinned, cam) = match job {
            Job::Soldier {
                glb, weapon, set, ..
            } => self.soldier(r, glb, weapon.as_deref(), set)?,
            Job::Weapon { glb, .. } => self.weapon(r, glb)?,
        };
        let mut frames = Vec::new();
        for clear in [[0.0, 0.0, 0.0, 1.0], [1.0, 1.0, 1.0, 1.0]] {
            r.render_frame_to(
                target,
                &cam,
                render::ViewProjection::Camera,
                &statics,
                &skinned,
                clear,
                None,
            )
            .map_err(|e| anyhow!("render: {e}"))?;
            let (rgba, w, h) = r.read_target(target).map_err(|e| anyhow!("read: {e}"))?;
            if (w, h) != (FRAME, FRAME) {
                return Err(anyhow!("capture is {w}x{h}"));
            }
            frames.push(rgba);
        }
        let rgba = crate::icon::unblend(&frames[0], &frames[1]);
        let ([x0, y0], [x1, y1]) =
            crate::icon::alpha_box(&rgba, FRAME).ok_or_else(|| anyhow!("nothing drew"))?;
        let (w, h) = (x1 - x0 + 1, y1 - y0 + 1);
        let mut out = Vec::with_capacity((w * h * 4) as usize);
        for y in y0..=y1 {
            let a = ((y * FRAME + x0) * 4) as usize;
            out.extend_from_slice(&rgba[a..a + (w * 4) as usize]);
        }
        Ok(Shot {
            key: job.key().to_owned(),
            rgba: out,
            w,
            h,
        })
    }

    fn soldier_parts(&mut self, r: &mut Renderer, glb: &Path) -> Result<std::sync::Arc<SoldierParts>> {
        if let Some(p) = self.soldiers.get(glb) {
            return Ok(p.clone());
        }
        let tex_dir = self.side(r, glb)?;
        let asset = load_skinned_glb(glb).with_context(|| glb.display().to_string())?;
        let side = tex_dir.parent().unwrap_or(&tex_dir).to_owned();
        let stem = glb.file_stem().and_then(|n| n.to_str()).unwrap_or_default();
        let rig = crate::soldier_vis::SoldierVisuals::load_rig(&side, stem, &asset);
        let mut parts = Vec::new();
        for (k, (mesh, mat, layer)) in upload_skinned(r, &asset.mesh)?.into_iter().enumerate()
        {
            let mat = mat.map(str::to_owned);
            let texture = self.texture(r, &tex_dir, mat.as_deref());
            let spec = crate::soldier_vis::part_spec(r, asset.mesh.spec_pass(k));
            parts.push((mesh, texture, layer, spec));
        }
        let p = std::sync::Arc::new(SoldierParts { asset, rig, parts });
        self.soldiers.insert(glb.to_owned(), p.clone());
        Ok(p)
    }

    fn weapon_parts(&mut self, r: &mut Renderer, glb: &Path) -> Result<std::sync::Arc<WeaponParts>> {
        if let Some(p) = self.weapons.get(glb) {
            return Ok(p.clone());
        }
        let tex_dir = self.side(r, glb)?;
        let cpu = load_glb(glb).with_context(|| glb.display().to_string())?;
        let (lo, hi) = cpu
            .positions
            .iter()
            .fold((Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)), |(lo, hi), p| {
                let p = Vec3::from(*p);
                (lo.min(p), hi.max(p))
            });
        if lo.x > hi.x {
            return Err(anyhow!("{} has no vertices", glb.display()));
        }
        let mut parts = Vec::new();
        for (k, (m, mat, layer, flags)) in upload_submeshes(r, &cpu)?.into_iter().enumerate()
        {
            let mat = mat.map(str::to_owned);
            let t = self.texture(r, &tex_dir, mat.as_deref());
            let spec = crate::soldier_vis::part_spec(r, cpu.spec_pass(k));
            let additive = crate::soldier_vis::weapon_part_additive(layer, flags);
            parts.push((m, t, layer, spec, additive));
        }
        let p = std::sync::Arc::new(WeaponParts { lo, hi, parts });
        self.weapons.insert(glb.to_owned(), p.clone());
        Ok(p)
    }

    fn soldier(
        &mut self,
        r: &mut Renderer,
        glb: &Path,
        weapon: Option<&Path>,
        set: &UnitSet,
    ) -> Result<(Vec<DrawCmd>, Vec<SkinnedDrawCmd>, render::Camera)> {
        // Three-quarter on, toward the camera and a little to its left.
        let model = Mat4::from_rotation_y(std::f32::consts::PI * -0.16);
        let (statics, skinned) = self.posed(r, glb, weapon, set, model, None, 0.0)?;
        // The whole body, a little room round it (the crop takes the rest).
        let cam = look_at(Vec3::new(0.0, 1.05, 4.6), Vec3::new(0.0, 0.92, 0.0));
        Ok((statics, skinned, cam))
    }

    /// The soldier at `model` in his weapon's stance (the set its bank
    /// picks: a launcher on the shoulder, a pistol in one hand), `frame`
    /// into its clips, playing `action` when given; his weapon in hand.
    #[allow(clippy::too_many_arguments)]
    fn posed(
        &mut self,
        r: &mut Renderer,
        glb: &Path,
        weapon: Option<&Path>,
        set: &UnitSet,
        model: Mat4,
        action: Option<crate::animator::ActionKind>,
        frame: f32,
    ) -> Result<(Vec<DrawCmd>, Vec<SkinnedDrawCmd>)> {
        let s = self.soldier_parts(r, glb)?;
        let asset = &s.asset;
        let pose = match &s.rig {
            Some(rig) => {
                let id = rig.weapon_set(&set.family, &set.bank);
                rig.still(
                    (&asset.clips, &asset.skeleton),
                    id,
                    crate::animator::Body::Feet(0, crate::animator::Move::Idle),
                    action,
                    frame,
                )
            }
            None => match crate::animator::find_clip(&asset.clips, "human_rifle_stand_idle_emote") {
                Some(i) => asset.clips[i].sample(&asset.skeleton, frame, true),
                None => crate::skin::Pose::bind(&asset.skeleton),
            },
        };
        let palette = asset.skeleton.palette(&pose.locals());
        let mut skinned = Vec::new();
        for (mesh, texture, layer, spec) in &s.parts {
            let base = SkinnedDrawCmd {
                mesh: *mesh,
                texture: *texture,
                color: [1.0; 4],
                model,
                palette: palette.clone().into(),
                layer: *layer,
                light: render::LightPath::Character,
                lit: None,
            };
            skinned.extend(crate::soldier_vis::with_spec(base, *spec));
        }
        let mut statics = Vec::new();
        if let (Some(w), Some(hp)) = (weapon, asset.skeleton.index_of("hp_weapons")) {
            let at = model * palette[hp] * asset.skeleton.global_bind[hp];
            let parts = self.weapon_parts(r, w)?;
            statics = weapon_draws(&parts, at);
        }
        Ok((statics, skinned))
    }

    fn weapon(&mut self, r: &mut Renderer, glb: &Path) -> Result<(Vec<DrawCmd>, Vec<SkinnedDrawCmd>, render::Camera)> {
        let w = self.weapon_parts(r, glb)?;
        let size = w.hi - w.lo;
        // Lay the barrel (the longest axis) along screen x, up kept up, and
        // look from the side, a touch from above.
        let turn = if size.x >= size.z {
            Mat4::IDENTITY
        } else {
            Mat4::from_rotation_y(std::f32::consts::FRAC_PI_2)
        };
        let centre = (w.lo + w.hi) * 0.5;
        let statics = weapon_draws(&w, turn * Mat4::from_translation(-centre));
        let reach = size.max_element().max(0.05);
        let cam = look_at(Vec3::new(0.0, reach * 0.25, reach * 1.9), Vec3::ZERO);
        Ok((statics, Vec::new(), cam))
    }
}

fn weapon_draws(w: &WeaponParts, at: Mat4) -> Vec<DrawCmd> {
    let mut out = Vec::new();
    for (m, t, layer, spec, additive) in &w.parts {
        let mut cmd =
            DrawCmd::flat(*m, [0.6, 0.6, 0.62, 1.0], at).with_light(render::LightPath::Character);
        if let Some(t) = t {
            cmd.texture = Some(*t);
            cmd.color = [1.0; 4];
            cmd.layer = *layer;
            cmd.additive = *additive;
            if let Some((rgb, power)) = spec {
                out.push(DrawCmd::specular(*m, *t, *rgb, *power, at));
            }
        }
        out.push(cmd);
    }
    out
}

/// `[ours]` The loadout screen's live soldier: drawn in the frame's 3-D
/// pass each frame, idling in his primary's stance, and playing the
/// stance's reload once when the primary changes (readying the new gun),
/// as the class select's soldiers stand in their weapon's set.
#[derive(Default)]
pub struct Stage {
    studio: Option<Studio>,
    /// The soldier picture key last drawn, the idle clock and the time
    /// left on the readying action.
    key: Option<String>,
    clock: f32,
    ready: f32,
}

/// How long the readying action plays (s). PROVISIONAL: the reload clips
/// run about this long; measure: watch a rifle, a pistol and a launcher.
pub const READY_SECS: f32 = 1.6;

/// The height the stage frames (m): the soldier and his raised gun, with
/// a little room.
const STAGE_HEIGHT: f32 = 2.5;
/// How far the model's origin stands above his soles in a stance (m).
const STAGE_LIFT: f32 = 0.3;

impl Stage {
    pub fn new() -> Stage {
        Stage::default()
    }

    /// The draws of the soldier `job` (a [`Job::Soldier`]) for a frame `dt`
    /// on, standing in the screen box `box_` (`[x0, y0, x1, y1]` as shares of
    /// the window) under `cam` with the window's `aspect`: (weapons, body).
    pub fn draws(
        &mut self,
        r: &mut Renderer,
        job: &Job,
        cam: &render::Camera,
        aspect: f32,
        box_: [f32; 4],
        dt: f32,
    ) -> Result<(Vec<DrawCmd>, Vec<SkinnedDrawCmd>)> {
        let Job::Soldier {
            key,
            glb,
            weapon,
            set,
        } = job
        else {
            return Ok((Vec::new(), Vec::new()));
        };
        if self.key.as_deref() != Some(key.as_str()) {
            // A new gun (not the first one shown): ready it.
            if self.key.is_some() {
                self.ready = READY_SECS;
            }
            self.key = Some(key.clone());
        }
        self.clock += dt;
        self.ready = (self.ready - dt).max(0.0);
        let studio = self.studio.get_or_insert_with(|| Studio::new(None));
        // Place him: his height fills the box's, his feet on its floor, at
        // its centre across, under the camera's perspective.
        let tan_v = (cam.fov_y * 0.5).tan();
        let [x0, y0, x1, y1] = box_;
        let share = (y1 - y0).max(0.05);
        let dist = STAGE_HEIGHT / (2.0 * tan_v * share);
        let x_ndc = (x0 + x1) - 1.0;
        let y_ndc = 1.0 - 2.0 * y1;
        let fwd = cam.forward().normalize_or_zero();
        let right = cam.right().normalize_or_zero();
        let up = right.cross(fwd);
        let feet = cam.position
            + fwd * dist
            + right * (x_ndc * tan_v * aspect * dist)
            + up * (y_ndc * tan_v * dist + STAGE_LIFT);
        let model = Mat4::from_translation(feet)
            * Mat4::from_rotation_y(cam.yaw + std::f32::consts::PI * 0.08);
        let (action, frame) = if self.ready > 0.0 {
            (
                Some(crate::animator::ActionKind::Reload),
                (READY_SECS - self.ready) * 30.0,
            )
        } else {
            (None, self.clock * 30.0)
        };
        studio.posed(r, glb, weapon.as_deref(), set, model, action, frame)
    }
}
