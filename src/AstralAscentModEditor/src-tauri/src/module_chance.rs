//! 「概率」页的数据模块：按**稀有度**调整光环 / 附魔的出现概率。
//!
//! 单独成文件的原因：这几个模块的字段不是「一个单元格一个值」，而是要把
//! `dictionary_globalvalues.json` 里一整串分号 / 连字符分隔的文本拆成
//! 若干子字段再拼回去。规则与 `modules_special.rs` 的其它复合字符串模块同构，
//! 但数据源单一、键名固定，独立成文件比塞进 800 行的 `module_list.rs` 更好读。
//!
//! 数据源与证据：
//! - `aura_tierLootChance_wN   = 90;4;0;6`（N = 1..6，世界）
//! - `gambit_tierLootChance_wN = 95;5;0;0`
//!   四个值依次是 普通 / 英雄 / 神话 / 星体。档位名取自本地化键
//!   `gambit_common`=普通、`gambit_rare`=英雄、`gambit_very_rare`=神话、
//!   `gambit_ultra_rare`=星体（`uiTutorial_barbecue_B` 里
//!   「大多数光环分为 普通、英雄 和 神话 三种稀有度」可交叉验证）。
//! - 法术**没有**按稀有度的抽取权重表：`dictionary_globalvalues.json` 里
//!   与法术相关的键只有等级区间（`spell_worldSpellLevel_wN` = `3-7` 之类）
//!   与几个出现概率，因此法术那一组只能给这两类，界面上要说明清楚。

use serde_json::Value;

use crate::module_specs::ModuleDef;
use crate::modules::{EntryOut, FieldOut};

/// 稀有度档位：顺序即 `*_tierLootChance_*` 串里四个值的顺序。
pub const TIERS: &[(&str, &str)] = &[
    ("common", "普通"),
    ("rare", "英雄"),
    ("veryRare", "神话"),
    ("ultraRare", "星体"),
];

/// 概率表按世界分行。原版只用到 w1-w5，w6 全为 0（保留以便对照）。
const WORLDS: &[&str] = &["w1", "w2", "w3", "w4", "w5", "w6"];

/// 模块 id → 概率表的键前缀。
pub fn tier_chance_prefix(module_id: &str) -> Option<&'static str> {
    match module_id {
        "chance_aura" => Some("aura_tierLootChance"),
        "chance_gambit" => Some("gambit_tierLootChance"),
        _ => None,
    }
}

/// 法术等级区间：掉落 / 黄道 / 日月三套，各 4 个世界。
pub const SPELL_LEVEL_KEYS: &[(&str, &str)] = &[
    ("spell_worldSpellLevel_w1", "掉落法术 · 世界 1"),
    ("spell_worldSpellLevel_w2", "掉落法术 · 世界 2"),
    ("spell_worldSpellLevel_w3", "掉落法术 · 世界 3"),
    ("spell_worldSpellLevel_w4", "掉落法术 · 世界 4"),
    ("spell_zodiacSpellLevel_w1", "黄道法术 · 世界 1"),
    ("spell_zodiacSpellLevel_w2", "黄道法术 · 世界 2"),
    ("spell_zodiacSpellLevel_w3", "黄道法术 · 世界 3"),
    ("spell_zodiacSpellLevel_w4", "黄道法术 · 世界 4"),
    ("spell_sunMoonSpellLevel_w1", "日月法术 · 世界 1"),
    ("spell_sunMoonSpellLevel_w2", "日月法术 · 世界 2"),
    ("spell_sunMoonSpellLevel_w3", "日月法术 · 世界 3"),
    ("spell_sunMoonSpellLevel_w4", "日月法术 · 世界 4"),
];

/// 与法术出现相关的全局概率项（`dictionary_globalvalues.json` 的数值键）。
///
/// 名称里的 c / s / u 是游戏内部前缀，官方没有给出中文，这里按「普通 / 稀有 /
/// 招牌」直译并保留原始键名，便于与数据文件对照。
pub const SPELL_CHANCE_KEYS: &[(&str, &str)] = &[
    ("endOfLevelReward_spell", "房间结算掉落法术的概率"),
    ("ldi_spawnRarity_spellLoot", "地图生成法术房的概率"),
    ("ldi_maxPerWorld_spellLoot", "每个世界最多法术掉落次数"),
    ("merchant_altar_cSpellChance", "商店法术出现概率 · c"),
    ("merchant_altar_sSpellChance", "商店法术出现概率 · s"),
    ("merchant_altar_uSpellChance", "商店法术出现概率 · u"),
];

#[allow(clippy::too_many_arguments)]
fn field(
    id: &str,
    label: &str,
    file: &str,
    pointer: String,
    value: Value,
    kind: &str,
    batch: bool,
    hint: &str,
    slot: &str,
    inline: bool,
) -> FieldOut {
    FieldOut {
        id: id.to_string(),
        label: label.to_string(),
        file: file.to_string(),
        pointer,
        kind: kind.to_string(),
        original: value.clone(),
        value,
        batch,
        hint: hint.to_string(),
        options: Vec::new(),
        slot: slot.to_string(),
        group: String::new(),
        inline,
        option_source: String::new(),
    }
}

/// 稀有度概率表：一个世界一条，四个档位各一个可批量字段。
pub fn extract_tier_chance(def: &ModuleDef, root: &Value) -> Vec<EntryOut> {
    let Some(map) = root.get("data").and_then(|d| d.as_object()) else {
        return Vec::new();
    };
    let Some(prefix) = tier_chance_prefix(def.id) else {
        return Vec::new();
    };

    let mut out = Vec::new();
    for (i, world) in WORLDS.iter().enumerate() {
        let key = format!("{prefix}_{world}");
        let Some(raw) = map.get(&key).and_then(|v| v.as_str()) else {
            continue;
        };
        let values: Vec<&str> = raw.split(';').map(str::trim).collect();
        let mut fields = Vec::new();
        for (t, (_slug, label)) in TIERS.iter().enumerate() {
            let value = values.get(t).copied().unwrap_or("");
            fields.push(field(
                &format!("tier{}", t + 1),
                label,
                def.file,
                format!("/data/{key}"),
                Value::from(value.parse::<f64>().unwrap_or(0.0)),
                "float",
                true,
                "该稀有度在这个世界的出现百分比",
                &format!("seg:{t}"),
                true,
            ));
        }
        let total: f64 = values.iter().filter_map(|v| v.parse::<f64>().ok()).sum();
        out.push(EntryOut {
            key: format!("r{}", i + 1),
            name: format!("世界 {}", i + 1),
            desc: String::new(),
            sub: format!("{key}   四档合计 {total}"),
            tags: Vec::new(),
            fields,
            raw: Some(raw.to_string()),
        });
    }
    out
}

/// 法术等级区间：原版有的是 `3-7`，有的只是单个数字，两种都要能读能写。
pub fn extract_level_range(def: &ModuleDef, root: &Value) -> Vec<EntryOut> {
    let Some(map) = root.get("data").and_then(|d| d.as_object()) else {
        return Vec::new();
    };

    let mut out = Vec::new();
    for (key, label) in SPELL_LEVEL_KEYS {
        let Some(value) = map.get(*key) else {
            continue;
        };
        let (lo, hi) = match value {
            Value::String(s) => match s.trim().split_once('-') {
                Some((a, b)) => (
                    a.trim().parse::<f64>().unwrap_or(0.0),
                    b.trim().parse::<f64>().unwrap_or(0.0),
                ),
                None => {
                    let v = s.trim().parse::<f64>().unwrap_or(0.0);
                    (v, v)
                }
            },
            other => {
                let v = other.as_f64().unwrap_or(0.0);
                (v, v)
            }
        };
        let raw = match value {
            Value::String(s) => s.clone(),
            other => other.to_string(),
        };
        let fields = vec![
            field(
                "min",
                "最低等级",
                def.file,
                format!("/data/{key}"),
                Value::from(lo),
                "float",
                true,
                "该来源的法术在这个世界的最低等级",
                "min",
                true,
            ),
            field(
                "max",
                "最高等级",
                def.file,
                format!("/data/{key}"),
                Value::from(hi),
                "float",
                true,
                "最高等级；与原版同为单个数字时只写最低等级",
                "max",
                true,
            ),
        ];
        out.push(EntryOut {
            key: (*key).to_string(),
            name: (*label).to_string(),
            desc: String::new(),
            sub: format!("{key}   原版 {raw}"),
            tags: Vec::new(),
            fields,
            raw: Some(raw),
        });
    }
    out
}
