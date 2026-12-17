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
use game::roster::loadout_catalog::{
    install_kits, weapon_label, NamedArmed, NamedLoadout, SeatLoadouts, SideCatalog,
};
use game::roster::FactionRoster;
use std::path::Path;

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
    // The mission's team order decides which side is team 0 (the class mix
    // each roster is built from is the mission team's), so the rosters take
    // the mission's factions in its order, whatever order they were typed.
    let armies = match pick.mission.teams.as_slice() {
        [a, b] if [&a.faction, &b.faction].iter().all(|f| armies.contains(f)) => {
            [a.faction.clone(), b.faction.clone()]
        }
        _ => armies,
    };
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
        let kit = NamedLoadout {
            name: "Report Kit".into(),
            primary: NamedArmed {
                weapon: primary.clone(),
                attachments: [
                    "3x Holoscope",
                    "Flash Hider",
                    "Vertical Grip",
                    "Padded Stock",
                    "Power Cell +20",
                ]
                .map(String::from)
                .to_vec(),
            },
            secondary: pick_role(core::loadout::WeaponRole::Secondary, None).map(|w| NamedArmed {
                weapon: w,
                attachments: vec!["Reflex Sight".into()],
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
        let mut kits = install_kits(&mut sim, r, &names, team as u8, &seats, &mut visuals);
        let added: Vec<(u8, usize)> = kits.iter().map(|k| (k.slot, k.class)).collect();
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
        check(w.zoom_max == 3.0, format!("zoom 3x (got {})", w.zoom_max));
        let ads = core::ads::AdsClass::zoom_of(w);
        check(ads == 3.0, format!("aimed zoom 3x in first person (got {ads})"));
        check(
            stock_w.rounds_per_clip == 0 || w.rounds_per_clip == stock_w.rounds_per_clip + 20,
            format!("clip {} -> {}", stock_w.rounds_per_clip, w.rounds_per_clip),
        );
        check(w.flash.is_none(), "flash hider: no muzzle flash".into());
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

        // Mid-round rebuild (the in-battle loadout screen): another primary
        // with a bigger magazine replaces the kit's class.
        let Some(mut kit) = kits.pop() else {
            continue;
        };
        let other = kit
            .cat
            .catalog
            .weapons
            .iter()
            .position(|d| d.role == core::loadout::WeaponRole::Primary && d.name != primary);
        let Some(other) = other else {
            println!("  (one primary only: no rebuild check)");
            continue;
        };
        let other_name = kit.cat.catalog.weapons[other].name.clone();
        let other_stock = sim
            .weapon_classes
            .iter()
            .find(|s| s.name == other_name)
            .cloned()
            .unwrap_or_default();
        let mag = kit
            .cat
            .catalog
            .attachments
            .iter()
            .position(|a| a.slot == core::loadout::AttachSlot::Magazine);
        let clipped = other_stock.rounds_per_clip > 0 && mag.is_some();
        let mut edited = kit.loadout.clone();
        edited.name = "Rebuilt Kit".into();
        edited.primary = core::loadout::Armed {
            weapon: other as u16,
            attachments: mag.filter(|_| clipped).map(|m| m as u16).into_iter().collect(),
        };
        let (old, classes, weapons) = (kit.class, sim.classes[team].len(), sim.weapon_classes.len());
        let rebuilt = kit.rebuild(&mut sim, edited.clone());
        let Some((ni, visual)) = rebuilt else {
            check(false, "rebuild returned a new class".into());
            continue;
        };
        visuals.resize(ni, kit.base_visual.clone());
        visuals.push(visual);
        check(
            ni == classes && sim.classes[team].len() == classes + 1,
            format!("rebuild added class {ni} (table {classes} -> {})", sim.classes[team].len()),
        );
        check(
            sim.weapon_classes.len() > weapons,
            format!("rebuild added a weapon clone ({weapons} -> {})", sim.weapon_classes.len()),
        );
        check(
            sim.spawn_class_indices(0, team as u8) == vec![ni] && kit.class == ni,
            format!("old class {old} retired; slot 0 sees only {:?}", sim.spawn_class_indices(0, team as u8)),
        );
        check(
            sim.spawn_class_indices(1, team as u8) == (0..stock).collect::<Vec<_>>(),
            "slot 1 still sees the stock classes".into(),
        );
        let nw = &sim.weapon_classes[sim.classes[team][ni].weapon_class];
        check(
            nw.name.starts_with(&other_name) && nw.name != primary,
            format!("new primary {} (picked {other_name})", nw.name),
        );
        if clipped {
            check(
                nw.rounds_per_clip == other_stock.rounds_per_clip + 20,
                format!("clip {} -> {}", other_stock.rounds_per_clip, nw.rounds_per_clip),
            );
        }
        check(
            sim.ai_class_weights(team as u8)[ni] == 0.0 && sim.ai_class_weights(team as u8)[old] == 0.0,
            "bots draw neither the new class nor the retired one".into(),
        );
        check(
            visuals.len() == sim.classes[team].len(),
            "one visual per class after the rebuild".into(),
        );
        check(
            kit.rebuild(&mut sim, edited).is_none(),
            "the same loadout again changes nothing".into(),
        );
    }
    println!();
    if failed > 0 {
        bail!("{failed} checks failed");
    }
    println!("all checks passed");
    Ok(())
}
