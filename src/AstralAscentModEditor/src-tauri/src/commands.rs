//! 暴露给前端的 Tauri 命令。

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::backup::{self, BackupMeta};
use crate::catalog;
use crate::config;
use crate::features::{self, PatchPayload};
use crate::modules;
use crate::game_data;
use crate::params;
use crate::plan;

#[derive(Serialize)]
pub struct ParamState {
    pub id: String,
    pub group: String,
    pub label: String,
    pub file: String,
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
    /// 当前内容是否已偏离原始版本（说明有改动生效中）。
    pub modified: bool,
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
    pub warnings: Vec<String>,
    pub patches: Vec<features::PatchReport>,
    /// 本次没有任何实际改动（跳过备份与写盘）。见需求 6。
    pub no_change: bool,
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

/// 探测游戏目录。
///
/// 优先级：编辑器自身所在目录 → 上一级/上两级 → 当前工作目录 → 配置里记录的目录
/// → Steam / Epic / 常见路径兜底。具体顺序与理由见 `config::detect_game_dir`。
#[tauri::command]
pub fn detect_game_dir() -> Option<String> {
    config::detect_game_dir()
}

/// 读取编辑器配置（游戏目录等），供前端启动时直接复用。
#[tauri::command]
pub fn load_config() -> config::Config {
    config::load()
}

/// 写入编辑器配置。`game_dir` 传空字符串表示不改这一项。
#[tauri::command]
pub fn save_config(
    game_dir: Option<String>,
    last_dir_hint: Option<String>,
) -> Result<config::Config, String> {
    let mut cfg = config::load();
    if let Some(dir) = game_dir {
        if !dir.trim().is_empty() {
            cfg.game_dir = Some(dir);
        }
    }
    if let Some(hint) = last_dir_hint {
        if !hint.trim().is_empty() {
            cfg.last_dir_hint = Some(hint);
        }
    }
    config::save(&cfg)?;
    Ok(cfg)
}

/// 配置文件的实际路径，用于在设置页面上告诉用户配置存在哪。
#[tauri::command]
pub fn config_location() -> String {
    config::config_path().to_string_lossy().to_string()
}

/// 通过 `reg query` 读取注册表字符串值（不引入额外依赖）。
fn reg_query_value(key: &str, value: &str) -> Option<String> {
    let output = std::process::Command::new("reg")
        .args(["query", key, "/v", value])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&output.stdout);
    for line in text.lines() {
        if let Some(pos) = line.find("REG_SZ") {
            let v = line[pos + "REG_SZ".len()..].trim();
            if !v.is_empty() {
                return Some(v.to_string());
            }
        }
    }
    None
}

/// Steam 库根目录（HKCU 注册表里的 SteamPath 与常见安装位置）。
/// `config` 模块会用它来找 Steam 云存档目录。
pub fn steam_roots() -> Vec<PathBuf> {
    let mut roots: Vec<PathBuf> = Vec::new();
    if let Some(p) = reg_query_value(r"HKCU\Software\Valve\Steam", "SteamPath") {
        roots.push(PathBuf::from(p));
    }
    if let Ok(pf) = std::env::var("ProgramFiles(x86)") {
        roots.push(PathBuf::from(pf).join("Steam"));
    }
    roots
}

/// Steam 库里的常见安装位置（含 HKCU 注册表里的 SteamPath 与 libraryfolders.vdf 中的其它库）。
pub fn steam_candidates() -> Vec<PathBuf> {
    let mut out = Vec::new();
    for root in steam_roots() {
        let vdf = root.join("steamapps").join("libraryfolders.vdf");
        if let Ok(text) = std::fs::read_to_string(&vdf) {
            for line in text.lines() {
                if let Some(path) = extract_vdf_path(line) {
                    out.push(
                        PathBuf::from(path)
                            .join("steamapps")
                            .join("common")
                            .join("Astral Ascent"),
                    );
                }
            }
        }
        out.push(root.join("steamapps").join("common").join("Astral Ascent"));
    }
    out
}

/// 从 libraryfolders.vdf 的一行里取出 `"path"  "D:\\SteamLibrary"` 的路径。
fn extract_vdf_path(line: &str) -> Option<String> {
    let t = line.trim();
    if !t.starts_with("\"path\"") {
        return None;
    }
    let parts: Vec<&str> = t.split('"').collect();
    parts.get(3).map(|s| s.replace("\\\\", "\\"))
}

/// Epic 的常见安装位置（从启动器清单里读取 InstallLocation）。
pub fn epic_candidates() -> Vec<PathBuf> {
    let mut out = Vec::new();
    if let Ok(pd) = std::env::var("ProgramData") {
        let manifests = PathBuf::from(pd)
            .join("Epic")
            .join("EpicGamesLauncher")
            .join("Data")
            .join("Manifests");
        if let Ok(entries) = std::fs::read_dir(&manifests) {
            for entry in entries.flatten() {
                if let Ok(text) = std::fs::read_to_string(entry.path()) {
                    if !text.to_ascii_lowercase().contains("astral ascent") {
                        continue;
                    }
                    if let Some(loc) = extract_epic_install(&text) {
                        out.push(PathBuf::from(loc));
                    }
                }
            }
        }
    }
    if let Ok(pf) = std::env::var("ProgramFiles") {
        out.push(PathBuf::from(pf).join("Epic Games").join("Astral Ascent"));
    }
    out
}

fn extract_epic_install(text: &str) -> Option<String> {
    let key = "\"InstallLocation\"";
    let idx = text.find(key)?;
    let rest = &text[idx + key.len()..];
    let colon = rest.find(':')?;
    let after = rest[colon + 1..].trim_start().strip_prefix('"')?;
    let end = after.find('"')?;
    Some(after[..end].replace("\\\\", "\\"))
}

/// 其它常见硬编码位置兜底。
pub fn common_candidates() -> Vec<PathBuf> {
    let mut out = Vec::new();
    for drive in ["C:", "D:", "E:", "F:"] {
        out.push(PathBuf::from(format!(
            "{drive}\\Program Files (x86)\\Steam\\steamapps\\common\\Astral Ascent"
        )));
        out.push(PathBuf::from(format!(
            "{drive}\\SteamLibrary\\steamapps\\common\\Astral Ascent"
        )));
        out.push(PathBuf::from(format!("{drive}\\Games\\Astral Ascent")));
    }
    out
}

#[tauri::command]
pub fn verify(game_dir: String) -> Result<VerifyReport, String> {
    let dir = ensure_game_dir(&game_dir)?;
    let baseline = backup::load_baseline(&dir);

    let mut files = Vec::new();
    let mut params_state = Vec::new();
    let mut missing = Vec::new();

    for file in all_managed_files() {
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
                    modified: backup::is_modified(&dir, file),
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
                        file: def.file.to_string(),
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
                    modified: false,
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
        format!(
            "有 {} 项在当前游戏数据中找不到，已自动禁用（可能是游戏版本变化）",
            missing.len()
        )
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

/// 应用修改后直接启动游戏。
#[tauri::command]
pub fn launch_game(game_dir: String) -> Result<String, String> {
    let dir = ensure_game_dir(&game_dir)?;
    let exe = dir.join("Astral Ascent.exe");
    std::process::Command::new(&exe)
        .current_dir(&dir)
        .spawn()
        .map_err(|e| format!("启动游戏失败：{e}"))?;
    Ok("已启动 Astral Ascent，改动已生效".to_string())
}

/// 编辑器会触碰的全部数据文件（基础参数文件 + 新页面的数据文件）。
fn all_managed_files() -> Vec<&'static str> {
    let mut files = params::managed_files();
    for file in catalog::MANAGED_FILES {
        if !files.contains(file) {
            files.push(file);
        }
    }
    files
}

/// 新版数据 Mod 页面的实时条目列表（武器/法术/房间/附魔/催化/毒液位置）。
#[tauri::command]
pub fn list_catalog(game_dir: String) -> Result<catalog::Catalog, String> {
    let dir = ensure_game_dir(&game_dir)?;
    catalog::list_catalog(&dir)
}

/// 「初始配置」里法术 / 光环搜索下拉的候选表（法术名与「法术调整」页一致）。
#[tauri::command]
pub fn list_options(game_dir: String) -> Result<catalog::OptionSets, String> {
    let dir = ensure_game_dir(&game_dir)?;
    catalog::list_options(&dir)
}

/// 保存 / 读取页面编辑状态（mods/editor_state.json），用于下次启动还原界面。
/// 列出全部「数据 Mod」模块（左侧导航用）。
#[tauri::command]
pub fn list_modules(game_dir: String) -> Result<Vec<modules::ModuleInfo>, String> {
    let dir = ensure_game_dir(&game_dir)?;
    Ok(modules::list_modules(&dir))
}

/// 读取单个模块的全部条目（含中文名、可编辑字段与筛选选项）。
#[tauri::command]
pub fn list_module(game_dir: String, module_id: String) -> Result<modules::ModuleData, String> {
    let dir = ensure_game_dir(&game_dir)?;
    modules::list_module(&dir, &module_id)
}

#[tauri::command]
pub fn save_editor_state(game_dir: String, state: serde_json::Value) -> Result<(), String> {
    let dir = ensure_game_dir(&game_dir)?;
    catalog::save_state(&dir, &state)
}

#[tauri::command]
pub fn load_editor_state(game_dir: String) -> Result<Option<serde_json::Value>, String> {
    let dir = ensure_game_dir(&game_dir)?;
    Ok(catalog::load_state(&dir))
}

#[tauri::command]
pub fn apply_all(
    game_dir: String,
    values: HashMap<String, f64>,
    patches: Vec<PatchPayload>,
    reset_files: Vec<String>,
    edits: Option<catalog::Edits>,
) -> Result<ApplyResult, String> {
    let dir = ensure_game_dir(&game_dir)?;

    if backup::load_baseline(&dir).is_none() {
        backup::init_baseline(&dir)?;
    }

    // 预览不会创建副本；真正应用前才为新增数据 Mod 文件补齐原始来源。
    for file in plan::target_files(&values, &patches, &reset_files, edits.as_ref()) {
        backup::ensure_initial_file(&dir, &file)?;
    }

    // 先算目标内容，再决定要不要落盘。
    // 这样两件事都能做到：① 预设补丁覆盖手动编辑（需求 3）；
    // ② 算出来和当前磁盘一样就既不备份也不写（需求 6）。
    let plan = plan::build_plan(&dir, &values, &patches, &reset_files, edits.as_ref())?;

    let targets: Vec<&plan::PlannedFile> = plan.files.iter().filter(|f| f.changed).collect();
    if targets.is_empty() {
        return Ok(ApplyResult {
            ok: true,
            message: if plan.total_changes == 0 {
                "当前编辑与游戏数据完全一致，没有需要保存的改动".to_string()
            } else {
                format!(
                    "识别到 {} 处编辑，但游戏数据里已经是这些值了，无需重复保存",
                    plan.total_changes
                )
            },
            backup_id: None,
            written: 0,
            skipped: plan.skipped,
            warnings: plan.warnings,
            patches: plan.patches,
            no_change: true,
        });
    }

    // 真有改动才留备份。
    let meta = backup::create_backup(&dir, "应用修改前")?;
    backup::rotate_backups(&dir, 10);

    let mut written = 0usize;
    for planned in &targets {
        game_data::save(&dir, &planned.file, &planned.root)?;
        written += planned.changes.len();
    }

    let mut message = format!(
        "已写入 {written} 处改动（{} 个文件），重开游戏后生效",
        targets.len()
    );
    if !plan.skipped.is_empty() {
        message.push_str(&format!(
            "；跳过 {} 项（当前版本无此键）",
            plan.skipped.len()
        ));
    }
    let overridden: usize = targets.iter().map(|f| f.preset_overridden).sum();
    if overridden > 0 {
        message.push_str(&format!(
            "；{overridden} 处手动编辑被 Mod 预设覆盖（预设优先）"
        ));
    }

    Ok(ApplyResult {
        ok: true,
        message,
        backup_id: Some(meta.id),
        written,
        skipped: plan.skipped,
        warnings: plan.warnings,
        patches: plan.patches,
        no_change: false,
    })
}

/// 预览本次会写哪些内容（git diff 风格），不落盘、不备份。
///
/// 设置页面用它展示「具体修改了什么」，也能在点「应用修改」前提示
/// 「和当前状态相同，无需保存」（需求 5 + 需求 6）。
#[tauri::command]
pub fn preview_changes(
    game_dir: String,
    values: HashMap<String, f64>,
    patches: Vec<PatchPayload>,
    reset_files: Vec<String>,
    edits: Option<catalog::Edits>,
) -> Result<plan::DiffReport, String> {
    let dir = ensure_game_dir(&game_dir)?;
    let built = plan::build_plan(&dir, &values, &patches, &reset_files, edits.as_ref())?;
    Ok(plan::to_report(&built))
}

/// 打开游戏存档目录（需求 7）。
#[tauri::command]
pub fn open_save_dir() -> Result<String, String> {
    let dir = config::find_save_dir().ok_or_else(|| {
        "没有找到游戏存档目录（可能还没进过游戏，或者使用了非默认位置）".to_string()
    })?;
    std::process::Command::new("explorer")
        .arg(&dir)
        .spawn()
        .map_err(|e| format!("打开资源管理器失败：{e}"))?;
    Ok(format!("已打开存档目录：{}", dir.display()))
}

/// 查询游戏存档目录路径（找不到返回空字符串），用于按钮提示。
#[tauri::command]
pub fn save_dir_path() -> String {
    config::save_dir_string().unwrap_or_default()
}

/// 打开某个数据文件：`initial=true` 打开初始化原版，否则打开游戏目录当前文件。
#[tauri::command]
pub fn open_data_file(game_dir: String, file: String, initial: bool) -> Result<String, String> {
    let dir = ensure_game_dir(&game_dir)?;
    let name = Path::new(&file)
        .file_name()
        .and_then(|value| value.to_str())
        .ok_or_else(|| "数据文件名无效".to_string())?;
    if name != file || !name.ends_with(".json") {
        return Err("只允许打开游戏根目录下的 JSON 数据文件".to_string());
    }
    let path = if initial {
        backup::initial_file(&dir, name)
    } else {
        game_data::data_path(&dir, name)
    };
    if !path.is_file() {
        return Err(format!("找不到文件：{}", path.display()));
    }
    std::process::Command::new("explorer")
        .arg(&path)
        .spawn()
        .map_err(|e| format!("打开文件失败：{e}"))?;
    Ok(path.to_string_lossy().to_string())
}

/// 检查哪些功能补丁当前已经生效（用于启动时同步勾选状态）。
#[tauri::command]
pub fn check_patches(
    game_dir: String,
    patches: Vec<features::PatchPayload>,
) -> Result<Vec<String>, String> {
    let dir = ensure_game_dir(&game_dir)?;
    let mut active = Vec::new();
    // 单项修改会有数百条补丁指向同一份文件，这里按目标文件缓存，避免反复读盘。
    let mut cache: HashMap<String, Option<serde_json::Value>> = HashMap::new();
    for payload in &patches {
        if payload.changes.is_empty() {
            continue;
        }
        let root = cache
            .entry(payload.target.clone())
            .or_insert_with(|| game_data::load(&dir, &payload.target).ok());
        let Some(root) = root.as_ref() else {
            continue;
        };
        let all_applied = payload.changes.iter().all(|(path, new_value, _)| {
            features::get_pointer(root, path)
                .map(|current| current == new_value)
                .unwrap_or(false)
        });
        if all_applied {
            active.push(payload.id.clone());
        }
    }
    Ok(active)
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
    let baseline =
        backup::load_baseline(&dir).ok_or_else(|| "尚未初始化基准，无法单项还原".to_string())?;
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
