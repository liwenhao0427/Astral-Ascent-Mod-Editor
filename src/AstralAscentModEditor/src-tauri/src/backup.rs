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
///
/// v1.2.1 起把 `module_list::MODULES` 里声明的全部数据表也算进来 ——
/// 此前只覆盖 11 个文件，模块化页面新增的表（等级曲线、太阳碎片奖励、光环书、
/// 寄存器数值、赐福表……）从来没被备份过，「还原全部」自然也还原不到。
pub(crate) fn managed_files() -> Vec<&'static str> {
    let mut files = params::managed_files();
    for file in crate::catalog::MANAGED_FILES {
        if !files.contains(file) {
            files.push(file);
        }
    }
    for file in crate::module_list::module_files() {
        if !files.contains(&file) {
            files.push(file);
        }
    }
    files.sort_unstable();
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

    // 先把原版副本补齐（已存在的不覆盖）：老版本只备份了 11 个文件，
    // 模块化页面新增的表从来没进过 `initial`，「还原全部」也就还原不到它们。
    ensure_initial_complete(game_dir)?;

    for file in managed_files() {
        if !game_data::data_path(game_dir, file).is_file() {
            // 个别文件在新版游戏里可能被移除，跳过而不是让整次初始化失败。
            continue;
        }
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
    Ok(baseline)
}

/// 把全部受管文件补进 `mods/backup/initial/`（**已存在的不会被覆盖**），并刷新 meta 清单。
///
/// 写盘前必须调用：`initial` 是「原版内容」的唯一来源 —— 缺了某张表时
/// `load_source()` 只能退回读磁盘现状（等于把用户改过的状态当成原版），
/// 而「还原全部」也覆盖不到那张表。
pub fn ensure_initial_complete(game_dir: &Path) -> Result<(), String> {
    for file in managed_files() {
        if game_data::data_path(game_dir, file).is_file() {
            ensure_initial_file(game_dir, file)?;
        }
    }
    write_initial_meta(game_dir)
}

/// 重写 `mods/backup/initial/meta.json`，文件清单以目录内容为准。
fn write_initial_meta(game_dir: &Path) -> Result<(), String> {
    let dir = backup_dir(game_dir).join(INITIAL_ID);
    let mut files: Vec<String> = Vec::new();
    if let Ok(entries) = fs::read_dir(&dir) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if name.ends_with(".json") && name != "meta.json" {
                files.push(name);
            }
        }
    }
    files.sort();
    let meta = BackupMeta {
        id: INITIAL_ID.to_string(),
        created: read_meta(&dir).map(|m| m.created).unwrap_or_else(now_secs),
        note: "初始化（原始文件）".to_string(),
        files,
    };
    let text = serde_json::to_string_pretty(&meta).map_err(|e| e.to_string())?;
    fs::write(dir.join("meta.json"), text).map_err(|e| format!("写入备份信息失败：{e}"))
}

fn backup_dir(game_dir: &Path) -> PathBuf {
    game_dir.join(BACKUP_REL.replace('/', "\\"))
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

#[cfg(test)]
mod tests {
    use super::*;

    /// 备份 / 基准 / 还原必须覆盖全部模块会写的文件。
    ///
    /// 早先 `managed_files()` 只列了参数页 + 旧数据 Mod 页面的 11 个文件，
    /// 模块化页面新增的表（等级曲线、太阳碎片奖励、光环书……）从来没被备份过 ——
    /// 于是「还原全部」还原不到它们，`load_source()` 也只能退回读磁盘现状。
    #[test]
    fn managed_files_covers_every_module_file() {
        let managed = managed_files();
        for file in crate::module_list::module_files() {
            assert!(
                managed.contains(&file),
                "{file} 不在备份范围内，「还原全部」还原不到它"
            );
        }
        for file in [
            "array_playerstartingvalues.json",
            "dictionary_globalvalues.json",
            "array_levelcurve.json",
            "array_capybara.json",
            "array_relicsbook.json",
            "dictionary_registervalues.json",
        ] {
            assert!(managed.contains(&file), "{file} 应受备份管理");
        }
    }

    /// `init_baseline` 要能把老版本遗漏的文件补进 `initial` 备份，并刷新 meta 清单。
    #[test]
    fn init_baseline_backfills_missing_initial_files() {
        let src = std::path::Path::new(r"E:/project/Astral.Ascent.Build.25134351");
        if !src.is_dir() {
            return;
        }
        let tmp = std::env::temp_dir().join("aa_editor_backfill_test");
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp).unwrap();

        // 只放三个受管文件，模拟「游戏目录 + 一个只备份了部分文件的旧 initial 目录」。
        let files = [
            "array_playerstartingvalues.json",
            "array_levelcurve.json",
            "array_capybara.json",
        ];
        for f in files {
            fs::copy(src.join(f), tmp.join(f)).unwrap();
        }
        let initial = tmp.join("mods").join("backup").join("initial");
        fs::create_dir_all(&initial).unwrap();
        fs::copy(tmp.join(files[0]), initial.join(files[0])).unwrap();

        init_baseline(&tmp).expect("初始化基准应成功（缺失的受管文件应被跳过）");

        for f in files {
            assert!(initial.join(f).is_file(), "{f} 没被补进 initial 备份");
        }
        let meta = read_meta(&initial).expect("应写出 meta.json");
        assert!(
            meta.files.contains(&files[1].to_string()),
            "meta 的文件清单不完整：{:?}",
            meta.files
        );
        let _ = fs::remove_dir_all(&tmp);
    }
}
