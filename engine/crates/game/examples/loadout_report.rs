//! `[ours]` What a custom loadout builds into on a real map
//! (`docs/loadout-sync.md`): each army's catalog, and a fully kitted
//! soldier installed for player slot 0 the way the battle's setup does it,
//! with the checks the playtest asks for (zoom, clip, health, items, and
//! that only slot 0 can pick it and bots never do). Exits non-zero when a
//! check fails.
//!
//! Run from `engine/`, against the baked data on disk or a packed build:
//!
//! ```text
//! cargo run --release -p game --example loadout_report -- bf2_kas2
//! cargo run --release -p game --example loadout_report -- --pak ../dist/openbf.pak bf2_geo1 rep cis
//! ```
//!
//! `--primary <text>` picks the first primary whose name holds the text.

use anyhow::{bail, Context, Result};
use core::loadout::{AttachSlot, WeaponMods};
use game::roster::loadout_catalog::{
    install, weapon_label, NamedArmed, NamedLoadout, SeatLoadouts, SideCatalog,
};
use game::roster::FactionRoster;
use std::path::Path;

/// The first of `list` in `slot` whose mods satisfy `want`.
fn first_of<'a>(
    list: &[&'a core::loadout::AttachmentDef],
    slot: AttachSlot,
    want: &dyn Fn(&WeaponMods) -> bool,
) -> Option<&'a core::loadout::AttachmentDef> {
    list.iter().find(|a| a.slot == slot && want(&a.mods)).copied()
}

fn main() -> Result<()> {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let mut take = |flag: &str| -> Option<String> {
        let i = args.iter().position(|a| a == flag)?;
        args.remove(i);
        (i < args.len()).then(|| args.remove(i))
    };
    let pak = take("--pak");
    let primary = take("--primary");
    let map = args.first().cloned().unwrap_or_else(|| "bf2_kas2".into());
    let armies = [
        args.get(1).cloned().unwrap_or_else(|| "rep".into()),
        args.get(2).cloned().unwrap_or_else(|| "cis".into()),
    ];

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
    let (rosters, warnings) = FactionRoster::pair(
        Path::new("assets_baked/classes"),
        game_key,
        [armies[0].as_str(), armies[1].as_str()],
        Some(&pick.mission),
    )?;
    for w in warnings {
        eprintln!("{w}");
    }

    let mut failed = 0;
    let mut check = |ok: bool, what: String| {
        println!("  [{}] {what}", if ok { "ok" } else { "FAIL" });
        if !ok {
            failed += 1;
        }
    };
    let mut sim = core::sim::Sim::empty(1);
    let mut names: Vec<(String, usize)> = Vec::new();
    for (team, r) in rosters.iter().enumerate() {
        let cat = SideCatalog::from_roster(r);
        println!("\n== {} ({}): {} classes", r.faction, pick.path.display(), r.classes.len());
        for (i, w) in cat.catalog.weapons.iter().enumerate() {
            println!(
                "  {:>2} {:<9} {:<28} {:<20} clips {} slots {}",
                i,
                format!("{:?}", w.role),
                w.name,
                cat.labels[i],
                w.clips,
                w.slots.len()
            );
        }

        // Register the side as `team_templates` does.
        let mut table = Vec::new();
        let mut visuals = Vec::new();
        for c in &r.classes {
            table.push(c.register(&mut sim, &mut names));
            visuals.push(game::walk::ClassVisual::from_roster_with_held(c));
        }
        sim.classes[team] = table;
        let stock = sim.classes[team].len();

        // A fully kitted soldier.
        let pick_role = |role: core::loadout::WeaponRole, like: Option<&str>| {
            cat.catalog
                .weapons
                .iter()
                .filter(|w| w.role == role)
                .find(|w| like.is_none_or(|t| w.name.contains(t)))
                .map(|w| w.name.clone())
        };
        let Some(primary) = pick_role(core::loadout::WeaponRole::Primary, primary.as_deref()) else {
            check(false, format!("{}: no primary", r.faction));
            continue;
        };
        // The kit takes the weapon's own attachments: the first optic with a
        // zoom, a flash-free muzzle device, a bigger magazine, then a grip and
        // a stock (a table gun's own list, or the hand-written one).
        let offered = |weapon: &str| -> Vec<&core::loadout::AttachmentDef> {
            cat.catalog
                .weapons
                .iter()
                .find(|w| w.name == weapon)
                .map(|w| {
                    w.attachments
                        .iter()
                        .map(|&i| &cat.catalog.attachments[i as usize])
                        .collect()
                })
                .unwrap_or_default()
        };
        let own = offered(&primary);
        let picks: Vec<&core::loadout::AttachmentDef> = [
            first_of(&own, AttachSlot::Optic, &|m| m.zoom.is_some_and(|z| z > 1.0)),
            first_of(&own, AttachSlot::Muzzle, &|m| m.no_flash),
            first_of(&own, AttachSlot::Magazine, &|m| m.clip > 0),
            first_of(&own, AttachSlot::Underbarrel, &|_| true),
            first_of(&own, AttachSlot::Stock, &|_| true),
        ]
        .into_iter()
        .flatten()
        .collect();
        let kit = NamedLoadout {
            name: "Report Kit".into(),
            primary: NamedArmed {
                weapon: primary.clone(),
                attachments: picks.iter().map(|a| a.name.clone()).collect(),
            },
            secondary: pick_role(core::loadout::WeaponRole::Secondary, None).map(|w| NamedArmed {
                attachments: first_of(&offered(&w), AttachSlot::Optic, &|_| true)
                    .map(|a| a.name.clone())
                    .into_iter()
                    .collect(),
                weapon: w,
            }),
            lethal: pick_role(core::loadout::WeaponRole::Lethal, None),
            tactical: pick_role(core::loadout::WeaponRole::Tactical, None),
            field: pick_role(core::loadout::WeaponRole::Field, None),
            passives: ["Heavy Plating", "Stim Regulator", "Bandolier"]
                .map(String::from)
                .to_vec(),
        };
        let seats = [SeatLoadouts {
            slot: 0,
            armies: vec![(r.faction.clone(), kit.clone())],
        }];
        let added = install(&mut sim, r, &names, team as u8, &seats, &mut visuals);
        println!("  kit: {kit:?}");
        check(added.len() == 1, format!("one class installed ({added:?})"));
        let Some(&(_, ci)) = added.first() else {
            continue;
        };
        let class = sim.classes[team][ci].clone();
        let base = &sim.classes[team][0];
        let w = &sim.weapon_classes[class.weapon_class];
        let stock_w = sim
            .weapon_classes
            .iter()
            .find(|s| s.name == primary)
            .cloned()
            .unwrap_or_default();
        println!(
            "  primary {} (HUD {:?}, model {:?})",
            w.name, visuals[ci].weapon_hud.key, visuals[ci].weapon_geometry
        );
        check(!picks.is_empty(), format!("{} attachments picked from the weapon's own list", picks.len()));
        let zoom = picks.iter().find_map(|a| a.mods.zoom);
        if let Some(z) = zoom {
            check(w.zoom_max == z, format!("zoom {z}x (got {})", w.zoom_max));
        }
        let clip: i32 = picks.iter().map(|a| a.mods.clip).sum();
        check(
            stock_w.rounds_per_clip == 0
                || w.rounds_per_clip as i32 == (stock_w.rounds_per_clip as i32 + clip).max(1),
            format!("clip {} -> {} ({clip:+})", stock_w.rounds_per_clip, w.rounds_per_clip),
        );
        if picks.iter().any(|a| a.mods.no_flash) {
            check(w.flash.is_none(), "no-flash muzzle device: no muzzle flash".into());
        }
        check(
            class.max_health == base.max_health + 100.0,
            format!("health {} -> {}", base.max_health, class.max_health),
        );
        check(
            class.consts.max_speed < base.consts.max_speed,
            format!("speed {} -> {}", base.consts.max_speed, class.consts.max_speed),
        );
        for s in class.slots.iter() {
            println!(
                "  slot {} ch {} {:<36} clips {} HUD {:?}",
                s.slot,
                s.channel,
                sim.weapon_classes[s.weapon_class].name,
                s.clips,
                visuals[ci].hud_of(s.slot).key
            );
        }
        let items = class.slots.iter().filter(|s| s.channel == 1).count();
        let want = [&kit.lethal, &kit.tactical, &kit.field]
            .iter()
            .filter(|i| i.is_some())
            .count();
        check(items == want, format!("{items} items on channel 1, {want} picked"));
        check(
            visuals.len() == sim.classes[team].len(),
            "one visual per class".into(),
        );
        check(
            sim.spawn_class_indices(0, team as u8) == vec![ci],
            format!("slot 0 sees only its loadout ({:?})", sim.spawn_class_indices(0, team as u8)),
        );
        check(
            sim.spawn_class_indices(1, team as u8) == (0..stock).collect::<Vec<_>>(),
            "slot 1 sees the stock classes".into(),
        );
        check(
            sim.ai_class_weights(team as u8)[ci] == 0.0,
            "bots never draw it".into(),
        );
        println!("  label {:?}, {}", visuals[ci].label, weapon_label(&w.name));
    }
    println!();
    if failed > 0 {
        bail!("{failed} checks failed");
    }
    println!("all checks passed");
    Ok(())
}
