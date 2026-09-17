//! 编辑器自身的配置持久化（独立于游戏目录，避免用户换游戏目录后丢配置）。
//!
//! 配置文件位置：`%APPDATA%\AstralAscentModEditor\config.json`
//! （读不到 APPDATA 时退回用户主目录的 `.astral_ascent_mod_editor/config.json`）。
//!
//! 目前只记录两件事：
//! - `game_dir`：用户选定/自动探测到的游戏根目录，下次启动直接复用，不用再选一次。
//! - `last_dir_hint`：上次手动选目录的起点，方便文件对话框落在上次的位置。

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// 判断一个目录是否是可用的游戏根目录（含 Astral Ascent.exe）。
pub fn is_game_dir(dir: &Path) -> bool {
    dir.is_dir() && dir.join("Astral Ascent.exe").is_file()
}

#[derive(Serialize, Deserialize, Default, Clone)]
pub struct Config {
    #[serde(default)]
    pub game_dir: Option<String>,
    #[serde(default)]
    pub last_dir_hint: Option<String>,
}

/// 配置目录：优先 %APPDATA%，其次用户主目录。
fn config_dir() -> PathBuf {
    if let Ok(appdata) = std::env::var("APPDATA") {
        if !appdata.trim().is_empty() {
            return PathBuf::from(appdata).join("AstralAscentModEditor");
        }
    }
    if let Ok(home) = std::env::var("USERPROFILE") {
        return PathBuf::from(home).join(".astral_ascent_mod_editor");
    }
    PathBuf::from(".astral_ascent_mod_editor")
}

pub fn config_path() -> PathBuf {
    config_dir().join("config.json")
}

pub fn load() -> Config {
    let path = config_path();
    match std::fs::read_to_string(&path) {
        Ok(text) => serde_json::from_str(&text).unwrap_or_default(),
        Err(_) => Config::default(),
    }
}

pub fn save(cfg: &Config) -> Result<(), String> {
    let dir = config_dir();
    std::fs::create_dir_all(&dir).map_err(|e| format!("创建配置目录失败：{e}"))?;
    let path = dir.join("config.json");
    let text = serde_json::to_string_pretty(cfg).map_err(|e| format!("序列化配置失败：{e}"))?;
    std::fs::write(&path, text).map_err(|e| format!("写入配置失败：{e}"))
}

/// 按优先级探测游戏目录，返回第一个命中的候选。
///
/// 顺序（需求 1：优先读编辑器所在目录）：
/// 1. 编辑器 exe 所在目录本身
/// 2. 其上一级 / 上两级（编辑器放在 `tools\` 之类子目录、或放在游戏目录的下一层时）
/// 3. 进程当前工作目录
/// 4. 配置里上次用过的目录（需求 2：持久化复用）
/// 5. Steam / Epic / 常见硬编码路径兜底
pub fn detect_game_dir() -> Option<String> {
    let mut candidates: Vec<PathBuf> = Vec::new();

    // 1 & 2：编辑器自身所在目录优先。
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            if is_game_dir(dir) {
                return Some(dir.to_string_lossy().to_string());
            }
            candidates.push(dir.to_path_buf());
            if let Some(parent) = dir.parent() {
                if is_game_dir(parent) {
                    return Some(parent.to_string_lossy().to_string());
                }
                candidates.push(parent.to_path_buf());
                if let Some(grand) = parent.parent() {
                    candidates.push(grand.to_path_buf());
                }
            }
        }
    }

    // 3：当前工作目录。
    if let Ok(cwd) = std::env::current_dir() {
        candidates.push(cwd);
    }

    // 4：上次配置过的游戏目录（换过目录也能直接命中）。
    if let Some(saved) = load().game_dir {
        candidates.push(PathBuf::from(saved));
    }

    // 5：平台兜底。
    candidates.extend(crate::commands::steam_candidates());
    candidates.extend(crate::commands::epic_candidates());
    candidates.extend(crate::commands::common_candidates());

    candidates
        .into_iter()
        .find(|dir| is_game_dir(dir))
        .map(|dir| dir.to_string_lossy().to_string())
}

/// 游戏存档目录的候选位置（需求 7：一键打开存档目录）。
///
/// 实测本作（Steam 版）把存档放在 `%USERPROFILE%\Saved Games\Astral Ascent\<SteamID>\`，
/// 所以 `Saved Games` 排在最前；后面再兜底 Unity 默认的
/// `%USERPROFILE%\AppData\LocalLow\<公司>\<产品>`、`AppData\Local`、`AppData\Roaming`
/// 以及 Steam 云存档 `userdata\<账号ID>\1280930\`。
pub fn save_dir_candidates() -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = Vec::new();
    let home = std::env::var("USERPROFILE").ok();

    if let Some(home) = &home {
        let user = PathBuf::from(home);
        // 实际生效的位置（Windows「保存的游戏」目录，语言无关）。
        out.push(user.join("Saved Games").join("Astral Ascent"));
        out.push(user.join("Saved Games").join("AstralAscent"));
        // Unity 默认（LocalLow），公司目录名在所有已知版本里都是 Hibernian Workshop。
        for company in [
            "Hibernian Workshop",
            "HibernianWorkshop",
            "Hibernian Workshop Ltd",
        ] {
            out.push(
                user.join("AppData")
                    .join("LocalLow")
                    .join(company)
                    .join("Astral Ascent"),
            );
        }
        // 有些打包方式会直接写成产品名。
        out.push(user.join("AppData").join("LocalLow").join("Astral Ascent"));
        out.push(user.join("AppData").join("Local").join("Astral Ascent"));
        out.push(user.join("AppData").join("Roaming").join("Astral Ascent"));
        out.push(
            user.join("AppData")
                .join("LocalLow")
                .join("Hibernian Workshop"),
        );
    }

    // Steam 云存档：userdata\<账号ID>\1280930\
    for root in crate::commands::steam_roots() {
        let userdata = root.join("userdata");
        if let Ok(entries) = std::fs::read_dir(&userdata) {
            for entry in entries.flatten() {
                let remote = entry.path().join("1280930");
                if remote.is_dir() {
                    out.push(remote);
                }
            }
        }
    }

    out
}

/// 找出第一个真实存在的存档目录；优先挑含存档文件的。
pub fn find_save_dir() -> Option<PathBuf> {
    let candidates = save_dir_candidates();
    // 先挑真的有存档文件的（sav / json / dat），避免命中一个空的同名目录。
    for dir in &candidates {
        if !dir.is_dir() {
            continue;
        }
        if let Ok(entries) = std::fs::read_dir(dir) {
            // 存档目录里通常直接躺着存档文件，但本作是「一个 SteamID 一个子目录」，
            // 所以子目录同样算命中。
            let has_save = entries.flatten().any(|e| {
                if e.file_type().map(|t| t.is_dir()).unwrap_or(false) {
                    return true;
                }
                let name = e.file_name().to_string_lossy().to_ascii_lowercase();
                name.ends_with(".sav")
                    || name.ends_with(".json")
                    || name.ends_with(".dat")
                    || name.contains("save")
                    || name.contains("slot")
            });
            if has_save {
                return Some(dir.clone());
            }
        }
    }
    candidates.into_iter().find(|d| d.is_dir())
}

/// 游戏存档目录（返回字符串），用于前端展示。
pub fn save_dir_string() -> Option<String> {
    find_save_dir().map(|p| p.to_string_lossy().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 实测本作存档在 `%USERPROFILE%\Saved Games\Astral Ascent\<SteamID>\`，
    /// 所以候选列表第一条必须是它（早先只找 AppData\LocalLow，本机根本不存在）。
    #[test]
    fn save_dir_prefers_saved_games() {
        let candidates = save_dir_candidates();
        let first = candidates
            .first()
            .expect("候选列表不应为空")
            .to_string_lossy()
            .to_string();
        assert!(
            first.contains("Saved Games") && first.contains("Astral Ascent"),
            "第一条候选应是 Saved Games 下的存档目录：{first}"
        );
        // 本机存在真实存档时，find_save_dir 必须挑中它。
        if let Some(dir) = find_save_dir() {
            let text = dir.to_string_lossy().to_string();
            assert!(
                text.contains("Saved Games"),
                "本机存在 Saved Games 存档，却挑中了 {text}"
            );
        }
    }
}
