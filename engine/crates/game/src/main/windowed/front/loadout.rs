//! `[ours]` Loadouts for an Instant Action launch (`docs/loadout-sync.md` §3).
//! There is no screen before loading any more: the loadout editor lives in
//! the battle, at the class step (`battle_loadout`). A launch with a Conquest
//! row only builds each local player's saved loadouts (the selected tab of
//! each army in their profile, else the catalog default `Custom 1`) and
//! launches at once with them (`App::loadouts`).
//!
//! Always on (the maintainer, 2026-12-16: new features go straight into the
//! game, no Settings rows); a launch with no Conquest row has none.

use super::App;
use game::loadout_menu::LoadoutMenu;
use game::roster::loadout_catalog::SideCatalog;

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
pub(in crate::windowed) fn input(edges: u32) -> ui::loadout::LoadoutInput {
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
    /// An Instant Action launch: set `self.loadouts` to each local player's
    /// saved loadouts over the playlist's Conquest rows (empty for a LAN
    /// session, no Conquest row or no catalog). The caller then launches.
    pub(in crate::windowed) fn set_loadouts(
        &mut self,
        rows: &[ui::shell::Launch],
        options: &ui::shell::SessionOptions,
    ) {
        self.loadouts.clear();
        if self.netplay.is_some() || !rows.iter().any(|r| r.mode == ui::shell::Mode::Con) {
            return;
        }
        let (cats, start) = catalogs(self, rows, options);
        if cats.is_empty() {
            eprintln!("loadout: no army has a catalog; the stock classes play");
            return;
        }
        let Some(front) = self.front.as_ref() else {
            return;
        };
        let seats: Vec<usize> = match self.split_party.as_ref() {
            Some(owners) => (0..input::owners::MAX_LOCAL_PLAYERS)
                .filter(|&i| owners.is_seated(i))
                .collect(),
            None => vec![0],
        };
        let fallback = game::profile::Profile::default();
        self.loadouts = seats
            .iter()
            .enumerate()
            .map(|(slot, &seat)| {
                let profile = match seat {
                    0 => &self.profile,
                    _ => match front.party.profile(seat) {
                        game::local_seats::SeatProfile::Ready(p) => p,
                        _ => &fallback,
                    },
                };
                LoadoutMenu::new(cats.clone(), profile, String::new(), start).seat(slot as u8)
            })
            .collect();
        println!(
            "loadout: {} armies, {} players, saved loadouts worn",
            cats.len(),
            seats.len()
        );
    }
}
