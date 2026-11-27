#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app_state;
mod backup;
mod catalog;
mod extractor;
mod save_continue;
mod save_profile;
mod textures;
mod theme;
mod ui_modals;
mod ui_tabs;

use crate::app_state::TrainerApp;
use crate::backup::{
    restore_continue_backup, restore_profile_backup, save_continue_verified, save_profile_verified,
    SavePaths,
};
use crate::catalog::{Catalog, ProfileJsonSnapshot};
use crate::extractor::{discover_mods_dir, extract_mod_assets};
use crate::save_continue::ContinueSave;
use crate::save_profile::{HsProfile, ShipScoreEntry, TopScoreData};
use crate::textures::load_window_icon;
use eframe::egui;
use std::env;
use std::fs;
use std::path::Path;

#[cfg(windows)]
fn attach_parent_console_if_any() {
    #[link(name = "kernel32")]
    extern "system" {
        fn AttachConsole(dwProcessId: u32) -> i32;
    }
    const ATTACH_PARENT_PROCESS: u32 = 0xFFFF_FFFF;
    unsafe {
        let _ = AttachConsole(ATTACH_PARENT_PROCESS);
    }
}

/// Choose a slightly-wider-than-16:9 (~1.86:1) initial window size adapted to the primary display:
/// - On 1440p displays: ~2140x1150 (slightly larger than 1080p)
/// - On 1080p displays: ~1748x940  (slightly larger than 900p)
/// Returns `(inner_size, optional_centered_pos)` in logical points.
fn compute_initial_window_geometry() -> ([f32; 2], Option<[f32; 2]>) {
    #[cfg(windows)]
    let (screen_w, screen_h) = {
        #[link(name = "user32")]
        extern "system" {
            fn GetSystemMetrics(nIndex: i32) -> i32;
        }
        const SM_CXSCREEN: i32 = 0;
        const SM_CYSCREEN: i32 = 1;
        let sw = unsafe { GetSystemMetrics(SM_CXSCREEN) };
        let sh = unsafe { GetSystemMetrics(SM_CYSCREEN) };
        if sw > 0 && sh > 0 {
            (sw as f32, sh as f32)
        } else {
            (1920.0, 1080.0)
        }
    };
    #[cfg(not(windows))]
    let (screen_w, screen_h) = (1920.0_f32, 1080.0_f32);

    const ASPECT: f32 = 1.86; // Slightly wider than 16:9 (1.778)
    let (w, h) = if screen_h >= 1360.0 {
        // 1440p / 4K display: slightly larger than 1080p (~2140x1150 on 1440p)
        let target_h = (screen_h * 0.80).clamp(1130.0, 1320.0);
        let target_w = (target_h * ASPECT).min(screen_w - 80.0);
        (target_w.round(), target_h.round())
    } else if screen_h >= 1000.0 {
        // 1080p display: slightly larger than 900p (~1748x940 on 1080p)
        let target_h = (screen_h * 0.87).clamp(930.0, 960.0);
        let target_w = (target_h * ASPECT).min(screen_w - 60.0);
        (target_w.round(), target_h.round())
    } else {
        // Smaller laptop displays
        let target_w = (screen_w - 40.0).max(1080.0);
        let target_h = (screen_h - 80.0).max(680.0);
        (target_w.round(), target_h.round())
    };

    let pos_x = ((screen_w - w) * 0.5).max(12.0).round();
    let pos_y = (((screen_h - 48.0) - h) * 0.5).max(12.0).round();
    ([w, h], Some([pos_x, pos_y]))
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let paths = SavePaths::discover();

    if let Some(pos) = args.iter().position(|a| a == "--extract-assets") {
        #[cfg(windows)]
        attach_parent_console_if_any();
        let explicit_dir = args.get(pos + 1).map(Path::new).map(|p| p.to_path_buf());
        let mods_dir = explicit_dir.or_else(|| discover_mods_dir(&paths.proj_root, None));
        let Some(mods_dir) = mods_dir else {
            eprintln!("Asset extraction error: Could not auto-detect an FTL: Multiverse mods/ directory. Pass one explicitly: FTLMultiverseTrainer --extract-assets <path-to-mods-dir>");
            std::process::exit(1);
        };
        match extract_mod_assets(&mods_dir, &paths.app_root) {
            Ok(msg) => {
                println!("{}", msg);
                std::process::exit(0);
            }
            Err(e) => {
                eprintln!("Asset extraction error: {}", e);
                std::process::exit(1);
            }
        }
    }

    if let Some(pos) = args.iter().position(|a| a == "--self-test") {
        #[cfg(windows)]
        attach_parent_console_if_any();
        let Some(scratch_arg) = args.get(pos + 1) else {
            eprintln!("Usage: FTLMultiverseTrainer --self-test <scratch_dir>");
            std::process::exit(1);
        };
        match run_self_test(&paths, Path::new(scratch_arg)) {
            Ok(report) => {
                println!("{}", report);
                std::process::exit(0);
            }
            Err(err) => {
                eprintln!("SELF-TEST FAILED: {}", err);
                std::process::exit(1);
            }
        }
    }

    let (init_size, init_pos) = compute_initial_window_geometry();
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("FTL: Multiverse — Save Editor & Trainer")
        .with_inner_size(init_size)
        .with_min_inner_size([1080.0, 680.0]);

    if let Some(pos) = init_pos {
        viewport = viewport.with_position(pos);
    }

    if let Some(icon) = load_window_icon(&paths.app_root) {
        viewport = viewport.with_icon(icon);
    }

    let native_options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    let run_res = eframe::run_native(
        "FTL: Multiverse — Save Editor & Trainer",
        native_options,
        Box::new(move |cc| {
            let app = TrainerApp::new(cc, paths).map_err(|e| -> Box<dyn std::error::Error + Send + Sync> {
                e.into()
            })?;
            Ok(Box::new(app))
        }),
    );

    if let Err(e) = run_res {
        eprintln!("Failed to launch native GUI: {}", e);
        std::process::exit(1);
    }
}

fn run_self_test(paths: &SavePaths, scratch_dir: &Path) -> Result<String, String> {
    let mut lines = Vec::new();
    fs::create_dir_all(scratch_dir).map_err(|e| e.to_string())?;

    // 1. Catalog & Assets Verification
    let catalog = Catalog::load(&paths.app_root)?;
    lines.push(format!(
        "[1] Catalog Loaded: pages={} cruisers={} variants={} quests={} ach_sections={}",
        catalog.data.pages.len(),
        catalog.all_ships.len(),
        catalog.total_variants_count,
        catalog.quest_catalog.len(),
        catalog.data.achievement_sections.len()
    ));
    if catalog.data.pages.len() != 18 || catalog.total_variants_count < 340 {
        return Err("Unexpected catalog counts".to_string());
    }

    // 2. Copy Reference Saves into Scratch (NEVER touching live saves)
    let ref_prof_src = paths.reference_save_dir.join("hs_mv_prof.sav");
    let ref_cont_src = paths.reference_save_dir.join("hs_mv_continue.sav");
    let orig_prof_bytes = fs::read(&ref_prof_src).map_err(|e| e.to_string())?;
    let orig_cont_bytes = fs::read(&ref_cont_src).map_err(|e| e.to_string())?;

    let scratch_prof = scratch_dir.join("hs_mv_prof.sav");
    let scratch_cont = scratch_dir.join("hs_mv_continue.sav");
    fs::write(&scratch_prof, &orig_prof_bytes).map_err(|e| e.to_string())?;
    fs::write(&scratch_cont, &orig_cont_bytes).map_err(|e| e.to_string())?;

    // 3. Profile Unedited Roundtrip
    let mut prof = HsProfile::load(&scratch_prof).map_err(|e| e.to_string())?;
    if !prof.tail_parsed || prof.crew_records.len() != 5 || prof.vanilla_layout_b_unlocks.len() != 12 {
        return Err("Profile tail did not parse as expected".to_string());
    }
    save_profile_verified(&scratch_prof, &prof).map_err(|e| e.to_string())?;
    let rt_prof_bytes = fs::read(&scratch_prof).map_err(|e| e.to_string())?;
    if rt_prof_bytes != orig_prof_bytes {
        return Err(format!(
            "Profile unedited roundtrip mismatch ({} vs {} bytes)",
            rt_prof_bytes.len(),
            orig_prof_bytes.len()
        ));
    }
    lines.push(format!(
        "[2] Profile Unedited Roundtrip: ByteExact=true ({} bytes)",
        rt_prof_bytes.len()
    ));

    // 4. Profile Edit + JSON Snapshot Roundtrip + Backup Restore
    prof.unlocked_ships.push("PLAYER_SHIP_CURA".to_string());
    prof.stats.total_victories = 19;
    prof.stats.total_scrap_collected = 123_456;
    prof.crew_records[0].name = "Tully".to_string();
    prof.crew_records[0].race = "human".to_string();
    prof.crew_records[0].value = 88;
    let sc = TopScoreData {
        ship_name: "C.U.R.A. Alpha".to_string(),
        ship_blueprint: "PLAYER_SHIP_CURA".to_string(),
        score: 9100,
        sector: 8,
        victory: 1,
        difficulty: 2,
        adv_edition: 1,
    };
    prof.top_scores.push(sc.clone());
    prof.ship_scores.push(ShipScoreEntry {
        ship_id: "PLAYER_SHIP_CURA".to_string(),
        scores: vec![sc],
    });
    save_profile_verified(&scratch_prof, &prof).map_err(|e| e.to_string())?;

    let reloaded_prof = HsProfile::load(&scratch_prof).map_err(|e| e.to_string())?;
    if reloaded_prof.stats.total_victories != 19
        || reloaded_prof.top_scores.first().map(|s| s.score) != Some(9100)
        || reloaded_prof
            .ship_scores
            .first()
            .and_then(|e| e.scores.first())
            .map(|s| (s.score, s.sector))
            != Some((9100, 8))
    {
        return Err("Edited profile fields failed to persist".to_string());
    }

    let snap = ProfileJsonSnapshot::from_profile(&reloaded_prof);
    let snap_json = serde_json::to_string_pretty(&snap).map_err(|e| e.to_string())?;
    let snap_back: ProfileJsonSnapshot =
        serde_json::from_str(&snap_json).map_err(|e| e.to_string())?;
    let mut fresh = HsProfile::default();
    snap_back.apply_to_profile(&mut fresh, true);
    if !fresh.unlocked_ships.contains(&"PLAYER_SHIP_CURA".to_string())
        || fresh.stats.total_victories != 19
    {
        return Err("JSON Snapshot export/import failed".to_string());
    }

    let prof_baks = crate::backup::list_profile_backups(&scratch_prof);
    let oldest_prof_bak = prof_baks.last().ok_or("Missing profile backup")?;
    restore_profile_backup(&scratch_prof, &oldest_prof_bak.full_path).map_err(|e| e.to_string())?;
    if fs::read(&scratch_prof).map_err(|e| e.to_string())? != orig_prof_bytes {
        return Err("Profile backup restore did not match original bytes".to_string());
    }
    lines.push("[3] Profile Edits, JSON Snapshot & Backup Restore: OK".to_string());

    // 5. ContinueSave Unedited Roundtrip + Edits + Restore
    let mut cs = ContinueSave::load(&scratch_cont).map_err(|e| e.to_string())?;
    save_continue_verified(&scratch_cont, &cs).map_err(|e| e.to_string())?;
    let rt_cont_bytes = fs::read(&scratch_cont).map_err(|e| e.to_string())?;
    if rt_cont_bytes != orig_cont_bytes {
        return Err(format!(
            "Continue unedited roundtrip mismatch ({} vs {} bytes)",
            rt_cont_bytes.len(),
            orig_cont_bytes.len()
        ));
    }
    lines.push(format!(
        "[4] Continue Unedited Roundtrip: ByteExact=true ({} bytes, crew={}, reactor={})",
        rt_cont_bytes.len(),
        cs.crew.len(),
        cs.reserve_power_capacity
    ));

    cs.set_ship_name_synced("MV Rust Cruiser".to_string());
    cs.scrap_amt = 777;
    cs.reserve_power_capacity = 25;
    for cm in &mut cs.crew {
        cm.set_health_synced(125);
        cm.max_all_skills();
    }
    save_continue_verified(&scratch_cont, &cs).map_err(|e| e.to_string())?;
    let reloaded_cs = ContinueSave::load(&scratch_cont).map_err(|e| e.to_string())?;
    if reloaded_cs.scrap_amt != 777
        || reloaded_cs.reserve_power_capacity != 25
        || reloaded_cs.crew[0].hs_health_curr != 125_000
        || reloaded_cs.crew[0].mastery_bools.iter().filter(|&&b| b == 1).count() != 12
    {
        return Err("Edited ContinueSave fields failed to persist".to_string());
    }

    let cont_baks = crate::backup::list_continue_backups(&scratch_cont);
    let oldest_cont_bak = cont_baks.last().ok_or("Missing continue backup")?;
    restore_continue_backup(&scratch_cont, &oldest_cont_bak.full_path)
        .map_err(|e| e.to_string())?;
    if fs::read(&scratch_cont).map_err(|e| e.to_string())? != orig_cont_bytes {
        return Err("Continue backup restore did not match original bytes".to_string());
    }
    lines.push("[5] Continue Edits & Backup Restore: OK".to_string());

    // 6. Read-only parse verification on Documents saves if present
    let doc_prof = paths.documents_save_dir.join("hs_mv_prof.sav");
    let doc_cont = paths.documents_save_dir.join("hs_mv_continue.sav");
    if doc_prof.exists() {
        let dp = HsProfile::load(&doc_prof).map_err(|e| e.to_string())?;
        let dp_rt = dp.serialize();
        let dp_orig = fs::read(&doc_prof).map_err(|e| e.to_string())?;
        if dp_rt != dp_orig {
            return Err("Documents hs_mv_prof.sav in-memory roundtrip differed".to_string());
        }
        lines.push(format!(
            "[6] Documents hs_mv_prof.sav Read-Only In-Memory Roundtrip: ByteExact=true ({} bytes)",
            dp_orig.len()
        ));
    }
    if doc_cont.exists() {
        let dc = ContinueSave::load(&doc_cont).map_err(|e| e.to_string())?;
        let dc_rt = dc.serialize();
        let dc_orig = fs::read(&doc_cont).map_err(|e| e.to_string())?;
        if dc_rt != dc_orig {
            return Err("Documents hs_mv_continue.sav in-memory roundtrip differed".to_string());
        }
        lines.push(format!(
            "[7] Documents hs_mv_continue.sav Read-Only In-Memory Roundtrip: ByteExact=true ({} bytes, crew={})",
            dc_orig.len(),
            dc.crew.len()
        ));
    }

    lines.push("ALL NATIVE RUST SELF-TESTS PASSED!".to_string());
    Ok(lines.join("\n"))
}
