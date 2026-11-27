use crate::save_continue::ContinueSave;
use crate::save_profile::HsProfile;
use chrono::{DateTime, Local};
use std::env;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

#[derive(Debug, Clone)]
pub struct BackupEntry {
    pub name: String,
    pub full_path: PathBuf,
    pub size: u64,
    pub date_str: String,
    pub modified: SystemTime,
}

#[derive(Debug, Clone)]
pub struct SavePaths {
    pub app_root: PathBuf,
    pub proj_root: PathBuf,
    pub documents_save_dir: PathBuf,
    pub reference_save_dir: PathBuf,
}

impl SavePaths {
    pub fn discover() -> Self {
        let exe_dir = env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|d| d.to_path_buf()))
            .unwrap_or_else(|| env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));

        let candidates = [
            exe_dir.join("app"),
            exe_dir.join("..").join("app"),
            exe_dir.join("..").join("..").join("app"),
            env::current_dir()
                .unwrap_or_else(|_| PathBuf::from("."))
                .join("app"),
        ];

        let app_root = candidates
            .into_iter()
            .find(|p| p.join("ships_data.json").exists() || p.join("assets").exists())
            .map(|p| fs::canonicalize(&p).unwrap_or(p))
            .unwrap_or_else(|| exe_dir.join("app"));

        let proj_root = app_root
            .parent()
            .map(|p| p.to_path_buf())
            .unwrap_or_else(|| exe_dir.clone());

        let user_profile = env::var("USERPROFILE").unwrap_or_else(|_| ".".to_string());
        let documents_save_dir = PathBuf::from(user_profile)
            .join("Documents")
            .join("My Games")
            .join("FasterThanLight");

        let reference_save_dir = documents_save_dir.clone();

        Self {
            app_root,
            proj_root,
            documents_save_dir,
            reference_save_dir,
        }
    }

    pub fn ensure_documents_initialized(&self) {
        let doc_prof = self.documents_save_dir.join("hs_mv_prof.sav");
        let ref_prof = self.reference_save_dir.join("hs_mv_prof.sav");
        if !doc_prof.exists() && ref_prof.exists() {
            let _ = fs::create_dir_all(&self.documents_save_dir);
            if let Ok(entries) = fs::read_dir(&self.reference_save_dir) {
                for entry in entries.flatten() {
                    let src = entry.path();
                    if src.is_file() {
                        if let Some(fname) = src.file_name() {
                            let dest = self.documents_save_dir.join(fname);
                            if !dest.exists() {
                                let _ = fs::copy(&src, &dest);
                            }
                        }
                    }
                }
            }
        }
    }

    pub fn default_active_save_path(&self) -> PathBuf {
        self.ensure_documents_initialized();
        let doc_prof = self.documents_save_dir.join("hs_mv_prof.sav");
        let ref_prof = self.reference_save_dir.join("hs_mv_prof.sav");
        if doc_prof.exists() {
            doc_prof
        } else if ref_prof.exists() {
            ref_prof
        } else {
            doc_prof
        }
    }
}

pub fn format_system_time(st: SystemTime) -> String {
    let dt: DateTime<Local> = st.into();
    dt.format("%Y-%m-%d %H:%M:%S").to_string()
}

pub fn file_meta_info(path: &Path) -> (u64, Option<SystemTime>, String) {
    match fs::metadata(path) {
        Ok(m) => {
            let size = m.len();
            let mtime = m.modified().ok();
            let s = mtime.map(format_system_time).unwrap_or_default();
            (size, mtime, s)
        }
        Err(_) => (0, None, String::new()),
    }
}

pub fn check_external_modification(path: &Path, loaded_mtime: Option<SystemTime>) -> bool {
    let Some(expected) = loaded_mtime else {
        return false;
    };
    let Ok(meta) = fs::metadata(path) else {
        return false;
    };
    let Ok(actual) = meta.modified() else {
        return false;
    };
    actual != expected
}

pub fn create_profile_backup(target_path: &Path) -> io::Result<String> {
    if !target_path.exists() {
        return Ok(String::new());
    }
    let dir = target_path.parent().unwrap_or_else(|| Path::new("."));
    let backup_dir = dir.join("backups");
    fs::create_dir_all(&backup_dir)?;

    let standard_backup = dir.join("hs_mv_prof_backup.sav");
    fs::copy(target_path, &standard_backup)?;

    let stamp = Local::now().format("%Y%m%d_%H%M%S_%3f").to_string();
    let stamped_name = format!("hs_mv_prof_{}.sav.bak", stamp);
    let stamped_path = backup_dir.join(&stamped_name);
    fs::copy(target_path, &stamped_path)?;

    prune_backups(&backup_dir, "hs_mv_prof_", 100);
    Ok(stamped_name)
}

pub fn create_continue_backup(cont_path: &Path) -> io::Result<String> {
    if !cont_path.exists() {
        return Ok(String::new());
    }
    let dir = cont_path.parent().unwrap_or_else(|| Path::new("."));
    let backup_dir = dir.join("backups");
    fs::create_dir_all(&backup_dir)?;

    let standard_backup = dir.join("hs_mv_continue_backup.sav");
    fs::copy(cont_path, &standard_backup)?;

    let stamp = Local::now().format("%Y%m%d_%H%M%S_%3f").to_string();
    let stamped_name = format!("hs_mv_continue_{}.sav.bak", stamp);
    let stamped_path = backup_dir.join(&stamped_name);
    fs::copy(cont_path, &stamped_path)?;

    prune_backups(&backup_dir, "hs_mv_continue_", 100);
    Ok(stamped_name)
}

fn prune_backups(backup_dir: &Path, prefix: &str, keep: usize) {
    let Ok(rd) = fs::read_dir(backup_dir) else {
        return;
    };
    let mut files: Vec<(PathBuf, SystemTime)> = rd
        .flatten()
        .filter_map(|e| {
            let p = e.path();
            let name = p.file_name()?.to_str()?;
            if name.starts_with(prefix) && name.ends_with(".sav.bak") {
                let mt = e.metadata().ok()?.modified().ok()?;
                Some((p, mt))
            } else {
                None
            }
        })
        .collect();
    files.sort_by(|a, b| b.1.cmp(&a.1));
    for (old_path, _) in files.into_iter().skip(keep) {
        let _ = fs::remove_file(old_path);
    }
}

pub fn list_profile_backups(target_path: &Path) -> Vec<BackupEntry> {
    list_backups_internal(target_path, "hs_mv_prof_backup.sav", "hs_mv_prof_")
}

pub fn list_continue_backups(cont_path: &Path) -> Vec<BackupEntry> {
    list_backups_internal(cont_path, "hs_mv_continue_backup.sav", "hs_mv_continue_")
}

fn list_backups_internal(base_file: &Path, std_backup_name: &str, prefix: &str) -> Vec<BackupEntry> {
    let mut out = Vec::new();
    let Some(dir) = base_file.parent() else {
        return out;
    };

    let std_bak = dir.join(std_backup_name);
    if let Ok(meta) = fs::metadata(&std_bak) {
        if let Ok(modified) = meta.modified() {
            out.push(BackupEntry {
                name: std_backup_name.to_string(),
                full_path: std_bak,
                size: meta.len(),
                date_str: format_system_time(modified),
                modified,
            });
        }
    }

    let backup_dir = dir.join("backups");
    if let Ok(rd) = fs::read_dir(&backup_dir) {
        let mut stamped: Vec<BackupEntry> = rd
            .flatten()
            .filter_map(|e| {
                let p = e.path();
                let name = p.file_name()?.to_str()?.to_string();
                if name.starts_with(prefix) && name.ends_with(".bat") {
                    return None;
                }
                if name.starts_with(prefix) && name.ends_with(".bak") {
                    let meta = e.metadata().ok()?;
                    let modified = meta.modified().ok()?;
                    Some(BackupEntry {
                        name,
                        full_path: p,
                        size: meta.len(),
                        date_str: format_system_time(modified),
                        modified,
                    })
                } else {
                    None
                }
            })
            .collect();
        stamped.sort_by(|a, b| b.modified.cmp(&a.modified));
        out.extend(stamped);
    }

    out
}

pub fn save_profile_verified(target_path: &Path, prof: &HsProfile) -> io::Result<(String, usize)> {
    if let Some(dir) = target_path.parent() {
        fs::create_dir_all(dir)?;
    }
    let backup_name = create_profile_backup(target_path)?;
    let bytes = prof.serialize();

    let tmp_path = target_path.with_extension("sav.tmp");
    fs::write(&tmp_path, &bytes)?;
    if let Err(verify_err) = HsProfile::load(&tmp_path) {
        let _ = fs::remove_file(&tmp_path);
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!(
                "Serialized profile failed verification; original file left untouched: {}",
                verify_err
            ),
        ));
    }

    if target_path.exists() {
        fs::remove_file(target_path)?;
    }
    fs::rename(&tmp_path, target_path)?;

    // Ensure companion hs_mv_version.sav exists (int32 = 4)
    if target_path
        .file_name()
        .and_then(|s| s.to_str())
        .map(|s| s.eq_ignore_ascii_case("hs_mv_prof.sav"))
        .unwrap_or(false)
    {
        if let Some(dir) = target_path.parent() {
            let version_path = dir.join("hs_mv_version.sav");
            if !version_path.exists() {
                let _ = fs::write(&version_path, 4_i32.to_le_bytes());
            }
        }
    }

    Ok((backup_name, bytes.len()))
}

pub fn restore_profile_backup(target_path: &Path, backup_path: &Path) -> io::Result<HsProfile> {
    let backup_bytes = fs::read(backup_path)?;
    let tmp_restore = target_path.with_extension("sav.tmp");
    fs::write(&tmp_restore, &backup_bytes)?;
    if let Err(verify_err) = HsProfile::load(&tmp_restore) {
        let _ = fs::remove_file(&tmp_restore);
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!(
                "Backup is not a valid hs_mv_prof.sav; live save left untouched: {}",
                verify_err
            ),
        ));
    }

    let _ = create_profile_backup(target_path)?;
    if target_path.exists() {
        fs::remove_file(target_path)?;
    }
    fs::rename(&tmp_restore, target_path)?;
    HsProfile::load(target_path)
}

pub fn save_continue_verified(cont_path: &Path, cs: &ContinueSave) -> io::Result<(String, usize)> {
    let backup_name = create_continue_backup(cont_path)?;
    let bytes = cs.serialize();

    let tmp_path = cont_path.with_extension("sav.tmp");
    fs::write(&tmp_path, &bytes)?;
    if let Err(verify_err) = ContinueSave::load(&tmp_path) {
        let _ = fs::remove_file(&tmp_path);
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!(
                "Serialized continue.sav failed verification; original file left untouched: {}",
                verify_err
            ),
        ));
    }

    if cont_path.exists() {
        fs::remove_file(cont_path)?;
    }
    fs::rename(&tmp_path, cont_path)?;
    Ok((backup_name, bytes.len()))
}

pub fn restore_continue_backup(cont_path: &Path, backup_path: &Path) -> io::Result<ContinueSave> {
    let backup_bytes = fs::read(backup_path)?;
    let tmp_restore = cont_path.with_extension("sav.tmp");
    fs::write(&tmp_restore, &backup_bytes)?;
    if let Err(verify_err) = ContinueSave::load(&tmp_restore) {
        let _ = fs::remove_file(&tmp_restore);
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!(
                "Backup is not a valid hs_mv_continue.sav; active run left untouched: {}",
                verify_err
            ),
        ));
    }

    let _ = create_continue_backup(cont_path)?;
    if cont_path.exists() {
        fs::remove_file(cont_path)?;
    }
    fs::rename(&tmp_restore, cont_path)?;
    ContinueSave::load(cont_path)
}
