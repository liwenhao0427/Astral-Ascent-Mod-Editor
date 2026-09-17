//! 新版「数据 Mod」页面的数据目录。
//!
//! 职责：从游戏数据文件里提取可编辑条目（武器被动 / 法术 / 房间 / 附魔 /
//! 出门催化 / 毒液 / 植物商人），供前端渲染列表；以及 `mods/editor_state.json`
//! 的界面状态读写。
//!
//! 实际写入逻辑在 [`crate::catalog_edit`]（从本文件拆出，避免单个文件过长）。
//! 所有写入都以「原始备份」为基础重建（由 commands::apply_all 统一调度），
//! 因此用户取消某个编辑后，对应数据会干净地回到原版。

use std::collections::HashMap;
use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::backup;

/// 编辑应用模块的公开接口，保持 `catalog::apply_edits_for_file` 这类旧调用路径可用。
pub use crate::catalog_edit::{apply_edits_for_file, collect_edit_pointers};

/// 新页面会触碰的数据文件（用于「还原未选中文件」与设置页的文件状态展示）。
pub const MANAGED_FILES: &[&str] = &[
    "array_arsenal.json",
    "array_botanist.json",
    "array_fightroomwaves.json",
    "array_hithandler.json",
    "array_modificatorsbook.json",
    "array_roombalancing.json",
    "array_voidcatalyst.json",
    "dictionary_localisation_chinese_simplified.json",
    "dictionary_spellbook.json",
];

// ── 列表条目 ──────────────────────────────────────────────

#[derive(Serialize)]
pub struct WeaponEntry {
    pub h: i64,
    pub w: i64,
    pub p: i64,
    /// `array_arsenal.json` 里的行号（1 起）。
    ///
    /// 武器被动页已改成通用的模块视图，条目 key 是 `r<row>`；保留行号是为了把
    /// 旧版「武器解锁」页留下的 `h_w_p` 勾选迁移过去，不至于被静默丢掉。
    pub row: usize,
    pub name: String,
    /// 所属角色的游戏内中文名（艾拉 / 基兰 / …），前端据此显示与筛选。
    pub hero: String,
    pub unlock: f64,
}

#[derive(Serialize)]
pub struct SpellEntry {
    pub id: i64,
    pub name: String,
    pub desc: String,
    pub mana: Option<f64>,
}

#[derive(Serialize)]
pub struct RoomEntry {
    pub room: f64,
    pub type_name: String,
    pub weight: f64,
}

#[derive(Serialize)]
pub struct EnchantEntry {
    pub row: usize,
    pub tier: f64,
    pub element: String,
    pub trigger: String,
    pub cond: String,
    pub effect: String,
    pub value: Value,
}

#[derive(Serialize)]
pub struct CatalystEntry {
    pub ability: String,
    pub name: String,
    /// token 中每一对的解锁等级（用于前端展示，应用时以 token 为准重算）。
    pub pairs: Vec<(f64, f64)>,
}

#[derive(Serialize)]
pub struct Catalog {
    pub weapons: Vec<WeaponEntry>,
    pub spells: Vec<SpellEntry>,
    pub rooms: Vec<RoomEntry>,
    pub enchants: Vec<EnchantEntry>,
    pub catalysts: Vec<CatalystEntry>,
    /// 毒液行的位置与原版伤害（用于「毒液伤害」动态补丁）。
    pub venom: Option<VenomInfo>,
}

#[derive(Serialize)]
pub struct VenomInfo {
    pub row: usize,
    pub min: f64,
    pub max: f64,
}

// ── 编辑载荷 ──────────────────────────────────────────────

#[derive(Deserialize, Clone)]
pub struct EnchantEdit {
    #[serde(default)]
    pub trigger: Option<String>,
    #[serde(default)]
    pub cond: Option<String>,
    #[serde(default)]
    pub effect: Option<String>,
    #[serde(default)]
    pub value: Option<Value>,
}

#[derive(Deserialize, Default)]
pub struct Edits {
    /// 武器被动三元组 "h_w_p"，解锁门槛 → 1。
    #[serde(default)]
    pub weapons: Vec<String>,
    /// 房间 id → 权重（0 = 不再出现）。
    #[serde(default)]
    pub rooms: HashMap<String, f64>,
    /// 附魔行号 → 字段修改。
    #[serde(default)]
    pub enchants: HashMap<String, EnchantEdit>,
    /// 勾选的出门催化（解锁等级 → 1，效果数值保持原版）。
    #[serde(default)]
    pub catalysts: Vec<String>,
    /// 灵体伙伴出门数量（token 中 level=20 那一对的值）。
    #[serde(default)]
    pub summon_count: Option<f64>,
    /// 毒液每跳伤害（原版 4）。
    #[serde(default)]
    pub venom_damage: Option<f64>,
    /// 通用模块页面的编辑（直接落到文件的某个 JSON Pointer）。
    ///
    /// 「初始配置」「法术调整」「植物商人」「其他」以及原来那七个页面里
    /// 由数据模块承担的部分，全部走这一条路径写入——同一个单元格只有一条
    /// 写入路径，不会出现「模块编辑覆盖手改值」的情况。
    #[serde(default)]
    pub module_edits: Vec<crate::modules::ModuleEdit>,
}

impl Edits {
    /// 本次编辑涉及的数据文件（用于计算需要一并写入/还原的目标）。
    pub fn touched_files(&self) -> Vec<String> {
        let mut files: Vec<String> = Vec::new();
        let mut push = |f: &str| {
            if !files.iter().any(|x| x == f) {
                files.push(f.to_string());
            }
        };
        if !self.weapons.is_empty() {
            push("array_arsenal.json");
        }
        if !self.rooms.is_empty() {
            push("array_roombalancing.json");
        }
        if !self.enchants.is_empty() {
            push("array_modificatorsbook.json");
        }
        if !self.catalysts.is_empty() || self.summon_count.is_some() {
            push("array_voidcatalyst.json");
        }
        if self.venom_damage.is_some() {
            push("array_hithandler.json");
        }
        for file in crate::modules::module_edit_files(&self.module_edits) {
            push(&file);
        }
        files
    }
}

#[derive(Default, Serialize)]
pub struct EditReport {
    pub applied: usize,
    pub skipped: Vec<String>,
}

// ── 工具 ──────────────────────────────────────────────────

/// 去掉本地化文本里的 [font]/[color]/[b] 等标签，保留可见文字。
pub(crate) fn strip_tags(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let bytes = text.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'[' {
            if let Some(end) = text[i..].find(']') {
                // 只丢弃形如标签的内容（开头是字母或 /）。
                let inner = &text[i + 1..i + end];
                let is_tag = inner
                    .chars()
                    .next()
                    .map(|c| c.is_ascii_alphabetic() || c == '/')
                    .unwrap_or(false);
                if is_tag {
                    i += end + 1;
                    continue;
                }
            }
        }
        // UTF-8：逐字符拷贝。
        let ch = text[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

// c2array 的 data 是 data[列][行][单元格] 三层结构（与 game_data::Loc::Cell 一致：
// 第一个下标是列，第二个是行）。下面的访问器统一用 (row, col) 语义，内部先列后行。

pub(crate) fn cell_str(root: &Value, row: usize, col: usize) -> String {
    root.get("data")
        .and_then(|d| d.get(col))
        .and_then(|r| r.get(row))
        .and_then(|c| {
            if let Some(arr) = c.as_array() {
                arr.first().and_then(|v| v.as_str())
            } else {
                c.as_str()
            }
        })
        .unwrap_or("")
        .to_string()
}

pub(crate) fn cell_num(root: &Value, row: usize, col: usize) -> Option<f64> {
    root.get("data")
        .and_then(|d| d.get(col))
        .and_then(|r| r.get(row))
        .and_then(|c| {
            if let Some(arr) = c.as_array() {
                arr.first().and_then(|v| v.as_f64())
            } else {
                c.as_f64()
            }
        })
}

pub(crate) fn cell_value(root: &Value, row: usize, col: usize) -> Value {
    root.get("data")
        .and_then(|d| d.get(col))
        .and_then(|r| r.get(row))
        .and_then(|c| {
            if let Some(arr) = c.as_array() {
                arr.first().cloned()
            } else {
                Some(c.clone())
            }
        })
        .unwrap_or(Value::Null)
}

/// 取单元格文本。
///
/// 多数表的单元格是字符串，但有些是 JSON 数字（等级曲线、难度分配、
/// 光环的数值列等），用 `cell_str` 会得到空串，这里对数字做一次转文本。
pub(crate) fn cell_text(root: &Value, row: usize, col: usize) -> String {
    match cell_value(root, row, col) {
        Value::String(s) => s,
        Value::Null => String::new(),
        other => other.to_string(),
    }
}

pub(crate) fn set_cell(
    root: &mut Value,
    row: usize,
    col: usize,
    value: Value,
) -> Result<(), String> {
    let slot = root
        .get_mut("data")
        .and_then(|d| d.as_array_mut())
        .and_then(|cols| cols.get_mut(col))
        .and_then(|r| r.as_array_mut())
        .and_then(|rows| rows.get_mut(row))
        .ok_or_else(|| format!("缺少第 {row} 行第 {col} 列"))?;
    match slot {
        Value::Array(items) => {
            if items.is_empty() {
                items.push(value);
            } else {
                items[0] = value;
            }
            Ok(())
        }
        other => {
            *other = value;
            Ok(())
        }
    }
}

pub(crate) fn num_value(v: f64) -> Value {
    if v.fract() == 0.0 && v.abs() < 9e15 {
        Value::Number(serde_json::Number::from(v as i64))
    } else {
        serde_json::Number::from_f64(v)
            .map(Value::Number)
            .unwrap_or(Value::Null)
    }
}

/// c2dictionary 取字符串。
pub(crate) fn dict_str(root: &Value, key: &str) -> Option<String> {
    root.get("data")?.get(key)?.as_str().map(|s| s.to_string())
}

// ── 列表提取 ──────────────────────────────────────────────

/// 解析 Progression token："10_1;20_1" → [(10,1),(20,1)]。
pub(crate) fn parse_token(raw: &str) -> Vec<(f64, f64)> {
    raw.split(';')
        .filter_map(|pair| {
            let mut it = pair.splitn(2, '_');
            let l = it.next()?.trim().parse::<f64>().ok()?;
            let v = it.next()?.trim().parse::<f64>().ok()?;
            Some((l, v))
        })
        .collect()
}

pub(crate) fn build_token(pairs: &[(f64, f64)]) -> String {
    pairs
        .iter()
        .map(|(l, v)| format!("{}_{}", fmt_num(*l), fmt_num(*v)))
        .collect::<Vec<_>>()
        .join(";")
}

pub(crate) fn fmt_num(v: f64) -> String {
    if v.fract() == 0.0 {
        format!("{}", v as i64)
    } else {
        format!("{}", v)
    }
}

pub fn list_catalog(game_dir: &Path) -> Result<Catalog, String> {
    // 统一从「原始备份」读取（没有备份才退回当前文件），保证应用修改后
    // 页面上的原版值不会跟着漂移。
    let load = |file: &str| -> Result<Value, String> { backup::load_source(game_dir, file) };
    let loca = load("dictionary_localisation_chinese_simplified.json")?;
    let spellbook = load("dictionary_spellbook.json")?;
    let arsenal = load("array_arsenal.json")?;
    let roombalancing = load("array_roombalancing.json")?;
    let modificators = load("array_modificatorsbook.json")?;
    let catalysts_raw = load("array_voidcatalyst.json")?;
    let hithandler = load("array_hithandler.json")?;

    let loc = |key: &str| -> String {
        dict_str(&loca, key)
            .map(|s| strip_tags(&s))
            .unwrap_or_default()
    };

    // 武器被动：按 (英雄, 武器, 被动) 三元组，名字按 heroes*100+weapon*10+passive 取本地化。
    let mut weapons = Vec::new();
    let arsenal_rows = arsenal
        .get("data")
        .and_then(|d| d.as_array())
        .and_then(|cols| cols.first())
        .and_then(|c| c.as_array())
        .map(|a| a.len())
        .unwrap_or(0);
    for row in 1..arsenal_rows {
        let (Some(h), Some(w), Some(p)) = (
            cell_num(&arsenal, row, 0),
            cell_num(&arsenal, row, 1),
            cell_num(&arsenal, row, 2),
        ) else {
            continue;
        };
        let name = loc(&format!(
            "arsenal_passive_title_{}",
            h as i64 * 100 + w as i64 * 10 + p as i64
        ));
        // 角色名走 `heroes_<slug>`，取不到就退回「角色N」。
        let hero = crate::module_names::hero_slug(h as i64)
            .map(|slug| loc(&format!("heroes_{slug}")))
            .filter(|text| !text.is_empty())
            .unwrap_or_else(|| format!("角色{}", h as i64));
        weapons.push(WeaponEntry {
            h: h as i64,
            w: w as i64,
            p: p as i64,
            row,
            name,
            hero,
            unlock: cell_num(&arsenal, row, 6).unwrap_or(0.0),
        });
    }

    // 法术：本地化 skill_name_N + spellbook spell_N 的第 3 段（法力）。
    let mut spells = Vec::new();
    if let Some(map) = spellbook.get("data").and_then(|d| d.as_object()) {
        for (key, raw) in map {
            let Some(id) = key
                .strip_prefix("spell_")
                .and_then(|s| s.parse::<i64>().ok())
            else {
                continue;
            };
            let raw = raw.as_str().unwrap_or("").to_string();
            let mana = raw
                .split('|')
                .nth(2)
                .and_then(|s| s.trim().parse::<f64>().ok());
            if mana.is_none() {
                continue;
            }
            let name = loc(&format!("skill_name_{id}"));
            if name.starts_with("title_skill") {
                continue;
            }
            let desc = loc(&format!("skill_desc_{id}"));
            spells.push(SpellEntry {
                id,
                name,
                desc,
                mana,
            });
        }
    }
    spells.sort_by_key(|s| s.id);

    // 房间：返回全部行，前端按「常规随机房间」过滤展示。
    let mut rooms = Vec::new();
    let room_rows = roombalancing
        .get("data")
        .and_then(|d| d.as_array())
        .and_then(|cols| cols.first())
        .and_then(|c| c.as_array())
        .map(|a| a.len())
        .unwrap_or(0);
    for row in 1..room_rows {
        let (Some(room), type_name, Some(weight)) = (
            cell_num(&roombalancing, row, 0),
            cell_str(&roombalancing, row, 1),
            cell_num(&roombalancing, row, 2),
        ) else {
            continue;
        };
        rooms.push(RoomEntry {
            room,
            type_name,
            weight,
        });
    }

    // 附魔：效果列非空的行。
    let mut enchants = Vec::new();
    let enc_rows = modificators
        .get("data")
        .and_then(|d| d.as_array())
        .and_then(|cols| cols.first())
        .and_then(|c| c.as_array())
        .map(|a| a.len())
        .unwrap_or(0);
    for row in 1..enc_rows {
        let effect = cell_str(&modificators, row, 2);
        if effect.is_empty() {
            continue;
        }
        enchants.push(EnchantEntry {
            row,
            tier: cell_num(&modificators, row, 5).unwrap_or(0.0),
            element: cell_str(&modificators, row, 6),
            trigger: cell_str(&modificators, row, 0),
            cond: cell_str(&modificators, row, 1),
            effect,
            value: cell_value(&modificators, row, 3),
        });
    }

    // 出门催化：ability name 列（跳过表头）。
    let mut catalysts = Vec::new();
    let cat_rows = catalysts_raw
        .get("data")
        .and_then(|d| d.as_array())
        .and_then(|cols| cols.get(2))
        .and_then(|c| c.as_array())
        .map(|a| a.len())
        .unwrap_or(0);
    for row in 1..cat_rows {
        let ability = cell_str(&catalysts_raw, row, 2);
        if ability.is_empty() || ability == "ability name" {
            continue;
        }
        let pairs = parse_token(&cell_str(&catalysts_raw, row, 14));
        catalysts.push(CatalystEntry {
            name: loc(&format!("ability_voidCatalyst_{ability}_title")),
            ability,
            pairs,
        });
    }

    // 毒液：array_hithandler 中 Handler ID = effect_poison 的行。
    let venom = find_venom(&hithandler);

    Ok(Catalog {
        weapons,
        spells,
        rooms,
        enchants,
        catalysts,
        venom,
    })
}

/// 下拉候选项（法术 / 光环）。
#[derive(Serialize)]
pub struct OptionItem {
    pub id: i64,
    pub name: String,
}

#[derive(Serialize)]
pub struct OptionSets {
    pub spells: Vec<OptionItem>,
    pub relics: Vec<OptionItem>,
}

/// 「初始配置」里法术 / 光环搜索下拉的候选表。
///
/// 法术名直接复用 [`list_catalog`] 的结果，保证与「法术调整」页显示的名字完全一致；
/// 光环 ID 就是 `array_relicsbook.json` 的行号（`relic_name_0` = 空光环槽，
/// 所以编号 0 作为「空」放在最前面）。
pub fn list_options(game_dir: &Path) -> Result<OptionSets, String> {
    let catalog = list_catalog(game_dir)?;
    let spells = catalog
        .spells
        .iter()
        .map(|s| OptionItem {
            id: s.id,
            name: s.name.clone(),
        })
        .collect();

    let relics_raw = backup::load_source(game_dir, "array_relicsbook.json")?;
    let loca = backup::load_source(game_dir, "dictionary_localisation_chinese_simplified.json")?;
    let rows = relics_raw
        .get("data")
        .and_then(|d| d.as_array())
        .and_then(|cols| cols.first())
        .and_then(|c| c.as_array())
        .map(|a| a.len())
        .unwrap_or(0);
    let mut relics = vec![OptionItem {
        id: 0,
        name: "空（不使用）".to_string(),
    }];
    for row in 1..rows {
        let name = dict_str(&loca, &format!("relic_name_{row}"))
            .map(|s| strip_tags(&s).trim().to_string())
            .unwrap_or_default();
        if name.is_empty() {
            continue;
        }
        relics.push(OptionItem {
            id: row as i64,
            name,
        });
    }

    Ok(OptionSets { spells, relics })
}

fn find_venom(hithandler: &Value) -> Option<VenomInfo> {
    let rows = hithandler
        .get("data")
        .and_then(|d| d.as_array())
        .and_then(|cols| cols.first())
        .and_then(|c| c.as_array())
        .map(|a| a.len())
        .unwrap_or(0);
    for row in 1..rows {
        if cell_str(hithandler, row, 0) == "effect_poison" {
            return Some(VenomInfo {
                row,
                min: cell_num(hithandler, row, 7).unwrap_or(0.0),
                max: cell_num(hithandler, row, 8).unwrap_or(0.0),
            });
        }
    }
    None
}

// ── 编辑状态存取（mods/editor_state.json） ────────────────

const STATE_REL: &str = "mods/editor_state.json";

pub fn save_state(game_dir: &Path, state: &Value) -> Result<(), String> {
    let path = game_dir.join(STATE_REL.replace('/', "\\"));
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("创建目录失败：{e}"))?;
    }
    let text = serde_json::to_string_pretty(state).map_err(|e| e.to_string())?;
    std::fs::write(&path, text).map_err(|e| format!("写入编辑状态失败：{e}"))
}

pub fn load_state(game_dir: &Path) -> Option<Value> {
    let text = std::fs::read_to_string(game_dir.join(STATE_REL.replace('/', "\\"))).ok()?;
    serde_json::from_str(&text).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    const REAL_GAME: &str = r"E:\project\Astral.Ascent.Build.25134351";

    #[test]
    fn strip_tags_works() {
        assert_eq!(strip_tags("[font=X]火球[/font]"), "火球");
        assert_eq!(strip_tags("[color=#fff]N°101[/color]（T1）"), "N°101（T1）");
        assert_eq!(strip_tags("无标签{占位}"), "无标签{占位}");
    }

    #[test]
    fn token_roundtrip() {
        let pairs = parse_token("10_1;20_1");
        assert_eq!(pairs, vec![(10.0, 1.0), (20.0, 1.0)]);
        assert_eq!(build_token(&pairs), "10_1;20_1");
    }

    #[test]
    fn real_game_catalog() {
        let dir = Path::new(REAL_GAME);
        if !dir.is_dir() {
            return;
        }
        let catalog = list_catalog(dir).expect("目录提取应成功");
        assert_eq!(catalog.weapons.len(), 66, "武器被动应有 66 行");
        assert!(catalog.spells.len() > 150, "法术应有 200 个左右");
        assert!(catalog.enchants.len() > 100, "附魔应有 170 条左右");
        assert_eq!(catalog.catalysts.len(), 24, "出门催化应有 24 项");
        let venom = catalog.venom.expect("应能找到毒液行");
        assert_eq!(venom.min, 4.0);
        assert_eq!(venom.max, 4.0);
    }

    /// 下拉候选：法术必须有名字，光环必须覆盖整张表且 0 号是「空」。
    #[test]
    fn real_game_options() {
        let dir = Path::new(REAL_GAME);
        if !dir.is_dir() {
            return;
        }
        let options = list_options(dir).expect("候选表应能读出");
        assert!(options.spells.len() > 150, "法术候选应有 200 个左右");
        assert!(options.spells.iter().all(|s| !s.name.is_empty()));
        assert_eq!(options.relics.first().map(|r| r.id), Some(0), "0 号应是空槽");
        assert!(options.relics.len() > 300, "光环候选应有 400 个左右");
        assert!(options.relics.iter().all(|r| !r.name.is_empty()));
    }
}
