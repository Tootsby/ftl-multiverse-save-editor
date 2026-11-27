use crate::catalog::{
    AchievementItem, AchievementSection, HangarPage, QuestEventInfo, ShipDef, ShipVariant,
    ShipsDataFile, UnlockRule, VictoryReq,
};
use image::{GenericImageView, ImageBuffer, Rgba};
use regex::Regex;
use std::collections::HashMap;
use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};
use zip::ZipArchive;

#[derive(Debug, Clone)]
pub struct ModArchives {
    pub mods_dir: PathBuf,
    pub mv_data: PathBuf,
    pub mv_assets: PathBuf,
    pub trc: Option<PathBuf>,
}

/// Normalize a user-chosen path: accepts either an FTL root folder containing `mods/`
/// or the `mods/` directory itself.
pub fn resolve_mods_subdir(path: &Path) -> PathBuf {
    let sub = path.join("mods");
    if sub.is_dir() {
        sub
    } else {
        path.to_path_buf()
    }
}

/// Flexibly locate Multiverse Data, Multiverse Assets, and optional TRC archives
/// (`.zip` or `.ftl`) inside a mods folder.
pub fn find_multiverse_archives(dir: &Path) -> Result<ModArchives, String> {
    let mods_dir = resolve_mods_subdir(dir);
    if !mods_dir.is_dir() {
        return Err(format!(
            "Mods folder does not exist: {}",
            mods_dir.display()
        ));
    }

    let mut entries: Vec<PathBuf> = fs::read_dir(&mods_dir)
        .map_err(|e| format!("Failed reading {}: {}", mods_dir.display(), e))?
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.is_file()
                && p.extension()
                    .and_then(|s| s.to_str())
                    .map(|ext| matches!(ext.to_ascii_lowercase().as_str(), "zip" | "ftl"))
                    .unwrap_or(false)
        })
        .collect();
    entries.sort();

    let mut mv_data: Option<PathBuf> = None;
    let mut mv_assets: Option<PathBuf> = None;
    let mut trc: Option<PathBuf> = None;

    for p in entries {
        let name = p
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();

        // Skip companion addons, gib packs, and readme archives (e.g. "MV TRC GenGibs v1.4.3.zip")
        if name.contains("gengibs")
            || name.contains("gibs")
            || name.contains("read me")
            || name.contains("readme")
            || name.contains("addon")
        {
            continue;
        }

        // Check Assets BEFORE Data because the official archive is named
        // "Multiverse 5.5 - Assets (Patch above Data).zip" (contains both "assets" and "data"!).
        if name.contains("multiverse") && name.contains("asset") {
            mv_assets = Some(p);
        } else if name.contains("multiverse") && name.contains("data") {
            mv_data = Some(p);
        } else if name.contains("trc") || name.contains("renegade") {
            trc = Some(p);
        }
    }

    match (mv_data, mv_assets) {
        (Some(d), Some(a)) => Ok(ModArchives {
            mods_dir,
            mv_data: d,
            mv_assets: a,
            trc,
        }),
        _ => Err(format!(
            "Could not find Multiverse Data & Assets (.zip/.ftl) archives in {}",
            mods_dir.display()
        )),
    }
}

/// Auto-detect an FTL: Multiverse `mods/` directory across saved settings and common Windows
/// Steam/GOG/Epic/Slipstream installation paths.
pub fn discover_mods_dir(_proj_root: &Path, saved_mods_dir: Option<&Path>) -> Option<PathBuf> {
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Some(saved) = saved_mods_dir {
        candidates.push(saved.to_path_buf());
    }

    // Standard Windows FTL installation paths across common drive letters
    for drive in ["C:", "D:", "E:", "F:", "G:"] {
        let root = PathBuf::from(format!("{}\\", drive));
        candidates.push(root.join(r"Program Files (x86)\Steam\steamapps\common\FTL Faster Than Light\mods"));
        candidates.push(root.join(r"Program Files\Steam\steamapps\common\FTL Faster Than Light\mods"));
        candidates.push(root.join(r"SteamLibrary\steamapps\common\FTL Faster Than Light\mods"));
        candidates.push(root.join(r"Steam\steamapps\common\FTL Faster Than Light\mods"));
        candidates.push(root.join(r"Program Files (x86)\GOG Galaxy\Games\FTL Advanced Edition\mods"));
        candidates.push(root.join(r"GOG Games\FTL Advanced Edition\mods"));
        candidates.push(root.join(r"Program Files\Epic Games\FTLFasterThanLight\mods"));
        candidates.push(root.join(r"Games\FTL Faster Than Light\mods"));
    }

    for cand in candidates {
        if let Ok(found) = find_multiverse_archives(&cand) {
            return Some(found.mods_dir);
        }
    }
    None
}

pub fn extract_mod_assets(mods_dir: &Path, out_app_dir: &Path) -> Result<String, String> {
    let archives = find_multiverse_archives(mods_dir)?;

    let assets_dir = out_app_dir.join("assets");
    for sub in ["ui", "miniships", "ships", "badges", "achievements", "traits"] {
        fs::create_dir_all(assets_dir.join(sub)).map_err(|e| e.to_string())?;
    }

    let mut mv_data_zip =
        ZipArchive::new(File::open(&archives.mv_data).map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())?;
    let mut trc_zip: Option<ZipArchive<File>> = match &archives.trc {
        Some(p) => Some(
            ZipArchive::new(File::open(p).map_err(|e| e.to_string())?)
                .map_err(|e| e.to_string())?,
        ),
        None => None,
    };
    let mut mv_asset_zip =
        ZipArchive::new(File::open(&archives.mv_assets).map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())?;

    // Build case-insensitive index -> (source: 0=mv_asset, 1=trc, entry_index, orig_filename)
    let mut entry_map: HashMap<String, (u8, usize, String)> = HashMap::new();
    for idx in 0..mv_asset_zip.len() {
        if let Ok(f) = mv_asset_zip.by_index(idx) {
            let full = f.name().to_string();
            let short = full.rsplit('/').next().unwrap_or(&full).to_string();
            entry_map.insert(full.to_ascii_lowercase(), (0, idx, short));
        }
    }
    if let Some(ref mut tz) = trc_zip {
        for idx in 0..tz.len() {
            if let Ok(f) = tz.by_index(idx) {
                let full = f.name().to_string();
                let short = full.rsplit('/').next().unwrap_or(&full).to_string();
                entry_map.insert(full.to_ascii_lowercase(), (1, idx, short));
            }
        }
    }

    let ui_files = [
        "img/customizeui/custom_background_people.png",
        "img/customizeui/button_ship_arrow_on.png",
    ];
    for f in ui_files {
        let fname = f.rsplit('/').next().unwrap_or(f);
        extract_entry_from_map(
            &entry_map,
            &mut mv_asset_zip,
            &mut trc_zip,
            f,
            &assets_dir.join("ui").join(fname),
        )?;
    }

    let badge_keys: Vec<(String, String)> = entry_map
        .iter()
        .filter(|(k, _)| {
            k.starts_with("img/achievements/s_")
                || *k == "img/achievements/ach_locked.png"
                || *k == "img/achievements/popup_box.png"
        })
        .map(|(k, (_, _, short))| (k.clone(), short.clone()))
        .collect();
    for (k, orig_name) in badge_keys {
        if !orig_name.is_empty() {
            extract_entry_from_map(
                &entry_map,
                &mut mv_asset_zip,
                &mut trc_zip,
                &k,
                &assets_dir.join("badges").join(orig_name),
            )?;
        }
    }

    let tb_xml = format!(
        "{}\n{}",
        read_zip_text(&mut mv_data_zip, "data/text_blueprints.xml.append"),
        trc_zip
            .as_mut()
            .map(|tz| read_zip_text(tz, "data/text_blueprints.xml.append"))
            .unwrap_or_default()
    );
    let re_text = Regex::new(r#"(?s)<text\s+name="([^"]+)"[^>]*>(.*?)</text>"#).unwrap();
    let mut text_dict: HashMap<String, String> = HashMap::new();
    for cap in re_text.captures_iter(&tb_xml) {
        text_dict.insert(cap[1].to_string(), clean_xml_text(&cap[2]));
    }

    let bp_xml = format!(
        "{}\n{}",
        read_zip_text(&mut mv_data_zip, "data/blueprints.xml.append"),
        trc_zip
            .as_mut()
            .map(|tz| read_zip_text(tz, "data/blueprints.xml.append"))
            .unwrap_or_default()
    );
    let re_bp =
        Regex::new(r#"(?s)<shipBlueprint\s+name="([^"]+)"([^>]*)>(.*?)</shipBlueprint>"#).unwrap();
    let re_health = Regex::new(r#"<health\s+([^>]+)>"#).unwrap();
    let re_power = Regex::new(r#"<maxPower\s+([^>]+)>"#).unwrap();
    let re_wlist = Regex::new(r#"<weaponList\s+([^>]+)>"#).unwrap();
    let re_dlist = Regex::new(r#"<droneList\s+([^>]+)>"#).unwrap();
    let re_syslist = Regex::new(r"(?s)<systemList>(.*?)</systemList>").unwrap();
    let re_sysitem = Regex::new(r#"<([a-zA-Z0-9_]+)\s+([^>]+)>"#).unwrap();
    let re_crewcnt = Regex::new(r#"<crewCount\s+([^>]+)>"#).unwrap();

    struct RawBlueprint {
        img: String,
        miniship: String,
        ship_class: String,
        name: String,
        desc: String,
        unlock: String,
        hull: String,
        power: String,
        weapon_slots: String,
        drone_slots: String,
        missiles: String,
        drone_parts: String,
        systems: Vec<String>,
        crew: Vec<String>,
    }

    let mut bp_map: HashMap<String, RawBlueprint> = HashMap::new();
    for cap in re_bp.captures_iter(&bp_xml) {
        let bp_name = cap[1].to_string();
        let attrs = &cap[2];
        let body = &cap[3];

        let img = get_attr(attrs, "img");
        let ship_class = get_tag(body, "class", &text_dict);
        let name = get_tag(body, "name", &text_dict);
        let desc = get_tag(body, "desc", &text_dict);
        let mut unlock = get_tag(body, "unlock", &text_dict);
        if unlock.is_empty() {
            if let Some(u) = text_dict.get(&format!("ship_{}_unlock", bp_name)) {
                unlock = u.clone();
            }
        }
        if bp_name == "PLAYER_SHIP_MVKESTREL" && unlock.is_empty() {
            unlock = "Unlocked by default at the start of Multiverse.".to_string();
        }

        let hull = re_health
            .captures(body)
            .map(|c| get_attr(&c[1], "amount"))
            .unwrap_or_default();
        let power = re_power
            .captures(body)
            .map(|c| get_attr(&c[1], "amount"))
            .unwrap_or_default();
        let weapon_slots = get_tag(body, "weaponSlots", &text_dict);
        let drone_slots = get_tag(body, "droneSlots", &text_dict);
        let missiles = re_wlist
            .captures(body)
            .map(|c| get_attr(&c[1], "missiles"))
            .unwrap_or_default();
        let drone_parts = re_dlist
            .captures(body)
            .map(|c| get_attr(&c[1], "drones"))
            .unwrap_or_default();

        let mut systems = Vec::new();
        if let Some(sc) = re_syslist.captures(body) {
            for sm in re_sysitem.captures_iter(&sc[1]) {
                let s_attrs = &sm[2];
                if get_attr(s_attrs, "start") == "true" {
                    systems.push(format!("{} (Lv.{})", &sm[1], get_attr(s_attrs, "power")));
                }
            }
        }

        let mut crew = Vec::new();
        for cm in re_crewcnt.captures_iter(body) {
            crew.push(format!(
                "{}x {}",
                get_attr(&cm[1], "amount"),
                get_attr(&cm[1], "class")
            ));
        }

        let mut miniship = String::new();
        if !img.is_empty() {
            let ms_key = format!("img/customizeui/miniship_{}.png", img.to_ascii_lowercase());
            let ms_file = format!("miniship_{}.png", img);
            let ms_dest = assets_dir.join("miniships").join(&ms_file);
            if extract_entry_from_map(&entry_map, &mut mv_asset_zip, &mut trc_zip, &ms_key, &ms_dest)? {
                miniship = ms_file;
                extract_trait_badges(&ms_dest, &assets_dir.join("traits"), &img);
            }
            let base_key = format!("img/ship/{}_base.png", img.to_ascii_lowercase());
            extract_entry_from_map(
                &entry_map,
                &mut mv_asset_zip,
                &mut trc_zip,
                &base_key,
                &assets_dir.join("ships").join(format!("{}_base.png", img)),
            )?;
        }

        bp_map.insert(
            bp_name,
            RawBlueprint {
                img,
                miniship,
                ship_class,
                name,
                desc,
                unlock,
                hull: if hull.is_empty() { "30".into() } else { hull },
                power: if power.is_empty() { "8".into() } else { power },
                weapon_slots: if weapon_slots.is_empty() {
                    "4".into()
                } else {
                    weapon_slots
                },
                drone_slots: if drone_slots.is_empty() {
                    "2".into()
                } else {
                    drone_slots
                },
                missiles: if missiles.is_empty() {
                    "0".into()
                } else {
                    missiles
                },
                drone_parts: if drone_parts.is_empty() {
                    "0".into()
                } else {
                    drone_parts
                },
                systems,
                crew,
            },
        );
    }

    let hs_xml = read_zip_text(&mut mv_data_zip, "data/hyperspace.xml");
    let trc_hs_xml = trc_zip
        .as_mut()
        .map(|tz| read_zip_text(tz, "data/hyperspace.xml.append"))
        .unwrap_or_default();
    let re_comments = Regex::new(r"(?s)<!--.*?-->").unwrap();
    let re_ship_inner = Regex::new(r"<ship>([^<]+)</ship>").unwrap();
    let no_comments = re_comments
        .replace_all(&format!("{}\n{}", hs_xml, trc_hs_xml), "")
        .into_owned();
    let combined_hs_safe = re_ship_inner
        .replace_all(&no_comments, "<reqShip>$1</reqShip>")
        .into_owned();

    // Scan event XMLs for questline narratives + Judge Boon metaVariables
    let mut event_unlock_map: HashMap<String, QuestEventInfo> = HashMap::new();
    let mut ach_to_boon_var: HashMap<String, String> = HashMap::new();
    let re_boon_ach = Regex::new(r"<achievement[^>]*>(ACH_BOON_[^<]+)</achievement>").unwrap();
    let re_metavar = Regex::new(r#"<metaVariable\s+name="([^"]+)""#).unwrap();
    let re_unlock_ship = Regex::new(r"<unlockCustomShip[^>]*>([^<]+)</unlockCustomShip>").unwrap();
    let re_ev_name = Regex::new(r#"<event\s+name="([^"]+)""#).unwrap();
    let re_plain_text = Regex::new(r"(?s)<text(?:\s+[^>]*)?>([^<]+)</text>").unwrap();
    let re_any_ach = Regex::new(r"<achievement[^>]*>([^<]+)</achievement>").unwrap();

    let mut archives_to_scan: Vec<&mut ZipArchive<File>> = vec![&mut mv_data_zip];
    if let Some(ref mut tz) = trc_zip {
        archives_to_scan.push(tz);
    }
    for archive in archives_to_scan {
        for idx in 0..archive.len() {
            let (full_name, short_name, xml_content) = {
                let Ok(mut entry) = archive.by_index(idx) else {
                    continue;
                };
                let full = entry.name().to_string();
                if !full.to_ascii_lowercase().starts_with("data/") || !full.contains(".xml") {
                    continue;
                }
                let short = full.rsplit('/').next().unwrap_or(&full).to_string();
                let mut s = String::new();
                let _ = entry.read_to_string(&mut s);
                (full, short, s)
            };
            let _ = full_name;

            for bm in re_boon_ach.captures_iter(&xml_content) {
                let m0 = bm.get(0).unwrap();
                let boon_id = bm[1].trim().to_string();
                if ach_to_boon_var.contains_key(&boon_id) {
                    continue;
                }
                let ev_start = xml_content[..m0.start()].rfind("<event");
                let ev_end = xml_content[m0.start()..]
                    .find("</event>")
                    .map(|o| m0.start() + o);
                let b_win = match (ev_start, ev_end) {
                    (Some(st), Some(en)) if en > m0.start() && (en - st) < 1600 => {
                        &xml_content[st..en]
                    }
                    _ => {
                        let st = slice_char_floor(&xml_content, m0.start().saturating_sub(350));
                        let en = slice_char_ceil(
                            &xml_content,
                            (st + 700).min(xml_content.len()),
                        );
                        &xml_content[st..en]
                    }
                };
                for mv in re_metavar.captures_iter(b_win) {
                    let cand = mv[1].trim();
                    if cand.to_ascii_lowercase().contains("boon") {
                        ach_to_boon_var.insert(boon_id, cand.to_string());
                        break;
                    }
                }
            }

            for um in re_unlock_ship.captures_iter(&xml_content) {
                let m0 = um.get(0).unwrap();
                let ship_id = um[1].trim().to_string();
                if event_unlock_map.contains_key(&ship_id) {
                    continue;
                }
                let before = &xml_content[..m0.start()];
                let last_ev = re_ev_name.captures_iter(before).last();
                let (ev_name, start_idx) = if let Some(c) = last_ev {
                    (c[1].to_string(), c.get(0).unwrap().start())
                } else {
                    (
                        "QUEST_EVENT".to_string(),
                        slice_char_floor(&xml_content, m0.start().saturating_sub(900)),
                    )
                };
                let end_idx = slice_char_ceil(
                    &xml_content,
                    (m0.start() + 900).min(xml_content.len()),
                );
                let window = &xml_content[start_idx..end_idx];

                let mut best_narrative = String::new();
                for tm in re_plain_text.captures_iter(window) {
                    let cand = clean_xml_text(&tm[1]);
                    if cand.len() > 20 && !cand.starts_with("Continue") {
                        best_narrative = cand;
                    }
                }

                let mut achs = Vec::new();
                for am in re_any_ach.captures_iter(window) {
                    let aid = am[1].trim().to_string();
                    if !aid.is_empty() && !achs.contains(&aid) {
                        achs.push(aid);
                    }
                }
                let mut vars = Vec::new();
                for vm in re_metavar.captures_iter(window) {
                    let vn = vm[1].trim().to_string();
                    if !vn.is_empty() && !vars.contains(&vn) {
                        vars.push(vn);
                    }
                }

                event_unlock_map.insert(
                    ship_id,
                    QuestEventInfo {
                        event_name: ev_name,
                        source_file: short_name.clone(),
                        narrative: best_narrative,
                        achievements: achs,
                        meta_variables: vars,
                    },
                );
            }
        }
    }

    let re_cship = Regex::new(
        r#"(?s)<(?:mod-append:)?customShip\s+name="([^"]+)">(.*?)</(?:mod-append:)?customShip>"#,
    )
    .unwrap();
    let mut crew_limits: HashMap<String, String> = HashMap::new();
    for cap in re_cship.captures_iter(&combined_hs_safe) {
        let cl = get_tag(&cap[2], "crewLimit", &text_dict);
        if !cl.is_empty() {
            crew_limits.insert(cap[1].to_string(), cl);
        }
    }

    struct ShipFlags {
        has_b: bool,
        has_c: bool,
        secret: bool,
        split_victory: bool,
        split_quest: bool,
    }
    let mut ship_meta: HashMap<String, ShipFlags> = HashMap::new();
    let mut variant_rules: HashMap<String, Vec<UnlockRule>> = HashMap::new();

    let re_ship_def = Regex::new(
        r#"(?s)<(?:mod-append:)?ship\s+name="([^"]+)"([^>]*?)(?:/>|>(.*?)</(?:mod-append:)?ship>)"#,
    )
    .unwrap();
    let re_unlock_blk = Regex::new(r#"(?s)<unlock\s+variant="([^"]+)"[^>]*>(.*?)</unlock>"#).unwrap();
    let re_req_ship = Regex::new(r"<reqShip>([^<]+)</reqShip>").unwrap();
    let re_victory = Regex::new(r#"<victory(?:\s+type="([^"]+)")?>([^<]+)</victory>"#).unwrap();

    for cap in re_ship_def.captures_iter(&combined_hs_safe) {
        let s_name = cap[1].to_string();
        if s_name == "PLAYER_SHIP_CUSTOM" {
            continue;
        }
        let s_attrs = &cap[2];
        let s_body = cap.get(3).map(|m| m.as_str()).unwrap_or("");
        ship_meta.insert(
            s_name.clone(),
            ShipFlags {
                has_b: get_attr(s_attrs, "b") == "true",
                has_c: get_attr(s_attrs, "c") == "true",
                secret: get_attr(s_attrs, "secret") == "true",
                split_victory: s_body.contains("<splitVictoryAchievement>true</splitVictoryAchievement>"),
                split_quest: s_body.contains("<splitUnlockQuestAchievement>true</splitUnlockQuestAchievement>"),
            },
        );

        for um in re_unlock_blk.captures_iter(s_body) {
            let v_let = um[1].to_ascii_lowercase();
            let u_body = &um[2];
            let target_var = match v_let.as_str() {
                "b" => format!("{}_2", s_name),
                "c" => format!("{}_3", s_name),
                _ => s_name.clone(),
            };
            let rule_type = get_tag(u_body, "type", &text_dict).parse::<i32>().unwrap_or(0);
            let ship_req = get_tag(u_body, "shipReq", &text_dict);
            let value = get_tag(u_body, "value", &text_dict).parse::<i32>().unwrap_or(0);
            let other_unlocks = re_req_ship
                .captures_iter(u_body)
                .map(|c| c[1].trim().to_string())
                .collect();
            let victories = re_victory
                .captures_iter(u_body)
                .map(|c| VictoryReq {
                    victory_type: c
                        .get(1)
                        .map(|m| m.as_str().trim().to_string())
                        .unwrap_or_else(|| "any".to_string()),
                    ship: c[2].trim().to_string(),
                })
                .collect();

            variant_rules
                .entry(target_var)
                .or_default()
                .push(UnlockRule {
                    rule_type,
                    ship_req,
                    value,
                    other_unlocks,
                    victories,
                });
        }
    }

    let re_order = Regex::new(r"(?s)<shipOrder>(.*?)</shipOrder>").unwrap();
    let re_trc_order = Regex::new(r#"(?s)<mod:findLike type="shipOrder">(.*?)</mod:findLike>"#).unwrap();
    let combined_order = format!(
        "{}\n{}",
        re_order
            .captures(&hs_xml)
            .and_then(|c| c.get(1))
            .map(|m| m.as_str())
            .unwrap_or(""),
        re_trc_order
            .captures(&trc_hs_xml)
            .and_then(|c| c.get(1))
            .map(|m| m.as_str())
            .unwrap_or("")
    );
    let re_slot =
        Regex::new(r"<(?:mod-append:)?ship>(.*?)</(?:mod-append:)?ship>|<(?:mod-append:)?empty\s*/>")
            .unwrap();
    let raw_slots: Vec<Option<String>> = re_slot
        .captures_iter(&combined_order)
        .map(|c| c.get(1).map(|m| m.as_str().trim().to_string()).filter(|s| !s.is_empty()))
        .collect();

    let page_titles = [
        "Page 1: Multiverse Cruisers",
        "Page 2: Union, Militia & Federation",
        "Page 3: Rebellion, Auto & Guild",
        "Page 4: Pirates, Tuco & Renegades",
        "Page 5: Engi Harmony & Separatists",
        "Page 6: Zoltan, Duskbringer & Monks",
        "Page 7: Mantis Hive, Free Mantis & Bishops",
        "Page 8: Rock, Outcast, Lost Sun & Crystal",
        "Page 9: Slug, Clan, Hektar & Sylvan",
        "Page 10: Orchid, Vampweed & Caretaker",
        "Page 11: Shell, Scientist, Mechanic & Morph",
        "Page 12: Eargen, Alkram, Tony & Coalition",
        "Page 13: Lanius, Augmented, Dynasty & Ghosts",
        "Page 14: Unique Crew Ships I",
        "Page 15: Unique Crew Ships II",
        "Page 16: Vanilla Cruisers",
        "Page 17: Secret & Special Cruisers",
        "Page 18: The Renegade Collection (TRC)",
    ];

    let build_variant = |v_code: &str, bp_id: &str| -> Option<ShipVariant> {
        let b = bp_map.get(bp_id)?;
        let sys_badge = if !b.img.is_empty()
            && assets_dir
                .join("traits")
                .join(format!("{}_sys.png", b.img))
                .exists()
        {
            format!("{}_sys.png", b.img)
        } else {
            String::new()
        };
        let crew_badge = if !b.img.is_empty()
            && assets_dir
                .join("traits")
                .join(format!("{}_crew.png", b.img))
                .exists()
        {
            format!("{}_crew.png", b.img)
        } else {
            String::new()
        };
        Some(ShipVariant {
            variant: v_code.to_string(),
            id: bp_id.to_string(),
            img: b.img.clone(),
            miniship: b.miniship.clone(),
            sys_badge,
            crew_badge,
            ship_class: b.ship_class.clone(),
            name: b.name.clone(),
            desc: b.desc.clone(),
            unlock: b.unlock.clone(),
            hull: b.hull.clone(),
            power: b.power.clone(),
            weapon_slots: b.weapon_slots.clone(),
            drone_slots: b.drone_slots.clone(),
            missiles: b.missiles.clone(),
            drone_parts: b.drone_parts.clone(),
            crew_limit: crew_limits
                .get(bp_id)
                .cloned()
                .unwrap_or_else(|| "8".to_string()),
            systems: b.systems.clone(),
            crew: b.crew.clone(),
            unlock_rules: variant_rules.get(bp_id).cloned().unwrap_or_default(),
            quest_event: event_unlock_map.get(bp_id).cloned(),
        })
    };

    let total_pages = (raw_slots.len() + 9) / 10;
    let mut pages = Vec::with_capacity(total_pages);
    for p in 0..total_pages {
        let title = page_titles
            .get(p)
            .map(|s| (*s).to_string())
            .unwrap_or_else(|| format!("Page {}", p + 1));
        let mut slots = Vec::with_capacity(10);
        for s in 0..10 {
            let idx = p * 10 + s;
            let slot_ship = raw_slots.get(idx).and_then(|opt| opt.as_ref()).and_then(|ship_id| {
                let flags = ship_meta.get(ship_id);
                let has_b = flags.map(|f| f.has_b).unwrap_or(false);
                let has_c = flags.map(|f| f.has_c).unwrap_or(false);
                let mut variants = Vec::new();
                if let Some(va) = build_variant("A", ship_id) {
                    variants.push(va);
                }
                if has_b {
                    if let Some(vb) = build_variant("B", &format!("{}_2", ship_id)) {
                        variants.push(vb);
                    }
                }
                if has_c {
                    if let Some(vc) = build_variant("C", &format!("{}_3", ship_id)) {
                        variants.push(vc);
                    }
                }
                if variants.is_empty() {
                    None
                } else {
                    Some(ShipDef {
                        id: ship_id.clone(),
                        has_b,
                        has_c,
                        secret: flags.map(|f| f.secret).unwrap_or(false),
                        split_victory: flags.map(|f| f.split_victory).unwrap_or(false),
                        split_quest: flags.map(|f| f.split_quest).unwrap_or(false),
                        variants,
                        page_index: p,
                        page_title: title.clone(),
                    })
                }
            });
            slots.push(slot_ship);
        }
        pages.push(HangarPage {
            page_index: p,
            title,
            slots,
        });
    }

    let mut achievement_sections = Vec::new();
    let re_achs_blk = Regex::new(r"(?s)<achievements>(.*?)</achievements>").unwrap();
    let re_sec = Regex::new(r#"(?s)<section\s+text="([^"]+)"([^>]*)>(.*?)</section>"#).unwrap();
    let re_ach_item =
        Regex::new(r#"(?s)<achievement\s+name="([^"]+)">(.*?)</achievement>"#).unwrap();
    let re_var_tag = Regex::new(r#"<variable\s+([^>]+)>"#).unwrap();

    if let Some(ab) = re_achs_blk.captures(&hs_xml) {
        for sc in re_sec.captures_iter(&ab[1]) {
            let sec_title = sc[1].to_string();
            let sec_body = &sc[3];
            let mut items = Vec::new();
            for am in re_ach_item.captures_iter(sec_body) {
                let ach_id = am[1].to_string();
                let ach_body = &am[2];
                let a_name = get_tag(ach_body, "name", &text_dict);
                let a_desc = get_tag(ach_body, "description", &text_dict);
                let a_icon = get_tag(ach_body, "icon", &text_dict);
                let mut a_var = re_var_tag
                    .captures(ach_body)
                    .map(|c| get_attr(&c[1], "name"))
                    .unwrap_or_default();
                if a_var.is_empty() {
                    if let Some(bv) = ach_to_boon_var.get(&ach_id) {
                        a_var = bv.clone();
                    }
                }
                if !a_icon.is_empty() {
                    let icon_key = format!("img/achievements/{}.png", a_icon.to_ascii_lowercase());
                    extract_entry_from_map(
                        &entry_map,
                        &mut mv_asset_zip,
                        &mut trc_zip,
                        &icon_key,
                        &assets_dir
                            .join("achievements")
                            .join(format!("{}.png", a_icon)),
                    )?;
                }
                items.push(AchievementItem {
                    id: ach_id,
                    name: a_name,
                    desc: a_desc,
                    icon: a_icon,
                    variable: a_var,
                    search_haystack: String::new(),
                });
            }
            achievement_sections.push(AchievementSection {
                title: sec_title,
                items,
            });
        }
    }

    let out_data = ShipsDataFile {
        pages,
        achievement_sections,
    };
    let json_str = serde_json::to_string_pretty(&out_data).map_err(|e| e.to_string())?;
    fs::write(out_app_dir.join("ships_data.json"), json_str).map_err(|e| e.to_string())?;

    Ok(format!(
        "Extracted mod assets and generated ships_data.json ({} pages)!",
        total_pages
    ))
}

fn extract_entry_from_map(
    entry_map: &HashMap<String, (u8, usize, String)>,
    mv_asset_zip: &mut ZipArchive<File>,
    trc_zip: &mut Option<ZipArchive<File>>,
    key_lower: &str,
    dest: &Path,
) -> Result<bool, String> {
    let Some(&(src, idx, _)) = entry_map.get(key_lower) else {
        return Ok(false);
    };
    if dest.exists() {
        return Ok(true);
    }
    let mut entry = if src == 0 {
        mv_asset_zip.by_index(idx).map_err(|e| e.to_string())?
    } else if let Some(tz) = trc_zip.as_mut() {
        tz.by_index(idx).map_err(|e| e.to_string())?
    } else {
        return Ok(false);
    };
    let mut bytes = Vec::new();
    entry.read_to_end(&mut bytes).map_err(|e| e.to_string())?;
    fs::write(dest, &bytes).map_err(|e| e.to_string())?;
    Ok(true)
}

fn extract_trait_badges(miniship_path: &Path, traits_dir: &Path, img_name: &str) {
    let sys_out = traits_dir.join(format!("{}_sys.png", img_name));
    let crew_out = traits_dir.join(format!("{}_crew.png", img_name));
    if sys_out.exists() && crew_out.exists() {
        return;
    }
    let Ok(dyn_img) = image::open(miniship_path) else {
        return;
    };
    let (bw_full, bh_full) = dyn_img.dimensions();
    let rgba = dyn_img.to_rgba8();

    let is_pill_bg = |p: &Rgba<u8>| p[3] > 200 && p[0] == 10 && p[1] == 22 && p[2] == 33;

    // 1. Top System/Trait Pill (Y = 9..30, starts at X = 10)
    if !sys_out.exists() && bh_full >= 31 && bw_full >= 20 {
        let mut flat_right = 0u32;
        for x in 10..bw_full {
            if is_pill_bg(rgba.get_pixel(x, 9)) && is_pill_bg(rgba.get_pixel(x, 30)) {
                flat_right = x;
            }
        }
        if flat_right > 14 {
            let pill_right = (bw_full - 1).min(flat_right + 4);
            let w = pill_right - 10 + 1;
            let h = 22u32;
            let mut top_img: ImageBuffer<Rgba<u8>, Vec<u8>> = ImageBuffer::new(w, h);
            for y in 0..h {
                let bevel = if y < 4 {
                    4 - y
                } else if y >= h - 4 {
                    y - (h - 5)
                } else {
                    0
                };
                for x in bevel..w.saturating_sub(bevel) {
                    top_img.put_pixel(x, y, *rgba.get_pixel(10 + x, 9 + y));
                }
            }
            let _ = top_img.save(&sys_out);
        }
    }

    // 2. Bottom-Left Crew/Hull Trait Badge (X = 10..40, Y = 81..111)
    if !crew_out.exists() && bh_full >= 112 && bw_full >= 41 {
        if is_pill_bg(rgba.get_pixel(20, 81)) && is_pill_bg(rgba.get_pixel(20, 111)) {
            let (bw, bh) = (31u32, 31u32);
            let mut bot_img: ImageBuffer<Rgba<u8>, Vec<u8>> = ImageBuffer::new(bw, bh);
            for y in 0..bh {
                let bevel = if y < 4 {
                    4 - y
                } else if y >= bh - 4 {
                    y - (bh - 5)
                } else {
                    0
                };
                for x in bevel..bw.saturating_sub(bevel) {
                    bot_img.put_pixel(x, y, *rgba.get_pixel(10 + x, 81 + y));
                }
            }
            let _ = bot_img.save(&crew_out);
        }
    }
}

fn slice_char_floor(s: &str, mut idx: usize) -> usize {
    idx = idx.min(s.len());
    while idx > 0 && !s.is_char_boundary(idx) {
        idx -= 1;
    }
    idx
}

fn slice_char_ceil(s: &str, mut idx: usize) -> usize {
    idx = idx.min(s.len());
    while idx < s.len() && !s.is_char_boundary(idx) {
        idx += 1;
    }
    idx
}

fn read_zip_text(archive: &mut ZipArchive<File>, name: &str) -> String {
    let Ok(mut entry) = archive.by_name(name) else {
        return String::new();
    };
    let mut s = String::new();
    let _ = entry.read_to_string(&mut s);
    s
}

fn get_attr(attrs: &str, attr_name: &str) -> String {
    let pat = format!(r#"{}\s*=\s*"([^"]*)""#, regex::escape(attr_name));
    let Ok(re) = Regex::new(&pat) else {
        return String::new();
    };
    re.captures(attrs)
        .map(|c| c[1].trim().to_string())
        .unwrap_or_default()
}

fn get_tag(body: &str, tag_name: &str, text_dict: &HashMap<String, String>) -> String {
    let pat_id = format!(r#"<{}\s+id="([^"]+)"\s*/>"#, regex::escape(tag_name));
    if let Ok(re_id) = Regex::new(&pat_id) {
        if let Some(c) = re_id.captures(body) {
            if let Some(v) = text_dict.get(&c[1]) {
                return v.clone();
            }
        }
    }
    let pat_body = format!(
        r"(?s)<{0}[^>]*>(.*?)</{0}>",
        regex::escape(tag_name)
    );
    if let Ok(re_b) = Regex::new(&pat_body) {
        if let Some(c) = re_b.captures(body) {
            return clean_xml_text(&c[1]);
        }
    }
    String::new()
}

fn clean_xml_text(s: &str) -> String {
    let decoded = s
        .trim()
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&#39;", "'")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&amp;", "&");
    decoded.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_find_multiverse_archives_real_filenames() {
        let tmp = std::env::temp_dir().join("ftl_mv_archive_detect_test");
        let mods = tmp.join("mods");
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&mods).unwrap();
        for fname in [
            "modorder.json",
            "Multiverse - TRC 2.6.zip",
            "Multiverse 5.5 - Assets (Patch above Data).zip",
            "Multiverse 5.5.1 - Data.zip",
            "MV Addon GenGibs v1.4.3.zip",
            "MV Read Me.zip",
            "MV TRC GenGibs v1.4.3.zip",
        ] {
            fs::write(mods.join(fname), b"").unwrap();
        }

        // Works when pointed at either the FTL root directory or the mods/ subfolder
        let found = find_multiverse_archives(&tmp).expect("should detect all 3 archives");
        assert_eq!(
            found.mv_data.file_name().unwrap().to_str().unwrap(),
            "Multiverse 5.5.1 - Data.zip"
        );
        assert_eq!(
            found.mv_assets.file_name().unwrap().to_str().unwrap(),
            "Multiverse 5.5 - Assets (Patch above Data).zip"
        );
        assert_eq!(
            found.trc.unwrap().file_name().unwrap().to_str().unwrap(),
            "Multiverse - TRC 2.6.zip"
        );

        let _ = fs::remove_dir_all(&tmp);
    }
}
