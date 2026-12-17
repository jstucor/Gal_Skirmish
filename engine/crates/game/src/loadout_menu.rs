//! `[ours]` The loadout screen's game side (`docs/loadout-sync.md` §3): one
//! local player's loadouts for each army of the match, edited through
//! [`ui::loadout::navigate`] and drawn by [`ui::loadout::draw_loadout`].
//! Menu state, never sim state: what it hands the match is a
//! [`SeatLoadouts`] by name, built into classes at setup.

use crate::profile::{ArmyLoadouts, Profile};
use crate::roster::loadout_catalog::{
    NamedLoadout, SeatLoadouts, SideCatalog, SAVED_LOADOUTS,
};
use core::loadout::{
    Armed, AttachSlot, Loadout, WeaponMods, WeaponRole, PASSIVES,
    PRIMARY_ATTACHMENTS, SECONDARY_ATTACHMENTS,
};
use core::weapon::WeaponClass;
use ui::loadout::{
    AttachmentOption, Gunsmith, GunsmithSlot, LoadoutAction, LoadoutInput, LoadoutScreen, Picker,
    SlotKind, SlotRow, Stat,
};

/// The loadout page's rows, top to bottom.
const ROWS: [SlotKind; 8] = [
    SlotKind::Primary,
    SlotKind::Secondary,
    SlotKind::Lethal,
    SlotKind::Tactical,
    SlotKind::Field,
    SlotKind::Passive,
    SlotKind::Passive,
    SlotKind::Passive,
];

/// What a frame of input did to the screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Stay,
    /// Into the match with these loadouts.
    Deploy,
    /// Out, back to the menu it came from.
    Back,
}

/// One army's catalog and its five loadouts.
struct Army {
    cat: SideCatalog,
    name: String,
    tabs: Vec<Loadout>,
    tab: usize,
}

/// The open picker: the row and what each option sets (`None`: empty).
struct PickState {
    row: usize,
    options: Vec<Option<u16>>,
    cursor: usize,
}

/// The open gunsmith: the row, its slot and cursor.
struct SmithState {
    row: usize,
    slot: usize,
    cursor: usize,
    /// The last refusal ("5 attachments max"), shown until the next move.
    note: String,
}

/// One player's loadout screen.
pub struct LoadoutMenu {
    /// "Player 2" in splitscreen; empty alone.
    pub player: String,
    armies: Vec<Army>,
    army: usize,
    cursor: usize,
    picker: Option<PickState>,
    smith: Option<SmithState>,
    /// The pictures drawn so far (`crate::loadout_portrait`), by key
    /// ([`LoadoutMenu::jobs`]); the screen shows each as it arrives.
    pub pictures: std::collections::HashMap<String, ui::loadout::Picture>,
}

/// An army's display name from its faction key.
pub fn army_name(faction: &str) -> String {
    match faction.to_ascii_lowercase().as_str() {
        "rep" => "Republic",
        "cis" => "CIS",
        "imp" => "Empire",
        "all" => "Rebels",
        other => return other.to_ascii_uppercase(),
    }
    .to_owned()
}

impl LoadoutMenu {
    /// The screen over `cats` (one per army in the match), the player's
    /// saved loadouts from `profile`, on army `start`.
    pub fn new(cats: Vec<SideCatalog>, profile: &Profile, player: String, start: usize) -> Self {
        let armies: Vec<Army> = cats
            .into_iter()
            .map(|cat| {
                let saved = profile
                    .loadouts
                    .iter()
                    .find(|a| a.faction.eq_ignore_ascii_case(&cat.faction));
                let tabs = (0..SAVED_LOADOUTS)
                    .map(|i| match saved.and_then(|a| a.list.get(i)) {
                        Some(named) => cat.resolve(named),
                        None => Loadout {
                            name: format!("Custom {}", i + 1),
                            ..cat.default.clone()
                        },
                    })
                    .collect();
                Army {
                    name: army_name(&cat.faction),
                    tab: saved.map_or(0, |a| a.selected.min(SAVED_LOADOUTS - 1)),
                    cat,
                    tabs,
                }
            })
            .collect();
        LoadoutMenu {
            player,
            army: start.min(armies.len().saturating_sub(1)),
            armies,
            cursor: 0,
            pictures: Default::default(),
            picker: None,
            smith: None,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.armies.is_empty()
    }

    fn cur(&self) -> &Army {
        &self.armies[self.army]
    }

    fn loadout(&self) -> &Loadout {
        let a = self.cur();
        &a.tabs[a.tab]
    }

    fn loadout_mut(&mut self) -> &mut Loadout {
        let a = &mut self.armies[self.army];
        &mut a.tabs[a.tab]
    }

    /// The worn loadout of every army, by name, for player slot `slot`.
    pub fn seat(&self, slot: u8) -> SeatLoadouts {
        SeatLoadouts {
            slot,
            armies: self
                .armies
                .iter()
                .map(|a| (a.cat.faction.clone(), a.cat.name(&a.tabs[a.tab])))
                .collect(),
        }
    }

    /// Keep every army's loadouts in `profile`.
    pub fn save_into(&self, profile: &mut Profile) {
        for a in &self.armies {
            let list: Vec<NamedLoadout> = a.tabs.iter().map(|l| a.cat.name(l)).collect();
            *profile.army_loadouts(&a.cat.faction) = ArmyLoadouts {
                faction: a.cat.faction.to_ascii_lowercase(),
                selected: a.tab,
                list,
            };
        }
    }

    /// One frame of menu input.
    pub fn step(&mut self, input: LoadoutInput) -> Outcome {
        if self.armies.is_empty() {
            return Outcome::Back;
        }
        let (m, actions) = ui::loadout::navigate(&self.screen(), input);
        self.cursor = m.cursor;
        if let (Some(p), Some(k)) = (self.picker.as_mut(), m.picker.as_ref()) {
            p.cursor = k.cursor;
        }
        if let (Some(s), Some(g)) = (self.smith.as_mut(), m.gunsmith.as_ref()) {
            if (s.slot, s.cursor) != (g.slot, g.cursor) {
                s.note.clear();
            }
            s.slot = g.slot;
            s.cursor = g.cursor;
        }
        let mut out = Outcome::Stay;
        for a in actions {
            match a {
                LoadoutAction::Edit(row) => self.open_picker(row),
                LoadoutAction::OpenGunsmith(row) => {
                    self.smith = Some(SmithState {
                        row,
                        slot: 0,
                        cursor: 0,
                        note: String::new(),
                    });
                    // Open on the first category with something to fit.
                    let first = self
                        .smith_slots()
                        .iter()
                        .position(|&k| !self.fitting(k).is_empty())
                        .unwrap_or(0);
                    if let Some(s) = self.smith.as_mut() {
                        s.slot = first;
                    }
                }
                LoadoutAction::GunsmithSlot(_) | LoadoutAction::PickerCursor(_) => {}
                LoadoutAction::Equip { slot, option } => self.equip(slot, option),
                LoadoutAction::Remove { slot } => self.remove(slot),
                LoadoutAction::CloseGunsmith => self.smith = None,
                LoadoutAction::Pick { row, option } => {
                    self.pick(row, option);
                    self.picker = None;
                }
                LoadoutAction::ClosePicker => self.picker = None,
                LoadoutAction::SelectTab(t) => {
                    self.armies[self.army].tab = t.min(SAVED_LOADOUTS - 1);
                }
                LoadoutAction::SelectArmy(a) => {
                    self.army = a.min(self.armies.len() - 1);
                }
                LoadoutAction::Deploy => out = Outcome::Deploy,
                LoadoutAction::Back => out = Outcome::Back,
            }
        }
        out
    }

    /// The armed weapon of a gunsmith row.
    fn armed(&self, row: usize) -> Option<&Armed> {
        let l = self.loadout();
        match ROWS.get(row)? {
            SlotKind::Primary => Some(&l.primary),
            SlotKind::Secondary => l.secondary.as_ref(),
            _ => None,
        }
    }

    fn armed_mut(&mut self, row: usize) -> Option<&mut Armed> {
        let l = self.loadout_mut();
        match ROWS.get(row)? {
            SlotKind::Primary => Some(&mut l.primary),
            SlotKind::Secondary => l.secondary.as_mut(),
            _ => None,
        }
    }

    /// The gunsmith's tabs: all eight Cold War categories, in order. A
    /// category the weapon has nothing for stays, drawn disabled.
    fn smith_slots(&self) -> Vec<AttachSlot> {
        match &self.smith {
            Some(s) if self.armed(s.row).is_some() => AttachSlot::ALL.to_vec(),
            _ => Vec::new(),
        }
    }

    /// The most attachments the gunsmith's weapon takes.
    fn smith_cap(&self) -> usize {
        match &self.smith {
            Some(s) if ROWS[s.row] == SlotKind::Primary => PRIMARY_ATTACHMENTS,
            _ => SECONDARY_ATTACHMENTS,
        }
    }

    /// The attachments that fit `slot`, as catalog indices.
    fn fitting(&self, slot: AttachSlot) -> Vec<u16> {
        let catalog = &self.cur().cat.catalog;
        let allowed: &[u16] = self
            .smith
            .as_ref()
            .and_then(|s| self.armed(s.row))
            .and_then(|a| catalog.weapons.get(a.weapon as usize))
            .map_or(&[], |w| &w.attachments);
        catalog
            .attachments
            .iter()
            .enumerate()
            .filter(|(i, a)| a.slot == slot && allowed.contains(&(*i as u16)))
            .map(|(i, _)| i as u16)
            .collect()
    }

    fn equip(&mut self, slot: usize, option: usize) {
        let Some(row) = self.smith.as_ref().map(|s| s.row) else {
            return;
        };
        let Some(&kind) = self.smith_slots().get(slot) else {
            return;
        };
        let Some(&at) = self.fitting(kind).get(option) else {
            return;
        };
        let cap = self.smith_cap();
        let cat = self.cur().cat.catalog.attachments.clone();
        let mut refused = false;
        if let Some(a) = self.armed_mut(row) {
            let occupied = a
                .attachments
                .iter()
                .any(|&i| cat.get(i as usize).is_some_and(|d| d.slot == kind));
            if !occupied && a.attachments.len() >= cap {
                // A swap inside an occupied category always works; a new
                // category past the cap does not.
                refused = true;
            } else {
                a.attachments
                    .retain(|&i| cat.get(i as usize).is_some_and(|d| d.slot != kind));
                a.attachments.push(at);
            }
        }
        if let Some(s) = self.smith.as_mut() {
            s.note = if refused {
                format!("{cap} attachments max - remove one first")
            } else {
                String::new()
            };
        }
    }

    fn remove(&mut self, slot: usize) {
        let Some(row) = self.smith.as_ref().map(|s| s.row) else {
            return;
        };
        let Some(&kind) = self.smith_slots().get(slot) else {
            return;
        };
        let cat = self.cur().cat.catalog.attachments.clone();
        if let Some(a) = self.armed_mut(row) {
            a.attachments
                .retain(|&i| cat.get(i as usize).is_some_and(|d| d.slot != kind));
        }
        if let Some(s) = self.smith.as_mut() {
            s.note.clear();
        }
    }

    fn role(kind: SlotKind) -> Option<WeaponRole> {
        Some(match kind {
            SlotKind::Primary => WeaponRole::Primary,
            SlotKind::Secondary => WeaponRole::Secondary,
            SlotKind::Lethal => WeaponRole::Lethal,
            SlotKind::Tactical => WeaponRole::Tactical,
            SlotKind::Field => WeaponRole::Field,
            SlotKind::Passive => return None,
        })
    }

    /// The pick a row holds now.
    fn current(&self, row: usize) -> Option<u16> {
        let l = self.loadout();
        match ROWS.get(row)? {
            SlotKind::Primary => Some(l.primary.weapon),
            SlotKind::Secondary => l.secondary.as_ref().map(|s| s.weapon),
            SlotKind::Lethal => l.lethal,
            SlotKind::Tactical => l.tactical,
            SlotKind::Field => l.field,
            SlotKind::Passive => self.in_tier(row - 4),
        }
    }

    /// The perk the loadout holds in perk slot `tier` (1-3).
    fn in_tier(&self, tier: usize) -> Option<u16> {
        let cat = &self.cur().cat.catalog;
        self.loadout().passives.iter().copied().find(|&p| {
            cat.passives
                .get(p as usize)
                .is_some_and(|d| usize::from(d.tier) == tier)
        })
    }

    fn open_picker(&mut self, row: usize) {
        let Some(&kind) = ROWS.get(row) else { return };
        let cat = &self.cur().cat.catalog;
        let mut options: Vec<Option<u16>> = match Self::role(kind) {
            Some(role) => cat
                .weapons
                .iter()
                .enumerate()
                .filter(|(_, w)| w.role == role)
                .map(|(i, _)| Some(i as u16))
                .collect(),
            // The perks of this row's slot.
            None => (0..cat.passives.len() as u16)
                .filter(|&p| usize::from(cat.passives[p as usize].tier) == row - 4)
                .map(Some)
                .collect(),
        };
        if kind != SlotKind::Primary {
            options.push(None);
        }
        let now = self.current(row);
        let cursor = options.iter().position(|o| *o == now).unwrap_or(0);
        self.picker = Some(PickState {
            row,
            options,
            cursor,
        });
    }

    fn pick(&mut self, row: usize, option: usize) {
        let Some(choice) = self
            .picker
            .as_ref()
            .filter(|p| p.row == row)
            .and_then(|p| p.options.get(option).copied())
        else {
            return;
        };
        let cat = self.cur().cat.catalog.clone();
        // A new weapon keeps the attachments its slots still take.
        let refit = |old: Option<&Armed>, weapon: u16| -> Armed {
            let slots = &cat.weapons[weapon as usize].slots;
            Armed {
                weapon,
                attachments: old.map_or_else(Vec::new, |a| {
                    a.attachments
                        .iter()
                        .copied()
                        .filter(|&i| {
                            cat.attachments
                                .get(i as usize)
                                .is_some_and(|d| slots.contains(&d.slot))
                        })
                        .collect()
                }),
            }
        };
        let l = self.loadout_mut();
        match ROWS[row] {
            SlotKind::Primary => {
                if let Some(w) = choice {
                    l.primary = refit(Some(&l.primary), w);
                }
            }
            SlotKind::Secondary => {
                l.secondary = choice.map(|w| refit(l.secondary.as_ref(), w));
            }
            SlotKind::Lethal => l.lethal = choice,
            SlotKind::Tactical => l.tactical = choice,
            SlotKind::Field => l.field = choice,
            SlotKind::Passive => {
                // One perk per slot: the slot's old perk goes.
                let tier = (row - 4) as u8;
                let tier_of = |p: u16| cat.passives.get(p as usize).map(|d| d.tier);
                l.passives.retain(|&p| tier_of(p) != Some(tier) && Some(p) != choice);
                l.passives.extend(choice);
                l.passives.sort_by_key(|&p| tier_of(p));
                l.passives.truncate(PASSIVES);
            }
        }
    }

    fn weapon_name(&self, i: u16) -> String {
        self.cur()
            .cat
            .labels
            .get(i as usize)
            .cloned()
            .unwrap_or_else(|| "None".into())
    }

    /// `armed`'s weapon with its attachments fitted.
    fn fitted(&self, armed: &Armed) -> Option<(WeaponClass, WeaponClass)> {
        let cat = &self.cur().cat;
        let stock = cat.weapons.get(armed.weapon as usize)?.clone();
        let mut w = stock.clone();
        for &i in &armed.attachments {
            if let Some(a) = cat.catalog.attachments.get(i as usize) {
                a.mods.apply(&mut w);
            }
        }
        Some((stock, w))
    }

    /// The model the screen draws.
    pub fn screen(&self) -> LoadoutScreen {
        let a = self.cur();
        let l = self.loadout();
        let row = |kind: SlotKind, label: &str, name: String, detail: String, att| SlotRow {
            kind,
            label: label.into(),
            name,
            detail,
            attachments: att,
            locked: false,
            image: None,
            effects: Vec::new(),
        };
        // The most attachments the weapon takes; none when it has none to fit.
        let cap = |weapon: u16, most: usize| -> u8 {
            a.cat
                .catalog
                .weapons
                .get(weapon as usize)
                .filter(|w| !w.attachments.is_empty())
                .map_or(0, |_| most as u8)
        };
        let item = |i: Option<u16>| i.map_or_else(|| "None".to_owned(), |i| self.weapon_name(i));
        let passive = |k: usize| {
            self.in_tier(k + 1)
                .and_then(|p| a.cat.catalog.passives.get(p as usize))
                .map_or_else(|| "None".to_owned(), |p| p.name.clone())
        };
        let clips = |i: Option<u16>| {
            i.and_then(|i| a.cat.catalog.weapons.get(i as usize))
                .filter(|w| w.clips > 0)
                .map_or_else(String::new, |w| format!("x{}", w.clips))
        };
        let rows = vec![
            row(
                SlotKind::Primary,
                "Primary",
                self.weapon_name(l.primary.weapon),
                String::new(),
                Some((
                    l.primary.attachments.len() as u8,
                    cap(l.primary.weapon, PRIMARY_ATTACHMENTS),
                )),
            ),
            row(
                SlotKind::Secondary,
                "Secondary",
                item(l.secondary.as_ref().map(|s| s.weapon)),
                String::new(),
                l.secondary
                    .as_ref()
                    .map(|s| (s.attachments.len() as u8, cap(s.weapon, SECONDARY_ATTACHMENTS))),
            ),
            row(SlotKind::Lethal, "Lethal", item(l.lethal), clips(l.lethal), None),
            row(
                SlotKind::Tactical,
                "Tactical",
                item(l.tactical),
                clips(l.tactical),
                None,
            ),
            row(
                SlotKind::Field,
                "Field Ability",
                item(l.field),
                clips(l.field),
                None,
            ),
            row(SlotKind::Passive, "Perk 1  Armor", passive(0), String::new(), None),
            row(SlotKind::Passive, "Perk 2", passive(1), String::new(), None),
            row(SlotKind::Passive, "Perk 3", passive(2), String::new(), None),
        ];
        let mode = if self.player.is_empty() {
            "Instant Action".to_owned()
        } else {
            format!("Instant Action  /  {}", self.player)
        };
        let mut m = LoadoutScreen {
            mode,
            side: usize::from(matches!(
                a.cat.faction.to_ascii_lowercase().as_str(),
                "cis" | "imp"
            )),
            side_name: a.name.clone(),
            loadout_name: l.name.clone(),
            tabs: SAVED_LOADOUTS,
            tab: a.tab,
            rows,
            cursor: self.cursor,
            unit_name: a.cat.base_label.clone(),
            unit_note: if self.armies.len() > 1 {
                format!(
                    "Worn when you play {}. Left / Right: the other army's loadout.",
                    a.name
                )
            } else {
                format!("Worn when you play {}.", a.name)
            },
            soldier_stats: self.soldier_stats(),
            portrait: None,
            stage: false,
            gunsmith: None,
            picker: None,
            armies: self.armies.len(),
            army: self.army,
            lock_note: "Spawn as this soldier in Conquest".into(),
            prompts: vec![
                ("A".into(), "Edit Slot".into()),
                ("X".into(), "Gunsmith".into()),
                ("LB".into(), "Loadout".into()),
                ("Start".into(), "Deploy".into()),
                ("B".into(), "Back".into()),
            ],
        };
        m.portrait = self.picture_of(self.soldier_key());
        m.rows[0].image = self.picture_of(self.weapon_key(l.primary.weapon));
        m.rows[1].image = l
            .secondary
            .as_ref()
            .and_then(|s| self.picture_of(self.weapon_key(s.weapon)));
        for k in 0..PASSIVES {
            if let Some(p) = self
                .in_tier(k + 1)
                .and_then(|p| a.cat.catalog.passives.get(p as usize))
            {
                m.rows[5 + k].effects = passive_effects(&p.mods);
            }
        }
        if let Some(s) = &self.smith {
            m.gunsmith = self.gunsmith_model(s);
            m.prompts = vec![
                ("A".into(), "Equip".into()),
                ("LB/RB".into(), "Change Slot".into()),
                ("X".into(), "Remove".into()),
                ("B".into(), "Back To Loadout".into()),
            ];
        }
        if let Some(p) = &self.picker {
            m.picker = Some(self.picker_model(p));
            m.prompts = vec![
                ("A".into(), "Choose".into()),
                ("B".into(), "Back To Loadout".into()),
            ];
        }
        m
    }

    /// The picture key of catalog weapon `i`, if it has a model.
    fn weapon_key(&self, i: u16) -> Option<String> {
        let a = self.cur();
        let g = a.cat.looks.get(i as usize)?.geometry.as_ref()?;
        Some(format!("weapon:{}:{g}", a.cat.game))
    }

    /// The picture key of the soldier holding the current primary.
    fn soldier_key(&self) -> Option<String> {
        let a = self.cur();
        let body = a.cat.base_geometry.as_ref()?;
        let held = self
            .weapon_key(self.loadout().primary.weapon)
            .unwrap_or_default();
        Some(format!("soldier:{}:{body}:{held}", a.cat.game))
    }

    /// The pictures this army's screen wants, under `assets`: the soldier
    /// with the current primary, then every primary and secondary.
    pub fn jobs(&self, assets: &std::path::Path) -> Vec<crate::loadout_portrait::Job> {
        use crate::loadout_portrait::{soldier_glb, weapon_glb, Job};
        let a = self.cur();
        let game = a.cat.game.as_str();
        let mut out = Vec::new();
        let primary = self.loadout().primary.weapon;
        let look = a.cat.looks.get(primary as usize);
        if let (Some(key), Some(glb)) = (
            self.soldier_key(),
            a.cat
                .base_geometry
                .as_deref()
                .and_then(|g| soldier_glb(assets, game, g)),
        ) {
            out.push(Job::Soldier {
                key,
                glb,
                weapon: look
                    .and_then(|l| l.geometry.as_deref())
                    .and_then(|g| weapon_glb(assets, game, g)),
                set: crate::gallery::UnitSet {
                    family: a.cat.base_family.clone(),
                    bank: look
                        .and_then(|l| l.bank.clone().or_else(|| l.fallback_bank.clone()))
                        .unwrap_or_default(),
                },
            });
        }
        for (i, d) in a.cat.catalog.weapons.iter().enumerate() {
            if !matches!(d.role, WeaponRole::Primary | WeaponRole::Secondary) {
                continue;
            }
            let (Some(key), Some(glb)) = (
                self.weapon_key(i as u16),
                a.cat.looks[i]
                    .geometry
                    .as_deref()
                    .and_then(|g| weapon_glb(assets, game, g)),
            ) else {
                continue;
            };
            out.push(Job::Weapon { key, glb });
        }
        out
    }

    /// The live soldier's job (`crate::loadout_portrait::Stage`): the
    /// first of [`LoadoutMenu::jobs`] when it is the soldier.
    pub fn soldier_job(&self, assets: &std::path::Path) -> Option<crate::loadout_portrait::Job> {
        self.jobs(assets)
            .into_iter()
            .find(|j| matches!(j, crate::loadout_portrait::Job::Soldier { .. }))
    }

    fn picture_of(&self, key: Option<String>) -> Option<ui::loadout::Picture> {
        key.and_then(|k| self.pictures.get(&k).copied())
    }

    fn soldier_stats(&self) -> Vec<Stat> {
        let a = self.cur();
        let l = self.loadout();
        let (mut health, mut speed, mut energy) = (0.0, 1.0, 1.0);
        for p in l
            .passives
            .iter()
            .filter_map(|&p| a.cat.catalog.passives.get(p as usize))
        {
            health += p.mods.max_health;
            speed *= p.mods.speed;
            energy *= p.mods.energy_restore;
        }
        let c = &a.cat;
        let bar = |base: f32, value: f32| (base / 1.6, value / 1.6);
        let (hb, hv) = bar(1.0, (c.base_health + health) / c.base_health.max(1.0));
        let (sb, sv) = bar(1.0, speed);
        let (eb, ev) = bar(1.0, energy);
        vec![
            Stat::new("Health", hb, hv),
            Stat::new("Speed", sb, sv),
            Stat::new("Energy Regen", eb, ev),
        ]
    }

    /// The stat bars of `stock` against `fitted`, scaled over every primary
    /// and secondary in the catalog.
    fn weapon_stats(&self, stock: &WeaponClass, fitted: &WeaponClass) -> Vec<Stat> {
        let cat = &self.cur().cat;
        let all: Vec<[f32; 6]> = cat
            .weapons
            .iter()
            .zip(&cat.catalog.weapons)
            .filter(|(_, d)| matches!(d.role, WeaponRole::Primary | WeaponRole::Secondary))
            .map(|(w, _)| raw_stats(w))
            .collect();
        let s = raw_stats(stock);
        let f = raw_stats(fitted);
        STAT_NAMES
            .iter()
            .enumerate()
            .map(|(i, name)| {
                // A little headroom over the best, so an attachment shows.
                let top = all.iter().map(|r| r[i]).fold(s[i].max(1e-6), f32::max) * 1.25;
                Stat::new(name, s[i] / top, f[i] / top)
            })
            .collect()
    }

    fn gunsmith_model(&self, s: &SmithState) -> Option<Gunsmith> {
        let armed = self.armed(s.row)?;
        let cat = &self.cur().cat.catalog;
        let slots = self.smith_slots();
        let in_slot = |k: AttachSlot| {
            armed
                .attachments
                .iter()
                .find(|&&i| cat.attachments.get(i as usize).is_some_and(|d| d.slot == k))
                .copied()
        };
        let slot = s.slot.min(slots.len().saturating_sub(1));
        let options = slots
            .get(slot)
            .map(|&k| {
                self.fitting(k)
                    .into_iter()
                    .map(|i| {
                        let d = &cat.attachments[i as usize];
                        AttachmentOption {
                            name: d.name.clone(),
                            effects: effects(&d.mods),
                            equipped: in_slot(k) == Some(i),
                            locked: false,
                            image: None,
                        }
                    })
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        let (stock, fitted) = self.fitted(armed)?;
        Some(Gunsmith {
            row: s.row,
            weapon: self.weapon_name(armed.weapon),
            slots: slots
                .iter()
                .map(|&k| GunsmithSlot {
                    name: format!("{k:?}"),
                    equipped: in_slot(k).map(|i| cat.attachments[i as usize].name.clone()),
                    available: !self.fitting(k).is_empty(),
                })
                .collect(),
            slot,
            cursor: s.cursor.min(options.len().saturating_sub(1)),
            options,
            stats: self.weapon_stats(&stock, &fitted),
            cap: self.smith_cap() as u8,
            note: s.note.clone(),
        })
    }

    fn picker_model(&self, p: &PickState) -> Picker {
        let a = self.cur();
        let kind = ROWS[p.row];
        let now = self.current(p.row);
        let options = p
            .options
            .iter()
            .map(|o| {
                let name = match (kind, o) {
                    (_, None) => "None".to_owned(),
                    (SlotKind::Passive, Some(i)) => a.cat.catalog.passives[*i as usize].name.clone(),
                    (_, Some(i)) => self.weapon_name(*i),
                };
                let effects = match (kind, o) {
                    (SlotKind::Passive, Some(i)) => {
                        passive_effects(&a.cat.catalog.passives[*i as usize].mods)
                    }
                    _ => Vec::new(),
                };
                let image = match (kind, o) {
                    (SlotKind::Primary | SlotKind::Secondary, Some(i)) => {
                        self.picture_of(self.weapon_key(*i))
                    }
                    _ => None,
                };
                AttachmentOption {
                    name,
                    effects,
                    equipped: *o == now,
                    locked: false,
                    image,
                }
            })
            .collect();
        // A weapon row: the highlighted weapon's stats against the worn one.
        let stats = match (kind, p.options.get(p.cursor).copied().flatten(), now) {
            (SlotKind::Primary | SlotKind::Secondary, Some(h), Some(n)) => {
                match (a.cat.weapons.get(n as usize), a.cat.weapons.get(h as usize)) {
                    (Some(n), Some(h)) => self.weapon_stats(n, h),
                    _ => Vec::new(),
                }
            }
            _ => Vec::new(),
        };
        Picker {
            row: p.row,
            title: ui::loadout::slot_title(kind).to_owned(),
            options,
            cursor: p.cursor,
            stats,
        }
    }
}

const STAT_NAMES: [&str; 6] = [
    "Damage",
    "Fire Rate",
    "Range",
    "Accuracy",
    "Recoil Control",
    "Magazine",
];

/// A weapon's stats before scaling: bigger is better.
fn raw_stats(w: &WeaponClass) -> [f32; 6] {
    let o = w.shot_ordnance();
    let spread: f32 = w.posture_spread.iter().flatten().sum::<f32>() / 9.0;
    let delay = w.shot_delay[0];
    [
        o.damage * o.scales[0],
        if delay > 1e-4 { 1.0 / delay } else { 10.0 },
        o.velocity * o.life_span,
        1.0 / (spread + 0.5),
        1.0 / (w.spread_per_shot + 0.5),
        w.rounds_per_clip as f32,
    ]
}

/// An attachment's tags: every effect it has, better (`true`) or worse. Each
/// carries its own sign as Cold War shows it ("+7% Vertical recoil
/// control"): positive is better for every stat, so a faster aim down
/// sight is "+", a slower one "-".
fn effects(m: &WeaponMods) -> Vec<(String, bool)> {
    let mut out = Vec::new();
    // A change in `k`, as signed percent; None when it rounds to nothing.
    let pct = |k: f32| {
        let v = (k * 100.0).round() as i32;
        (v != 0).then_some(v)
    };
    fn put(out: &mut Vec<(String, bool)>, v: Option<i32>, what: &str) {
        if let Some(v) = v {
            out.push((format!("{v:+}% {what}"), v > 0));
        }
    }
    if let Some(z) = m.zoom {
        out.push((format!("Zoom {z}x"), true));
    }
    if m.no_flash {
        out.push(("No Flash".into(), true));
    }
    put(&mut out, pct(m.damage - 1.0), "Damage");
    put(&mut out, pct(m.range - 1.0), "Range");
    put(&mut out, pct(m.falloff - 1.0), "Damage range");
    // Lower bloom, spread and reload time are the better ones.
    put(&mut out, pct(1.0 - m.bloom), "Recoil control");
    put(&mut out, pct(m.recover - 1.0), "Recoil recovery");
    put(&mut out, pct(1.0 - m.spread), "Accuracy");
    put(&mut out, pct(1.0 - m.reload), "Reload speed");
    if m.clip != 0 {
        out.push((format!("{:+} Rounds", m.clip), m.clip > 0));
    }
    if m.clips != 0 {
        out.push((format!("{:+} Extra clips", m.clips), m.clips > 0));
    }
    for &(stat, v) in m.extra {
        let v = v.round() as i32;
        if v != 0 {
            out.push((format!("{v:+}% {}", stat.label()), v > 0));
        }
    }
    out
}

fn passive_effects(m: &core::loadout::SoldierMods) -> Vec<(String, bool)> {
    let mut out = Vec::new();
    let pct = |k: f32| ((k - 1.0) * 100.0).round().abs();
    if m.max_health != 0.0 {
        let sign = if m.max_health > 0.0 { "+" } else { "" };
        out.push((format!("{sign}{} Health", m.max_health), m.max_health > 0.0));
    }
    if m.speed != 1.0 {
        let sign = if m.speed > 1.0 { "+" } else { "-" };
        out.push((format!("{sign}{}% Speed", pct(m.speed)), m.speed > 1.0));
    }
    if m.blast_scale < 1.0 {
        out.push((format!("-{}% Explosive Damage", pct(m.blast_scale)), true));
    }
    if m.energy_restore > 1.0 {
        out.push((format!("+{}% Energy Regen", pct(m.energy_restore)), true));
    }
    if m.sprint_energy < 1.0 {
        out.push((format!("-{}% Sprint Drain", pct(m.sprint_energy)), true));
    }
    if m.energy_bar > 0.0 {
        out.push((format!("+{} Energy", m.energy_bar), true));
    }
    if m.immune_to_mines {
        out.push(("Mines Ignore You".into(), true));
    }
    if m.extra_clips > 0 {
        out.push((format!("+{} Clip", m.extra_clips), true));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::loadout::{AttachSlot, Catalog, WeaponDef};

    fn weapon(name: &str, clip: u32) -> WeaponClass {
        WeaponClass {
            name: name.into(),
            rounds_per_clip: clip,
            reload_time: 2.0,
            ..WeaponClass::default()
        }
    }

    /// A side with two rifles, a pistol, a grenade and a mine, the
    /// catalog's own attachments and passives.
    fn side(faction: &str) -> SideCatalog {
        let defs = [
            ("rifle", WeaponRole::Primary, 50),
            ("sniper", WeaponRole::Primary, 5),
            ("pistol", WeaponRole::Secondary, 10),
            ("grenade", WeaponRole::Lethal, 0),
            ("mine", WeaponRole::Tactical, 0),
            ("rig", WeaponRole::Primary, 30),
        ];
        let base = crate::roster::loadout_catalog::tests_support::catalog_parts();
        let stock = base.0.len() as u16;
        let mut atts = base.0;
        // The rig takes 54 more: 12 optics and 6 in each other category,
        // each with a spread of effects.
        const EXTRA: &[(core::loadout::Stat, f32)] = &[
            (core::loadout::Stat::VerticalRecoil, 7.0),
            (core::loadout::Stat::AdsSpeed, -12.0),
            (core::loadout::Stat::SprintToFire, -4.0),
        ];
        for slot in AttachSlot::ALL {
            let n = if slot == AttachSlot::Optic { 12 } else { 6 };
            for k in 0..n {
                atts.push(core::loadout::AttachmentDef {
                    name: format!("{slot:?} {}", k + 1),
                    slot,
                    mods: WeaponMods {
                        damage: 1.1,
                        clips: 1,
                        extra: EXTRA,
                        ..WeaponMods::NONE
                    },
                });
            }
        }
        let mut cat = SideCatalog {
            faction: faction.into(),
            catalog: Catalog {
                weapons: Vec::new(),
                attachments: atts,
                passives: base.1,
            },
            weapons: Vec::new(),
            looks: Vec::new(),
            labels: Vec::new(),
            base_label: "Trooper".into(),
            base_health: 300.0,
            base_speed: 7.0,
            base_energy_restore: 1.0,
            default: Loadout::default(),
            game: "bf2".into(),
            base_geometry: None,
            base_family: String::new(),
        };
        for (i, (n, role, clip)) in defs.into_iter().enumerate() {
            let slots = match role {
                WeaponRole::Primary => AttachSlot::ALL.to_vec(),
                WeaponRole::Secondary => vec![AttachSlot::Optic],
                _ => Vec::new(),
            };
            let attachments = (0..cat.catalog.attachments.len() as u16)
                .filter(|&k| {
                    let rig = n == "rig";
                    (rig != (k < stock)) && slots.contains(&cat.catalog.attachments[k as usize].slot)
                })
                .collect();
            cat.catalog.weapons.push(WeaponDef {
                name: n.into(),
                role,
                class: i,
                clips: 4,
                slots,
                attachments,
            });
            cat.weapons.push(weapon(n, clip));
            cat.looks.push(Default::default());
            cat.labels.push(n.into());
        }
        cat.bind(&[
            ("rifle".into(), 0),
            ("sniper".into(), 1),
            ("pistol".into(), 2),
            ("grenade".into(), 3),
            ("mine".into(), 4),
            ("rig".into(), 5),
        ]);
        cat
    }

    fn press(f: impl FnOnce(&mut LoadoutInput)) -> LoadoutInput {
        let mut i = LoadoutInput::default();
        f(&mut i);
        i
    }

    #[test]
    fn edit_fit_deploy_and_keep() {
        let mut profile = Profile::default();
        let mut menu = LoadoutMenu::new(vec![side("rep"), side("cis")], &profile, String::new(), 1);
        assert_eq!(menu.screen().side_name, "CIS");
        // Primary row: pick the sniper.
        menu.step(press(|i| i.accept = true));
        assert!(menu.screen().picker.is_some());
        menu.step(press(|i| i.down = true));
        menu.step(press(|i| i.accept = true));
        assert!(menu.screen().picker.is_none());
        assert_eq!(menu.screen().rows[0].name, "sniper");
        // Gunsmith: the optic slot's second option (3x).
        menu.step(press(|i| i.alt = true));
        let g = menu.screen().gunsmith.expect("gunsmith");
        assert_eq!(g.slots[0].name, "Optic");
        menu.step(press(|i| i.down = true));
        menu.step(press(|i| i.accept = true));
        let g = menu.screen().gunsmith.expect("gunsmith");
        assert_eq!(g.slots[0].equipped.as_deref(), Some("3x Holoscope"));
        menu.step(press(|i| i.back = true));
        assert_eq!(menu.screen().rows[0].attachments, Some((1, 5)));
        // A passive, then Deploy.
        menu.cursor = 5;
        menu.step(press(|i| i.accept = true));
        // The picker opens on the row's pick (None, last); Down wraps to the first.
        menu.step(press(|i| i.down = true));
        menu.step(press(|i| i.accept = true));
        assert_eq!(menu.screen().rows[5].name, "Heavy Plating");
        assert_eq!(menu.step(press(|i| i.start = true)), Outcome::Deploy);

        let seat = menu.seat(0);
        let cis = seat.for_faction("cis").expect("cis");
        assert_eq!(cis.primary.weapon, "sniper");
        assert_eq!(cis.primary.attachments, vec!["3x Holoscope".to_owned()]);
        assert_eq!(cis.passives, vec!["Heavy Plating".to_owned()]);
        // Republic untouched: the default rifle.
        assert_eq!(seat.for_faction("rep").unwrap().primary.weapon, "rifle");

        // Kept in the profile and read back.
        menu.save_into(&mut profile);
        let text = ron::to_string(&profile).unwrap();
        let back: Profile = ron::from_str(&text).unwrap();
        let again = LoadoutMenu::new(vec![side("rep"), side("cis")], &back, String::new(), 1);
        assert_eq!(again.seat(0), seat);
    }

    /// Opens the gunsmith on the rig (54 attachments) in `menu`.
    fn open_rig(menu: &mut LoadoutMenu) {
        menu.step(press(|i| i.accept = true));
        while menu.screen().picker.as_ref().is_some_and(|p| p.options[p.cursor].name != "rig") {
            menu.step(press(|i| i.down = true));
        }
        menu.step(press(|i| i.accept = true));
        menu.step(press(|i| i.alt = true));
        assert!(menu.screen().gunsmith.is_some());
    }

    #[test]
    fn gunsmith_shows_all_eight_and_scrolls_to_the_12th_optic() {
        let mut menu = LoadoutMenu::new(vec![side("rep")], &Profile::default(), String::new(), 0);
        open_rig(&mut menu);
        let g = menu.screen().gunsmith.unwrap();
        let names: Vec<_> = g.slots.iter().map(|s| s.name.as_str()).collect();
        assert_eq!(
            names,
            ["Optic", "Muzzle", "Barrel", "Body", "Underbarrel", "Magazine", "Handle", "Stock"]
        );
        assert!(g.slots.iter().all(|s| s.available));
        assert_eq!((g.options.len(), g.cap), (12, 5));
        assert!(g.options.iter().all(|o| !o.locked));
        // Up from the first option wraps to the 12th, which equips.
        menu.step(press(|i| i.up = true));
        let g = menu.screen().gunsmith.unwrap();
        assert_eq!(g.cursor, 11);
        assert_eq!(ui::loadout::window_first(g.cursor, 12, ui::loadout::GUNSMITH_ROWS), 2);
        menu.step(press(|i| i.accept = true));
        let g = menu.screen().gunsmith.unwrap();
        assert_eq!(g.slots[0].equipped.as_deref(), Some("Optic 12"));
        // The other categories hold six.
        menu.step(press(|i| i.next = true));
        assert_eq!(menu.screen().gunsmith.unwrap().options.len(), 6);
    }

    #[test]
    fn a_weapon_without_a_category_has_it_disabled_and_skipped() {
        let mut menu = LoadoutMenu::new(vec![side("rep")], &Profile::default(), String::new(), 0);
        // The stock rifle's attachments are the old catalog's; take a
        // category out of the rig.
        {
            let cat = &mut menu.armies[0].cat.catalog;
            let rig = cat.weapons.iter().position(|w| w.name == "rig").unwrap();
            let atts = cat.attachments.clone();
            cat.weapons[rig].attachments.retain(|&i| atts[i as usize].slot != AttachSlot::Barrel);
        }
        open_rig(&mut menu);
        let g = menu.screen().gunsmith.unwrap();
        assert_eq!(g.slots.len(), 8);
        assert!(!g.slots[2].available);
        menu.step(press(|i| i.next = true)); // Muzzle
        menu.step(press(|i| i.next = true)); // past Barrel
        assert_eq!(menu.screen().gunsmith.unwrap().slot, 3);
        menu.step(press(|i| i.prev = true));
        assert_eq!(menu.screen().gunsmith.unwrap().slot, 1);
    }

    #[test]
    fn the_fifth_attachment_is_the_last_and_swaps_still_work() {
        let mut menu = LoadoutMenu::new(vec![side("rep")], &Profile::default(), String::new(), 0);
        open_rig(&mut menu);
        // Fit Optic, Muzzle, Barrel, Body, Underbarrel.
        for _ in 0..5 {
            menu.step(press(|i| i.accept = true));
            menu.step(press(|i| i.next = true));
        }
        let g = menu.screen().gunsmith.unwrap();
        assert_eq!(g.slot, 5);
        assert_eq!(g.slots.iter().filter(|s| s.equipped.is_some()).count(), 5);
        assert!(g.note.is_empty());
        // A sixth, in an empty category: refused with a message.
        menu.step(press(|i| i.accept = true));
        let g = menu.screen().gunsmith.unwrap();
        assert_eq!(g.slots.iter().filter(|s| s.equipped.is_some()).count(), 5);
        assert!(g.slots[5].equipped.is_none());
        assert_eq!(g.note, "5 attachments max - remove one first");
        // Moving clears it.
        menu.step(press(|i| i.down = true));
        assert!(menu.screen().gunsmith.unwrap().note.is_empty());
        // Swapping inside an occupied category (Optic) still works.
        menu.step(press(|i| i.prev = true));
        menu.step(press(|i| i.prev = true));
        menu.step(press(|i| i.prev = true));
        menu.step(press(|i| i.prev = true));
        menu.step(press(|i| i.prev = true));
        assert_eq!(menu.screen().gunsmith.unwrap().slot, 0);
        menu.step(press(|i| i.down = true));
        menu.step(press(|i| i.accept = true));
        let g = menu.screen().gunsmith.unwrap();
        assert_eq!(g.slots[0].equipped.as_deref(), Some("Optic 2"));
        assert!(g.note.is_empty());
        // Removing one frees a place for the sixth category.
        menu.step(press(|i| i.alt = true));
        assert!(menu.screen().gunsmith.unwrap().slots[0].equipped.is_none());
    }

    #[test]
    fn effects_list_everything_with_signs() {
        let menu = LoadoutMenu::new(vec![side("rep")], &Profile::default(), String::new(), 0);
        let cat = &menu.armies[0].cat.catalog;
        let rig = cat.attachments.iter().find(|a| a.name == "Optic 1").unwrap();
        let fx = effects(&rig.mods);
        assert!(fx.contains(&("+10% Damage".to_owned(), true)));
        assert!(fx.contains(&("+1 Extra clips".to_owned(), true)));
        assert!(fx.contains(&("+7% Vertical recoil control".to_owned(), true)));
        assert!(fx.contains(&("-12% Aim down sight speed".to_owned(), false)));
        assert!(fx.contains(&("-4% Sprint to fire speed".to_owned(), false)));
        let m = WeaponMods { reload: 1.2, bloom: 0.85, clip: -5, ..WeaponMods::NONE };
        let fx = effects(&m);
        assert!(fx.contains(&("-20% Reload speed".to_owned(), false)));
        assert!(fx.contains(&("+15% Recoil control".to_owned(), true)));
        assert!(fx.contains(&("-5 Rounds".to_owned(), false)));
        assert!(effects(&WeaponMods::NONE).is_empty());
    }

    #[test]
    fn armies_switch_and_back_leaves() {
        let mut menu = LoadoutMenu::new(vec![side("rep"), side("cis")], &Profile::default(), "Player 2".into(), 0);
        assert!(menu.screen().mode.contains("Player 2"));
        menu.step(press(|i| i.right = true));
        assert_eq!(menu.screen().side_name, "CIS");
        assert_eq!(menu.step(press(|i| i.back = true)), Outcome::Back);
    }
}
