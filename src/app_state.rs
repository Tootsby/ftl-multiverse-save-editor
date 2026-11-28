use crate::backup::{
    check_external_modification, file_meta_info, list_continue_backups, list_profile_backups,
    restore_continue_backup, restore_profile_backup, save_continue_verified, save_profile_verified,
    BackupEntry, SavePaths,
};
use crate::catalog::{
    is_renegade_achievement, set_achievement_unlocked, Catalog, ProfileJsonSnapshot, QuestCategory,
    QuestItem, VICTORY_TYPES,
};
use crate::extractor::{discover_mods_dir, extract_mod_assets, resolve_mods_subdir};
use crate::save_continue::ContinueSave;
use crate::save_profile::{CrewRecordEntry, HsProfile, ShipScoreEntry, TopScoreData};
use crate::textures::TextureCache;
use crate::theme::apply_ftl_theme;
use eframe::egui;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Instant, SystemTime};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActiveTab {
    Ships,
    Quests,
    Boons,
    Stats,
    Continue,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShipFilterStatus {
    All,
    Unlocked,
    Locked,
}

#[derive(Debug, Clone)]
pub enum PendingRewardKind {
    Ship {
        variant_id: String,
        quest_badge_key: Option<String>,
    },
    Achievement {
        ach_id: String,
        variable: String,
    },
    MetaVars {
        vars: Vec<String>,
    },
}

#[derive(Debug, Clone)]
pub struct PendingModalReward {
    pub kind: PendingRewardKind,
    pub checked: bool,
    pub thumb_rel: String,
    pub title: String,
    pub subtitle: String,
    pub badge_text: String,
    pub is_cascade_style: bool,
}

#[derive(Debug, Clone)]
pub struct QuestModalState {
    pub cat_label: String,
    pub title: String,
    pub condition: String,
    pub event_code: String,
    pub narrative: String,
    pub rewards: Vec<PendingModalReward>,
}

#[derive(Debug, Clone)]
pub enum ConfirmAction {
    UnlockPage(usize),
    UnlockAllTypeA,
    UnlockAllShips,
    LockAllShips,
    UnlockAllBoons,
    ResetAllBoons,
    ToggleBoonSection { section_idx: usize, unlock: bool },
    ApplyPreset(String),
    ReloadProfile,
    SwitchProfilePath(PathBuf),
    BrowseProfile,
    RestoreProfileBackup(PathBuf, String),
    ForceSaveProfile,
    ReloadContinue,
    RestoreContinueBackup(PathBuf, String),
    ForceSaveContinue,
    ExitUnsaved,
}

#[derive(Debug, Clone)]
pub struct ProfileUndoSnapshot {
    pub label: String,
    pub prof: HsProfile,
    pub unlocked_set: HashSet<String>,
    pub was_dirty: bool,
}

#[derive(Debug, Clone)]
pub struct ContinueUndoSnapshot {
    pub label: String,
    pub run: ContinueSave,
    pub was_dirty: bool,
}

/// Physical egui zoom factor corresponding to "100%" in the UI Scale dropdown.
pub const BASE_ZOOM_MULTIPLIER: f32 = 1.15;
const CURRENT_SCALE_VERSION: u8 = 1;

fn legacy_scale_version_zero() -> u8 {
    0
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct TrainerSettings {
    pub ui_scale: f32,
    pub mods_dir: Option<String>,
    #[serde(default = "legacy_scale_version_zero")]
    pub scale_version: u8,
}

impl Default for TrainerSettings {
    fn default() -> Self {
        Self {
            ui_scale: 1.0,
            mods_dir: None,
            scale_version: CURRENT_SCALE_VERSION,
        }
    }
}

#[derive(Debug, Clone)]
pub struct ConfirmDialog {
    pub title: String,
    pub message: String,
    pub confirm_label: String,
    pub danger: bool,
    pub action: ConfirmAction,
}

#[derive(Debug, Clone)]
pub struct ToastMsg {
    pub text: String,
    pub is_error: bool,
    pub created: Instant,
}

pub struct TrainerApp {
    pub paths: SavePaths,
    pub catalog: Catalog,
    pub catalog_loaded: bool,
    pub mods_dir: Option<PathBuf>,
    pub last_extract_error: Option<String>,
    pub textures: TextureCache,
    pub theme_initialized: bool,
    pub ui_scale: f32,
    pub applied_ui_scale: f32,

    // Profile state
    pub active_save_path: PathBuf,
    pub prof: HsProfile,
    pub unlocked_set: HashSet<String>,
    pub file_size: u64,
    pub last_modified_mtime: Option<SystemTime>,
    pub last_modified_str: String,
    pub backups: Vec<BackupEntry>,
    pub is_dirty: bool,
    pub profile_undo_stack: Vec<ProfileUndoSnapshot>,

    // Active Run (continue.sav) state
    pub continue_path: PathBuf,
    pub continue_run: Option<ContinueSave>,
    pub continue_size: u64,
    pub continue_mtime: Option<SystemTime>,
    pub continue_modified_str: String,
    pub continue_backups: Vec<BackupEntry>,
    pub continue_dirty: bool,
    pub continue_undo_stack: Vec<ContinueUndoSnapshot>,

    // Navigation & filter state
    pub active_tab: ActiveTab,
    pub current_page: usize,
    pub selected_ship_idx: usize,
    pub selected_variant: String,
    pub card_variant_view: HashMap<String, String>,
    pub ship_search: String,
    pub ship_filter: ShipFilterStatus,

    pub quest_search: String,
    pub quest_category: String,
    pub quest_status: String,

    pub boon_search: String,
    pub boon_section: String,
    pub boon_status: String,

    // High Score Add Form
    pub all_variant_ids: Vec<(String, String)>, // (bp_id, label)
    pub new_score_bp_idx: usize,
    pub new_score_ship_name: String,
    pub new_score_value: i32,
    pub new_score_sector: i32,
    pub new_score_diff: i32,
    pub new_score_victory: bool,

    // Modals
    pub quest_modal: Option<QuestModalState>,
    pub show_presets_modal: bool,
    pub import_replace_mode: bool,
    pub show_backups_modal: bool,
    pub show_continue_backups_modal: bool,
    pub confirm_dialog: Option<ConfirmDialog>,
    pub allow_immediate_close: bool,

    pub toasts: Vec<ToastMsg>,
}

impl TrainerApp {
    pub fn new(cc: &eframe::CreationContext<'_>, paths: SavePaths) -> Result<Self, String> {
        let mut settings = load_trainer_settings(&paths.app_root);
        let migrated_scale = settings.scale_version < CURRENT_SCALE_VERSION;
        if migrated_scale {
            // Migrate legacy pre-rebase scale (where 1.15 was default) into the new 1.00 = 100% baseline
            settings.ui_scale = ((settings.ui_scale / BASE_ZOOM_MULTIPLIER) * 100.0).round() / 100.0;
            settings.scale_version = CURRENT_SCALE_VERSION;
            save_trainer_settings(&paths.app_root, &settings);
        }
        let ui_scale = settings.ui_scale.clamp(0.80, 1.35);
        let saved_mods = settings.mods_dir.as_deref().map(Path::new);
        let mods_dir = discover_mods_dir(&paths.proj_root, saved_mods);

        let (catalog, catalog_loaded) = match Catalog::load_optional(&paths.app_root) {
            Ok(Some(c)) => (c, true),
            Ok(None) => (Catalog::empty(), false),
            Err(e) => {
                eprintln!("Catalog load notice: {}", e);
                (Catalog::empty(), false)
            }
        };

        let mut textures = TextureCache::new(&paths.app_root);
        let active_save_path = paths.default_active_save_path();

        let (card_variant_view, all_variant_ids) = Self::build_catalog_indices(&catalog);

        // Apply theme, persisted UI scale, and multi-pass layout convergence BEFORE the first
        // frame ever paints so the window opens cleanly at final scale/widths with zero shuffle.
        apply_ftl_theme(&cc.egui_ctx);
        cc.egui_ctx.set_zoom_factor(ui_scale * BASE_ZOOM_MULTIPLIER);
        cc.egui_ctx.options_mut(|o| {
            if let Some(passes) = std::num::NonZeroUsize::new(3) {
                o.max_passes = passes;
            }
        });
        textures.poll_uploads(&cc.egui_ctx);

        let mut app = Self {
            paths,
            catalog,
            catalog_loaded,
            mods_dir,
            last_extract_error: None,
            textures,
            theme_initialized: true,
            ui_scale,
            applied_ui_scale: ui_scale,
            active_save_path: active_save_path.clone(),
            prof: HsProfile::default(),
            unlocked_set: HashSet::new(),
            file_size: 0,
            last_modified_mtime: None,
            last_modified_str: String::new(),
            backups: Vec::new(),
            is_dirty: false,
            profile_undo_stack: Vec::new(),

            continue_path: PathBuf::new(),
            continue_run: None,
            continue_size: 0,
            continue_mtime: None,
            continue_modified_str: String::new(),
            continue_backups: Vec::new(),
            continue_dirty: false,
            continue_undo_stack: Vec::new(),

            active_tab: ActiveTab::Ships,
            current_page: 0,
            selected_ship_idx: 0,
            selected_variant: "A".to_string(),
            card_variant_view,
            ship_search: String::new(),
            ship_filter: ShipFilterStatus::All,

            quest_search: String::new(),
            quest_category: "all".to_string(),
            quest_status: "all".to_string(),

            boon_search: String::new(),
            boon_section: "all".to_string(),
            boon_status: "all".to_string(),

            all_variant_ids,
            new_score_bp_idx: 0,
            new_score_ship_name: String::new(),
            new_score_value: 5500,
            new_score_sector: 8,
            new_score_diff: 1,
            new_score_victory: true,

            quest_modal: None,
            show_presets_modal: false,
            import_replace_mode: false,
            show_backups_modal: false,
            show_continue_backups_modal: false,
            confirm_dialog: None,
            allow_immediate_close: false,
            toasts: Vec::new(),
        };

        app.load_profile_from(&active_save_path);
        app.load_continue_state();
        Ok(app)
    }

    pub fn show_toast(&mut self, msg: impl Into<String>, is_error: bool) {
        self.toasts.push(ToastMsg {
            text: msg.into(),
            is_error,
            created: Instant::now(),
        });
        if self.toasts.len() > 6 {
            self.toasts.remove(0);
        }
    }

    fn build_catalog_indices(
        catalog: &Catalog,
    ) -> (HashMap<String, String>, Vec<(String, String)>) {
        let mut card_variant_view = HashMap::new();
        let mut all_variant_ids = Vec::new();
        for ship in &catalog.all_ships {
            card_variant_view.insert(ship.id.clone(), "A".to_string());
            for v in &ship.variants {
                all_variant_ids.push((
                    v.id.clone(),
                    format!("{} ({}) — {}", v.ship_class, v.variant, v.name),
                ));
            }
        }
        (card_variant_view, all_variant_ids)
    }

    fn persist_settings(&self) {
        let _ = fs::create_dir_all(&self.paths.app_root);
        save_trainer_settings(
            &self.paths.app_root,
            &TrainerSettings {
                ui_scale: self.ui_scale,
                mods_dir: self
                    .mods_dir
                    .as_ref()
                    .map(|p| p.to_string_lossy().to_string()),
                scale_version: CURRENT_SCALE_VERSION,
            },
        );
    }

    pub fn set_ui_scale(&mut self, new_scale: f32) {
        let clamped = (new_scale.clamp(0.80, 1.35) * 100.0).round() / 100.0;
        if (self.ui_scale - clamped).abs() > 0.001 {
            self.ui_scale = clamped;
            self.persist_settings();
            self.show_toast(
                format!("UI Scale set to {}%", (clamped * 100.0).round() as i32),
                false,
            );
        }
    }

    pub fn push_profile_undo(&mut self, label: impl Into<String>) {
        self.profile_undo_stack.push(ProfileUndoSnapshot {
            label: label.into(),
            prof: self.prof.clone(),
            unlocked_set: self.unlocked_set.clone(),
            was_dirty: self.is_dirty,
        });
        if self.profile_undo_stack.len() > 30 {
            self.profile_undo_stack.remove(0);
        }
    }

    pub fn undo_last_profile(&mut self) {
        if let Some(snap) = self.profile_undo_stack.pop() {
            self.prof = snap.prof;
            self.unlocked_set = snap.unlocked_set;
            self.is_dirty = snap.was_dirty;
            self.show_toast(format!("Undid: {}", snap.label), false);
        } else {
            self.show_toast("Nothing to undo.", false);
        }
    }

    pub fn last_profile_undo_label(&self) -> Option<&str> {
        self.profile_undo_stack.last().map(|s| s.label.as_str())
    }

    pub fn undo_last_continue(&mut self) {
        if let Some(snap) = self.continue_undo_stack.pop() {
            self.continue_run = Some(snap.run);
            self.continue_dirty = snap.was_dirty;
            self.show_toast(format!("Undid active run change: {}", snap.label), false);
        } else {
            self.show_toast("Nothing to undo for active run.", false);
        }
    }

    pub fn last_continue_undo_label(&self) -> Option<&str> {
        self.continue_undo_stack.last().map(|s| s.label.as_str())
    }

    pub fn any_modal_open(&self) -> bool {
        self.quest_modal.is_some()
            || self.show_presets_modal
            || self.show_backups_modal
            || self.show_continue_backups_modal
            || self.confirm_dialog.is_some()
    }

    pub fn close_all_modals(&mut self) {
        self.quest_modal = None;
        self.show_presets_modal = false;
        self.show_backups_modal = false;
        self.show_continue_backups_modal = false;
        self.confirm_dialog = None;
    }

    pub fn load_profile_from(&mut self, path: &Path) {
        self.active_save_path = path.to_path_buf();
        let prof_res = if path.exists() {
            HsProfile::load(path)
        } else {
            let ref_fallback = self.paths.reference_save_dir.join("hs_mv_prof.sav");
            if ref_fallback.exists() {
                HsProfile::load(&ref_fallback)
            } else {
                Ok(HsProfile::default())
            }
        };

        match prof_res {
            Ok(mut p) => {
                p.strip_bogus_achievement_keys();
                p.ensure_canonical_type_victories();
                while p.crew_records.len() < 5 {
                    p.crew_records.push(CrewRecordEntry::default());
                }
                self.unlocked_set = p.unlocked_ships.iter().cloned().collect();
                self.unlocked_set.insert("PLAYER_SHIP_MVKESTREL".to_string());
                self.prof = p;

                let (sz, mt, s) = file_meta_info(path);
                self.file_size = sz;
                self.last_modified_mtime = mt;
                self.last_modified_str = s;
                self.backups = list_profile_backups(path);
                self.is_dirty = false;
                self.profile_undo_stack.clear();
            }
            Err(e) => {
                self.show_toast(
                    format!("Failed to load {}: {}", path.display(), e),
                    true,
                );
            }
        }
    }

    pub fn sync_unlocked_set_to_profile(&mut self) {
        // Preserve existing order of ships already in prof.unlocked_ships, then append newly unlocked ones deterministically
        let mut next_vec = Vec::with_capacity(self.unlocked_set.len());
        for existing in &self.prof.unlocked_ships {
            if existing != "PLAYER_SHIP_MVKESTREL" && self.unlocked_set.contains(existing) && !next_vec.contains(existing) {
                next_vec.push(existing.clone());
            }
        }
        for ship in &self.catalog.all_ships {
            for v in &ship.variants {
                if v.id != "PLAYER_SHIP_MVKESTREL"
                    && self.unlocked_set.contains(&v.id)
                    && !next_vec.contains(&v.id)
                {
                    next_vec.push(v.id.clone());
                }
            }
        }
        for extra in &self.unlocked_set {
            if extra != "PLAYER_SHIP_MVKESTREL" && !next_vec.contains(extra) {
                next_vec.push(extra.clone());
            }
        }
        self.prof.unlocked_ships = next_vec;
        self.prof.strip_bogus_achievement_keys();
    }

    pub fn save_profile(&mut self, force: bool) {
        if !force
            && self.active_save_path.exists()
            && check_external_modification(&self.active_save_path, self.last_modified_mtime)
        {
            self.confirm_dialog = Some(ConfirmDialog {
                title: "External Save File Modification Detected".to_string(),
                message: "The profile save file on disk was modified externally since you loaded it (for example, FTL ran or exited). Overwrite the newer file on disk anyway?".to_string(),
                confirm_label: "OVERWRITE ANYWAY".to_string(),
                danger: true,
                action: ConfirmAction::ForceSaveProfile,
            });
            return;
        }

        self.sync_unlocked_set_to_profile();
        match save_profile_verified(&self.active_save_path, &self.prof) {
            Ok((backup_name, _new_len)) => {
                let saved_path = self.active_save_path.clone();
                self.load_profile_from(&saved_path);
                let bak_note = if backup_name.is_empty() {
                    "New save".to_string()
                } else {
                    format!("Backup: {}", backup_name)
                };
                self.show_toast(
                    format!("Saved profile to {} ({})", saved_path.display(), bak_note),
                    false,
                );
            }
            Err(e) => {
                self.show_toast(format!("Save failed: {}", e), true);
            }
        }
    }

    pub fn derive_continue_path(&self) -> PathBuf {
        let dir = self
            .active_save_path
            .parent()
            .unwrap_or(&self.paths.documents_save_dir);
        let file_name = self
            .active_save_path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("hs_mv_prof.sav");
        if file_name.eq_ignore_ascii_case("hs_prof.sav")
            || file_name.eq_ignore_ascii_case("ae_prof.sav")
        {
            dir.join("continue.sav")
        } else {
            dir.join("hs_mv_continue.sav")
        }
    }

    pub fn load_continue_state(&mut self) {
        let cont_path = self.derive_continue_path();
        self.continue_path = cont_path.clone();
        self.continue_backups = list_continue_backups(&cont_path);
        if !cont_path.exists() {
            self.continue_run = None;
            self.continue_size = 0;
            self.continue_mtime = None;
            self.continue_modified_str.clear();
            self.continue_dirty = false;
            self.continue_undo_stack.clear();
            return;
        }

        match ContinueSave::load(&cont_path) {
            Ok(cs) => {
                let (sz, mt, s) = file_meta_info(&cont_path);
                self.continue_run = Some(cs);
                self.continue_size = sz;
                self.continue_mtime = mt;
                self.continue_modified_str = s;
                self.continue_dirty = false;
                self.continue_undo_stack.clear();
            }
            Err(e) => {
                self.continue_run = None;
                self.show_toast(
                    format!("Failed parsing {}: {}", cont_path.display(), e),
                    true,
                );
            }
        }
    }

    pub fn save_continue(&mut self, force: bool) {
        let Some(cs_clone) = self.continue_run.clone() else {
            return;
        };
        if !force
            && self.continue_path.exists()
            && check_external_modification(&self.continue_path, self.continue_mtime)
        {
            self.confirm_dialog = Some(ConfirmDialog {
                title: "Active Run Modified Externally".to_string(),
                message: "hs_mv_continue.sav was modified externally since you loaded it (for example, FTL saved your run). Overwrite anyway?".to_string(),
                confirm_label: "OVERWRITE RUN".to_string(),
                danger: true,
                action: ConfirmAction::ForceSaveContinue,
            });
            return;
        }

        match save_continue_verified(&self.continue_path, &cs_clone) {
            Ok((backup_name, _)) => {
                let p = self.continue_path.display().to_string();
                self.load_continue_state();
                self.show_toast(
                    format!("Saved active run to {} (Backup: {})", p, backup_name),
                    false,
                );
            }
            Err(e) => {
                self.show_toast(format!("Failed to save active run: {}", e), true);
            }
        }
    }

    pub fn is_variant_unlocked(&self, variant_id: &str) -> bool {
        variant_id == "PLAYER_SHIP_MVKESTREL" || self.unlocked_set.contains(variant_id)
    }

    pub fn set_variant_unlocked(&mut self, variant_id: &str, unlocked: bool) {
        if variant_id == "PLAYER_SHIP_MVKESTREL" {
            return;
        }
        if unlocked {
            self.unlocked_set.insert(variant_id.to_string());
        } else {
            self.unlocked_set.remove(variant_id);
        }
        self.is_dirty = true;
    }

    pub fn unlocked_variants_count(&self) -> usize {
        let mut cnt = 0;
        for ship in &self.catalog.all_ships {
            for v in &ship.variants {
                if self.is_variant_unlocked(&v.id) {
                    cnt += 1;
                }
            }
        }
        cnt
    }

    pub fn set_page(&mut self, page_idx: isize) {
        let total = self.catalog.data.pages.len() as isize;
        if total > 0 {
            self.current_page = page_idx.rem_euclid(total) as usize;
        }
    }

    pub fn select_ship(&mut self, ship_idx: usize, variant_code: &str) {
        if let Some(ship) = self.catalog.all_ships.get(ship_idx) {
            self.selected_ship_idx = ship_idx;
            let chosen = if ship.variants.iter().any(|v| v.variant == variant_code) {
                variant_code.to_string()
            } else {
                ship.variants
                    .first()
                    .map(|v| v.variant.clone())
                    .unwrap_or_else(|| "A".to_string())
            };
            self.selected_variant = chosen.clone();
            self.card_variant_view.insert(ship.id.clone(), chosen);
        }
    }

    pub fn jump_to_ship_in_hangar(&mut self, variant_id: &str) {
        let Some(lk) = self.catalog.variant_by_id.get(variant_id).cloned() else {
            return;
        };
        let page_idx = self.catalog.all_ships[lk.ship_idx].page_index;
        let var_code = self.catalog.all_ships[lk.ship_idx].variants[lk.variant_idx]
            .variant
            .clone();
        self.active_tab = ActiveTab::Ships;
        self.ship_search.clear();
        self.ship_filter = ShipFilterStatus::All;
        self.current_page = page_idx;
        self.select_ship(lk.ship_idx, &var_code);
    }

    pub fn is_quest_completed(&self, q: &QuestItem) -> bool {
        let ships_done =
            q.ships_optional || q.ship_ids.iter().all(|id| self.is_variant_unlocked(id));
        let achs_done = q
            .achievements
            .iter()
            .all(|aid| self.prof.custom_achievements.contains_key(aid));
        ships_done && achs_done
    }

    pub fn open_quest_unlock_modal(&mut self, quest: QuestItem) {
        let mut rewards = Vec::new();
        let mut added_ships = HashSet::new();

        // 1. Primary ships
        for var_id in &quest.ship_ids {
            if added_ships.contains(var_id) {
                continue;
            }
            let Some((ship, v_obj)) = self.catalog.get_variant(var_id) else {
                continue;
            };
            added_ships.insert(var_id.clone());
            let already = self.is_variant_unlocked(var_id);
            let optional = quest.ships_optional;
            let q_badge = if optional {
                None
            } else {
                Some(quest.quest_badge_key.clone().unwrap_or_else(|| {
                    if ship.split_quest {
                        var_id.clone()
                    } else {
                        ship.id.clone()
                    }
                }))
            };

            let mut sub = String::new();
            if already {
                sub.push_str("[Already Unlocked] ");
            }
            if optional {
                sub.push_str("[Optional: this fight does not unlock it in-game] ");
            }
            sub.push_str(if v_obj.unlock.is_empty() {
                "Primary reward for this questline."
            } else {
                &v_obj.unlock
            });

            rewards.push(PendingModalReward {
                kind: PendingRewardKind::Ship {
                    variant_id: var_id.clone(),
                    quest_badge_key: q_badge,
                },
                checked: !optional,
                thumb_rel: format!("ships/{}_base.png", v_obj.img),
                title: format!(
                    "Unlock Ship: {} — {} (Type {})",
                    v_obj.ship_class, v_obj.name, v_obj.variant
                ),
                subtitle: sub,
                badge_text: if optional {
                    "RELATED SHIP".to_string()
                } else {
                    "PRIMARY SHIP".to_string()
                },
                is_cascade_style: optional,
            });
        }

        // 2. Achievements & MetaVariables
        for ach_id in &quest.achievements {
            let ach_obj = self.catalog.ach_by_id.get(ach_id);
            let title = if let Some(a) = ach_obj {
                format!("Unlock Achievement: {} ({})", a.name, ach_id)
            } else {
                format!("Unlock Event Achievement: {}", ach_id)
            };
            let subtitle = ach_obj
                .map(|a| a.desc.clone())
                .unwrap_or_else(|| "Marks this quest achievement as completed in your profile.".to_string());
            let thumb_rel = ach_obj
                .filter(|a| !a.icon.is_empty())
                .map(|a| format!("achievements/{}.png", a.icon))
                .unwrap_or_else(|| "badges/S_Q_on.png".to_string());
            let variable = ach_obj.map(|a| a.variable.clone()).unwrap_or_default();

            rewards.push(PendingModalReward {
                kind: PendingRewardKind::Achievement {
                    ach_id: ach_id.clone(),
                    variable,
                },
                checked: true,
                thumb_rel,
                title,
                subtitle,
                badge_text: "ACHIEVEMENT".to_string(),
                is_cascade_style: false,
            });
        }

        if !quest.meta_variables.is_empty() {
            rewards.push(PendingModalReward {
                kind: PendingRewardKind::MetaVars {
                    vars: quest.meta_variables.clone(),
                },
                checked: true,
                thumb_rel: "badges/S_Q_on.png".to_string(),
                title: format!(
                    "Set Profile Meta-Variables ({})",
                    quest.meta_variables.join(", ")
                ),
                subtitle: "Updates in-game progression flags & jukebox tracks triggered by this event.".to_string(),
                badge_text: "META FLAG".to_string(),
                is_cascade_style: false,
            });
        }

        // 3. Automatic Cascade Unlocks
        let cascade_base: Vec<String> = if quest.ships_optional {
            Vec::new()
        } else {
            added_ships.iter().cloned().collect()
        };
        let cascades = self.catalog.find_cascades(
            &self.unlocked_set,
            &self.prof.ship_victories,
            &self.prof.type_victories,
            &cascade_base,
            &quest.newly_won_ship_ids,
            &quest.victory_type,
        );
        for c in cascades {
            if added_ships.contains(&c.variant_id) {
                continue;
            }
            if let Some((_ship, v_obj)) = self.catalog.get_variant(&c.variant_id) {
                added_ships.insert(c.variant_id.clone());
                rewards.push(PendingModalReward {
                    kind: PendingRewardKind::Ship {
                        variant_id: c.variant_id.clone(),
                        quest_badge_key: None,
                    },
                    checked: true,
                    thumb_rel: format!("ships/{}_base.png", v_obj.img),
                    title: format!(
                        "Cascade Unlock: {} — {} (Type {})",
                        v_obj.ship_class, v_obj.name, v_obj.variant
                    ),
                    subtitle: c.reason,
                    badge_text: "AUTO CASCADE".to_string(),
                    is_cascade_style: true,
                });
            }
        }

        // 4. Optional sibling layouts (Type B / Type C)
        if let Some(primary_id) = &quest.primary_variant_id {
            if let Some((ship, _)) = self.catalog.get_variant(primary_id) {
                let sibs: Vec<_> = ship.variants.clone();
                for sib in sibs {
                    if !added_ships.contains(&sib.id) && !self.is_variant_unlocked(&sib.id) {
                        added_ships.insert(sib.id.clone());
                        rewards.push(PendingModalReward {
                            kind: PendingRewardKind::Ship {
                                variant_id: sib.id.clone(),
                                quest_badge_key: None,
                            },
                            checked: false,
                            thumb_rel: format!("ships/{}_base.png", sib.img),
                            title: format!(
                                "Also Unlock Layout: {} Type {} ({})",
                                sib.ship_class, sib.variant, sib.name
                            ),
                            subtitle: format!("Optional follow-up layout: {}", sib.unlock),
                            badge_text: format!("TYPE {} LAYOUT", sib.variant),
                            is_cascade_style: true,
                        });
                    }
                }
            }
        }

        self.quest_modal = Some(QuestModalState {
            cat_label: quest.cat_label,
            title: quest.title,
            condition: quest.condition,
            event_code: quest.event_code,
            narrative: quest.narrative,
            rewards,
        });
    }

    pub fn trigger_inspector_quest_prompt(&mut self, ship_idx: usize, variant_code: &str) {
        let Some(ship) = self.catalog.all_ships.get(ship_idx).cloned() else {
            return;
        };
        let Some(v_obj) = ship
            .variants
            .iter()
            .find(|v| v.variant == variant_code)
            .or_else(|| ship.variants.first())
            .cloned()
        else {
            return;
        };

        if let Some(existing) = self
            .catalog
            .quest_catalog
            .iter()
            .find(|q| q.primary_variant_id.as_deref() == Some(v_obj.id.as_str()))
            .cloned()
        {
            self.open_quest_unlock_modal(existing);
            return;
        }

        let event_code = if let Some(qe) = &v_obj.quest_event {
            crate::catalog::format_human_event_header(&qe.event_name, &qe.source_file)
        } else {
            format!("Layout Unlock: {} ({})", v_obj.ship_class, v_obj.variant)
        };
        let narrative = v_obj
            .quest_event
            .as_ref()
            .map(|q| q.narrative.clone())
            .unwrap_or_default();
        let achs = v_obj
            .quest_event
            .as_ref()
            .map(|q| q.achievements.clone())
            .unwrap_or_default();
        let vars = v_obj
            .quest_event
            .as_ref()
            .map(|q| q.meta_variables.clone())
            .unwrap_or_default();

        self.open_quest_unlock_modal(QuestItem {
            id: format!("LAYOUT_{}", v_obj.id),
            title: format!("{} Type {} — {}", v_obj.ship_class, v_obj.variant, v_obj.name),
            category: QuestCategory::Milestones,
            cat_label: "SHIP UNLOCK REQUIREMENT".to_string(),
            condition: if v_obj.unlock.is_empty() {
                "Complete the requirement for this layout.".to_string()
            } else {
                v_obj.unlock.clone()
            },
            event_code,
            narrative,
            primary_variant_id: Some(v_obj.id.clone()),
            ship_ids: vec![v_obj.id.clone()],
            ships_optional: false,
            quest_badge_key: Some(if ship.split_quest {
                v_obj.id.clone()
            } else {
                ship.id.clone()
            }),
            achievements: achs,
            meta_variables: vars,
            newly_won_ship_ids: Vec::new(),
            victory_type: "flagship".to_string(),
            search_haystack: String::new(),
        });
    }

    pub fn confirm_quest_unlock_modal(&mut self) {
        let Some(modal) = self.quest_modal.take() else {
            return;
        };
        self.push_profile_undo(format!("Quest Rewards: {}", modal.title));
        let mut unlocked_ships_count = 0usize;
        let mut last_unlocked_var: Option<String> = None;

        for r in modal.rewards {
            if !r.checked {
                continue;
            }
            match r.kind {
                PendingRewardKind::Ship {
                    variant_id,
                    quest_badge_key,
                } => {
                    self.set_variant_unlocked(&variant_id, true);
                    if let Some(qk) = quest_badge_key {
                        self.prof.ship_quests.insert(qk, 2);
                    }
                    last_unlocked_var = Some(variant_id);
                    unlocked_ships_count += 1;
                }
                PendingRewardKind::Achievement { ach_id, variable } => {
                    if let Some(ach_item) = self.catalog.ach_by_id.get(&ach_id).cloned() {
                        set_achievement_unlocked(&ach_item, &mut self.prof, true);
                    } else {
                        self.prof.custom_achievements.insert(ach_id, 2);
                        if !variable.is_empty() {
                            self.prof.meta_variables.insert(variable, 1);
                        }
                    }
                }
                PendingRewardKind::MetaVars { vars } => {
                    for vn in vars {
                        self.prof.meta_variables.insert(vn, 1);
                    }
                }
            }
        }

        self.is_dirty = true;
        if let Some(var_id) = last_unlocked_var {
            if let Some(lk) = self.catalog.variant_by_id.get(&var_id).cloned() {
                let code = self.catalog.all_ships[lk.ship_idx].variants[lk.variant_idx]
                    .variant
                    .clone();
                self.select_ship(lk.ship_idx, &code);
            }
        }
        self.show_toast(
            format!(
                "Quest rewards applied! Unlocked {} ship layout(s). Click BACKUP & SAVE PROFILE to write to disk.",
                unlocked_ships_count
            ),
            false,
        );
    }

    pub fn open_cascade_modal_for_ships(&mut self, title: String, cat_label: String, condition: String, cascade_ids: Vec<String>) {
        if cascade_ids.is_empty() {
            return;
        }
        self.open_quest_unlock_modal(QuestItem {
            id: "CASCADE".to_string(),
            title,
            category: QuestCategory::Milestones,
            cat_label,
            condition,
            event_code: String::new(),
            narrative: String::new(),
            primary_variant_id: None,
            ship_ids: cascade_ids,
            ships_optional: false,
            quest_badge_key: None,
            achievements: Vec::new(),
            meta_variables: Vec::new(),
            newly_won_ship_ids: Vec::new(),
            victory_type: "flagship".to_string(),
            search_haystack: String::new(),
        });
    }

    pub fn add_high_score_entry(&mut self) {
        let Some((bp_id, _)) = self.all_variant_ids.get(self.new_score_bp_idx).cloned() else {
            return;
        };
        let default_name = self
            .catalog
            .get_variant(&bp_id)
            .map(|(_, v)| v.name.clone())
            .unwrap_or_else(|| bp_id.clone());
        let ship_name = if self.new_score_ship_name.trim().is_empty() {
            default_name
        } else {
            self.new_score_ship_name.trim().to_string()
        };
        let score = self.new_score_value.max(0);
        let sector = self.new_score_sector.max(1);
        let diff = self.new_score_diff.clamp(0, 2);
        let victory = i32::from(self.new_score_victory);

        let entry = TopScoreData {
            ship_name: ship_name.clone(),
            ship_blueprint: bp_id.clone(),
            score,
            sector,
            victory,
            difficulty: diff,
            adv_edition: 1,
        };

        self.push_profile_undo(format!("Add High Score ({})", ship_name));
        self.prof.top_scores.push(entry.clone());
        self.prof.top_scores.sort_by(|a, b| b.score.cmp(&a.score));
        self.prof.top_scores.truncate(5);

        if let Some(bucket) = self
            .prof
            .ship_scores
            .iter_mut()
            .find(|e| e.ship_id == bp_id)
        {
            bucket.scores.push(entry);
            bucket.scores.sort_by(|a, b| b.score.cmp(&a.score));
            bucket.scores.truncate(4);
        } else {
            self.prof.ship_scores.push(ShipScoreEntry {
                ship_id: bp_id,
                scores: vec![entry],
            });
        }

        self.is_dirty = true;
        self.show_toast(
            format!("Added high score ({} pts) for {}!", score, ship_name),
            false,
        );
    }

    pub fn apply_preset(&mut self, preset_key: &str) {
        let (title, msg, confirm_lbl, danger) = match preset_key {
            "starter" => (
                "Apply Fresh Starter Preset?",
                "Reset unlocked ships to ONLY the starter MV Kestrel (in memory until you save)?",
                "RESET TO STARTER",
                true,
            ),
            "page1" => (
                "Apply Page 1 Preset?",
                "Unlock all layouts on Page 1 (Multiverse Cruisers & Proto-MV, excluding Flagship)?",
                "UNLOCK PAGE 1",
                false,
            ),
            "factionA" => (
                "Apply All Faction Type A Preset?",
                "Unlock Type A for all Faction Cruisers across Pages 1–13?",
                "UNLOCK FACTION TYPE A",
                false,
            ),
            "crewsers" => (
                "Apply Unique Crew & Crewsers Preset?",
                "Unlock all Unique Crew achievements and Crewser ships on Pages 14–15?",
                "UNLOCK CREWSERS",
                false,
            ),
            "boons" => (
                "Apply All 60 Judge Boons Preset?",
                "Unlock all 60 Judge Boons, Grants & Blessings along with their Judge intro flags?",
                "UNLOCK ALL BOONS",
                false,
            ),
            "complete100" => (
                "Apply 100% Completionist Preset?",
                "Unlock ALL 342 ship layouts and ALL 276 achievements & boons in memory?",
                "UNLOCK 100%",
                false,
            ),
            _ => return,
        };

        self.confirm_dialog = Some(ConfirmDialog {
            title: title.to_string(),
            message: format!("{} You can use UNDO LAST before saving.", msg),
            confirm_label: confirm_lbl.to_string(),
            danger,
            action: ConfirmAction::ApplyPreset(preset_key.to_string()),
        });
    }

    fn execute_preset_now(&mut self, preset_key: &str) {
        self.push_profile_undo(format!("Preset: {}", preset_key));
        match preset_key {
            "starter" => {
                self.unlocked_set.clear();
                self.unlocked_set.insert("PLAYER_SHIP_MVKESTREL".to_string());
                self.is_dirty = true;
                self.show_presets_modal = false;
                self.show_toast("Applied Preset: Fresh Starter (MV Kestrel only).", false);
            }
            "page1" => {
                if let Some(p1) = self.catalog.data.pages.first() {
                    for ship in p1.slots.iter().flatten() {
                        if ship.id != "PLAYER_SHIP_FLAGSHIP" {
                            for v in &ship.variants {
                                self.unlocked_set.insert(v.id.clone());
                            }
                        }
                    }
                }
                self.is_dirty = true;
                self.show_presets_modal = false;
                self.show_toast(
                    "Applied Preset: Unlocked Page 1 Multiverse Cruisers & Proto-MV!",
                    false,
                );
            }
            "factionA" => {
                for p in self.catalog.data.pages.iter().take(13) {
                    for ship in p.slots.iter().flatten() {
                        self.unlocked_set.insert(ship.id.clone());
                    }
                }
                self.is_dirty = true;
                self.show_presets_modal = false;
                self.show_toast(
                    "Applied Preset: Unlocked Type A for all Faction Cruisers (Pages 1–13)!",
                    false,
                );
            }
            "crewsers" => {
                for idx in [13usize, 14usize] {
                    if let Some(p) = self.catalog.data.pages.get(idx) {
                        for ship in p.slots.iter().flatten() {
                            for v in &ship.variants {
                                self.unlocked_set.insert(v.id.clone());
                            }
                        }
                    }
                }
                if let Some(sec) = self
                    .catalog
                    .data
                    .achievement_sections
                    .iter()
                    .find(|s| s.title == "Unique Crew")
                {
                    for item in &sec.items {
                        set_achievement_unlocked(item, &mut self.prof, true);
                    }
                }
                self.is_dirty = true;
                self.show_presets_modal = false;
                self.show_toast(
                    "Applied Preset: Unlocked all Unique Crew achievements & Crewsers!",
                    false,
                );
            }
            "boons" => {
                for sec in &self.catalog.data.achievement_sections {
                    if sec.title.contains("Boons")
                        || sec.title.contains("Grants")
                        || sec.title.contains("Blessings")
                    {
                        for item in &sec.items {
                            set_achievement_unlocked(item, &mut self.prof, true);
                        }
                    }
                }
                self.is_dirty = true;
                self.show_presets_modal = false;
                self.show_toast(
                    "Applied Preset: Unlocked all 60 Judge Boons, Grants & Blessings (+ Judge intro flags)!",
                    false,
                );
            }
            "complete100" => {
                for ship in &self.catalog.all_ships {
                    for v in &ship.variants {
                        self.unlocked_set.insert(v.id.clone());
                    }
                }
                for sec in &self.catalog.data.achievement_sections {
                    for item in &sec.items {
                        set_achievement_unlocked(item, &mut self.prof, true);
                    }
                }
                self.is_dirty = true;
                self.show_presets_modal = false;
                self.show_toast(
                    "Applied Preset: 100% Completionist (All 342 ships & 276 achievements/boons)!",
                    false,
                );
            }
            _ => {}
        }
    }

    pub fn export_profile_json_dialog(&mut self) {
        self.sync_unlocked_set_to_profile();
        let snap = ProfileJsonSnapshot::from_profile(&self.prof);
        let stamp = chrono::Local::now().format("%Y-%m-%d").to_string();
        let default_name = format!("ftl_mv_profile_snapshot_{}.json", stamp);

        let Some(dest) = rfd::FileDialog::new()
            .set_title("Export FTL: Multiverse Profile JSON Snapshot")
            .add_filter("JSON Snapshot", &["json"])
            .set_file_name(&default_name)
            .save_file()
        else {
            return;
        };

        match serde_json::to_string_pretty(&snap) {
            Ok(json_str) => match fs::write(&dest, json_str) {
                Ok(()) => self.show_toast(
                    format!("Exported JSON profile snapshot to {}", dest.display()),
                    false,
                ),
                Err(e) => self.show_toast(format!("Failed writing JSON: {}", e), true),
            },
            Err(e) => self.show_toast(format!("Failed serializing JSON: {}", e), true),
        }
    }

    pub fn import_profile_json_dialog(&mut self) {
        let Some(src) = rfd::FileDialog::new()
            .set_title("Import FTL: Multiverse Profile JSON Snapshot")
            .add_filter("JSON Snapshot", &["json"])
            .pick_file()
        else {
            return;
        };

        let raw = match fs::read_to_string(&src) {
            Ok(s) => s,
            Err(e) => {
                self.show_toast(format!("Failed reading JSON file: {}", e), true);
                return;
            }
        };

        let snap: ProfileJsonSnapshot = match serde_json::from_str(&raw) {
            Ok(s) => s,
            Err(e) => {
                self.show_toast(format!("Invalid JSON snapshot: {}", e), true);
                return;
            }
        };

        self.push_profile_undo("Import JSON Snapshot");
        self.sync_unlocked_set_to_profile();
        let replace = self.import_replace_mode;
        snap.apply_to_profile(&mut self.prof, replace);
        self.unlocked_set = self.prof.unlocked_ships.iter().cloned().collect();
        self.unlocked_set.insert("PLAYER_SHIP_MVKESTREL".to_string());
        self.is_dirty = true;
        self.show_presets_modal = false;
        self.show_toast(
            format!(
                "Imported JSON snapshot ({} mode)! Click BACKUP & SAVE PROFILE to write to disk.",
                if replace { "REPLACE" } else { "MERGE" }
            ),
            false,
        );
    }

    pub fn browse_mods_dir(&mut self) {
        let mut dlg = rfd::FileDialog::new()
            .set_title("Select FTL: Multiverse 'mods' Folder (or FTL Installation Folder)");
        if let Some(ref cur) = self.mods_dir {
            if cur.exists() {
                dlg = dlg.set_directory(cur);
            }
        }
        if let Some(picked) = dlg.pick_folder() {
            let resolved = resolve_mods_subdir(&picked);
            self.mods_dir = Some(resolved.clone());
            self.last_extract_error = None;
            self.persist_settings();
            self.show_toast(
                format!("Mods folder set to: {}", resolved.display()),
                false,
            );
        }
    }

    pub fn reextract_assets(&mut self) {
        let Some(mods_dir) = self
            .mods_dir
            .clone()
            .or_else(|| discover_mods_dir(&self.paths.proj_root, None))
        else {
            let msg = "No FTL: Multiverse mods folder selected. Click 'BROWSE MODS FOLDER' to choose your FTL mods directory.".to_string();
            self.last_extract_error = Some(msg.clone());
            self.show_toast(msg, true);
            return;
        };

        let _ = fs::create_dir_all(&self.paths.app_root);
        match extract_mod_assets(&mods_dir, &self.paths.app_root) {
            Ok(msg) => {
                self.mods_dir = Some(mods_dir);
                self.persist_settings();
                match Catalog::load(&self.paths.app_root) {
                    Ok(new_cat) => {
                        let (cv, all_v) = Self::build_catalog_indices(&new_cat);
                        self.catalog = new_cat;
                        self.card_variant_view = cv;
                        self.all_variant_ids = all_v;
                        self.catalog_loaded = true;
                        self.selected_ship_idx = 0;
                        self.current_page = 0;
                        self.last_extract_error = None;
                        self.textures.clear();
                        self.show_toast(msg, false);
                    }
                    Err(e) => {
                        self.last_extract_error = Some(e.clone());
                        self.show_toast(format!("Failed loading extracted catalog: {}", e), true);
                    }
                }
            }
            Err(e) => {
                self.last_extract_error = Some(e.clone());
                self.show_toast(format!("Asset extraction failed: {}", e), true);
            }
        }
    }

    pub fn browse_for_profile(&mut self) {
        let mut dlg = rfd::FileDialog::new()
            .set_title("Select FTL Multiverse Profile Save (hs_mv_prof.sav)")
            .add_filter("FTL Profile Save (*.sav)", &["sav"])
            .set_file_name("hs_mv_prof.sav");
        if self.paths.documents_save_dir.exists() {
            dlg = dlg.set_directory(&self.paths.documents_save_dir);
        } else if self.paths.reference_save_dir.exists() {
            dlg = dlg.set_directory(&self.paths.reference_save_dir);
        }
        if let Some(picked) = dlg.pick_file() {
            self.load_profile_from(&picked);
            self.load_continue_state();
            self.show_toast(format!("Loaded profile: {}", picked.display()), false);
        }
    }

    pub fn open_active_save_folder(&self) {
        if let Some(dir) = self.active_save_path.parent() {
            if dir.exists() {
                let _ = Command::new("explorer.exe").arg(dir).spawn();
            }
        }
    }

    pub fn execute_confirmed_action(&mut self, action: ConfirmAction, ctx: &egui::Context) {
        match action {
            ConfirmAction::UnlockPage(page_idx) => {
                if let Some(page) = self.catalog.data.pages.get(page_idx).cloned() {
                    self.push_profile_undo(format!("Unlock {}", page.title));
                    for ship in page.slots.iter().flatten() {
                        for v in &ship.variants {
                            self.set_variant_unlocked(&v.id, true);
                        }
                    }
                    self.show_toast(format!("Unlocked all ships on {}", page.title), false);
                }
            }
            ConfirmAction::UnlockAllTypeA => {
                self.push_profile_undo("Unlock All Type A Cruisers");
                let ids: Vec<String> = self.catalog.all_ships.iter().map(|s| s.id.clone()).collect();
                for id in ids {
                    self.set_variant_unlocked(&id, true);
                }
                self.show_toast("Unlocked Type A layout for all 133 cruisers!", false);
            }
            ConfirmAction::UnlockAllShips => {
                self.push_profile_undo("Unlock All 342 Ships");
                let ids: Vec<String> = self
                    .catalog
                    .all_ships
                    .iter()
                    .flat_map(|s| s.variants.iter().map(|v| v.id.clone()))
                    .collect();
                for id in ids {
                    self.set_variant_unlocked(&id, true);
                }
                self.show_toast(
                    "Unlocked all 342 ship layouts (Type A, B, and C)!",
                    false,
                );
            }
            ConfirmAction::LockAllShips => {
                self.push_profile_undo("Lock All Ships");
                self.unlocked_set.clear();
                self.unlocked_set.insert("PLAYER_SHIP_MVKESTREL".to_string());
                self.is_dirty = true;
                self.show_toast("Locked all ships except the starter MV Kestrel.", false);
            }
            ConfirmAction::UnlockAllBoons => {
                self.push_profile_undo("Unlock All Achievements & Boons");
                let secs = self.catalog.data.achievement_sections.clone();
                for sec in &secs {
                    for item in &sec.items {
                        set_achievement_unlocked(item, &mut self.prof, true);
                    }
                }
                let keys: Vec<String> = self.prof.meta_variables.keys().cloned().collect();
                for k in keys {
                    if k.contains("boon") {
                        self.prof.meta_variables.insert(k, 1);
                    }
                }
                self.is_dirty = true;
                self.show_toast(
                    "Unlocked all Custom Achievements, Renegades, Transports & Judge Boons!",
                    false,
                );
            }
            ConfirmAction::ResetAllBoons => {
                self.push_profile_undo("Reset All Achievements & Boons");
                for sec in &self.catalog.data.achievement_sections {
                    for item in &sec.items {
                        set_achievement_unlocked(item, &mut self.prof, false);
                    }
                }
                let keys: Vec<String> = self.prof.meta_variables.keys().cloned().collect();
                for k in keys {
                    if k.contains("boon") {
                        self.prof.meta_variables.insert(k, 0);
                    }
                }
                self.is_dirty = true;
                self.show_toast("Reset Custom Achievements & Boons.", false);
            }
            ConfirmAction::ToggleBoonSection { section_idx, unlock } => {
                if let Some(sec) = self.catalog.data.achievement_sections.get(section_idx).cloned() {
                    self.push_profile_undo(format!(
                        "{} Section: {}",
                        if unlock { "Unlock" } else { "Reset" },
                        sec.title
                    ));
                    for item in &sec.items {
                        set_achievement_unlocked(item, &mut self.prof, unlock);
                    }
                    self.is_dirty = true;
                    self.show_toast(
                        format!(
                            "{} all {} items in {}.",
                            if unlock { "Unlocked" } else { "Reset" },
                            sec.items.len(),
                            sec.title
                        ),
                        false,
                    );
                }
            }
            ConfirmAction::ApplyPreset(key) => {
                self.execute_preset_now(&key);
            }
            ConfirmAction::ReloadProfile => {
                let p = self.active_save_path.clone();
                self.load_profile_from(&p);
                self.show_toast(format!("Reloaded profile from disk: {}", p.display()), false);
            }
            ConfirmAction::SwitchProfilePath(target) => {
                self.load_profile_from(&target);
                self.load_continue_state();
                self.show_toast(format!("Switched active save to: {}", target.display()), false);
            }
            ConfirmAction::BrowseProfile => {
                self.browse_for_profile();
            }
            ConfirmAction::RestoreProfileBackup(bak_path, bak_name) => {
                match restore_profile_backup(&self.active_save_path, &bak_path) {
                    Ok(_) => {
                        let p = self.active_save_path.clone();
                        self.load_profile_from(&p);
                        self.show_backups_modal = false;
                        self.show_toast(format!("Restored profile from backup: {}", bak_name), false);
                    }
                    Err(e) => self.show_toast(format!("Restore failed: {}", e), true),
                }
            }
            ConfirmAction::ForceSaveProfile => {
                self.save_profile(true);
            }
            ConfirmAction::ReloadContinue => {
                self.load_continue_state();
                self.show_toast("Reloaded active run from disk.", false);
            }
            ConfirmAction::RestoreContinueBackup(bak_path, bak_name) => {
                match restore_continue_backup(&self.continue_path, &bak_path) {
                    Ok(_) => {
                        self.load_continue_state();
                        self.show_continue_backups_modal = false;
                        self.show_toast(
                            format!("Restored active run from backup: {}", bak_name),
                            false,
                        );
                    }
                    Err(e) => self.show_toast(format!("Restore failed: {}", e), true),
                }
            }
            ConfirmAction::ForceSaveContinue => {
                self.save_continue(true);
            }
            ConfirmAction::ExitUnsaved => {
                self.allow_immediate_close = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
    }

    pub fn toggle_achievement_card(&mut self, sec_title: &str, item_id: &str) {
        let Some(item) = self.catalog.ach_by_id.get(item_id).cloned() else {
            return;
        };
        let currently_unlocked = crate::catalog::is_achievement_unlocked(
            &item,
            &self.prof.custom_achievements,
            &self.prof.meta_variables,
        );
        let will_unlock = !currently_unlocked;
        self.push_profile_undo(format!(
            "{} {}",
            if will_unlock { "Unlock" } else { "Lock" },
            if item.name.is_empty() { &item.id } else { &item.name }
        ));
        set_achievement_unlocked(&item, &mut self.prof, will_unlock);
        self.is_dirty = true;

        let linked_ships = self
            .catalog
            .ach_to_ships
            .get(&item.id)
            .cloned()
            .unwrap_or_default();
        if will_unlock && !linked_ships.is_empty() && !is_renegade_achievement(&item.id) {
            let any_locked = linked_ships.iter().any(|sid| !self.is_variant_unlocked(sid));
            if any_locked {
                self.open_quest_unlock_modal(QuestItem {
                    id: format!("ACH_PROMPT_{}", item.id),
                    title: format!("{} ({})", item.name, sec_title),
                    category: QuestCategory::Faction,
                    cat_label: format!("{} COMPLETED", sec_title.to_ascii_uppercase()),
                    condition: item.desc.clone(),
                    event_code: format!("ACHIEVEMENT :: {}", item.id),
                    narrative: String::new(),
                    primary_variant_id: linked_ships.first().cloned(),
                    ship_ids: linked_ships,
                    ships_optional: false,
                    quest_badge_key: None,
                    achievements: vec![item.id.clone()],
                    meta_variables: if item.variable.is_empty() {
                        Vec::new()
                    } else {
                        vec![item.variable.clone()]
                    },
                    newly_won_ship_ids: Vec::new(),
                    victory_type: "flagship".to_string(),
                    search_haystack: String::new(),
                });
            }
        }
    }

    pub fn toggle_victory_ribbon(&mut self, ship_idx: usize, variant_code: &str, vt_key: &str, vt_label: &str) {
        let Some(ship) = self.catalog.all_ships.get(ship_idx).cloned() else {
            return;
        };
        let Some(v_obj) = ship
            .variants
            .iter()
            .find(|v| v.variant == variant_code)
            .or_else(|| ship.variants.first())
            .cloned()
        else {
            return;
        };
        let vic_key = if ship.split_victory {
            v_obj.id.clone()
        } else {
            ship.id.clone()
        };

        self.prof.ensure_canonical_type_victories();
        let is_earned = self
            .prof
            .type_victories
            .get(vt_key)
            .map(|m| m.contains_key(&vic_key))
            .unwrap_or(false);

        self.push_profile_undo(format!("Toggle {} ({})", vt_label, v_obj.ship_class));
        if is_earned {
            if let Some(m) = self.prof.type_victories.get_mut(vt_key) {
                m.shift_remove(&vic_key);
            }
            let any_left = VICTORY_TYPES.iter().any(|t| {
                self.prof
                    .type_victories
                    .get(t.key)
                    .map(|m| m.contains_key(&vic_key))
                    .unwrap_or(false)
            });
            if !any_left {
                self.prof.ship_victories.shift_remove(&vic_key);
            }
            self.is_dirty = true;
        } else {
            let win_candidates = vec![vic_key.clone(), v_obj.id.clone(), ship.id.clone()];
            let cascades = self.catalog.find_cascades(
                &self.unlocked_set,
                &self.prof.ship_victories,
                &self.prof.type_victories,
                &[],
                &win_candidates,
                vt_key,
            );

            self.prof
                .type_victories
                .entry(vt_key.to_string())
                .or_default()
                .insert(vic_key.clone(), 2);
            self.prof.ship_victories.insert(vic_key, 2);
            self.is_dirty = true;

            if !cascades.is_empty() {
                let ids: Vec<String> = cascades.into_iter().map(|c| c.variant_id).collect();
                self.open_cascade_modal_for_ships(
                    format!("{} Achieved with {}!", vt_label, v_obj.ship_class),
                    "VICTORY MILESTONE UNLOCK".to_string(),
                    format!(
                        "Recording a {} with {} ({}) satisfies the unlock condition for {} ship(s)!",
                        vt_label,
                        v_obj.ship_class,
                        v_obj.name,
                        ids.len()
                    ),
                    ids,
                );
            }
        }
    }
}

impl eframe::App for TrainerApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if !self.theme_initialized {
            apply_ftl_theme(ctx);
            self.theme_initialized = true;
        }
        if (self.applied_ui_scale - self.ui_scale).abs() > 0.001 {
            ctx.set_zoom_factor(self.ui_scale * BASE_ZOOM_MULTIPLIER);
            self.applied_ui_scale = self.ui_scale;
        }
        self.textures.poll_uploads(ctx);

        // Intercept window close if there are unsaved edits
        if ctx.input(|i| i.viewport().close_requested())
            && !self.allow_immediate_close
            && (self.is_dirty || self.continue_dirty)
        {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.confirm_dialog = Some(ConfirmDialog {
                title: "Unsaved Changes".to_string(),
                message: "You have unsaved edits in memory that have not been written to disk yet. Quit without saving?".to_string(),
                confirm_label: "QUIT WITHOUT SAVING".to_string(),
                danger: true,
                action: ConfirmAction::ExitUnsaved,
            });
        }

        // Global keyboard shortcuts (Ctrl+S, Ctrl+Z, Ctrl+/-/0, Esc, ArrowLeft/ArrowRight)
        let ctrl_s = ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::S));
        let ctrl_z = ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::Z));
        let ctrl_plus = ctx.input(|i| {
            i.modifiers.command
                && (i.key_pressed(egui::Key::Plus) || i.key_pressed(egui::Key::Equals))
        });
        let ctrl_minus = ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::Minus));
        let ctrl_zero = ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::Num0));
        let esc = ctx.input(|i| i.key_pressed(egui::Key::Escape));
        let left = ctx.input(|i| i.key_pressed(egui::Key::ArrowLeft));
        let right = ctx.input(|i| i.key_pressed(egui::Key::ArrowRight));
        let typing = ctx.wants_keyboard_input();

        if ctrl_s {
            if self.active_tab == ActiveTab::Continue && self.continue_run.is_some() {
                self.save_continue(false);
            } else {
                self.save_profile(false);
            }
        } else if ctrl_z && !typing && !self.any_modal_open() {
            if self.active_tab == ActiveTab::Continue && self.continue_run.is_some() {
                self.undo_last_continue();
            } else {
                self.undo_last_profile();
            }
        } else if ctrl_plus && !typing {
            self.set_ui_scale(self.ui_scale + 0.05);
        } else if ctrl_minus && !typing {
            self.set_ui_scale(self.ui_scale - 0.05);
        } else if ctrl_zero && !typing {
            self.set_ui_scale(1.0);
        } else if esc && self.any_modal_open() {
            self.close_all_modals();
        } else if !typing && !self.any_modal_open() && self.active_tab == ActiveTab::Ships {
            if left {
                self.set_page(self.current_page as isize - 1);
            } else if right {
                self.set_page(self.current_page as isize + 1);
            }
        }

        // Prune expired toasts (> 4s)
        self.toasts.retain(|t| t.created.elapsed().as_secs_f32() < 4.2);
        if !self.toasts.is_empty() {
            ctx.request_repaint_after(std::time::Duration::from_millis(200));
        }

        crate::ui_tabs::render_main_ui(self, ctx);
        crate::ui_modals::render_modals_and_toasts(self, ctx);
    }
}

fn settings_file_path(app_root: &Path) -> PathBuf {
    app_root.join("trainer_settings.json")
}

fn load_trainer_settings(app_root: &Path) -> TrainerSettings {
    let p = settings_file_path(app_root);
    fs::read_to_string(&p)
        .ok()
        .and_then(|s| serde_json::from_str::<TrainerSettings>(&s).ok())
        .unwrap_or_default()
}

fn save_trainer_settings(app_root: &Path, settings: &TrainerSettings) {
    let p = settings_file_path(app_root);
    if let Ok(json) = serde_json::to_string_pretty(settings) {
        let _ = fs::write(&p, json);
    }
}
