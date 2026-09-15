//! 新版「数据 Mod」页面的数据目录与编辑应用。
//!
//! 分两部分：
//! 1. [`list_catalog`]：从游戏当前数据文件实时提取可编辑条目
//!    （武器被动 / 法术 / 房间 / 附魔 / 出门催化），供前端渲染列表；
//! 2. [`apply_edits_for_file`]：把用户在七个页面上做的编辑写进数据文件。
//!    所有写入都以「原始备份」为基础重建（由 commands::apply_all 统一调度），
//!    因此用户取消某个编辑后，对应数据会干净地回到原版。

use std::collections::HashMap;
use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::backup;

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
    pub name: String,
    pub unlock: f64,
}

#[derive(Serialize)]
pub struct SpellEntry {
    pub id: i64,
    pub name: String,
    pub desc: String,
    pub mana: Option<f64>,
    /// spellbook 里的原始字符串，应用法力修改时按段替换。
    pub raw: String,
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
    /// 植物商人升级项原版值（用于「植物商人」页的默认显示与还原）。
    pub botanist: Option<BotanistInfo>,
}

#[derive(Serialize)]
pub struct VenomInfo {
    pub row: usize,
    pub min: f64,
    pub max: f64,
}

/// 植物商人三个升级项的原版值（按 stats tag 定位）。
#[derive(Serialize)]
pub struct BotanistInfo {
    pub relic_slot: f64,
    pub blessing_reroll: f64,
    pub telescope_reroll: f64,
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
    /// 法术 id → 法力消耗。
    #[serde(default)]
    pub spells: HashMap<String, f64>,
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
    /// 赐福重掷次数（原版 1）。
    #[serde(default)]
    pub blessing_reroll: Option<f64>,
    /// 诅咒望远镜重掷次数（原版 1）。
    #[serde(default)]
    pub telescope_reroll: Option<f64>,
    /// 遗物槽位（原版 1）。
    #[serde(default)]
    pub relic_slots: Option<f64>,
}

impl Edits {
    /// 本次编辑涉及的数据文件（用于计算需要一并写入/还原的目标）。
    pub fn touched_files(&self) -> Vec<&'static str> {
        let mut files = Vec::new();
        let mut push = |f: &'static str| {
            if !files.contains(&f) {
                files.push(f);
            }
        };
        if !self.weapons.is_empty() {
            push("array_arsenal.json");
        }
        if !self.spells.is_empty() {
            push("dictionary_spellbook.json");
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
        if self.blessing_reroll.is_some()
            || self.telescope_reroll.is_some()
            || self.relic_slots.is_some()
        {
            push("array_botanist.json");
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
fn strip_tags(text: &str) -> String {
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

fn cell_str(root: &Value, row: usize, col: usize) -> String {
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

fn cell_num(root: &Value, row: usize, col: usize) -> Option<f64> {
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

fn cell_value(root: &Value, row: usize, col: usize) -> Value {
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

fn set_cell(root: &mut Value, row: usize, col: usize, value: Value) -> Result<(), String> {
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

fn num_value(v: f64) -> Value {
    if v.fract() == 0.0 && v.abs() < 9e15 {
        Value::Number(serde_json::Number::from(v as i64))
    } else {
        serde_json::Number::from_f64(v)
            .map(Value::Number)
            .unwrap_or(Value::Null)
    }
}

/// c2dictionary 取字符串。
fn dict_str(root: &Value, key: &str) -> Option<String> {
    root.get("data")?.get(key)?.as_str().map(|s| s.to_string())
}

// ── 列表提取 ──────────────────────────────────────────────

/// spellbook 字符串按 `|` 分段后替换某一段（保留原有空白风格）。
fn replace_segment(raw: &str, index: usize, new_text: &str) -> String {
    let mut parts: Vec<String> = raw.split('|').map(|s| s.to_string()).collect();
    if let Some(seg) = parts.get_mut(index) {
        let trimmed = seg.trim();
        if trimmed.is_empty() {
            *seg = new_text.to_string();
        } else {
            *seg = seg.replace(trimmed, new_text);
        }
    }
    parts.join("|")
}

/// 解析 Progression token："10_1;20_1" → [(10,1),(20,1)]。
fn parse_token(raw: &str) -> Vec<(f64, f64)> {
    raw.split(';')
        .filter_map(|pair| {
            let mut it = pair.splitn(2, '_');
            let l = it.next()?.trim().parse::<f64>().ok()?;
            let v = it.next()?.trim().parse::<f64>().ok()?;
            Some((l, v))
        })
        .collect()
}

fn build_token(pairs: &[(f64, f64)]) -> String {
    pairs
        .iter()
        .map(|(l, v)| format!("{}_{}", fmt_num(*l), fmt_num(*v)))
        .collect::<Vec<_>>()
        .join(";")
}

fn fmt_num(v: f64) -> String {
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
        dict_str(&loca, key).map(|s| strip_tags(&s)).unwrap_or_default()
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
        weapons.push(WeaponEntry {
            h: h as i64,
            w: w as i64,
            p: p as i64,
            name,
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
                raw,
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

    // 植物商人：array_botanist 按 stats tag（col 4）定位，数值在 col 5。
    let botanist = load("array_botanist.json").ok()
        .map(|botanist| {
            let rows = botanist
                .get("data")
                .and_then(|d| d.as_array())
                .and_then(|cols| cols.first())
                .and_then(|c| c.as_array())
                .map(|a| a.len())
                .unwrap_or(0);
            let find = |tag: &str| {
                for row in 1..rows {
                    if cell_str(&botanist, row, 4) == tag {
                        return cell_num(&botanist, row, 5).unwrap_or(0.0);
                    }
                }
                0.0
            };
            BotanistInfo {
                relic_slot: find("relicSlot"),
                blessing_reroll: find("perkReroll"),
                telescope_reroll: find("telescopeReroll"),
            }
        });

    Ok(Catalog {
        weapons,
        spells,
        rooms,
        enchants,
        catalysts,
        venom,
        botanist,
    })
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

// ── 编辑应用 ──────────────────────────────────────────────

/// 在「原始版本重建」出来的 root 上应用某一文件的编辑。
/// 返回的报告并入 apply_all 的统计。
pub fn apply_edits_for_file(
    root: &mut Value,
    file: &str,
    edits: &Edits,
    report: &mut EditReport,
) {
    match file {
        "array_arsenal.json" => apply_weapons(root, edits, report),
        "dictionary_spellbook.json" => apply_spells(root, edits, report),
        "array_roombalancing.json" => apply_rooms(root, edits, report),
        "array_modificatorsbook.json" => apply_enchants(root, edits, report),
        "array_voidcatalyst.json" => apply_catalysts(root, edits, report),
        "array_hithandler.json" => apply_venom(root, edits, report),
        "array_botanist.json" => apply_botanist(root, edits, report),
        _ => {}
    }
}

fn apply_weapons(root: &mut Value, edits: &Edits, report: &mut EditReport) {
    if edits.weapons.is_empty() {
        return;
    }
    let want: std::collections::HashSet<&String> = edits.weapons.iter().collect();
    let rows = root
        .get("data")
        .and_then(|d| d.as_array())
        .and_then(|cols| cols.first())
        .and_then(|c| c.as_array())
        .map(|a| a.len())
        .unwrap_or(0);
    for row in 1..rows {
        let key = format!(
            "{}_{}_{}",
            cell_num(root, row, 0).unwrap_or(-1.0) as i64,
            cell_num(root, row, 1).unwrap_or(-1.0) as i64,
            cell_num(root, row, 2).unwrap_or(-1.0) as i64
        );
        if want.contains(&key) {
            if set_cell(root, row, 6, num_value(1.0)).is_ok() {
                report.applied += 1;
            } else {
                report.skipped.push(format!("武器被动 {key}"));
            }
        }
    }
}

fn apply_spells(root: &mut Value, edits: &Edits, report: &mut EditReport) {
    for (key, mana) in &edits.spells {
        // 前端只传数字 id，spellbook 的键是 spell_<id>，这里统一补前缀。
        let full_key = if key.starts_with("spell_") {
            key.clone()
        } else {
            format!("spell_{key}")
        };
        let Some(raw) = dict_str(root, &full_key) else {
            report.skipped.push(format!("法术 {full_key}"));
            continue;
        };
        let new_raw = replace_segment(&raw, 2, &fmt_num(*mana));
        if let Some(map) = root.get_mut("data").and_then(|d| d.as_object_mut()) {
            map.insert(full_key, Value::String(new_raw));
            report.applied += 1;
        }
    }
}

fn apply_rooms(root: &mut Value, edits: &Edits, report: &mut EditReport) {
    if edits.rooms.is_empty() {
        return;
    }
    let rows = root
        .get("data")
        .and_then(|d| d.as_array())
        .and_then(|cols| cols.first())
        .and_then(|c| c.as_array())
        .map(|a| a.len())
        .unwrap_or(0);
    for (room_id, weight) in &edits.rooms {
        let target = room_id.parse::<f64>().ok();
        let mut done = false;
        for row in 1..rows {
            if target == cell_num(root, row, 0) {
                if set_cell(root, row, 2, num_value(*weight)).is_ok() {
                    report.applied += 1;
                } else {
                    report.skipped.push(format!("房间 {room_id}"));
                }
                done = true;
                break;
            }
        }
        if !done {
            report.skipped.push(format!("房间 {room_id}"));
        }
    }
}

fn apply_enchants(root: &mut Value, edits: &Edits, report: &mut EditReport) {
    for (row_key, edit) in &edits.enchants {
        let Ok(row) = row_key.parse::<usize>() else {
            report.skipped.push(format!("附魔行 {row_key}"));
            continue;
        };
        let mut changed = 0;
        for (col, field) in [
            (0usize, edit.trigger.clone()),
            (1, edit.cond.clone()),
            (2, edit.effect.clone()),
        ] {
            if let Some(text) = field {
                if set_cell(root, row, col, Value::String(text)).is_ok() {
                    changed += 1;
                }
            }
        }
        if let Some(value) = &edit.value {
            if set_cell(root, row, 3, value.clone()).is_ok() {
                changed += 1;
            }
        }
        if changed > 0 {
            report.applied += changed;
        } else {
            report.skipped.push(format!("附魔行 {row_key}"));
        }
    }
}

fn apply_catalysts(root: &mut Value, edits: &Edits, report: &mut EditReport) {
    if edits.catalysts.is_empty() && edits.summon_count.is_none() {
        return;
    }
    let checked: std::collections::HashSet<&String> = edits.catalysts.iter().collect();
    let rows = root
        .get("data")
        .and_then(|d| d.as_array())
        .and_then(|cols| cols.get(2))
        .and_then(|c| c.as_array())
        .map(|a| a.len())
        .unwrap_or(0);
    for row in 1..rows {
        let ability = cell_str(root, row, 2);
        if ability.is_empty() {
            continue;
        }
        let mut pairs = parse_token(&cell_str(root, row, 14));
        if pairs.is_empty() {
            continue;
        }
        let mut changed = false;

        // 灵体伙伴出门数量：token 中 level=20 那一对的值。
        if Some(&ability) == Some(&"startBuff_randomNPCSummon".to_string()) {
            if let Some(count) = edits.summon_count {
                if let Some(pair) = pairs.iter_mut().find(|(l, _)| *l == 20.0) {
                    if pair.1 != count {
                        pair.1 = count;
                        changed = true;
                    }
                }
            }
        }

        // 勾选的催化：解锁等级全部 → 1（数值保持原版）。
        if checked.contains(&ability) {
            for pair in pairs.iter_mut() {
                if pair.0 != 1.0 {
                    pair.0 = 1.0;
                    changed = true;
                }
            }
        }

        if changed {
            // 把 token 同步回各档位列：4/6/8/10/12 = 等级，5/7/9/11/13 = 数值。
            for (i, (level, value)) in pairs.iter().enumerate() {
                if i > 4 {
                    break;
                }
                let _ = set_cell(root, row, 4 + i * 2, num_value(*level));
                let _ = set_cell(root, row, 5 + i * 2, num_value(*value));
            }
            if set_cell(root, row, 14, Value::String(build_token(&pairs))).is_ok() {
                report.applied += 1;
            } else {
                report.skipped.push(format!("催化 {ability}"));
            }
        }
    }
}

fn apply_venom(root: &mut Value, edits: &Edits, report: &mut EditReport) {
    let Some(damage) = edits.venom_damage else {
        return;
    };
    let rows = root
        .get("data")
        .and_then(|d| d.as_array())
        .and_then(|cols| cols.first())
        .and_then(|c| c.as_array())
        .map(|a| a.len())
        .unwrap_or(0);
    for row in 1..rows {
        if cell_str(root, row, 0) == "effect_poison" {
            for col in [7usize, 8] {
                if set_cell(root, row, col, num_value(damage)).is_ok() {
                    report.applied += 1;
                } else {
                    report.skipped.push(format!("毒液第 {col} 列"));
                }
            }
            return;
        }
    }
    report.skipped.push("毒液（effect_poison 行）".to_string());
}

fn apply_botanist(root: &mut Value, edits: &Edits, report: &mut EditReport) {
    let rows = root
        .get("data")
        .and_then(|d| d.as_array())
        .and_then(|cols| cols.first())
        .and_then(|c| c.as_array())
        .map(|a| a.len())
        .unwrap_or(0);
    let want: [(&str, Option<f64>); 3] = [
        ("relicSlot", edits.relic_slots),
        ("perkReroll", edits.blessing_reroll),
        ("telescopeReroll", edits.telescope_reroll),
    ];
    for (tag, value) in want {
        let Some(value) = value else { continue };
        let mut done = false;
        for row in 1..rows {
            if cell_str(root, row, 4) == tag {
                if set_cell(root, row, 5, num_value(value)).is_ok() {
                    report.applied += 1;
                } else {
                    report.skipped.push(format!("植物商人 {tag}"));
                }
                done = true;
                break;
            }
        }
        if !done {
            report.skipped.push(format!("植物商人 {tag}"));
        }
    }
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
    use serde_json::json;

    const REAL_GAME: &str = r"E:\project\Astral.Ascent.Build.25134351";

    #[test]
    fn strip_tags_works() {
        assert_eq!(strip_tags("[font=X]火球[/font]"), "火球");
        assert_eq!(
            strip_tags("[color=#fff]N°101[/color]（T1）"),
            "N°101（T1）"
        );
        assert_eq!(strip_tags("无标签{占位}"), "无标签{占位}");
    }

    #[test]
    fn token_roundtrip() {
        let pairs = parse_token("10_1;20_1");
        assert_eq!(pairs, vec![(10.0, 1.0), (20.0, 1.0)]);
        assert_eq!(build_token(&pairs), "10_1;20_1");
    }

    #[test]
    fn spell_segment_replace() {
        let raw = "Anim_CSPELL_1| 0 | 2 ||6 | |+|4||fire|155|1-9";
        assert_eq!(
            replace_segment(raw, 2, "1"),
            "Anim_CSPELL_1| 0 | 1 ||6 | |+|4||fire|155|1-9"
        );
    }

    #[test]
    fn spell_edit_adds_prefix() {
        // 前端只传数字 id，应用时必须补上 spell_ 前缀。
        let mut root = json!({"c2dictionary": true, "data": {
            "spell_57": "Anim_CSPELL_1| 0 | 2 ||6 | |+|4||fire|155|1-9"
        }});
        let mut edits = Edits::default();
        edits.spells.insert("57".to_string(), 1.0);
        let mut report = EditReport::default();
        apply_spells(&mut root, &edits, &mut report);
        assert_eq!(report.applied, 1);
        assert_eq!(
            dict_str(&root, "spell_57").unwrap(),
            "Anim_CSPELL_1| 0 | 1 ||6 | |+|4||fire|155|1-9"
        );
    }

    #[test]
    fn real_game_spell_edit_roundtrip() {
        let dir = Path::new(REAL_GAME);
        if !dir.is_dir() {
            return;
        }
        let catalog = list_catalog(dir).expect("目录提取应成功");
        let spell = catalog.spells.iter().find(|s| s.mana.is_some()).unwrap();
        let mut root = crate::backup::load_source(dir, "dictionary_spellbook.json").unwrap();
        let target = spell.mana.unwrap() + 1.0;
        let mut edits = Edits::default();
        edits.spells.insert(spell.id.to_string(), target);
        let mut report = EditReport::default();
        apply_spells(&mut root, &edits, &mut report);
        assert_eq!(report.applied, 1, "法术编辑应命中 spell_{}", spell.id);
        let raw = dict_str(&root, &format!("spell_{}", spell.id)).unwrap();
        let mana: f64 = raw.split('|').nth(2).unwrap().trim().parse().unwrap();
        assert_eq!(mana, target);
    }

    #[test]
    fn edits_semantics() {
        // c2array：data[列][行]，row0 为表头；col0=id、col1=类型、col2=权重。
        let mut root = json!({"c2array": true, "data": [
            [["ROOM ID"],[2]],
            [["Type"],["yaleeKingdom"]],
            [["weight"],[1]]
        ]});
        let mut edits = Edits::default();
        edits.rooms.insert("2".to_string(), 0.0);
        let mut report = EditReport::default();
        apply_rooms(&mut root, &edits, &mut report);
        assert_eq!(report.applied, 1);
        assert_eq!(cell_num(&root, 1, 2), Some(0.0));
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
        let bot = catalog.botanist.expect("应能读取植物商人升级项");
        assert_eq!(bot.relic_slot, 1.0);
        assert_eq!(bot.blessing_reroll, 1.0);
        assert_eq!(bot.telescope_reroll, 1.0);
    }
}
