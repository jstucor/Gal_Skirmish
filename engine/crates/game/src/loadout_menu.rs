//! `[ours]` The loadout screen's game side (`docs/loadout-sync.md` §3): one
//! local player's loadouts for each army of the match, edited through
//! [`ui::loadout::navigate`] and drawn by [`ui::loadout::draw_loadout`].
//! Menu state, never sim state: what it hands the match is a
//! [`SeatLoadouts`] by name, built into classes at setup.

use crate::profile::{ArmyLoadouts, Profile};
use crate::roster::loadout_catalog::{
    NamedLoadout, SeatLoadouts, SideCatalog, SAVED_LOADOUTS,
};
use core::loadout::{Armed, AttachSlot, Loadout, WeaponMods, WeaponRole, PASSIVES};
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
                    });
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

    /// The attachment slots of the gunsmith's weapon.
    fn smith_slots(&self) -> Vec<AttachSlot> {
        let Some(s) = &self.smith else {
            return Vec::new();
        };
        self.armed(s.row)
            .and_then(|a| self.cur().cat.catalog.weapons.get(a.weapon as usize))
            .map_or_else(Vec::new, |w| w.slots.clone())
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
        let cap = if ROWS[row] == SlotKind::Primary {
            core::loadout::PRIMARY_ATTACHMENTS
        } else {
            core::loadout::SECONDARY_ATTACHMENTS
        };
        let cat = self.cur().cat.catalog.attachments.clone();
        if let Some(a) = self.armed_mut(row) {
            a.attachments
                .retain(|&i| cat.get(i as usize).is_some_and(|d| d.slot != kind));
            if a.attachments.len() < cap {
                a.attachments.push(at);
            }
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
        let cap = |weapon: u16| -> u8 {
            a.cat
                .catalog
                .weapons
                .get(weapon as usize)
                .map_or(0, |w| w.slots.len() as u8)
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
                Some((l.primary.attachments.len() as u8, cap(l.primary.weapon))),
            ),
            row(
                SlotKind::Secondary,
                "Secondary",
                item(l.secondary.as_ref().map(|s| s.weapon)),
                String::new(),
                l.secondary
                    .as_ref()
                    .map(|s| (s.attachments.len() as u8, cap(s.weapon))),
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
                ("LB".into(), "Change Slot".into()),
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
                })
                .collect(),
            slot,
            cursor: s.cursor.min(options.len().saturating_sub(1)),
            options,
            stats: self.weapon_stats(&stock, &fitted),
            cap: slots.len() as u8,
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

/// An attachment's tags: what it changes, better or worse.
fn effects(m: &WeaponMods) -> Vec<(String, bool)> {
    let mut out = Vec::new();
    if let Some(z) = m.zoom {
        out.push((format!("Zoom {z}x"), true));
    }
    if m.no_flash {
        out.push(("No Flash".into(), true));
    }
    if m.bloom < 1.0 {
        out.push(("Recoil".into(), true));
    }
    if m.spread < 1.0 {
        out.push(("Accuracy".into(), true));
    }
    if m.clip > 0 {
        out.push((format!("{} Rounds", m.clip), true));
    }
    if m.reload > 1.0 {
        out.push(("Reload".into(), false));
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
        ];
        let base = crate::roster::loadout_catalog::tests_support::catalog_parts();
        let mut cat = SideCatalog {
            faction: faction.into(),
            catalog: Catalog {
                weapons: Vec::new(),
                attachments: base.0,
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
                .filter(|&k| slots.contains(&cat.catalog.attachments[k as usize].slot))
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
        assert_eq!(menu.screen().rows[0].attachments, Some((1, 8)));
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

    #[test]
    fn armies_switch_and_back_leaves() {
        let mut menu = LoadoutMenu::new(vec![side("rep"), side("cis")], &Profile::default(), "Player 2".into(), 0);
        assert!(menu.screen().mode.contains("Player 2"));
        menu.step(press(|i| i.right = true));
        assert_eq!(menu.screen().side_name, "CIS");
        assert_eq!(menu.step(press(|i| i.back = true)), Outcome::Back);
    }
}
