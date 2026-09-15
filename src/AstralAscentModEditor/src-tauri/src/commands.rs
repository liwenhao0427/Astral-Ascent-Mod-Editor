//! 暴露给前端的 Tauri 命令。

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::backup::{self, BackupMeta};
use crate::game_data;
use crate::params;

#[derive(Serialize)]
pub struct ParamState {
    pub id: String,
    pub group: String,
    pub label: String,
    pub hint: String,
    pub is_int: bool,
    pub present: bool,
    pub current: Option<f64>,
    pub baseline: Option<f64>,
    pub changed: bool,
}

#[derive(Serialize)]
pub struct FileState {
    pub file: String,
    pub exists: bool,
    pub signature: Option<String>,
    pub baseline_signature: Option<String>,
    pub structure_changed: bool,
    pub error: Option<String>,
}

#[derive(Serialize)]
pub struct VerifyReport {
    pub has_baseline: bool,
    pub ok: bool,
    pub message: String,
    pub missing: Vec<String>,
    pub files: Vec<FileState>,
    pub params: Vec<ParamState>,
}

#[derive(Serialize)]
pub struct ApplyResult {
    pub ok: bool,
    pub message: String,
    pub backup_id: Option<String>,
    pub written: usize,
    pub skipped: Vec<String>,
}

fn ensure_game_dir(game_dir: &str) -> Result<PathBuf, String> {
    let dir = PathBuf::from(game_dir);
    if !dir.is_dir() {
        return Err(format!("目录不存在：{game_dir}"));
    }
    if !dir.join("Astral Ascent.exe").is_file() {
        return Err("这个目录里没有 Astral Ascent.exe，请选择游戏根目录".to_string());
    }
    Ok(dir)
}

#[tauri::command]
pub fn detect_game_dir() -> Option<String> {
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            candidates.push(dir.to_path_buf());
            // exe 放在游戏目录的上一级时也能命中。
            if let Some(parent) = dir.parent() {
                candidates.push(parent.to_path_buf());
            }
        }
    }
    if let Ok(cwd) = std::env::current_dir() {
        candidates.push(cwd);
    }
    candidates
        .into_iter()
        .find(|dir| dir.join("Astral Ascent.exe").is_file())
        .map(|dir| dir.to_string_lossy().to_string())
}

#[tauri::command]
pub fn verify(game_dir: String) -> Result<VerifyReport, String> {
    let dir = ensure_game_dir(&game_dir)?;
    let baseline = backup::load_baseline(&dir);

    let mut files = Vec::new();
    let mut params_state = Vec::new();
    let mut missing = Vec::new();

    for file in params::managed_files() {
        let path = game_data::data_path(&dir, file);
        let baseline_signature = baseline
            .as_ref()
            .and_then(|b| b.signatures.get(file).cloned());

        match game_data::load(&dir, file) {
            Ok(root) => {
                let signature = game_data::signature(&root);
                let structure_changed = baseline_signature
                    .as_ref()
                    .map(|expected| *expected != signature)
                    .unwrap_or(false);
                files.push(FileState {
                    file: file.to_string(),
                    exists: true,
                    signature: Some(signature),
                    baseline_signature,
                    structure_changed,
                    error: None,
                });

                for def in params::PARAMS.iter().filter(|p| p.file == file) {
                    let current = game_data::read(&root, def.loc);
                    let base = baseline
                        .as_ref()
                        .and_then(|b| b.values.get(def.id).copied());
                    if current.is_none() {
                        missing.push(def.label.to_string());
                    }
                    params_state.push(ParamState {
                        id: def.id.to_string(),
                        group: def.group.to_string(),
                        label: def.label.to_string(),
                        hint: def.hint.to_string(),
                        is_int: def.is_int,
                        present: current.is_some(),
                        current,
                        baseline: base,
                        changed: match (current, base) {
                            (Some(a), Some(b)) => (a - b).abs() > f64::EPSILON,
                            _ => false,
                        },
                    });
                }
            }
            Err(err) => {
                files.push(FileState {
                    file: file.to_string(),
                    exists: path.is_file(),
                    signature: None,
                    baseline_signature,
                    structure_changed: false,
                    error: Some(err),
                });
            }
        }
    }

    // 界面按 params::GROUPS 的顺序展示分组卡片。
    let group_order = |group: &str| {
        params::GROUPS
            .iter()
            .position(|g| *g == group)
            .unwrap_or(usize::MAX)
    };
    params_state.sort_by_key(|p| group_order(&p.group));

    let ok = missing.is_empty() && files.iter().all(|f| f.error.is_none());
    let message = if baseline.is_none() {
        "尚未初始化基准：点「初始化基准」以记录当前游戏数据的原值并备份".to_string()
    } else if !ok {
        format!("有 {} 项在当前游戏数据中找不到，已自动禁用（可能是游戏版本变化）", missing.len())
    } else {
        "数据文件与基准一致，全部可编辑".to_string()
    };

    Ok(VerifyReport {
        has_baseline: baseline.is_some(),
        ok,
        message,
        missing,
        files,
        params: params_state,
    })
}

#[tauri::command]
pub fn init_baseline(game_dir: String) -> Result<VerifyReport, String> {
    let dir = ensure_game_dir(&game_dir)?;
    backup::init_baseline(&dir)?;
    verify(game_dir)
}

#[tauri::command]
pub fn apply(game_dir: String, values: HashMap<String, f64>) -> Result<ApplyResult, String> {
    let dir = ensure_game_dir(&game_dir)?;

    if backup::load_baseline(&dir).is_none() {
        backup::init_baseline(&dir)?;
    }

    // 落盘前先留一份当前状态，方便撤销。
    let meta = backup::create_backup(&dir, "应用修改前")?;
    backup::rotate_backups(&dir, 10);

    // 按文件分组，每个文件只读写一次。
    let mut grouped: HashMap<&str, Vec<(&params::ParamDef, f64)>> = HashMap::new();
    let mut skipped = Vec::new();
    for (id, value) in &values {
        match params::find(id) {
            Some(def) => grouped.entry(def.file).or_default().push((def, *value)),
            None => skipped.push(id.clone()),
        }
    }

    let mut written = 0usize;
    for (file, items) in grouped {
        let mut root = game_data::load(&dir, file)?;
        for (def, value) in &items {
            if game_data::read(&root, def.loc).is_none() {
                skipped.push(def.label.to_string());
                continue;
            }
            game_data::write(&mut root, def.loc, *value, def.is_int)?;
            written += 1;
        }
        game_data::save(&dir, file, &root)?;
    }

    let message = if skipped.is_empty() {
        format!("已写入 {written} 项，改动会在下次启动游戏时生效")
    } else {
        format!("已写入 {written} 项；跳过 {} 项（当前版本无此键）", skipped.len())
    };

    Ok(ApplyResult {
        ok: true,
        message,
        backup_id: Some(meta.id),
        written,
        skipped,
    })
}

#[tauri::command]
pub fn list_backups(game_dir: String) -> Result<Vec<BackupMeta>, String> {
    let dir = ensure_game_dir(&game_dir)?;
    Ok(backup::list_backups(&dir))
}

#[tauri::command]
pub fn create_backup(game_dir: String, note: String) -> Result<BackupMeta, String> {
    let dir = ensure_game_dir(&game_dir)?;
    backup::create_backup(&dir, &note)
}

#[tauri::command]
pub fn restore_backup(game_dir: String, id: String) -> Result<String, String> {
    let dir = ensure_game_dir(&game_dir)?;
    let count = backup::restore_backup(&dir, &id)?;
    Ok(format!("已从备份 {id} 还原 {count} 个数据文件"))
}

#[tauri::command]
pub fn restore_all(game_dir: String) -> Result<String, String> {
    let dir = ensure_game_dir(&game_dir)?;
    let backups = backup::list_backups(&dir);
    let initial = backups
        .iter()
        .find(|b| b.id == "initial")
        .or_else(|| backups.last())
        .ok_or_else(|| "没有可用备份，无法还原".to_string())?;
    let count = backup::restore_backup(&dir, &initial.id)?;
    Ok(format!(
        "已还原到「{}」，共 {count} 个文件。重开游戏后完全恢复。",
        initial.note
    ))
}

#[tauri::command]
pub fn restore_param(game_dir: String, id: String) -> Result<String, String> {
    let dir = ensure_game_dir(&game_dir)?;
    let baseline = backup::load_baseline(&dir)
        .ok_or_else(|| "尚未初始化基准，无法单项还原".to_string())?;
    if backup::restore_param_to_baseline(&dir, &baseline, &id) {
        Ok("已还原该项的原始值".to_string())
    } else {
        Err("还原失败：基准里没有该项的原值".to_string())
    }
}

#[tauri::command]
pub fn reveal_in_explorer(path: String) -> Result<(), String> {
    let target = Path::new(&path);
    if !target.exists() {
        return Err("路径不存在".to_string());
    }
    std::process::Command::new("explorer")
        .arg(target)
        .spawn()
        .map_err(|e| format!("打开资源管理器失败：{e}"))?;
    Ok(())
}
