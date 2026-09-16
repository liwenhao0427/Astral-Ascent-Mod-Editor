//! 备份、还原与「基准指纹」。
//!
//! 基准（mods/baseline.json）记录受管文件的结构签名与各参数在**初始化那一刻**的原值，
//! 用于：① 判断键是否存在（版本适配）；② 标记哪些项已被修改；③ 结构大变时提示重新初始化。
//!
//! 备份目录 mods/backup/<时间戳>/ 保存受管文件的原始副本，用于完全还原。

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::game_data;
use crate::params;

/// 所有编辑器可能写入的数据文件。备份、基准和还原必须覆盖参数页之外的
/// 数据 Mod 文件，否则应用新页面后无法完整回滚。
fn managed_files() -> Vec<&'static str> {
    let mut files = params::managed_files();
    for file in crate::catalog::MANAGED_FILES {
        if !files.contains(file) {
            files.push(file);
        }
    }
    files
}

const BASELINE_REL: &str = "mods/baseline.json";
const BACKUP_REL: &str = "mods/backup";
const INITIAL_ID: &str = "initial";

#[derive(Serialize, Deserialize, Clone, Default)]
pub struct Baseline {
    pub created: u64,
    pub signatures: BTreeMap<String, String>,
    pub values: BTreeMap<String, f64>,
}

#[derive(Serialize, Deserialize, Clone, Default)]
pub struct BackupMeta {
    pub id: String,
    pub created: u64,
    pub note: String,
    pub files: Vec<String>,
}

pub fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn baseline_path(game_dir: &Path) -> PathBuf {
    game_dir.join(BASELINE_REL.replace('/', "\\"))
}

pub fn load_baseline(game_dir: &Path) -> Option<Baseline> {
    let text = fs::read_to_string(baseline_path(game_dir)).ok()?;
    serde_json::from_str(&text).ok()
}

pub fn save_baseline(game_dir: &Path, baseline: &Baseline) -> Result<(), String> {
    let path = baseline_path(game_dir);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("创建目录失败：{e}"))?;
    }
    let text = serde_json::to_string_pretty(baseline).map_err(|e| e.to_string())?;
    fs::write(&path, text).map_err(|e| format!("写入基准失败：{e}"))
}

/// 读取当前游戏数据，记录签名与各参数值，并创建 `initial` 备份（若尚不存在）。
pub fn init_baseline(game_dir: &Path) -> Result<Baseline, String> {
    let mut baseline = Baseline {
        created: now_secs(),
        ..Default::default()
    };

    for file in managed_files() {
        let root = game_data::load(game_dir, file)?;
        baseline
            .signatures
            .insert(file.to_string(), game_data::signature(&root));
        for param in params::PARAMS.iter().filter(|p| p.file == file) {
            if let Some(value) = game_data::read(&root, param.loc) {
                baseline.values.insert(param.id.to_string(), value);
            }
        }
    }

    save_baseline(game_dir, &baseline)?;
    if !backup_exists(game_dir, INITIAL_ID) {
        create_backup_with_id(game_dir, INITIAL_ID, "初始化（原始文件）")?;
    }
    Ok(baseline)
}

fn backup_dir(game_dir: &Path) -> PathBuf {
    game_dir.join(BACKUP_REL.replace('/', "\\"))
}

fn backup_exists(game_dir: &Path, id: &str) -> bool {
    backup_dir(game_dir).join(id).join("meta.json").is_file()
}

fn read_meta(dir: &Path) -> Option<BackupMeta> {
    let text = fs::read_to_string(dir.join("meta.json")).ok()?;
    serde_json::from_str(&text).ok()
}

pub fn create_backup(game_dir: &Path, note: &str) -> Result<BackupMeta, String> {
    let id = now_secs().to_string();
    create_backup_with_id(game_dir, &id, note)
}

fn create_backup_with_id(game_dir: &Path, id: &str, note: &str) -> Result<BackupMeta, String> {
    let dir = backup_dir(game_dir).join(id);
    fs::create_dir_all(&dir).map_err(|e| format!("创建备份目录失败：{e}"))?;

    let mut copied = Vec::new();
    for file in managed_files() {
        let source = game_data::data_path(game_dir, file);
        if !source.is_file() {
            continue;
        }
        fs::copy(&source, dir.join(file)).map_err(|e| format!("备份 {file} 失败：{e}"))?;
        copied.push(file.to_string());
    }

    let meta = BackupMeta {
        id: id.to_string(),
        created: now_secs(),
        note: note.to_string(),
        files: copied,
    };
    let text = serde_json::to_string_pretty(&meta).map_err(|e| e.to_string())?;
    fs::write(dir.join("meta.json"), text).map_err(|e| format!("写入备份信息失败：{e}"))?;
    Ok(meta)
}

pub fn list_backups(game_dir: &Path) -> Vec<BackupMeta> {
    let mut items = Vec::new();
    if let Ok(entries) = fs::read_dir(backup_dir(game_dir)) {
        for entry in entries.flatten() {
            if entry.path().is_dir() {
                if let Some(meta) = read_meta(&entry.path()) {
                    items.push(meta);
                }
            }
        }
    }
    items.sort_by(|a, b| b.created.cmp(&a.created));
    items
}

pub fn restore_backup(game_dir: &Path, id: &str) -> Result<usize, String> {
    let dir = backup_dir(game_dir).join(id);
    if !dir.is_dir() {
        return Err(format!("找不到备份 {id}"));
    }
    let mut restored = 0;
    for entry in fs::read_dir(&dir).map_err(|e| format!("读取备份目录失败：{e}"))? {
        let path = entry.map_err(|e| e.to_string())?.path();
        let name = match path.file_name().and_then(|n| n.to_str()) {
            Some(n) => n.to_string(),
            None => continue,
        };
        if name == "meta.json" || !name.ends_with(".json") {
            continue;
        }
        fs::copy(&path, game_dir.join(&name)).map_err(|e| format!("还原 {name} 失败：{e}"))?;
        restored += 1;
    }
    Ok(restored)
}

/// 应用前的安全备份；超过 10 个时删掉最旧的（保留 initial）。
pub fn rotate_backups(game_dir: &Path, keep: usize) {
    let backups = list_backups(game_dir);
    let mut removable: Vec<_> = backups.into_iter().filter(|b| b.id != INITIAL_ID).collect();
    if removable.len() <= keep {
        return;
    }
    removable.sort_by(|a, b| a.created.cmp(&b.created));
    for meta in removable.iter().take(removable.len() - keep) {
        let _ = fs::remove_dir_all(backup_dir(game_dir).join(&meta.id));
    }
}

/// 把某参数写回其基准原值。
pub fn restore_param_to_baseline(game_dir: &Path, baseline: &Baseline, id: &str) -> bool {
    let Some(def) = params::find(id) else {
        return false;
    };
    let Some(value) = baseline.values.get(id).copied() else {
        return false;
    };
    let Ok(mut root) = game_data::load(game_dir, def.file) else {
        return false;
    };
    if game_data::write(&mut root, def.loc, value, def.is_int).is_err() {
        return false;
    }
    game_data::save(game_dir, def.file, &root).is_ok()
}

/// 原始文件副本的位置（mods/backup/initial/<file>）。
pub fn initial_file(game_dir: &Path, file: &str) -> PathBuf {
    backup_dir(game_dir).join(INITIAL_ID).join(file)
}

/// 需要时把游戏当前文件补进 initial 备份（首次应用新功能时该文件可能还没被备份过）。
pub fn ensure_initial_file(game_dir: &Path, file: &str) -> Result<(), String> {
    let target = initial_file(game_dir, file);
    if target.is_file() {
        return Ok(());
    }
    let source = game_data::data_path(game_dir, file);
    if !source.is_file() {
        return Err(format!("游戏目录里找不到 {file}"));
    }
    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("创建备份目录失败：{e}"))?;
    }
    fs::copy(&source, &target).map_err(|e| format!("备份 {file} 失败：{e}"))?;
    Ok(())
}

/// 读取「原始版本」内容：优先用 initial 备份，没有才退回游戏当前文件。
///
/// 所有写入都以它为基础重新计算，这样取消勾选某项功能时也能干净地回到原版。
pub fn load_source(game_dir: &Path, file: &str) -> Result<serde_json::Value, String> {
    let initial = initial_file(game_dir, file);
    if initial.is_file() {
        let text = fs::read_to_string(&initial).map_err(|e| format!("读取原始备份失败：{e}"))?;
        return serde_json::from_str(&text).map_err(|e| format!("解析原始备份失败：{e}"));
    }
    game_data::load(game_dir, file)
}

/// 判断某文件当前是否已偏离原始版本。
pub fn is_modified(game_dir: &Path, file: &str) -> bool {
    let Ok(current) = game_data::load(game_dir, file) else {
        return false;
    };
    let Ok(source) = load_source(game_dir, file) else {
        return false;
    };
    current != source
}
