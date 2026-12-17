//! `[ours]` The loadout screen: one soldier built slot by slot, Cold War
//! style (`docs/game-plan.md`, Strike Team; the approved mockups of
//! 2026-12-16). Two pages: the loadout (primary, secondary, lethal,
//! tactical, field ability, three passives, the soldier beside them) and
//! the gunsmith (one weapon's attachment slots and the stats they move).
//!
//! Pure presentation, like `crate::spawn`: [`LoadoutScreen`] is filled by
//! the game layer from `core::loadout` (names, what each pick does, the
//! stats before and after), and [`navigate`] turns a pad or keyboard input
//! into the new cursor and the [`LoadoutAction`]s the game layer applies.
//! The screen is menu state, not sim state: Strike Team locks the loadout
//! before the match, and Conquest sends it with the respawn.
//!
//! Every size is in shell units (1/448 of the menu height) and every text
//! takes its role from `crate::typography`.

use crate::typography::{
    self, BODY, HELP, ITEM, LIST, TAG, TITLE, TextStyle, Tint, egui_color, egui_font, tint,
};
use egui::{Align2, Color32, Painter, Pos2, Rect, Shape, Stroke, Vec2};

/// What a row of the loadout page holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SlotKind {
    Primary,
    Secondary,
    Lethal,
    Tactical,
    Field,
    Passive,
}

impl SlotKind {
    /// A weapon row opens the gunsmith.
    pub fn has_gunsmith(self) -> bool {
        matches!(self, SlotKind::Primary | SlotKind::Secondary)
    }
}

/// A row kind's name, as a picker's title.
pub fn slot_title(kind: SlotKind) -> &'static str {
    match kind {
        SlotKind::Primary => "Primary",
        SlotKind::Secondary => "Secondary",
        SlotKind::Lethal => "Lethal",
        SlotKind::Tactical => "Tactical",
        SlotKind::Field => "Field Ability",
        SlotKind::Passive => "Perk",
    }
}

/// A picture the game layer drew and loaded (the soldier, a weapon): its
/// texture and its size in pixels, which the screen fits in its box.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Picture {
    pub id: egui::TextureId,
    pub size: [f32; 2],
}

/// One row of the loadout page.
#[derive(Clone, Debug, PartialEq)]
pub struct SlotRow {
    pub kind: SlotKind,
    /// "Primary", "Passive 2".
    pub label: String,
    /// The pick: "DC-15S Carbine", "Recon Droid".
    pub name: String,
    /// A short line beside the label: "x2", "Recharges 60 s".
    pub detail: String,
    /// A weapon's attachments fitted and its cap.
    pub attachments: Option<(u8, u8)>,
    /// The mode keeps this slot at its default (Conquest's base units).
    pub locked: bool,
    /// The pick's picture (a weapon), when drawn.
    pub image: Option<Picture>,
    /// What the pick does (a perk's gains and costs), each better or worse.
    pub effects: Vec<(String, bool)>,
}

/// One stat bar. `base` and `value` are 0..1 of the bar: the stock
/// weapon's and the fitted one's.
#[derive(Clone, Debug, PartialEq)]
pub struct Stat {
    pub name: String,
    pub base: f32,
    pub value: f32,
}

impl Stat {
    pub fn new(name: &str, base: f32, value: f32) -> Stat {
        Stat {
            name: name.into(),
            base,
            value,
        }
    }
}

/// One attachment the gunsmith offers in its current slot.
#[derive(Clone, Debug, PartialEq)]
pub struct AttachmentOption {
    pub name: String,
    /// What it does, each better (`true`) or worse: ("Range", true).
    pub effects: Vec<(String, bool)>,
    pub equipped: bool,
    pub locked: bool,
    /// The option's picture (a weapon), when drawn.
    pub image: Option<Picture>,
}

/// One of the weapon's attachment slots: its name and what is in it.
#[derive(Clone, Debug, PartialEq)]
pub struct GunsmithSlot {
    pub name: String,
    pub equipped: Option<String>,
    /// The weapon has attachments in this category; an empty one is drawn
    /// dim and skipped by LB / RB.
    pub available: bool,
}

/// The gunsmith page.
#[derive(Clone, Debug, PartialEq)]
pub struct Gunsmith {
    /// The loadout row being fitted.
    pub row: usize,
    pub weapon: String,
    pub slots: Vec<GunsmithSlot>,
    pub slot: usize,
    /// The current slot's options; the game layer refills them when the
    /// slot changes.
    pub options: Vec<AttachmentOption>,
    pub cursor: usize,
    pub stats: Vec<Stat>,
    pub cap: u8,
    /// A short refusal or hint ("5 attachments max - remove one first"),
    /// empty when there is none.
    pub note: String,
}

/// The list a loadout row's pick is chosen from (a weapon, an item, a
/// passive): the gunsmith's option list without its weapon.
#[derive(Clone, Debug, PartialEq)]
pub struct Picker {
    /// The loadout row being changed.
    pub row: usize,
    pub title: String,
    pub options: Vec<AttachmentOption>,
    pub cursor: usize,
    /// The highlighted option's stats against the current pick's (empty
    /// for a pick with none).
    pub stats: Vec<Stat>,
}

/// The whole screen.
#[derive(Clone, Debug, PartialEq)]
pub struct LoadoutScreen {
    /// "Strike Team", "Conquest".
    pub mode: String,
    /// 0 Republic, 1 CIS: the accent.
    pub side: usize,
    pub side_name: String,
    pub loadout_name: String,
    /// Saved loadouts and the one shown.
    pub tabs: usize,
    pub tab: usize,
    pub rows: Vec<SlotRow>,
    pub cursor: usize,
    /// The soldier the loadout is worn by, and a note under it.
    pub unit_name: String,
    pub unit_note: String,
    pub soldier_stats: Vec<Stat>,
    /// The soldier wearing the loadout, when drawn.
    pub portrait: Option<Picture>,
    /// The game draws the soldier live in the 3-D pass, in
    /// [`stage_box`]: the screen leaves its backdrop open and draws no
    /// soldier of its own.
    pub stage: bool,
    pub gunsmith: Option<Gunsmith>,
    pub picker: Option<Picker>,
    /// The armies a loadout is built for (Left / Right), and the one shown.
    pub armies: usize,
    pub army: usize,
    /// When the loadout is fixed: "Locked In When The Match Starts".
    pub lock_note: String,
    /// The help line: (button, what it does).
    pub prompts: Vec<(String, String)>,
}

/// One frame's input, menu style (edges, not held).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LoadoutInput {
    pub up: bool,
    pub down: bool,
    /// LB / RB: the loadout tabs, or the gunsmith's slots.
    pub prev: bool,
    pub next: bool,
    /// A: edit the row, or equip.
    pub accept: bool,
    /// X: the gunsmith, or remove.
    pub alt: bool,
    /// B.
    pub back: bool,
    /// Left / Right: the army.
    pub left: bool,
    pub right: bool,
    /// Start: done, into the match.
    pub start: bool,
}

/// What the game layer does with a frame's input.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoadoutAction {
    /// Open the picker for this row (a weapon, an item, a passive).
    Edit(usize),
    /// Open the gunsmith on this weapon row.
    OpenGunsmith(usize),
    /// The gunsmith moved to this slot: refill its options.
    GunsmithSlot(usize),
    Equip {
        slot: usize,
        option: usize,
    },
    Remove {
        slot: usize,
    },
    CloseGunsmith,
    /// The picker moved to this option: refill its stats.
    PickerCursor(usize),
    /// The picker's option for its row.
    Pick {
        row: usize,
        option: usize,
    },
    ClosePicker,
    SelectTab(usize),
    SelectArmy(usize),
    /// Done: into the match with these loadouts.
    Deploy,
    /// Leave the screen.
    Back,
}

fn step(cur: usize, len: usize, up: bool, down: bool) -> usize {
    if len == 0 {
        return 0;
    }
    match (up, down) {
        (true, false) => (cur + len - 1) % len,
        (false, true) => (cur + 1) % len,
        _ => cur.min(len - 1),
    }
}

/// The next slot LB / RB reaches from `cur`, skipping empty categories;
/// `cur` when no other slot has anything to fit.
fn step_slot(slots: &[GunsmithSlot], cur: usize, back: bool, fwd: bool) -> usize {
    if slots.is_empty() || back == fwd {
        return cur;
    }
    let n = slots.len();
    let mut at = cur;
    for _ in 0..n {
        at = if fwd { (at + 1) % n } else { (at + n - 1) % n };
        if slots[at].available {
            return at;
        }
    }
    cur
}

/// The first of `rows` list rows to draw so `cursor` shows in a list of
/// `len`: the list scrolls only when the cursor leaves the window.
pub fn window_first(cursor: usize, len: usize, rows: usize) -> usize {
    cursor
        .saturating_sub(rows.saturating_sub(1))
        .min(len.saturating_sub(rows))
}

/// Move the screen by `input`: the new screen and what to do.
pub fn navigate(m: &LoadoutScreen, input: LoadoutInput) -> (LoadoutScreen, Vec<LoadoutAction>) {
    let mut m = m.clone();
    let mut out = Vec::new();
    if let Some(k) = &mut m.picker {
        if input.back {
            m.picker = None;
            out.push(LoadoutAction::ClosePicker);
            return (m, out);
        }
        let cursor = step(k.cursor, k.options.len(), input.up, input.down);
        if cursor != k.cursor {
            k.cursor = cursor;
            out.push(LoadoutAction::PickerCursor(cursor));
        }
        if input.accept && k.options.get(k.cursor).is_some_and(|o| !o.locked) {
            out.push(LoadoutAction::Pick {
                row: k.row,
                option: k.cursor,
            });
        }
        return (m, out);
    }
    if let Some(g) = &mut m.gunsmith {
        if input.back {
            m.gunsmith = None;
            out.push(LoadoutAction::CloseGunsmith);
            return (m, out);
        }
        let slot = step_slot(&g.slots, g.slot, input.prev, input.next);
        if slot != g.slot {
            g.slot = slot;
            g.cursor = 0;
            out.push(LoadoutAction::GunsmithSlot(slot));
            return (m, out);
        }
        g.cursor = step(g.cursor, g.options.len(), input.up, input.down);
        // No unlock levels: an attachment is never locked in the gunsmith.
        if input.accept && g.options.get(g.cursor).is_some() {
            out.push(LoadoutAction::Equip {
                slot: g.slot,
                option: g.cursor,
            });
        }
        if input.alt && g.slots.get(g.slot).is_some_and(|s| s.equipped.is_some()) {
            out.push(LoadoutAction::Remove { slot: g.slot });
        }
        return (m, out);
    }
    if input.back {
        out.push(LoadoutAction::Back);
        return (m, out);
    }
    if input.start {
        out.push(LoadoutAction::Deploy);
        return (m, out);
    }
    let army = step(m.army, m.armies, input.left, input.right);
    if army != m.army {
        m.army = army;
        out.push(LoadoutAction::SelectArmy(army));
        return (m, out);
    }
    let tab = step(m.tab, m.tabs, input.prev, input.next);
    if tab != m.tab {
        m.tab = tab;
        out.push(LoadoutAction::SelectTab(tab));
    }
    m.cursor = step(m.cursor, m.rows.len(), input.up, input.down);
    if let Some(row) = m.rows.get(m.cursor) {
        if input.accept && !row.locked {
            out.push(LoadoutAction::Edit(m.cursor));
        }
        if input.alt && row.kind.has_gunsmith() && row.attachments.is_some_and(|(_, cap)| cap > 0) {
            out.push(LoadoutAction::OpenGunsmith(m.cursor));
        }
    }
    (m, out)
}

// ── Drawing ──────────────────────────────────────────────────────────────

/// The screen's flat colours (shapes, not text): the hull behind it all,
/// a panel, a panel's edge.
const HULL: [u8; 3] = [21, 28, 34];
const PANEL: [u8; 4] = [233, 236, 236, 14];
const EDGE: [u8; 4] = [233, 236, 236, 40];

fn rgba(c: [u8; 4]) -> Color32 {
    Color32::from_rgba_unmultiplied(c[0], c[1], c[2], c[3])
}

fn faded(t: Tint, alpha: f32) -> Color32 {
    egui_color((t.0, t.1 * alpha))
}

/// The page's frame in shell units: `at(x, y)` is a point, `u(v)` a length.
struct Frame {
    origin: Pos2,
    ppu: f32,
    /// The width in units.
    w: f32,
    h: f32,
}

impl Frame {
    fn new(ctx: &egui::Context) -> Frame {
        let r = ctx.content_rect();
        let ppu = typography::points_per_unit(ctx);
        Frame {
            origin: r.min,
            ppu,
            w: r.width() / ppu,
            h: r.height() / ppu,
        }
    }
    fn at(&self, x: f32, y: f32) -> Pos2 {
        self.origin + Vec2::new(x, y) * self.ppu
    }
    fn u(&self, v: f32) -> f32 {
        v * self.ppu
    }
    fn rect(&self, x: f32, y: f32, w: f32, h: f32) -> Rect {
        Rect::from_min_size(self.at(x, y), Vec2::new(w, h) * self.ppu)
    }
}

/// `s` in `style` and `tint` at `pos`, its case applied.
fn text(
    p: &Painter,
    ctx: &egui::Context,
    pos: Pos2,
    align: Align2,
    style: &TextStyle,
    tint: Tint,
    s: &str,
) -> Rect {
    p.text(
        pos,
        align,
        style.case.apply(s),
        egui_font(ctx, style),
        egui_color(tint),
    )
}

/// `s` wrapped to `width` points, its case applied; returns its height.
fn wrapped(
    p: &Painter,
    ctx: &egui::Context,
    pos: Pos2,
    width: f32,
    style: &TextStyle,
    tint: Tint,
    s: &str,
) -> f32 {
    // The font first: `egui_font` reads the context, which `fonts_mut`
    // holds locked.
    let font = egui_font(ctx, style);
    let s = style.case.apply(s).into_owned();
    let galley = ctx.fonts_mut(|f| f.layout(s, font, egui_color(tint), width));
    let h = galley.size().y;
    p.galley(pos, galley, egui_color(tint));
    h
}

/// The colour behind the screen (sRGB): the game clears the frame to it
/// when the soldier stands live ([`LoadoutScreen::stage`]).
pub const BACKDROP: [u8; 3] = HULL;

/// Where the live soldier stands on the loadout page, `[x0, y0, x1, y1]`
/// as shares of a window of `aspect` (width / height): the middle column.
pub fn stage_box(aspect: f32) -> [f32; 4] {
    let (w, h) = (448.0 * aspect.max(0.5), 448.0);
    let (cx0, cx1) = (24.0 + 300.0 + 16.0, w - 24.0 - 232.0 - 16.0);
    [cx0 / w, 76.0 / h, cx1.max(cx0 + 1.0) / w, (h - 64.0) / h]
}

fn backdrop(p: &Painter, f: &Frame, side: usize, open: bool) {
    let full = f.rect(0.0, 0.0, f.w, f.h);
    if !open {
        p.rect_filled(full, 0.0, Color32::from_rgb(HULL[0], HULL[1], HULL[2]));
    }
    // A cool glow behind the soldier and a darker floor.
    let accent = tint::LOADOUT_SIDES[side.min(1)];
    let mut mesh = egui::Mesh::default();
    let top = faded(accent, 0.10);
    let bottom = Color32::from_rgba_unmultiplied(0, 0, 0, 120);
    mesh.colored_vertex(full.left_top(), top);
    mesh.colored_vertex(full.right_top(), Color32::TRANSPARENT);
    mesh.colored_vertex(full.right_bottom(), bottom);
    mesh.colored_vertex(full.left_bottom(), bottom);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    p.add(Shape::mesh(mesh));
    // Hairlines framing the content band.
    let edge = Stroke::new(1.0_f32, rgba(EDGE));
    p.line_segment([f.at(20.0, 54.0), f.at(f.w - 20.0, 54.0)], edge);
    p.line_segment([f.at(20.0, f.h - 40.0), f.at(f.w - 20.0, f.h - 40.0)], edge);
}

fn header(p: &Painter, ctx: &egui::Context, f: &Frame, accent: Tint, crumb: &str, title: &str) {
    p.rect_filled(f.rect(20.0, 16.0, 3.0, 32.0), 0.0, egui_color(accent));
    text(
        p,
        ctx,
        f.at(30.0, 14.0),
        Align2::LEFT_TOP,
        &LIST,
        tint::LOADOUT_DIM,
        crumb,
    );
    text(
        p,
        ctx,
        f.at(30.0, 27.0),
        Align2::LEFT_TOP,
        &TITLE,
        tint::BODY,
        title,
    );
}

fn prompts(p: &Painter, ctx: &egui::Context, f: &Frame, items: &[(String, String)]) {
    let mut x = 24.0;
    let y = f.h - 22.0;
    for (key, what) in items {
        let c = f.at(x + 8.0, y);
        // The key's outline is as wide as its label ("Start"), at least a
        // circle.
        let font = egui_font(ctx, &LIST);
        let label = ctx.fonts_mut(|fo| {
            fo.layout_no_wrap(LIST.case.apply(key).into_owned(), font, egui_color(tint::HELP))
                .size()
                .x
        }) / f.ppu;
        let kw = (label * 0.5 + 5.0).max(8.0);
        p.rect_stroke(
            Rect::from_center_size(
                c + Vec2::new(f.u(kw - 8.0), 0.0),
                Vec2::new(f.u(kw * 2.0), f.u(16.0)),
            ),
            f.u(8.0),
            Stroke::new(f.u(1.2), egui_color(tint::HELP)),
            egui::StrokeKind::Inside,
        );
        text(
            p,
            ctx,
            c + Vec2::new(f.u(kw - 8.0), 0.0),
            Align2::CENTER_CENTER,
            &LIST,
            tint::HELP,
            key,
        );
        let r = text(
            p,
            ctx,
            f.at(x + 2.0 * kw + 4.0, y),
            Align2::LEFT_CENTER,
            &HELP,
            tint::HELP,
            what,
        );
        x += 2.0 * kw + 4.0 + r.width() / f.ppu + 18.0;
    }
}

fn bar(p: &Painter, f: &Frame, x: f32, y: f32, w: f32, s: &Stat) {
    let h = 4.0;
    p.rect_filled(f.rect(x, y, w, h), 0.0, rgba(PANEL));
    let base = s.base.clamp(0.0, 1.0);
    let value = s.value.clamp(0.0, 1.0);
    let lo = base.min(value);
    p.rect_filled(f.rect(x, y, w * lo, h), 0.0, egui_color(tint::BODY));
    if value > base {
        p.rect_filled(
            f.rect(x + w * base, y, w * (value - base), h),
            0.0,
            egui_color(tint::LOADOUT_GOOD),
        );
    } else if value < base {
        p.rect_filled(
            f.rect(x + w * value, y, w * (base - value), h),
            0.0,
            egui_color(tint::LOADOUT_BAD),
        );
    }
}

fn stats(p: &Painter, ctx: &egui::Context, f: &Frame, x: f32, mut y: f32, w: f32, list: &[Stat]) {
    // The values own the right-hand end of `w`, aligned there; the panel is
    // wide enough that no label reaches it.
    for s in list {
        text(
            p,
            ctx,
            f.at(x, y),
            Align2::LEFT_TOP,
            &LIST,
            tint::LOADOUT_DIM,
            &s.name,
        );
        let d = ((s.value - s.base) * 100.0).round() as i32;
        if d != 0 {
            let (t, sign) = if d > 0 {
                (tint::LOADOUT_GOOD, "+")
            } else {
                (tint::LOADOUT_BAD, "")
            };
            text(
                p,
                ctx,
                f.at(x + w, y),
                Align2::RIGHT_TOP,
                &LIST,
                t,
                &format!("{sign}{d}"),
            );
        }
        bar(p, f, x, y + 17.0, w, s);
        y += 30.0;
    }
}

/// A plain armoured soldier standing at `(cx, foot)`, `h` units tall: the
/// stand-in until the screen draws the class's own model.
fn soldier(p: &Painter, f: &Frame, cx: f32, foot: f32, h: f32, accent: Tint) {
    let k = h / 100.0;
    let pt = |x: f32, y: f32| f.at(cx + x * k, foot - h + y * k);
    let armor = Color32::from_rgb(214, 219, 221);
    let shade = Color32::from_rgb(150, 158, 163);
    let poly = |pts: &[(f32, f32)], c: Color32| {
        p.add(Shape::convex_polygon(
            pts.iter().map(|&(x, y)| pt(x, y)).collect(),
            c,
            Stroke::NONE,
        ));
    };
    // Floor ring.
    p.add(Shape::ellipse_filled(
        pt(0.0, 100.0),
        Vec2::new(f.u(30.0 * k), f.u(5.0 * k)),
        faded(accent, 0.25),
    ));
    // Legs.
    poly(
        &[(-11.0, 52.0), (-2.0, 52.0), (-3.0, 98.0), (-12.0, 98.0)],
        shade,
    );
    poly(
        &[(2.0, 52.0), (11.0, 52.0), (12.0, 98.0), (3.0, 98.0)],
        shade,
    );
    poly(
        &[(-11.0, 70.0), (-2.0, 70.0), (-2.5, 76.0), (-11.0, 76.0)],
        armor,
    );
    poly(
        &[(2.0, 70.0), (11.0, 70.0), (11.0, 76.0), (2.5, 76.0)],
        armor,
    );
    // Torso and belt.
    poly(
        &[(-14.0, 20.0), (14.0, 20.0), (12.0, 48.0), (-12.0, 48.0)],
        armor,
    );
    poly(
        &[(-12.0, 46.0), (12.0, 46.0), (11.0, 54.0), (-11.0, 54.0)],
        shade,
    );
    // Arms, the right one bringing a carbine across.
    poly(
        &[(-20.0, 21.0), (-14.0, 21.0), (-15.0, 44.0), (-21.0, 44.0)],
        armor,
    );
    poly(
        &[(14.0, 21.0), (20.0, 21.0), (17.0, 40.0), (11.0, 40.0)],
        armor,
    );
    poly(
        &[(-24.0, 36.0), (22.0, 30.0), (23.0, 34.0), (-23.0, 41.0)],
        Color32::from_rgb(40, 44, 48),
    );
    // Helmet and visor.
    p.circle_filled(pt(0.0, 10.0), f.u(9.5 * k), armor);
    poly(
        &[(-7.0, 9.0), (7.0, 9.0), (7.0, 12.0), (-7.0, 12.0)],
        Color32::from_rgb(30, 34, 38),
    );
    poly(
        &[(-1.6, 11.0), (1.6, 11.0), (1.6, 18.0), (-1.6, 18.0)],
        Color32::from_rgb(30, 34, 38),
    );
    // The side's markings.
    poly(
        &[(-14.0, 24.0), (-4.0, 24.0), (-4.0, 27.0), (-14.0, 27.0)],
        egui_color(accent),
    );
    poly(
        &[(-20.0, 23.0), (-14.0, 23.0), (-14.0, 27.0), (-20.0, 27.0)],
        egui_color(accent),
    );
}

/// A blaster carbine side-on, `w` units long, its muzzle to the right;
/// returns where each of the eight attachment slots sits, in
/// `core::loadout::AttachSlot::ALL` order (optic, muzzle, barrel, body,
/// underbarrel, magazine, handle, stock).
fn carbine(p: &Painter, f: &Frame, x: f32, y: f32, w: f32) -> [Pos2; 8] {
    let k = w / 100.0;
    let pt = |a: f32, b: f32| f.at(x + a * k, y + b * k);
    let dark = Color32::from_rgb(52, 58, 64);
    let mid = Color32::from_rgb(86, 94, 101);
    let poly = |pts: &[(f32, f32)], c: Color32| {
        p.add(Shape::convex_polygon(
            pts.iter().map(|&(a, b)| pt(a, b)).collect(),
            c,
            Stroke::new(1.0_f32, rgba(EDGE)),
        ));
    };
    poly(&[(0.0, 2.0), (18.0, 0.0), (20.0, 8.0), (2.0, 12.0)], mid); // stock
    poly(
        &[(18.0, -2.0), (66.0, -2.0), (66.0, 8.0), (18.0, 8.0)],
        dark,
    ); // body
    poly(&[(66.0, 0.0), (94.0, 0.0), (94.0, 5.0), (66.0, 5.0)], mid); // barrel
    poly(
        &[(94.0, -1.0), (100.0, -1.0), (100.0, 6.0), (94.0, 6.0)],
        dark,
    ); // muzzle
    poly(&[(36.0, 8.0), (44.0, 8.0), (46.0, 26.0), (38.0, 26.0)], mid); // magazine
    poly(
        &[(26.0, 8.0), (32.0, 8.0), (29.0, 20.0), (23.0, 20.0)],
        dark,
    ); // grip
    poly(&[(56.0, 5.0), (62.0, 5.0), (62.0, 15.0), (56.0, 15.0)], mid); // fore grip
    poly(
        &[(34.0, -9.0), (54.0, -9.0), (54.0, -3.0), (34.0, -3.0)],
        mid,
    ); // optic
    [
        pt(44.0, -6.0), // optic
        pt(98.0, 2.5),  // muzzle
        pt(80.0, 2.5),  // barrel
        pt(52.0, 3.0),  // body
        pt(59.0, 12.0), // underbarrel
        pt(41.0, 20.0), // magazine
        pt(26.0, 14.0), // handle
        pt(8.0, 5.0),   // stock
    ]
}

fn row_panel(p: &Painter, f: &Frame, r: Rect, selected: bool, accent: Tint) {
    if selected {
        p.rect_filled(r, 0.0, faded(accent, 0.16));
        p.rect_stroke(
            r,
            0.0,
            Stroke::new(1.0_f32, faded(accent, 0.8)),
            egui::StrokeKind::Inside,
        );
        p.rect_filled(
            Rect::from_min_size(r.min, Vec2::new(f.u(3.0), r.height())),
            0.0,
            egui_color(accent),
        );
    } else {
        p.rect_filled(r, 0.0, rgba(PANEL));
    }
}

/// `pic` fitted inside `r`, centred, its aspect kept.
fn picture(p: &Painter, r: Rect, pic: &Picture) {
    let [pw, ph] = pic.size;
    if pw <= 0.0 || ph <= 0.0 {
        return;
    }
    let k = (r.width() / pw).min(r.height() / ph);
    let fit = Rect::from_center_size(r.center(), Vec2::new(pw * k, ph * k));
    p.image(
        pic.id,
        fit,
        Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
        Color32::WHITE,
    );
}

/// A row of effect tags from `(x, y)`, wrapping at `right`; returns the
/// y under the last line.
fn effect_tags(
    p: &Painter,
    ctx: &egui::Context,
    f: &Frame,
    (x, mut y): (f32, f32),
    right: f32,
    effects: &[(String, bool)],
    pitch: f32,
) -> f32 {
    let mut ex = x;
    for (e, good) in effects {
        let t = if *good {
            tint::LOADOUT_GOOD
        } else {
            tint::LOADOUT_BAD
        };
        let font = egui_font(ctx, &TAG);
        let width = ctx.fonts_mut(|fo| {
            fo.layout_no_wrap(TAG.case.apply(e).into_owned(), font, egui_color(t))
                .size()
                .x
        }) / f.ppu;
        if ex > x && ex + width > right {
            ex = x;
            y += pitch;
        }
        text(p, ctx, f.at(ex, y), Align2::LEFT_TOP, &TAG, t, e);
        ex += width + 8.0;
    }
    y + pitch
}

/// One tile of the loadout page: its label, its pick in `name_style`, its
/// picture on the right, its perk effects and attachment pips under.
fn tile(
    p: &Painter,
    ctx: &egui::Context,
    f: &Frame,
    (x, y, w, h): (f32, f32, f32, f32),
    row: &SlotRow,
    selected: bool,
    name_style: &TextStyle,
) {
    let accent = tint::LOADOUT_ACCENT;
    row_panel(p, f, f.rect(x, y, w, h), selected, accent);
    let pad = 10.0;
    text(
        p,
        ctx,
        f.at(x + pad, y + 7.0),
        Align2::LEFT_TOP,
        &LIST,
        if selected { accent } else { tint::LOADOUT_DIM },
        &row.label,
    );
    let right = if row.locked {
        "Locked"
    } else {
        row.detail.as_str()
    };
    text(
        p,
        ctx,
        f.at(x + w - pad, y + 7.0),
        Align2::RIGHT_TOP,
        &LIST,
        tint::LOADOUT_DIM,
        right,
    );
    // A weapon's picture fills the tile's lower right; its name sits over
    // the picture's left edge.
    if let Some(pic) = &row.image {
        let r = f.rect(x + w * 0.30, y + 22.0, w * 0.70 - pad, h - 30.0);
        picture(p, r, pic);
    }
    let name_tint = if row.locked { tint::DIMMED } else { tint::BODY };
    let name_y = if row.image.is_some() { y + h - 30.0 } else { y + 24.0 };
    text(
        p,
        ctx,
        f.at(x + pad, name_y),
        Align2::LEFT_TOP,
        name_style,
        name_tint,
        &row.name,
    );
    if !row.effects.is_empty() {
        effect_tags(p, ctx, f, (x + pad, y + 46.0), x + w - pad, &row.effects, 13.0);
    }
    if let Some((n, cap)) = row.attachments {
        for k in 0..cap {
            let c = f.at(x + w - pad - 4.0 - (cap - 1 - k) as f32 * 12.0, y + h - 10.0);
            let r = Rect::from_center_size(c, Vec2::splat(f.u(7.0)));
            if k < n {
                p.rect_filled(r, 0.0, egui_color(accent));
            } else {
                p.rect_stroke(
                    r,
                    0.0,
                    Stroke::new(1.0_f32, egui_color(tint::LOADOUT_DIM)),
                    egui::StrokeKind::Inside,
                );
            }
        }
    }
}

fn draw_loadout_page(p: &Painter, ctx: &egui::Context, f: &Frame, m: &LoadoutScreen) {
    let accent = tint::LOADOUT_ACCENT;
    let side = tint::LOADOUT_SIDES[m.side.min(1)];
    header(
        p,
        ctx,
        f,
        side,
        &format!("{}  /  {}  /  Create A Loadout", m.mode, m.side_name),
        &m.loadout_name,
    );
    // Loadout tabs.
    for i in 0..m.tabs {
        let x = f.w - 20.0 - (m.tabs - i) as f32 * 26.0;
        let r = f.rect(x, 22.0, 22.0, 20.0);
        if i == m.tab {
            p.rect_filled(r, 0.0, faded(accent, 0.9));
        } else {
            p.rect_stroke(
                r,
                0.0,
                Stroke::new(1.0_f32, rgba(EDGE)),
                egui::StrokeKind::Inside,
            );
        }
        let t = if i == m.tab {
            tint::BODY
        } else {
            tint::LOADOUT_DIM
        };
        text(
            p,
            ctx,
            r.center(),
            Align2::CENTER_CENTER,
            &LIST,
            t,
            &(i + 1).to_string(),
        );
    }

    // Three columns: the weapons (and the soldier's stats) on the left,
    // the soldier in the middle, the equipment and perks on the right.
    let top = 64.0;
    let gap = 8.0;
    let (lx, lw) = (24.0, 300.0);
    let rw = 232.0;
    let rx = f.w - 24.0 - rw;
    let tile_of = |i: usize| m.rows.get(i).map(|r| (i, r));
    let mut y = top;
    for (i, h) in [(0usize, 116.0), (1, 88.0)] {
        if let Some((i, row)) = tile_of(i) {
            tile(p, ctx, f, (lx, y, lw, h), row, i == m.cursor, &ITEM);
        }
        y += h + gap;
    }
    // The soldier's stats under the weapons.
    y += 6.0;
    text(
        p,
        ctx,
        f.at(lx, y),
        Align2::LEFT_TOP,
        &BODY,
        tint::BODY,
        &m.unit_name,
    );
    stats(p, ctx, f, lx, y + 24.0, lw, &m.soldier_stats);

    let mut y = top;
    for i in 2..m.rows.len() {
        let row = &m.rows[i];
        let h = if row.kind == SlotKind::Passive { 58.0 } else { 42.0 };
        if row.kind == SlotKind::Passive && m.rows[i - 1].kind != SlotKind::Passive {
            y += 6.0;
        }
        tile(p, ctx, f, (rx, y, rw, h), row, i == m.cursor, &BODY);
        y += h + 6.0;
    }

    // The soldier, between the columns, on a soft floor glow.
    let (cx0, cx1) = (lx + lw + 16.0, rx - 16.0);
    let side = tint::LOADOUT_SIDES[m.side.min(1)];
    let floor = f.at((cx0 + cx1) * 0.5, f.h - 60.0);
    p.add(Shape::ellipse_filled(
        floor,
        Vec2::new(f.u((cx1 - cx0) * 0.42), f.u(10.0)),
        faded(side, 0.22),
    ));
    if cx1 - cx0 > 60.0 && !m.stage {
        let r = f.rect(cx0, top - 4.0, cx1 - cx0, f.h - 62.0 - (top - 4.0));
        match &m.portrait {
            Some(pic) => picture(p, r, pic),
            None => soldier(p, f, (cx0 + cx1) * 0.5, f.h - 62.0, (f.h - 140.0).min(300.0), side),
        }
    }
    // Which army the loadout is for, under the loadout tabs.
    text(
        p,
        ctx,
        f.at(f.w - 24.0, 46.0),
        Align2::RIGHT_TOP,
        &TAG,
        tint::LOADOUT_DIM,
        &m.unit_note,
    );

    text(
        p,
        ctx,
        f.at((cx0 + cx1) * 0.5, f.h - 54.0),
        Align2::CENTER_TOP,
        &TAG,
        tint::LOADOUT_ACCENT,
        &m.lock_note,
    );
}

/// The option rows the gunsmith list shows at once; a longer list scrolls.
pub const GUNSMITH_ROWS: usize = 10;

fn draw_gunsmith_page(
    p: &Painter,
    ctx: &egui::Context,
    f: &Frame,
    m: &LoadoutScreen,
    g: &Gunsmith,
) {
    let accent = tint::LOADOUT_ACCENT;
    let side = tint::LOADOUT_SIDES[m.side.min(1)];
    let what = m.rows.get(g.row).map_or("Weapon", |r| r.label.as_str());
    header(
        p,
        ctx,
        f,
        side,
        &format!("{}  /  {}  /  Gunsmith", m.loadout_name, what),
        &g.weapon,
    );

    // The categories as one strip of tabs, LB / RB; an empty category is
    // drawn dim and skipped.
    // Two rows of four, so the longest name ("Underbarrel") fits at 4:3.
    let per_row = g.slots.len().div_ceil(2).max(1);
    let cell = (f.w - 40.0) / per_row as f32;
    for (i, s) in g.slots.iter().enumerate() {
        let (col, line) = (i % per_row, i / per_row);
        let r = f.rect(
            20.0 + cell * col as f32,
            54.0 + 21.0 * line as f32,
            cell - 3.0,
            18.0,
        );
        let lit = i == g.slot;
        if lit {
            p.rect_filled(r, 0.0, faded(accent, 0.9));
        } else if s.equipped.is_some() {
            p.rect_filled(r, 0.0, faded(accent, 0.18));
        }
        p.rect_stroke(
            r,
            0.0,
            Stroke::new(1.0_f32, if s.available { rgba(EDGE) } else { faded(tint::DIMMED, 0.4) }),
            egui::StrokeKind::Inside,
        );
        let t = if lit {
            tint::BODY
        } else if s.available {
            tint::LOADOUT_DIM
        } else {
            tint::DIMMED
        };
        text(p, ctx, r.center(), Align2::CENTER_CENTER, &LIST, t, &s.name);
    }

    // The current category's options, a window of them.
    let (x, w) = (20.0, 200.0);
    let slot = g.slots.get(g.slot);
    let top = 100.0;
    text(
        p,
        ctx,
        f.at(x, top),
        Align2::LEFT_TOP,
        &ITEM,
        accent,
        slot.map_or("", |s| s.name.as_str()),
    );
    let list_y = top + 26.0;
    let rh = 24.0;
    let first = window_first(g.cursor, g.options.len(), GUNSMITH_ROWS);
    let mut y = list_y;
    if g.options.is_empty() {
        text(
            p,
            ctx,
            f.at(x + 10.0, y + 4.0),
            Align2::LEFT_TOP,
            &BODY,
            tint::DIMMED,
            "None Available",
        );
    }
    for (i, o) in g.options.iter().enumerate().skip(first).take(GUNSMITH_ROWS) {
        let r = f.rect(x, y, w, rh - 3.0);
        row_panel(p, f, r, i == g.cursor, accent);
        text(
            p,
            ctx,
            f.at(x + 8.0, y + 3.0),
            Align2::LEFT_TOP,
            &BODY,
            tint::BODY,
            &o.name,
        );
        if o.equipped {
            text(
                p,
                ctx,
                f.at(x + w - 6.0, y + 5.0),
                Align2::RIGHT_TOP,
                &LIST,
                accent,
                "Equipped",
            );
        }
        y += rh;
    }
    // The scroll hint: an arrow at each end that has more, and the place.
    if g.options.len() > GUNSMITH_ROWS {
        let hint = tint::LOADOUT_DIM;
        let cx = x + w * 0.5;
        if first > 0 {
            let c = (cx, list_y - 5.0);
            p.add(Shape::convex_polygon(
                vec![
                    f.at(c.0 - 5.0, c.1 + 3.0),
                    f.at(c.0 + 5.0, c.1 + 3.0),
                    f.at(c.0, c.1 - 3.0),
                ],
                egui_color(hint),
                Stroke::NONE,
            ));
        }
        if first + GUNSMITH_ROWS < g.options.len() {
            let c = (cx, y + 2.0);
            p.add(Shape::convex_polygon(
                vec![
                    f.at(c.0 - 5.0, c.1 - 3.0),
                    f.at(c.0 + 5.0, c.1 - 3.0),
                    f.at(c.0, c.1 + 3.0),
                ],
                egui_color(hint),
                Stroke::NONE,
            ));
        }
        text(
            p,
            ctx,
            f.at(x + w, y + 2.0),
            Align2::RIGHT_TOP,
            &LIST,
            hint,
            &format!("{} / {}", g.cursor + 1, g.options.len()),
        );
    }

    // The weapon with one dot per category: lit for the current slot,
    // filled when something is fitted.
    let rw = 170.0;
    let right_x = f.w - 20.0 - rw;
    let cx0 = x + w + 16.0;
    let cx1 = right_x - 12.0;
    let gw = (cx1 - cx0 - 20.0).clamp(60.0, 260.0);
    let gx = cx0 + ((cx1 - cx0) - gw) * 0.5;
    let gy = top + 44.0;
    let nodes = carbine(p, f, gx, gy, gw);
    for (i, s) in g.slots.iter().enumerate() {
        let Some(&node) = nodes.get(i) else { continue };
        let lit = i == g.slot;
        let col = if lit {
            egui_color(accent)
        } else if s.available {
            faded(tint::BODY, 0.7)
        } else {
            faded(tint::DIMMED, 0.5)
        };
        if lit {
            let label = f.at(
                (node.x - f.origin.x) / f.ppu,
                gy - 26.0,
            );
            p.line_segment([node, label], Stroke::new(1.0_f32, col));
            text(p, ctx, label, Align2::CENTER_BOTTOM, &LIST, accent, &s.name);
        }
        if s.equipped.is_some() || lit {
            p.circle_filled(node, f.u(if lit { 4.0 } else { 3.0 }), col);
        } else {
            p.circle_stroke(node, f.u(3.0), Stroke::new(1.0_f32, col));
        }
    }

    // The highlighted option's every effect, under the weapon.
    let dy = gy + gw * 0.3 + 6.0;
    let mut effects_end = dy;
    if let Some(o) = g.options.get(g.cursor) {
        text(
            p,
            ctx,
            f.at(cx0, dy),
            Align2::LEFT_TOP,
            &ITEM,
            tint::BODY,
            &o.name,
        );
        // A long list packs its lines closer so the fitted list still fits.
        let pitch = if o.effects.len() > 5 { 11.5 } else { 13.0 };
        effects_end = effect_tags(p, ctx, f, (cx0, dy + 24.0), cx1, &o.effects, pitch);
    }

    // What is fitted, one line per attachment, along the bottom.
    let fitted: Vec<(&str, &str)> = g
        .slots
        .iter()
        .filter_map(|s| s.equipped.as_deref().map(|e| (s.name.as_str(), e)))
        .collect();
    // Below the effects, never over them: the list sits at the bottom when
    // there is room, otherwise right under the effects, its lines packed
    // closer and its category tags shortened.
    let n = fitted.len().max(1) as f32;
    let floor = f.h - if g.note.is_empty() { 46.0 } else { 58.0 };
    let top_free = effects_end + 6.0;
    let pitch = ((floor - top_free) / n).clamp(10.5, 16.0);
    let measure = |s: &str| {
        let font = egui_font(ctx, &LIST);
        ctx.fonts_mut(|fo| {
            fo.layout_no_wrap(LIST.case.apply(s).into_owned(), font, egui_color(tint::BODY))
                .size()
                .x
        }) / f.ppu
    };
    // The whole category name when it and the widest name fit between the
    // weapon column and the stats; a three-letter tag when they do not.
    let widest = |f: &dyn Fn(&str) -> f32, pick: usize| {
        fitted
            .iter()
            .map(|e| f(if pick == 0 { e.0 } else { e.1 }))
            .fold(0.0_f32, f32::max)
    };
    let full = widest(&measure, 0) + 10.0 + widest(&measure, 1) <= cx1 - cx0;
    let tag = |c: &str| -> String {
        if full {
            c.to_owned()
        } else {
            c.chars().take(3).collect()
        }
    };
    let col = fitted
        .iter()
        .map(|(c, _)| measure(&tag(c)))
        .fold(0.0_f32, f32::max)
        + 10.0;
    let fy = (floor - pitch * n).max(top_free);
    if fitted.is_empty() {
        text(
            p,
            ctx,
            f.at(cx0, fy),
            Align2::LEFT_TOP,
            &LIST,
            tint::LOADOUT_DIM,
            "Nothing Fitted",
        );
    }
    for (i, (cat, name)) in fitted.iter().enumerate() {
        let ly = fy + pitch * i as f32;
        text(p, ctx, f.at(cx0, ly), Align2::LEFT_TOP, &LIST, tint::LOADOUT_DIM, &tag(cat));
        text(p, ctx, f.at(cx0 + col, ly), Align2::LEFT_TOP, &LIST, tint::BODY, name);
    }

    // Stats.
    p.rect_filled(f.rect(right_x, top, rw, 4.0), 0.0, egui_color(side));
    text(
        p,
        ctx,
        f.at(right_x, top + 10.0),
        Align2::LEFT_TOP,
        &ITEM,
        tint::BODY,
        "Weapon Stats",
    );
    stats(p, ctx, f, right_x, top + 40.0, rw, &g.stats);
    let count = g.slots.iter().filter(|s| s.equipped.is_some()).count();
    text(
        p,
        ctx,
        f.at(f.w - 20.0, f.h - 50.0),
        Align2::RIGHT_TOP,
        &LIST,
        accent,
        &format!("{count} Of {} Attachments", g.cap),
    );
    if !g.note.is_empty() {
        text(
            p,
            ctx,
            f.at(20.0, f.h - 50.0),
            Align2::LEFT_TOP,
            &LIST,
            tint::LOADOUT_BAD,
            &g.note,
        );
    }
}

/// The rows a picker shows at once; a longer list scrolls with its cursor.
const PICKER_ROWS: usize = 8;

fn draw_picker_page(p: &Painter, ctx: &egui::Context, f: &Frame, m: &LoadoutScreen, k: &Picker) {
    let accent = tint::LOADOUT_ACCENT;
    let side = tint::LOADOUT_SIDES[m.side.min(1)];
    let what = m.rows.get(k.row).map_or("Slot", |r| r.label.as_str());
    header(
        p,
        ctx,
        f,
        side,
        &format!("{}  /  {}  /  Choose", m.loadout_name, what),
        &k.title,
    );
    let (x, w) = (20.0, 250.0);
    let first = window_first(k.cursor, k.options.len(), PICKER_ROWS);
    let mut y = 62.0;
    for (i, o) in k.options.iter().enumerate().skip(first).take(PICKER_ROWS) {
        let h = 40.0;
        let r = f.rect(x, y, w, h - 4.0);
        row_panel(p, f, r, i == k.cursor, accent);
        let name_tint = if o.locked { tint::DIMMED } else { tint::BODY };
        text(
            p,
            ctx,
            f.at(x + 10.0, y + 4.0),
            Align2::LEFT_TOP,
            &BODY,
            name_tint,
            &o.name,
        );
        if o.equipped {
            text(
                p,
                ctx,
                f.at(x + w - 8.0, y + 6.0),
                Align2::RIGHT_TOP,
                &LIST,
                accent,
                "Equipped",
            );
        }
        let mut ex = x + 10.0;
        for (e, good) in &o.effects {
            let (t, sign) = if *good {
                (tint::LOADOUT_GOOD, "+")
            } else {
                (tint::LOADOUT_BAD, "-")
            };
            // An effect that carries its own sign ("+100 Health") keeps it.
            let sign = if e.starts_with(['+', '-']) { "" } else { sign };
            let r = text(
                p,
                ctx,
                f.at(ex, y + 23.0),
                Align2::LEFT_TOP,
                &TAG,
                t,
                &format!("{sign}{e}"),
            );
            ex += r.width() / f.ppu + 7.0;
        }
        y += h;
    }
    if k.options.len() > PICKER_ROWS {
        text(
            p,
            ctx,
            f.at(x + w, y + 2.0),
            Align2::RIGHT_TOP,
            &LIST,
            tint::LOADOUT_DIM,
            &format!("{} / {}", k.cursor + 1, k.options.len()),
        );
    }
    // The highlighted option, large, between the list and the stats.
    if let Some(o) = k.options.get(k.cursor) {
        let (px0, px1) = (x + w + 24.0, f.w - 236.0);
        if px1 - px0 > 80.0 {
            if let Some(pic) = &o.image {
                picture(p, f.rect(px0, 80.0, px1 - px0, 150.0), pic);
            }
            let ny = if o.image.is_some() { 244.0 } else { 80.0 };
            text(
                p,
                ctx,
                f.at(px0, ny),
                Align2::LEFT_TOP,
                &ITEM,
                tint::BODY,
                &o.name,
            );
            effect_tags(p, ctx, f, (px0, ny + 30.0), px1, &o.effects, 13.0);
        }
    }
    if !k.stats.is_empty() {
        let right_x = f.w - 210.0;
        let rw = 190.0;
        p.rect_filled(f.rect(right_x, 62.0, rw, 4.0), 0.0, egui_color(side));
        text(
            p,
            ctx,
            f.at(right_x, 72.0),
            Align2::LEFT_TOP,
            &ITEM,
            tint::BODY,
            "Weapon Stats",
        );
        stats(p, ctx, f, right_x, 104.0, rw, &k.stats);
    }
}

/// Draw the screen over the whole window.
pub fn draw_loadout(ctx: &egui::Context, m: &LoadoutScreen) {
    let p = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Foreground,
        egui::Id::new("loadout_screen"),
    ));
    let f = Frame::new(ctx);
    let live = m.stage && m.picker.is_none() && m.gunsmith.is_none();
    backdrop(&p, &f, m.side, live);
    match (&m.picker, &m.gunsmith) {
        (Some(k), _) => draw_picker_page(&p, ctx, &f, m, k),
        (None, Some(g)) => draw_gunsmith_page(&p, ctx, &f, m, g),
        (None, None) => draw_loadout_page(&p, ctx, &f, m),
    }
    prompts(&p, ctx, &f, &m.prompts);
}

/// A weapon with every Cold War attachment (54: 12 optics and 6 in each
/// other category), the optic list at its longest, the Barrel category
/// empty to show a disabled tab.
pub fn sample_gunsmith() -> Gunsmith {
    let names = [
        "Optic", "Muzzle", "Barrel", "Body", "Underbarrel", "Magazine", "Handle", "Stock",
    ];
    let fitted = [
        Some("3x Holoscope"),
        Some("Flash Hider"),
        None,
        Some("Ranger Receiver"),
        None,
        Some("Power Cell +20"),
        None,
        Some("Padded Stock"),
    ];
    let fx = |v: &[(&str, bool)]| -> Vec<(String, bool)> {
        v.iter().map(|(e, g)| (e.to_string(), *g)).collect()
    };
    Gunsmith {
        row: 0,
        weapon: "DC-15S Carbine".into(),
        slots: names
            .iter()
            .zip(fitted)
            .enumerate()
            .map(|(i, (n, e))| GunsmithSlot {
                name: (*n).into(),
                equipped: e.map(str::to_owned),
                available: i != 2,
            })
            .collect(),
        slot: 0,
        options: (0..12)
            .map(|i| AttachmentOption {
                name: if i == 2 {
                    "3x Holoscope".into()
                } else {
                    format!("Optic {}", i + 1)
                },
                effects: fx(&[
                    ("Zoom 3x", true),
                    ("+7% Vertical recoil control", true),
                    ("+5% Accuracy", true),
                    ("-12% Aim down sight speed", false),
                    ("-6% Aim walking speed", false),
                    ("-4% Sprint to fire speed", false),
                ]),
                equipped: i == 2,
                locked: false,
                image: None,
            })
            .collect(),
        cursor: 2,
        stats: vec![
            Stat::new("Damage", 0.55, 0.55),
            Stat::new("Fire Rate", 0.7, 0.7),
            Stat::new("Range", 0.5, 0.58),
            Stat::new("Accuracy", 0.52, 0.64),
            Stat::new("Recoil Control", 0.48, 0.6),
            Stat::new("Aim Speed", 0.66, 0.57),
            Stat::new("Mobility", 0.6, 0.6),
        ],
        cap: 5,
        note: String::new(),
    }
}

/// The approved mockup's Republic Breacher, for the headless capture and
/// the tests until `loadout/content` fills the screen from the catalog.
pub fn sample(gunsmith: bool) -> LoadoutScreen {
    let row = |kind, label: &str, name: &str, detail: &str, att: Option<(u8, u8)>| SlotRow {
        kind,
        label: label.into(),
        name: name.into(),
        detail: detail.into(),
        attachments: att,
        locked: false,
        image: None,
        effects: Vec::new(),
    };
    let mut m = LoadoutScreen {
        portrait: None,
        stage: false,
        mode: "Strike Team".into(),
        side: 0,
        side_name: "Republic".into(),
        loadout_name: "Breacher".into(),
        tabs: 5,
        tab: 0,
        rows: vec![
            row(
                SlotKind::Primary,
                "Primary",
                "DC-15S Carbine",
                "Carbine",
                Some((5, 5)),
            ),
            row(
                SlotKind::Secondary,
                "Secondary",
                "DC-17 Hand Blaster",
                "Pistol",
                Some((2, 3)),
            ),
            row(SlotKind::Lethal, "Lethal", "Thermal Detonator", "x2", None),
            row(SlotKind::Tactical, "Tactical", "Flash Grenade", "x1", None),
            row(
                SlotKind::Field,
                "Field Ability",
                "Recon Droid",
                "Recharges 60 s",
                None,
            ),
            row(
                SlotKind::Passive,
                "Passive 1",
                "Durasteel Plating",
                "",
                None,
            ),
            row(SlotKind::Passive, "Passive 2", "Quickdraw Drills", "", None),
            row(SlotKind::Passive, "Passive 3", "Scavenger", "", None),
        ],
        cursor: 0,
        unit_name: "Clone Trooper".into(),
        unit_note: "Placeholder: Republic Commando model coming".into(),
        soldier_stats: vec![
            Stat::new("Health", 0.6, 0.72),
            Stat::new("Speed", 0.62, 0.62),
            Stat::new("Energy", 0.55, 0.55),
        ],
        gunsmith: None,
        picker: None,
        armies: 1,
        army: 0,
        lock_note: "Locked In When The Match Starts".into(),
        prompts: vec![
            ("A".into(), "Edit Slot".into()),
            ("X".into(), "Gunsmith".into()),
            ("Y".into(), "Rename".into()),
            ("B".into(), "Back".into()),
        ],
    };
    if gunsmith {
        m.gunsmith = Some(sample_gunsmith());
        m.prompts = vec![
            ("A".into(), "Equip".into()),
            ("LB/RB".into(), "Change Slot".into()),
            ("X".into(), "Remove".into()),
            ("B".into(), "Back To Loadout".into()),
        ];
    }
    m
}

#[cfg(test)]
mod tests {
    use super::*;

    fn press(f: impl FnOnce(&mut LoadoutInput)) -> LoadoutInput {
        let mut i = LoadoutInput::default();
        f(&mut i);
        i
    }

    #[test]
    fn rows_wrap_and_edit() {
        let m = sample(false);
        let (m, a) = navigate(&m, press(|i| i.up = true));
        assert_eq!(m.cursor, 7);
        assert!(a.is_empty());
        let (m, _) = navigate(&m, press(|i| i.down = true));
        assert_eq!(m.cursor, 0);
        let (_, a) = navigate(&m, press(|i| i.accept = true));
        assert_eq!(a, vec![LoadoutAction::Edit(0)]);
        let (_, a) = navigate(&m, press(|i| i.alt = true));
        assert_eq!(a, vec![LoadoutAction::OpenGunsmith(0)]);
        let (_, a) = navigate(&m, press(|i| i.back = true));
        assert_eq!(a, vec![LoadoutAction::Back]);
    }

    #[test]
    fn tabs_and_items_without_gunsmith() {
        let mut m = sample(false);
        let (n, a) = navigate(&m, press(|i| i.prev = true));
        assert_eq!((n.tab, a), (4, vec![LoadoutAction::SelectTab(4)]));
        m.cursor = 2; // Lethal: no gunsmith.
        let (_, a) = navigate(&m, press(|i| i.alt = true));
        assert!(a.is_empty());
        m.rows[2].locked = true;
        let (_, a) = navigate(&m, press(|i| i.accept = true));
        assert!(a.is_empty());
    }

    #[test]
    fn gunsmith_slots_equip_remove_close() {
        let m = sample(true);
        let g = m.gunsmith.as_ref().unwrap();
        assert_eq!(g.slots.len(), 8);
        let (n, a) = navigate(&m, press(|i| i.next = true));
        assert_eq!(a, vec![LoadoutAction::GunsmithSlot(1)]);
        assert_eq!(n.gunsmith.as_ref().unwrap().cursor, 0);
        let (_, a) = navigate(&m, press(|i| i.accept = true));
        assert_eq!(a, vec![LoadoutAction::Equip { slot: 0, option: 2 }]);
        let (_, a) = navigate(&m, press(|i| i.alt = true));
        assert_eq!(a, vec![LoadoutAction::Remove { slot: 0 }]);
        let (n, a) = navigate(&m, press(|i| i.back = true));
        assert_eq!(a, vec![LoadoutAction::CloseGunsmith]);
        assert!(n.gunsmith.is_none());
    }

    #[test]
    fn disabled_categories_are_skipped_and_all_eight_exist() {
        let mut m = sample(true);
        let g = m.gunsmith.as_mut().unwrap();
        let names: Vec<_> = g.slots.iter().map(|s| s.name.as_str()).collect();
        assert_eq!(
            names,
            ["Optic", "Muzzle", "Barrel", "Body", "Underbarrel", "Magazine", "Handle", "Stock"]
        );
        // Barrel (2) is empty: Muzzle -> Body, and Body back -> Muzzle.
        g.slot = 1;
        let (n, a) = navigate(&m, press(|i| i.next = true));
        assert_eq!(a, vec![LoadoutAction::GunsmithSlot(3)]);
        let (_, a) = navigate(&n, press(|i| i.prev = true));
        assert_eq!(a, vec![LoadoutAction::GunsmithSlot(1)]);
        // Wraps both ways.
        let mut w = sample(true);
        let (n, _) = navigate(&w, press(|i| i.prev = true));
        assert_eq!(n.gunsmith.as_ref().unwrap().slot, 7);
        w.gunsmith.as_mut().unwrap().slot = 7;
        let (n, _) = navigate(&w, press(|i| i.next = true));
        assert_eq!(n.gunsmith.as_ref().unwrap().slot, 0);
    }

    #[test]
    fn long_option_lists_scroll_to_the_last_option() {
        let mut m = sample(true);
        let mut at = m.clone();
        assert_eq!(m.gunsmith.as_ref().unwrap().options.len(), 12);
        // Up from the first wraps to the 12th; the window shows it.
        m.gunsmith.as_mut().unwrap().cursor = 0;
        let (n, _) = navigate(&m, press(|i| i.up = true));
        assert_eq!(n.gunsmith.as_ref().unwrap().cursor, 11);
        assert_eq!(window_first(11, 12, GUNSMITH_ROWS), 2);
        // Down from the first: the window holds until the cursor leaves it.
        assert_eq!(window_first(9, 12, GUNSMITH_ROWS), 0);
        assert_eq!(window_first(10, 12, GUNSMITH_ROWS), 1);
        for _ in 0..11 {
            at = navigate(&at, press(|i| i.down = true)).0;
        }
        assert_eq!(at.gunsmith.as_ref().unwrap().cursor, 1);
        let mut c = m.clone();
        for _ in 0..11 {
            c = navigate(&c, press(|i| i.down = true)).0;
        }
        let g = c.gunsmith.as_ref().unwrap();
        assert_eq!(g.cursor, 11);
        let (_, a) = navigate(&c, press(|i| i.accept = true));
        assert_eq!(a, vec![LoadoutAction::Equip { slot: 0, option: 11 }]);
    }

    #[test]
    fn attachments_are_never_locked() {
        let mut m = sample(true);
        m.gunsmith.as_mut().unwrap().options[1].locked = true;
        m.gunsmith.as_mut().unwrap().cursor = 1;
        let (_, a) = navigate(&m, press(|i| i.accept = true));
        assert_eq!(a, vec![LoadoutAction::Equip { slot: 0, option: 1 }]);
    }

    #[test]
    fn picker_moves_picks_and_closes() {
        let mut m = sample(false);
        let opt = |n: &str| AttachmentOption {
            name: n.into(),
            effects: Vec::new(),
            equipped: false,
            locked: false,
            image: None,
        };
        m.picker = Some(Picker {
            row: 2,
            title: "Lethal".into(),
            options: vec![opt("Thermal Detonator"), opt("Impact Grenade")],
            cursor: 0,
            stats: Vec::new(),
        });
        let (n, a) = navigate(&m, press(|i| i.down = true));
        assert_eq!(a, vec![LoadoutAction::PickerCursor(1)]);
        let (_, a) = navigate(&n, press(|i| i.accept = true));
        assert_eq!(a, vec![LoadoutAction::Pick { row: 2, option: 1 }]);
        // Start and the army keys belong to the loadout page only.
        let (_, a) = navigate(&n, press(|i| i.start = true));
        assert!(a.is_empty());
        let (n, a) = navigate(&n, press(|i| i.back = true));
        assert_eq!(a, vec![LoadoutAction::ClosePicker]);
        assert!(n.picker.is_none());
    }

    #[test]
    fn armies_and_deploy() {
        let mut m = sample(false);
        m.armies = 2;
        let (n, a) = navigate(&m, press(|i| i.right = true));
        assert_eq!((n.army, a), (1, vec![LoadoutAction::SelectArmy(1)]));
        let (_, a) = navigate(&n, press(|i| i.start = true));
        assert_eq!(a, vec![LoadoutAction::Deploy]);
    }

    #[test]
    fn draws_headless() {
        let mut picking = sample(false);
        picking.picker = Some(Picker {
            row: 0,
            title: "Primary".into(),
            options: (0..12)
                .map(|i| AttachmentOption {
                    name: format!("Weapon {i}"),
                    effects: vec![("Range".into(), true)],
                    equipped: i == 3,
                    locked: false,
                    image: None,
                })
                .collect(),
            cursor: 10,
            stats: vec![Stat::new("Damage", 0.5, 0.6)],
        });
        let mut noted = sample(true);
        let g = noted.gunsmith.as_mut().unwrap();
        g.cursor = 11;
        g.note = "5 attachments max - remove one first".into();
        let mut empty = sample(true);
        let g = empty.gunsmith.as_mut().unwrap();
        (g.slot, g.options) = (2, Vec::new());
        for m in [sample(false), sample(true), noted, empty, picking] {
            let ctx = egui::Context::default();
            let input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1920.0, 1080.0))),
                ..Default::default()
            };
            let out = ctx.run(input, |ctx| draw_loadout(ctx, &m));
            assert!(out.shapes.len() > 50);
        }
    }
}
