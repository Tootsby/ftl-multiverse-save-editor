use crate::save_profile::{CrewRecordEntry, HsProfile, ProfileStats, ShipScoreEntry, TopScoreData};
use indexmap::IndexMap;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Copy)]
pub struct VictoryTypeInfo {
    pub key: &'static str,
    pub short_label: &'static str,
    pub label: &'static str,
    pub icon_on: &'static str,
    pub icon_off: &'static str,
}

pub const VICTORY_TYPES: [VictoryTypeInfo; 6] = [
    VictoryTypeInfo {
        key: "flagship",
        short_label: "Flagship",
        label: "Flagship Victory",
        icon_on: "S_F_on.png",
        icon_off: "S_F_off.png",
    },
    VictoryTypeInfo {
        key: "true",
        short_label: "True",
        label: "True Ending",
        icon_on: "S_T_on.png",
        icon_off: "S_T_off.png",
    },
    VictoryTypeInfo {
        key: "nexus",
        short_label: "Nexus",
        label: "Nexus Ending",
        icon_on: "S_N_on.png",
        icon_off: "S_N_off.png",
    },
    VictoryTypeInfo {
        key: "chaos",
        short_label: "Chaos",
        label: "Chaos Ending",
        icon_on: "S_C_on.png",
        icon_off: "S_C_off.png",
    },
    VictoryTypeInfo {
        key: "peace",
        short_label: "Peace",
        label: "Peace Ending",
        icon_on: "S_P_on.png",
        icon_off: "S_P_off.png",
    },
    VictoryTypeInfo {
        key: "slug",
        short_label: "Klepto",
        label: "Slug Ending",
        icon_on: "S_S_on.png",
        icon_off: "S_S_off.png",
    },
];

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ShipsDataFile {
    pub pages: Vec<HangarPage>,
    #[serde(rename = "achievementSections")]
    pub achievement_sections: Vec<AchievementSection>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct HangarPage {
    #[serde(rename = "pageIndex")]
    pub page_index: usize,
    pub title: String,
    pub slots: Vec<Option<ShipDef>>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ShipDef {
    pub id: String,
    #[serde(rename = "hasB")]
    pub has_b: bool,
    #[serde(rename = "hasC")]
    pub has_c: bool,
    pub secret: bool,
    #[serde(rename = "splitVictory")]
    pub split_victory: bool,
    #[serde(rename = "splitQuest")]
    pub split_quest: bool,
    pub variants: Vec<ShipVariant>,
    #[serde(skip)]
    pub page_index: usize,
    #[serde(skip)]
    pub page_title: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ShipVariant {
    pub variant: String,
    pub id: String,
    pub img: String,
    pub miniship: String,
    #[serde(rename = "sysBadge")]
    pub sys_badge: String,
    #[serde(rename = "crewBadge")]
    pub crew_badge: String,
    #[serde(rename = "shipClass")]
    pub ship_class: String,
    pub name: String,
    pub desc: String,
    pub unlock: String,
    pub hull: String,
    pub power: String,
    #[serde(rename = "weaponSlots")]
    pub weapon_slots: String,
    #[serde(rename = "droneSlots")]
    pub drone_slots: String,
    pub missiles: String,
    #[serde(rename = "droneParts")]
    pub drone_parts: String,
    #[serde(rename = "crewLimit")]
    pub crew_limit: String,
    pub systems: Vec<String>,
    pub crew: Vec<String>,
    #[serde(rename = "unlockRules")]
    pub unlock_rules: Vec<UnlockRule>,
    #[serde(rename = "questEvent")]
    pub quest_event: Option<QuestEventInfo>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct UnlockRule {
    #[serde(rename = "type")]
    pub rule_type: i32,
    #[serde(rename = "shipReq")]
    pub ship_req: String,
    pub value: i32,
    #[serde(rename = "otherUnlocks")]
    pub other_unlocks: Vec<String>,
    pub victories: Vec<VictoryReq>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct VictoryReq {
    pub ship: String,
    #[serde(rename = "type")]
    pub victory_type: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct QuestEventInfo {
    #[serde(rename = "eventName")]
    pub event_name: String,
    #[serde(rename = "sourceFile")]
    pub source_file: String,
    pub narrative: String,
    pub achievements: Vec<String>,
    #[serde(rename = "metaVariables")]
    pub meta_variables: Vec<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct AchievementSection {
    pub title: String,
    pub items: Vec<AchievementItem>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct AchievementItem {
    pub id: String,
    pub name: String,
    pub desc: String,
    pub icon: String,
    pub variable: String,
    #[serde(skip)]
    pub search_haystack: String,
}

#[derive(Debug, Clone)]
pub struct VariantLookup {
    pub ship_idx: usize,
    pub variant_idx: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum QuestCategory {
    Endings,
    Faction,
    Secret,
    Crewsers,
    Renegades,
    Milestones,
}

impl QuestCategory {
    pub fn matches_filter(&self, filter: &str) -> bool {
        match filter {
            "all" => true,
            "endings" => *self == Self::Endings,
            "faction" => *self == Self::Faction,
            "secret" => *self == Self::Secret,
            "crewsers" => *self == Self::Crewsers,
            "renegades" => *self == Self::Renegades,
            "milestones" => *self == Self::Milestones,
            _ => true,
        }
    }
}

#[derive(Debug, Clone)]
pub struct QuestItem {
    #[allow(dead_code)]
    pub id: String,
    pub title: String,
    pub category: QuestCategory,
    pub cat_label: String,
    pub condition: String,
    pub event_code: String,
    pub narrative: String,
    pub primary_variant_id: Option<String>,
    pub ship_ids: Vec<String>,
    pub ships_optional: bool,
    pub quest_badge_key: Option<String>,
    pub achievements: Vec<String>,
    pub meta_variables: Vec<String>,
    pub newly_won_ship_ids: Vec<String>,
    pub victory_type: String,
    pub search_haystack: String,
}

#[derive(Debug, Clone)]
pub struct CascadeMatch {
    pub variant_id: String,
    pub reason: String,
}

pub struct Catalog {
    pub data: ShipsDataFile,
    pub all_ships: Vec<ShipDef>,
    pub ship_by_id: HashMap<String, usize>,
    pub variant_by_id: HashMap<String, VariantLookup>,
    pub ach_by_id: HashMap<String, AchievementItem>,
    pub ach_to_ships: HashMap<String, Vec<String>>,
    pub quest_catalog: Vec<QuestItem>,
    pub total_variants_count: usize,
}

impl Catalog {
    pub fn empty() -> Self {
        Self {
            data: ShipsDataFile::default(),
            all_ships: Vec::new(),
            ship_by_id: HashMap::new(),
            variant_by_id: HashMap::new(),
            ach_by_id: HashMap::new(),
            ach_to_ships: HashMap::new(),
            quest_catalog: Vec::new(),
            total_variants_count: 0,
        }
    }

    pub fn load_optional(app_root: &Path) -> Result<Option<Self>, String> {
        let json_path = app_root.join("ships_data.json");
        if !json_path.exists() {
            return Ok(None);
        }
        Self::load(app_root).map(Some)
    }

    pub fn load(app_root: &Path) -> Result<Self, String> {
        let json_path = app_root.join("ships_data.json");
        if !json_path.exists() {
            return Err(format!(
                "Catalog data not found at {}. Please extract assets from your FTL: Multiverse mods folder.",
                json_path.display()
            ));
        }
        let raw_json = fs::read_to_string(&json_path)
            .map_err(|e| format!("Failed reading {}: {}", json_path.display(), e))?;

        let mut data: ShipsDataFile = serde_json::from_str(&raw_json)
            .map_err(|e| format!("Failed parsing ships_data.json: {}", e))?;

        let mut all_ships = Vec::new();
        let mut ship_by_id = HashMap::new();
        let mut variant_by_id = HashMap::new();
        let mut ach_by_id = HashMap::new();
        let mut total_variants_count = 0usize;

        for page in &mut data.pages {
            for slot in &mut page.slots {
                if let Some(ship) = slot {
                    ship.page_index = page.page_index;
                    ship.page_title = page.title.clone();
                    let ship_idx = all_ships.len();
                    ship_by_id.insert(ship.id.clone(), ship_idx);
                    total_variants_count += ship.variants.len();
                    for (v_idx, v) in ship.variants.iter().enumerate() {
                        variant_by_id.insert(
                            v.id.clone(),
                            VariantLookup {
                                ship_idx,
                                variant_idx: v_idx,
                            },
                        );
                    }
                    all_ships.push(ship.clone());
                }
            }
        }

        for sec in &mut data.achievement_sections {
            for item in &mut sec.items {
                item.search_haystack = format!(
                    "{} {} {} {} {}",
                    sec.title, item.id, item.name, item.desc, item.variable
                )
                .to_ascii_lowercase();
                ach_by_id.insert(item.id.clone(), item.clone());
            }
        }

        let mut ach_to_ships = build_achievement_to_ships_map();
        for list in ach_to_ships.values_mut() {
            list.retain(|id| variant_by_id.contains_key(id));
        }

        let quest_catalog =
            build_quest_catalog(&all_ships, &data.achievement_sections, &ach_by_id, &ach_to_ships);

        Ok(Self {
            data,
            all_ships,
            ship_by_id,
            variant_by_id,
            ach_by_id,
            ach_to_ships,
            quest_catalog,
            total_variants_count,
        })
    }

    pub fn get_variant(&self, variant_id: &str) -> Option<(&ShipDef, &ShipVariant)> {
        let lk = self.variant_by_id.get(variant_id)?;
        let ship = self.all_ships.get(lk.ship_idx)?;
        let var = ship.variants.get(lk.variant_idx)?;
        Some((ship, var))
    }

    pub fn find_cascades(
        &self,
        current_unlocked: &HashSet<String>,
        ship_victories: &IndexMap<String, i32>,
        type_victories: &IndexMap<String, IndexMap<String, i32>>,
        newly_unlocked_ships: &[String],
        newly_won_ships: &[String],
        victory_type: &str,
    ) -> Vec<CascadeMatch> {
        let mut sim_unlocked = current_unlocked.clone();
        sim_unlocked.insert("PLAYER_SHIP_MVKESTREL".to_string());
        for id in newly_unlocked_ships {
            sim_unlocked.insert(id.clone());
        }

        let mut out = Vec::new();
        for ship in &self.all_ships {
            for v in &ship.variants {
                if sim_unlocked.contains(&v.id) || v.unlock_rules.is_empty() {
                    continue;
                }
                for rule in &v.unlock_rules {
                    // Type 3: Multi-ship collection unlock (<otherUnlocks>)
                    if rule.rule_type == 3 && !rule.other_unlocks.is_empty() {
                        let involves_new = rule
                            .other_unlocks
                            .iter()
                            .any(|req| newly_unlocked_ships.contains(req));
                        let all_met = rule
                            .other_unlocks
                            .iter()
                            .all(|req| sim_unlocked.contains(req));
                        if involves_new && all_met {
                            out.push(CascadeMatch {
                                variant_id: v.id.clone(),
                                reason: format!(
                                    "Collection Complete: Unlocked all {} prerequisite ships ({})",
                                    rule.other_unlocks.len(),
                                    v.unlock
                                ),
                            });
                            break;
                        }
                    }

                    // Type 2: Victory with shipReq
                    if rule.rule_type == 2
                        && !rule.ship_req.is_empty()
                        && newly_won_ships.contains(&rule.ship_req)
                    {
                        out.push(CascadeMatch {
                            variant_id: v.id.clone(),
                            reason: format!(
                                "Victory Milestone: Won the game with {} ({})",
                                rule.ship_req, v.unlock
                            ),
                        });
                        break;
                    }

                    // Type 5: Specific victories
                    if rule.rule_type == 5
                        && !rule.victories.is_empty()
                        && !newly_won_ships.is_empty()
                        && rule.victories.len() <= 3
                    {
                        let involves_new_win = rule.victories.iter().any(|vc| {
                            newly_won_ships.contains(&vc.ship)
                                && (vc.victory_type == "any" || vc.victory_type == victory_type)
                        });
                        if involves_new_win {
                            let all_met = rule.victories.iter().all(|vc| {
                                if newly_won_ships.contains(&vc.ship)
                                    && (vc.victory_type == "any" || vc.victory_type == victory_type)
                                {
                                    return true;
                                }
                                if vc.victory_type == "any" {
                                    ship_victories.contains_key(&vc.ship)
                                } else {
                                    type_victories
                                        .get(&vc.victory_type)
                                        .map(|m| m.contains_key(&vc.ship))
                                        .unwrap_or(false)
                                }
                            });
                            if all_met {
                                out.push(CascadeMatch {
                                    variant_id: v.id.clone(),
                                    reason: format!("Victory Requirement Met: {}", v.unlock),
                                });
                                break;
                            }
                        }
                    }
                }
            }
        }
        out
    }
}

pub fn is_renegade_achievement(ach_id: &str) -> bool {
    ach_id.starts_with("ACH_REN_")
}

pub fn is_achievement_unlocked(
    item: &AchievementItem,
    custom_achs: &IndexMap<String, i32>,
    meta_vars: &IndexMap<String, i32>,
) -> bool {
    let ach_done = custom_achs.contains_key(&item.id);
    let var_done = !item.variable.is_empty() && meta_vars.get(&item.variable).copied().unwrap_or(0) > 0;
    if item.id.starts_with("ACH_BOON_") && !item.variable.is_empty() {
        var_done && ach_done
    } else {
        ach_done || var_done
    }
}

pub fn set_achievement_unlocked(item: &AchievementItem, prof: &mut HsProfile, unlocked: bool) {
    if unlocked {
        prof.custom_achievements.insert(item.id.clone(), 2);
        if !item.variable.is_empty() {
            prof.meta_variables.insert(item.variable.clone(), 1);
            if item.id.starts_with("ACH_BOON_") {
                prof.meta_variables.insert("prof_judges_met".to_string(), 1);
                if item.variable.starts_with("prof_z_boon_") {
                    prof.meta_variables
                        .insert("prof_judges_zoltan".to_string(), 1);
                }
                if item.variable.starts_with("prof_e_boon_") {
                    prof.meta_variables
                        .insert("prof_judges_engi".to_string(), 1);
                }
                if item.variable.starts_with("prof_r_boon_") {
                    prof.meta_variables
                        .insert("prof_judges_rockman".to_string(), 1);
                }
            }
        }
    } else {
        prof.custom_achievements.shift_remove(&item.id);
        if !item.variable.is_empty() {
            prof.meta_variables.insert(item.variable.clone(), 0);
        }
    }
}

fn format_sector_name(source_file: &str) -> String {
    if source_file.is_empty() {
        return "MULTIVERSE QUEST".to_string();
    }
    format_human_source_file(source_file).to_ascii_uppercase()
}

pub fn format_human_source_file(source_file: &str) -> String {
    if source_file.is_empty() {
        return "Multiverse Event".to_string();
    }
    let mut s = source_file.to_ascii_lowercase();
    for ext in [".xml.append", ".xml"] {
        if let Some(stripped) = s.strip_suffix(ext) {
            s = stripped.to_string();
        }
    }
    if s.contains("trc") {
        return "The Renegade Collection".to_string();
    }
    if let Some(rest) = s.strip_prefix("events_sector_") {
        return format!("{} Sector", humanize_tokens(rest));
    }
    if let Some(rest) = s.strip_prefix("events_special_") {
        if rest == "multiverse" {
            return "Multiverse Special Event".to_string();
        }
        return format!("{} Special Event", humanize_tokens(rest));
    }
    if let Some(rest) = s.strip_prefix("events_") {
        return format!("{} Event", humanize_tokens(rest));
    }
    humanize_tokens(&s)
}

pub fn format_human_event_name(event_name: &str) -> String {
    if event_name.is_empty() {
        return "In-Game Event".to_string();
    }
    if let Some(rest) = event_name.strip_prefix("TRUE_VICTORY_CREW_") {
        return format!("True Ending — {}", humanize_tokens(rest));
    }
    humanize_tokens(event_name)
}

pub fn format_human_event_header(event_name: &str, source_file: &str) -> String {
    let ev = format_human_event_name(event_name);
    let src = format_human_source_file(source_file);
    if ev.is_empty() {
        src
    } else if src.is_empty() {
        ev
    } else {
        format!("{} ({})", ev, src)
    }
}

fn humanize_tokens(raw: &str) -> String {
    let mut parts: Vec<String> = Vec::new();
    let raw_tokens: Vec<&str> = raw.split('_').filter(|t| !t.is_empty()).collect();
    for (idx, tok) in raw_tokens.iter().enumerate() {
        let up = tok.to_ascii_uppercase();
        // Drop trailing numeric step indices or technical suffixes like REAL / NOCREW / MV
        let is_last = idx + 1 == raw_tokens.len();
        if (is_last || idx + 2 == raw_tokens.len())
            && (up.chars().all(|c| c.is_ascii_digit())
                || matches!(up.as_str(), "REAL" | "NOCREW" | "MV"))
        {
            continue;
        }
        let mapped: &str = match up.as_str() {
            "CURA" => "C.U.R.A.",
            "A55" => "A55",
            "MFK" => "MFK",
            "SSLG" => "SSLG",
            "TRC" => "TRC",
            "FED" => "Federation",
            "WIN" => "Victory",
            "LOSTSUN" => "Lost Sun",
            "FREEMANTIS" => "Free Mantis",
            "FREDDYSAVE" => "Freddy Rescue",
            "HANGARATTACK" => "Hangar Attack",
            "POWERCORE" => "Power Core",
            "NEXUSPORTAL" => "Nexus Portal",
            "AUTOSHIP" => "Auto-Ship",
            "OOJMAJOO" => "Oojmajoo",
            "SLOCKNOG" => "Slocknog",
            "UNLOCK3" | "UNLOCK2" | "UNLOCK4" => "Unlock",
            _ => "",
        };
        if !mapped.is_empty() {
            parts.push(mapped.to_string());
        } else {
            let mut chars = tok.chars();
            if let Some(first) = chars.next() {
                let mut w = String::new();
                for c in first.to_uppercase() {
                    w.push(c);
                }
                w.push_str(&chars.as_str().to_ascii_lowercase());
                parts.push(w);
            }
        }
    }
    if parts.is_empty() {
        raw.to_string()
    } else {
        parts.join(" ")
    }
}

fn build_quest_catalog(
    all_ships: &[ShipDef],
    ach_sections: &[AchievementSection],
    ach_by_id: &HashMap<String, AchievementItem>,
    ach_to_ships: &HashMap<String, Vec<String>>,
) -> Vec<QuestItem> {
    let mut catalog = Vec::new();
    let major_boss_ids: HashSet<&str> = [
        "PLAYER_SHIP_FLAGSHIP",
        "PLAYER_SHIP_CURA",
        "PLAYER_SHIP_RHYME",
        "PLAYER_SHIP_CEL",
        "PLAYER_SHIP_ANCIENT",
        "PLAYER_SHIP_ANCIENT_2",
        "PLAYER_SHIP_SYLVAN",
        "PLAYER_SHIP_SYLVAN_2",
        "PLAYER_SHIP_SYLVAN_3",
        "PLAYER_SHIP_GOLD_2",
        "PLAYER_SHIP_LIMIT_4",
        "TRC_PLAYER_SHIP_REBEL_2",
    ]
    .into_iter()
    .collect();

    for ship in all_ships {
        for v in &ship.variants {
            if v.id == "PLAYER_SHIP_MVKESTREL" || v.unlock == "COMING SOON" {
                continue;
            }
            let has_quest_event = v.quest_event.is_some();
            let u_low = v.unlock.to_ascii_lowercase();
            let is_std_b = v.variant == "B"
                && !has_quest_event
                && (u_low.starts_with("get to sector 5 with")
                    || u_low.starts_with("get to sector 8 with"));
            let is_std_c = v.variant == "C"
                && !has_quest_event
                && (u_low.starts_with("win")
                    || u_low.starts_with("beat")
                    || u_low.starts_with("defeat the flagship"))
                && (v.unlock.contains("Type A") || v.unlock.contains("Type B"));

            if v.variant != "A" && (is_std_b || is_std_c) {
                continue;
            }

            let (category, cat_label) = if major_boss_ids.contains(v.id.as_str()) {
                (
                    QuestCategory::Endings,
                    "MAIN ENDING / BOSS ENCOUNTER".to_string(),
                )
            } else if v.id.starts_with("CREW_SHIP_") {
                (
                    QuestCategory::Crewsers,
                    "UNIQUE CREW SHOWDOWN (CREWSER)".to_string(),
                )
            } else if ship.page_index == 16
                || ship.secret
                || v.id.starts_with("PLAYER_SHIP_STUPIDGHOST")
                || v.id.starts_with("PLAYER_SHIP_GOLD")
                || v.id == "PLAYER_SHIP_MORPH"
                || v.id == "PLAYER_SHIP_HORSE"
            {
                (
                    QuestCategory::Secret,
                    "SECRET & SPECIAL QUEST".to_string(),
                )
            } else if !has_quest_event
                && (v.id.starts_with("ELITE_SHIP_")
                    || v.id.starts_with("VANILLA_SHIP_")
                    || v.id.starts_with("TRC_PLAYER_SHIP_")
                    || ship.page_index == 0)
            {
                (
                    QuestCategory::Milestones,
                    "PROGRESSION / COLLECTION MILESTONE".to_string(),
                )
            } else if let Some(qe) = &v.quest_event {
                (QuestCategory::Faction, format_sector_name(&qe.source_file))
            } else {
                (QuestCategory::Faction, "FACTION CRUISER QUEST".to_string())
            };

            let mut linked_achs: Vec<String> = v
                .quest_event
                .as_ref()
                .map(|q| q.achievements.clone())
                .unwrap_or_default();
            for (ach_id, ship_list) in ach_to_ships {
                if ship_list.first().map(|s| s == &v.id).unwrap_or(false)
                    && !is_renegade_achievement(ach_id)
                    && !linked_achs.contains(ach_id)
                {
                    linked_achs.push(ach_id.clone());
                }
            }

            let mut linked_vars: Vec<String> = v
                .quest_event
                .as_ref()
                .map(|q| q.meta_variables.clone())
                .unwrap_or_default();
            for ach_id in &linked_achs {
                if let Some(ach_obj) = ach_by_id.get(ach_id) {
                    if !ach_obj.variable.is_empty() && !linked_vars.contains(&ach_obj.variable) {
                        linked_vars.push(ach_obj.variable.clone());
                    }
                }
            }

            let quest_title = if v.variant != "A" {
                format!("{} Type {} — {}", v.ship_class, v.variant, v.name)
            } else {
                format!("{} — {}", v.ship_class, v.name)
            };

            let event_code = if let Some(qe) = &v.quest_event {
                format_human_event_header(&qe.event_name, &qe.source_file)
            } else {
                format!("Ship Unlock: {} ({})", v.ship_class, v.variant)
            };
            let narrative = v
                .quest_event
                .as_ref()
                .map(|qe| qe.narrative.clone())
                .unwrap_or_default();

            let cond_str = if v.unlock.is_empty() {
                "Complete the corresponding in-game objective to unlock this ship.".to_string()
            } else {
                v.unlock.clone()
            };
            let search_haystack = format!(
                "{} {} {} {} {} {}",
                quest_title, cat_label, cond_str, narrative, event_code, v.id
            )
            .to_ascii_lowercase();

            catalog.push(QuestItem {
                id: format!("QUEST_SHIP_{}", v.id),
                title: quest_title,
                category,
                cat_label,
                condition: cond_str,
                event_code,
                narrative,
                primary_variant_id: Some(v.id.clone()),
                ship_ids: vec![v.id.clone()],
                ships_optional: false,
                quest_badge_key: Some(if ship.split_quest {
                    v.id.clone()
                } else {
                    ship.id.clone()
                }),
                achievements: linked_achs,
                meta_variables: linked_vars,
                newly_won_ship_ids: Vec::new(),
                victory_type: "flagship".to_string(),
                search_haystack,
            });
        }
    }

    if let Some(ren_sec) = ach_sections.iter().find(|s| s.title == "Renegade Cruisers") {
        for item in &ren_sec.items {
            let mapped = ach_to_ships.get(&item.id).cloned().unwrap_or_default();
            let primary_var = mapped.first().cloned();
            let title = format!("Renegade Boss: {}", item.name);
            let cat_label = "RENEGADE CRUISER BOSS FIGHT".to_string();
            let event_code = format!("Renegade Encounter ({})", item.name);
            let narrative = format!(
                "Defeating this hostile Multiverse Renegade Cruiser awards its signature loot weapon and records {} in your profile.",
                item.name
            );
            let search_haystack = format!(
                "{} {} {} {} {} {}",
                title,
                cat_label,
                item.desc,
                narrative,
                event_code,
                mapped.join(" ")
            )
            .to_ascii_lowercase();
            catalog.push(QuestItem {
                id: format!("QUEST_REN_{}", item.id),
                title,
                category: QuestCategory::Renegades,
                cat_label,
                condition: item.desc.clone(),
                event_code,
                narrative,
                primary_variant_id: primary_var,
                ship_ids: mapped,
                ships_optional: true,
                quest_badge_key: None,
                achievements: vec![item.id.clone()],
                meta_variables: if item.variable.is_empty() {
                    Vec::new()
                } else {
                    vec![item.variable.clone()]
                },
                newly_won_ship_ids: Vec::new(),
                victory_type: "flagship".to_string(),
                search_haystack,
            });
        }
    }

    catalog
}

fn build_achievement_to_ships_map() -> HashMap<String, Vec<String>> {
    let pairs: &[(&str, &[&str])] = &[
        ("ACH_EVENT_KASPAROV", &["PLAYER_SHIP_KESTREL"]),
        ("ACH_EVENT_EXPLOSION", &["PLAYER_SHIP_ENGINEER"]),
        ("ACH_EVENT_PUPPET", &["PLAYER_SHIP_CURA"]),
        ("ACH_EVENT_STORYTELLER", &["PLAYER_SHIP_CLAN"]),
        ("ACH_EVENT_BUTTBUDDIES", &["PLAYER_SHIP_TONY", "CREW_SHIP_SLOTB_3"]),
        ("ACH_EVENT_DARWIN", &["PLAYER_SHIP_GOLD"]),
        ("ACH_EVENT_MYSTERY", &["PLAYER_SHIP_MILITIA", "CREW_SHIP_SLOT1"]),
        ("ACH_CREW_HAYNES", &["PLAYER_SHIP_MILITIA", "CREW_SHIP_SLOT1"]),
        ("ACH_CREW_TULLY", &["CREW_SHIP_SLOT1_2", "PLAYER_SHIP_FEDERATION"]),
        ("ACH_CREW_A55", &["PLAYER_SHIP_AUTO", "CREW_SHIP_SLOT1_3"]),
        ("ACH_CREW_JERRY", &["PLAYER_SHIP_MFK", "CREW_SHIP_SLOT2"]),
        ("ACH_CREW_ANURAK", &["PLAYER_SHIP_DUSKBRINGER", "CREW_SHIP_SLOT2_2"]),
        ("ACH_CREW_DEVORAK", &["PLAYER_SHIP_PEACEKEEPER", "CREW_SHIP_SLOT2_2"]),
        ("ACH_CREW_TURZIL", &["PLAYER_SHIP_ENGI", "CREW_SHIP_SLOT2_3"]),
        ("ACH_CREW_ALKALI", &["CREW_SHIP_SLOT3", "PLAYER_SHIP_SCIENTIST"]),
        ("ACH_CREW_OOJ", &["PLAYER_SHIP_MORPH", "CREW_SHIP_SLOT3_2"]),
        ("ACH_CREW_ELLIE", &["PLAYER_SHIP_HORSE", "CREW_SHIP_SLOT3_3"]),
        ("ACH_CREW_NIGHTS", &["PLAYER_SHIP_KNIGHT", "CREW_SHIP_SLOT4"]),
        ("ACH_CREW_SLOCKNOG", &["PLAYER_SHIP_KNIGHT", "CREW_SHIP_SLOT4_2"]),
        ("ACH_CREW_IRWIN", &["PLAYER_SHIP_SPIDER", "CREW_SHIP_SLOT4_3"]),
        ("ACH_CREW_ALKRAM", &["PLAYER_SHIP_ALKRAM", "CREW_SHIP_SLOT5"]),
        ("ACH_CREW_TYRDEO", &["PLAYER_SHIP_LEECH", "CREW_SHIP_SLOT5_2"]),
        ("ACH_CREW_MAFAN", &["CREW_SHIP_SLOT5_3", "PLAYER_SHIP_MONK"]),
        ("ACH_CREW_FREDDY", &["PLAYER_SHIP_FREEMANTIS", "CREW_SHIP_SLOT6"]),
        ("ACH_CREW_KAZ", &["PLAYER_SHIP_HIVE", "CREW_SHIP_SLOT6_2"]),
        ("ACH_CREW_DIANESH", &["PLAYER_SHIP_CRYSTALLINE", "CREW_SHIP_SLOT6_3"]),
        ("ACH_CREW_ARIADNE", &["PLAYER_SHIP_LOSTSUN", "CREW_SHIP_SLOT7"]),
        ("ACH_CREW_RUWEN", &["PLAYER_SHIP_SSLG", "CREW_SHIP_SLOT7_2"]),
        ("ACH_CREW_TUCO", &["PLAYER_SHIP_TUCO", "CREW_SHIP_SLOT7_3"]),
        ("ACH_CREW_EATER", &["PLAYER_SHIP_LANIUS", "CREW_SHIP_SLOT8"]),
        ("ACH_CREW_ANOINTED", &["PLAYER_SHIP_AUGMENTED", "CREW_SHIP_SLOT8_2"]),
        ("ACH_CREW_DESSIUS", &["PLAYER_SHIP_DYNASTY", "CREW_SHIP_SLOT8_3"]),
        ("ACH_CREW_VORTIGON", &["PLAYER_SHIP_CULTIST", "CREW_SHIP_SLOTA"]),
        ("ACH_CREW_BILLY", &["PLAYER_SHIP_ANGEL", "CREW_SHIP_SLOTA_2"]),
        ("ACH_CREW_GUNTPUT", &["CREW_SHIP_SLOTA_3"]),
        ("ACH_CREW_METYUNT", &["CREW_SHIP_SLOTA_3"]),
        ("ACH_CREW_SPIDER", &["PLAYER_SHIP_BROOD", "CREW_SHIP_SLOTB"]),
        ("ACH_CREW_OBYN", &["PLAYER_SHIP_SYLVAN_2", "CREW_SHIP_SLOTB_2"]),
        ("ACH_CREW_SYMBIOTE", &["CREW_SHIP_SLOTB_3"]),
        ("ACH_CREW_TONY", &["PLAYER_SHIP_TONY"]),
        ("ACH_CREW_MAYEB", &["PLAYER_SHIP_CARETAKER", "CREW_SHIP_ORCHID"]),
        ("ACH_CREW_IVAR", &["PLAYER_SHIP_CULTIVATOR", "CREW_SHIP_ORCHID_2"]),
        ("ACH_CREW_TYEREL", &["PLAYER_SHIP_AMBASSADOR", "CREW_SHIP_ORCHID_3"]),
        ("ACH_TRUEEND_DREADONE", &["PLAYER_SHIP_ANCIENT"]),
        ("ACH_TRUEEND_MFKFS", &["PLAYER_SHIP_FLAGSHIP", "PLAYER_SHIP_ANCIENT_2"]),
        ("ACH_TRUEEND_AENWITHE", &["CREW_SHIP_WITHER", "CREW_SHIP_WITHER_2"]),
        ("ACH_TRUEEND_AUGMENTED", &["PLAYER_SHIP_AUGMENTED"]),
        ("ACH_LEAH_TRUEEND", &["PLAYER_SHIP_SYLVAN"]),
        ("ACH_SYLVAN_LOVER", &["PLAYER_SHIP_SYLVAN_2"]),
        ("ACH_SYLVAN_KILL", &["PLAYER_SHIP_SYLVAN_3"]),
        ("ACH_GNOME_COMPLETE", &["PLAYER_SHIP_RHYME"]),
        ("ACH_HER_FIND", &["PLAYER_SHIP_CEL"]),
        ("ACH_HER_SPARE", &["PLAYER_SHIP_CEL"]),
        ("ACH_HER_DEFEAT", &["PLAYER_SHIP_CEL"]),
        ("ACH_REN_KESTREL", &["PLAYER_SHIP_KESTREL_2", "PLAYER_SHIP_KESTREL"]),
        ("ACH_REN_FED", &["PLAYER_SHIP_FEDERATION_2", "PLAYER_SHIP_FEDERATION"]),
        ("ACH_REN_STEALTH", &["PLAYER_SHIP_CLOAK_2", "PLAYER_SHIP_CLOAK"]),
        ("ACH_REN_ENGINEER", &["PLAYER_SHIP_ENGINEER_2", "PLAYER_SHIP_ENGINEER"]),
        ("ACH_REN_MVREBEL", &["PLAYER_SHIP_MVREBEL_3", "PLAYER_SHIP_MVREBEL"]),
        ("ACH_REN_TUCO", &["PLAYER_SHIP_TUCO_2", "PLAYER_SHIP_TUCO"]),
        ("ACH_REN_ENGI", &["PLAYER_SHIP_ENGI_3", "PLAYER_SHIP_ENGI"]),
        ("ACH_REN_SEPARATIST", &["PLAYER_SHIP_SEPARATIST_2", "PLAYER_SHIP_SEPARATIST"]),
        ("ACH_REN_ZOLTAN", &["PLAYER_SHIP_ZOLTAN_3", "PLAYER_SHIP_ZOLTAN"]),
        ("ACH_REN_MONK", &["PLAYER_SHIP_MONK_2", "PLAYER_SHIP_MONK"]),
        ("ACH_REN_DUSK", &["PLAYER_SHIP_DUSKBRINGER_2", "PLAYER_SHIP_DUSKBRINGER"]),
        ("ACH_REN_MANTIS", &["PLAYER_SHIP_HIVE_2", "PLAYER_SHIP_HIVE"]),
        ("ACH_REN_FREEMANTIS", &["PLAYER_SHIP_FREEMANTIS_2", "PLAYER_SHIP_FREEMANTIS"]),
        ("ACH_REN_ROCK", &["PLAYER_SHIP_ROCKMAN_3", "PLAYER_SHIP_ROCKMAN"]),
        ("ACH_REN_LOSTSUN", &["PLAYER_SHIP_LOSTSUN_2", "PLAYER_SHIP_LOSTSUN"]),
        ("ACH_REN_CRYSTAL", &["PLAYER_SHIP_CRYSTALLINE_3", "PLAYER_SHIP_CRYSTALLINE"]),
        ("ACH_REN_SLUG", &["PLAYER_SHIP_SLUG_3", "PLAYER_SHIP_SLUG"]),
        ("ACH_REN_CLAN", &["PLAYER_SHIP_CLAN_2", "PLAYER_SHIP_CLAN"]),
        ("ACH_REN_ORCHID", &["PLAYER_SHIP_ORCHID_3", "PLAYER_SHIP_ORCHID"]),
        ("ACH_REN_VAMPWEED", &["PLAYER_SHIP_VAMPWEED_2", "PLAYER_SHIP_VAMPWEED"]),
        ("ACH_REN_SHELL", &["PLAYER_SHIP_SHELL_3", "PLAYER_SHIP_SHELL"]),
        ("ACH_REN_LEECH", &["PLAYER_SHIP_LEECH_3", "PLAYER_SHIP_LEECH"]),
        ("ACH_REN_COALITION", &["PLAYER_SHIP_COALITION_2", "PLAYER_SHIP_COALITION"]),
        ("ACH_REN_LANIUS", &["PLAYER_SHIP_LANIUS_2", "PLAYER_SHIP_LANIUS"]),
        ("ACH_REN_HORSE", &["PLAYER_SHIP_HORSE_3", "PLAYER_SHIP_HORSE"]),
        ("ACH_REN_MFK", &["PLAYER_SHIP_MFK_3", "PLAYER_SHIP_MFK"]),
        ("ACH_REN_ANGEL", &["PLAYER_SHIP_ANGEL_2", "PLAYER_SHIP_ANGEL"]),
        ("ACH_REN_SPIDER", &["PLAYER_SHIP_SPIDER_3", "PLAYER_SHIP_SPIDER"]),
        ("ACH_REN_OSMIAN", &["PLAYER_SHIP_OSMIA_2", "PLAYER_SHIP_OSMIA"]),
        ("ACH_REN_SALT", &["PLAYER_SHIP_SALT_3", "PLAYER_SHIP_SALT"]),
        ("ACH_REN_SYLVAN", &["PLAYER_SHIP_SYLVAN_3", "PLAYER_SHIP_SYLVAN"]),
        ("ACH_REN_HEKTAR", &["PLAYER_SHIP_HEKTAR_3", "PLAYER_SHIP_HEKTAR"]),
        ("ACH_REN_MORPH", &["PLAYER_SHIP_MORPH_2", "PLAYER_SHIP_MORPH"]),
    ];

    pairs
        .iter()
        .map(|(k, v)| {
            (
                (*k).to_string(),
                v.iter().map(|s| (*s).to_string()).collect(),
            )
        })
        .collect()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ProfileJsonSnapshot {
    pub format: String,
    #[serde(rename = "exportedAt")]
    pub exported_at: String,
    #[serde(rename = "unlockedShips")]
    pub unlocked_ships: Vec<String>,
    #[serde(rename = "shipQuests")]
    pub ship_quests: IndexMap<String, i32>,
    #[serde(rename = "shipVictories")]
    pub ship_victories: IndexMap<String, i32>,
    #[serde(rename = "typeVictories")]
    pub type_victories: IndexMap<String, IndexMap<String, i32>>,
    #[serde(rename = "customAchievements")]
    pub custom_achievements: IndexMap<String, i32>,
    #[serde(rename = "metaVariables")]
    pub meta_variables: IndexMap<String, i32>,
    pub stats: Option<ProfileStats>,
    #[serde(rename = "crewRecords")]
    pub crew_records: Option<Vec<CrewRecordEntry>>,
    #[serde(rename = "topScores")]
    pub top_scores: Option<Vec<TopScoreData>>,
    #[serde(rename = "shipScores")]
    pub ship_scores: Option<Vec<ShipScoreEntry>>,
}

impl Default for ProfileJsonSnapshot {
    fn default() -> Self {
        Self {
            format: "ftl-mv-profile-snapshot-v1".to_string(),
            exported_at: String::new(),
            unlocked_ships: Vec::new(),
            ship_quests: IndexMap::new(),
            ship_victories: IndexMap::new(),
            type_victories: IndexMap::new(),
            custom_achievements: IndexMap::new(),
            meta_variables: IndexMap::new(),
            stats: None,
            crew_records: None,
            top_scores: None,
            ship_scores: None,
        }
    }
}

impl ProfileJsonSnapshot {
    pub fn from_profile(prof: &HsProfile) -> Self {
        Self {
            format: "ftl-mv-profile-snapshot-v1".to_string(),
            exported_at: chrono::Local::now().to_rfc3339(),
            unlocked_ships: prof
                .unlocked_ships
                .iter()
                .filter(|s| s.as_str() != "PLAYER_SHIP_MVKESTREL")
                .cloned()
                .collect(),
            ship_quests: prof.ship_quests.clone(),
            ship_victories: prof.ship_victories.clone(),
            type_victories: prof.type_victories.clone(),
            custom_achievements: prof.custom_achievements.clone(),
            meta_variables: prof.meta_variables.clone(),
            stats: Some(prof.stats.clone()),
            crew_records: Some(prof.crew_records.clone()),
            top_scores: Some(prof.top_scores.clone()),
            ship_scores: Some(prof.ship_scores.clone()),
        }
    }

    pub fn apply_to_profile(self, prof: &mut HsProfile, replace_mode: bool) {
        if replace_mode {
            prof.unlocked_ships.clear();
            for s in self.unlocked_ships {
                if s != "PLAYER_SHIP_MVKESTREL" && !prof.unlocked_ships.contains(&s) {
                    prof.unlocked_ships.push(s);
                }
            }
            prof.ship_quests = self.ship_quests;
            prof.ship_victories = self.ship_victories;
            prof.type_victories.clear();
            prof.ensure_canonical_type_victories();
            for (k, v) in self.type_victories {
                prof.type_victories.insert(k, v);
            }
            prof.custom_achievements = self.custom_achievements;
            prof.strip_bogus_achievement_keys();
            if !self.meta_variables.is_empty() {
                prof.meta_variables = self.meta_variables;
            }
            if let Some(st) = self.stats {
                prof.stats = st;
            }
            if let Some(cr) = self.crew_records {
                if cr.len() == 5 {
                    prof.crew_records = cr;
                }
            }
            if let Some(ts) = self.top_scores {
                prof.top_scores = ts;
            }
            if let Some(ss) = self.ship_scores {
                prof.ship_scores = ss;
            }
        } else {
            for s in self.unlocked_ships {
                if s != "PLAYER_SHIP_MVKESTREL" && !prof.unlocked_ships.contains(&s) {
                    prof.unlocked_ships.push(s);
                }
            }
            for (k, v) in self.ship_quests {
                prof.ship_quests.insert(k, v);
            }
            for (k, v) in self.ship_victories {
                prof.ship_victories.insert(k, v);
            }
            prof.ensure_canonical_type_victories();
            for (k, sub) in self.type_victories {
                let target = prof.type_victories.entry(k).or_insert_with(IndexMap::new);
                for (sk, sv) in sub {
                    target.insert(sk, sv);
                }
            }
            for (k, v) in self.custom_achievements {
                prof.custom_achievements.insert(k, v);
            }
            prof.strip_bogus_achievement_keys();
            for (k, v) in self.meta_variables {
                if v > 0 || !prof.meta_variables.contains_key(&k) {
                    prof.meta_variables.insert(k, v);
                }
            }
        }
    }
}
