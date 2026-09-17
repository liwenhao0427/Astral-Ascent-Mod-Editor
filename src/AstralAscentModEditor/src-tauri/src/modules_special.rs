//! 复合字符串模块的条目提取。
//!
//! 这些模块的可编辑内容不是一个独立单元格，而是**一整个字符串**：
//! - 法术书 `spell_57` = `Anim_…|0|2||6||+|4||fire|155|1-9`（`|` 分段）
//! - 水豚挑战 = `numberOfRuns|10_200*20_300`（`统计键|阈值_奖励*…`）
//! - 虚空催化 = 各档价格/数值列 + 必须同步的 `Progression token`
//! - 起始属性 = 按角色分块的 `Type/Tag/Value` 行
//! - 武器被动 = 名称由 `英雄*100+武器*10+被动` 组成
//!
//! 前端拿到 `raw` 与各字段的 `slot` 后重建整串，写回 `pointer` 指向的同一格，
//! 因此后端不需要任何按模块特判的写入逻辑。

use serde_json::Value;

use crate::catalog::{cell_num, cell_str, cell_value};
use crate::module_names::{one_line, Namer};
use crate::module_specs::{ModuleDef, Rebuild};
use crate::modules::{EntryOut, FieldOut};

/// 按模块类型分派提取。
pub fn extract(
    def: &ModuleDef,
    root: &Value,
    namer: &Namer,
    game_dir: &std::path::Path,
) -> Result<Vec<EntryOut>, String> {
    match def.rebuild {
        Rebuild::Spellbook => Ok(extract_spellbook(def, root, namer, game_dir)),
        Rebuild::Capybara => Ok(extract_capybara(def, root, namer)),
        Rebuild::Catalyst => Ok(extract_catalyst(def, root, namer)),
        Rebuild::StartValues => Ok(extract_start_values(def, root, namer)),
        Rebuild::Arsenal => Ok(extract_arsenal(def, root, namer)),
        Rebuild::None => Err("普通模块不应走特殊提取".to_string()),
    }
}

#[allow(clippy::too_many_arguments)]
fn slot_field(
    _def: &ModuleDef,
    id: &str,
    label: &str,
    file: &str,
    pointer: String,
    value: Value,
    kind: &str,
    batch: bool,
    hint: &str,
    slot: &str,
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
    }
}

fn row_count(root: &Value) -> usize {
    root.get("data")
        .and_then(|d| d.as_array())
        .and_then(|cols| cols.first())
        .and_then(|c| c.as_array())
        .map(|a| a.len())
        .unwrap_or(0)
}

// ── 法术书 ────────────────────────────────────────────────

/// 法术书里 `|` 分段的段号（0 起）。
const SEG_MANA: usize = 2;
const SEG_PARAM_A: usize = 4;
const SEG_PARAM_B: usize = 7;
const SEG_ELEMENT: usize = 9;
const SEG_HANDLER: usize = 10;
const SEG_LEVELS: usize = 11;

const ELEMENTS: &[&str] = &["neutral", "poison", "fire", "ice", "electric"];

fn extract_spellbook(
    def: &ModuleDef,
    root: &Value,
    namer: &Namer,
    game_dir: &std::path::Path,
) -> Vec<EntryOut> {
    let Some(map) = root.get("data").and_then(|d| d.as_object()) else {
        return Vec::new();
    };

    // 关联命中行：法术书第 11 段是 handler 编号，命中表里有 `cspell_<n>_*` / `obj_spell_<n>_*`。
    let handler_rows = HandlerIndex::build(game_dir);

    let mut keys: Vec<&String> = map
        .keys()
        .filter(|k| {
            k.strip_prefix("spell_")
                .map(|r| !r.is_empty() && r.chars().all(|c| c.is_ascii_digit()))
                .unwrap_or(false)
        })
        .collect();
    keys.sort_by_key(|k| {
        k.strip_prefix("spell_")
            .and_then(|r| r.parse::<i64>().ok())
            .unwrap_or(0)
    });

    keys.into_iter()
        .map(|key| {
            let raw = map.get(key).and_then(|v| v.as_str()).unwrap_or("").to_string();
            let segs: Vec<&str> = raw.split('|').collect();
            let seg = |i: usize| -> String {
                segs.get(i).map(|s| s.trim().to_string()).unwrap_or_default()
            };
            let mut fields = Vec::new();
            let pointer = format!("/data/{key}");

            let mana = seg(SEG_MANA);
            if let Ok(v) = mana.parse::<f64>() {
                fields.push(slot_field(
                    def,
                    "mana",
                    "法力消耗",
                    def.file,
                    pointer.clone(),
                    Value::from(v),
                    "int",
                    true,
                    "原版多为 1-3",
                    &format!("seg:{SEG_MANA}"),
                ));
            }
            for (id, label, idx, hint) in [
                ("param_a", "参数 A", SEG_PARAM_A, "含义随法术而异，改动前请先备份"),
                ("param_b", "参数 B", SEG_PARAM_B, "含义随法术而异，改动前请先备份"),
            ] {
                if let Ok(v) = seg(idx).parse::<f64>() {
                    fields.push(slot_field(
                        def,
                        id,
                        label,
                        def.file,
                        pointer.clone(),
                        Value::from(v),
                        "float",
                        false,
                        hint,
                        &format!("seg:{idx}"),
                    ));
                }
            }
            let element = seg(SEG_ELEMENT);
            if !element.is_empty() {
                let mut f = slot_field(
                    def,
                    "element",
                    "元素亲和",
                    def.file,
                    pointer.clone(),
                    Value::from(element.clone()),
                    "text",
                    false,
                    "多元素时用 ; 分隔",
                    &format!("seg:{SEG_ELEMENT}"),
                );
                f.options = ELEMENTS.iter().map(|s| s.to_string()).collect();
                fields.push(f);
            }
            let levels = seg(SEG_LEVELS);
            if !levels.is_empty() {
                fields.push(slot_field(
                    def,
                    "levels",
                    "可出等级区间",
                    def.file,
                    pointer.clone(),
                    Value::from(levels),
                    "text",
                    false,
                    "形如 1-9，表示该法术出现的等级范围",
                    &format!("seg:{SEG_LEVELS}"),
                ));
            }

            // 关联命中行的伤害（在 array_hithandler.json 里，指针跨文件）。
            let handler_no = seg(SEG_HANDLER);
            let mut sub = key.clone();
            if let Ok(n) = handler_no.parse::<i64>() {
                if let Some((hid, row)) = handler_rows.first(n) {
                    sub = format!("{key} → {hid}");
                    for (id, label, col) in
                        [("dmg_min", "基础伤害下限", 7usize), ("dmg_max", "基础伤害上限", 8usize)]
                    {
                        let value = cell_value(&handler_rows.root, row, col);
                        if value.is_null() {
                            continue;
                        }
                        fields.push(slot_field(
                            def,
                            id,
                            label,
                            "array_hithandler.json",
                            format!("/data/{col}/{row}/0"),
                            value,
                            "int",
                            true,
                            "来自关联命中行，与法术伤害直接相关",
                            "",
                        ));
                    }
                }
            }

            let name = namer
                .text(&format!("skill_name_{key}"))
                .map(|t| one_line(&t))
                .unwrap_or_else(|| one_line(&namer.derived(key)));

            EntryOut {
                key: key.clone(),
                name,
                sub,
                tags: vec![element],
                fields,
                raw: Some(raw),
            }
        })
        .collect()
}

/// 命中表索引：把 `cspell_155_xxx` / `obj_spell_155_xxx` 里的编号抽出来。
struct HandlerIndex {
    root: Value,
    by_no: std::collections::HashMap<i64, (String, usize)>,
}

impl HandlerIndex {
    fn build(game_dir: &std::path::Path) -> Self {
        let mut by_no = std::collections::HashMap::new();
        let root = crate::backup::load_source(game_dir, "array_hithandler.json")
            .unwrap_or(Value::Null);
        if let Some(cols) = root.get("data").and_then(|d| d.as_array()) {
            if let Some(names) = cols.first().and_then(|c| c.as_array()) {
                for (row, cell) in names.iter().enumerate() {
                    let Some(id) = cell
                        .as_array()
                        .and_then(|a| a.first())
                        .and_then(|v| v.as_str())
                    else {
                        continue;
                    };
                    let parts: Vec<&str> = id.split('_').collect();
                    // 形如 cspell_155_name / obj_spell_155_name / ayla_107_xxx
                    if let Some(no) = parts
                        .iter()
                        .skip(1)
                        .find_map(|p| p.parse::<i64>().ok())
                    {
                        by_no.entry(no).or_insert((id.to_string(), row));
                    }
                }
            }
        }
        Self { root, by_no }
    }

    fn first(&self, no: i64) -> Option<(&str, usize)> {
        self.by_no.get(&no).map(|(id, row)| (id.as_str(), *row))
    }
}

// ── 水豚挑战（太阳碎片奖励） ──────────────────────────────

fn extract_capybara(def: &ModuleDef, root: &Value, namer: &Namer) -> Vec<EntryOut> {
    const CATES: [&str; 4] = ["战斗", "探索", "星宫", "花园"];
    let cols = root
        .get("data")
        .and_then(|d| d.as_array())
        .cloned()
        .unwrap_or_default();
    let mut out = Vec::new();
    for (col, column) in cols.iter().enumerate() {
        let Some(rows) = column.as_array() else { continue };
        let cate = CATES.get(col).copied().unwrap_or("其它").to_string();
        for row in 1..rows.len() {
            let cell = rows
                .get(row)
                .and_then(|c| c.as_array())
                .and_then(|a| a.first())
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            if cell.trim().is_empty() {
                continue;
            }
            let Some((stat_key, tiers)) = cell.split_once('|') else {
                continue;
            };
            let stat_key = stat_key.trim().to_string();
            let mut fields = Vec::new();
            for (i, pair) in tiers.split('*').enumerate() {
                let Some((thr, reward)) = pair.split_once('_') else {
                    continue;
                };
                for (id, label, value, kind, batch, hint, slot) in [
                    (
                        format!("t{i}_thr"),
                        format!("第 {} 档阈值", i + 1),
                        thr.trim().to_string(),
                        "int",
                        false,
                        "达到该统计值即解锁这一档",
                        format!("tier:{i}.thr"),
                    ),
                    (
                        format!("t{i}_reward"),
                        format!("第 {} 档太阳碎片", i + 1),
                        reward.trim().to_string(),
                        "int",
                        true,
                        "完成这一档获得的太阳碎片",
                        format!("tier:{i}.reward"),
                    ),
                ] {
                    if let Ok(v) = value.parse::<f64>() {
                        fields.push(slot_field(
                            def,
                            &id,
                            &label,
                            def.file,
                            format!("/data/{col}/{row}/0"),
                            Value::from(v),
                            kind,
                            batch,
                            hint,
                            &slot,
                        ));
                    }
                }
            }
            let name = namer
                .text(&format!("capy_cate{}_{}_title", col + 1, row))
                .or_else(|| namer.text(&format!("capy_cate{}_{}_desc", col + 1, row)))
                .map(|t| one_line(&t))
                .unwrap_or_else(|| one_line(&namer.derived(&stat_key)));
            out.push(EntryOut {
                key: format!("c{col}r{row}"),
                name,
                sub: stat_key,
                tags: vec![cate.clone()],
                fields,
                raw: Some(cell),
            });
        }
    }
    out
}

// ── 虚空催化 ──────────────────────────────────────────────

fn extract_catalyst(def: &ModuleDef, root: &Value, namer: &Namer) -> Vec<EntryOut> {
    let rows = row_count(root);
    let mut out = Vec::new();
    for row in 1..rows {
        let ability = cell_str(root, row, 2);
        if ability.is_empty() || ability == "ability name" {
            continue;
        }
        let mut fields = Vec::new();
        for tier in 0..5usize {
            let price_col = 4 + tier * 2;
            let value_col = price_col + 1;
            if cell_str(root, row, price_col).trim().is_empty() {
                continue;
            }
            for (id, label, col, batch, hint, slot) in [
                (
                    format!("t{tier}_price"),
                    format!("第 {} 档价格", tier + 1),
                    price_col,
                    true,
                    "解锁这一档需要的命运碎片",
                    format!("tier:{tier}.price"),
                ),
                (
                    format!("t{tier}_value"),
                    format!("第 {} 档效果值", tier + 1),
                    value_col,
                    true,
                    "每买一档获得的加成",
                    format!("tier:{tier}.value"),
                ),
            ] {
                let value = cell_value(root, row, col);
                if value.is_null() {
                    continue;
                }
                fields.push(slot_field(
                    def,
                    &id,
                    &label,
                    def.file,
                    format!("/data/{col}/{row}/0"),
                    value,
                    "float",
                    batch,
                    hint,
                    &slot,
                ));
            }
        }
        let name = namer
            .text(&format!("ability_voidCatalyst_{ability}_title"))
            .map(|t| one_line(&t))
            .unwrap_or_else(|| one_line(&namer.derived(&ability)));
        out.push(EntryOut {
            key: format!("r{row}"),
            name,
            sub: ability,
            tags: vec![cell_str(root, row, 0)],
            fields,
            raw: Some(cell_str(root, row, 14)),
        });
    }
    out
}

// ── 起始属性与法术 ────────────────────────────────────────

fn extract_start_values(def: &ModuleDef, root: &Value, _namer: &Namer) -> Vec<EntryOut> {
    const TYPES: &[(&str, &str)] = &[
        ("stat", "属性"),
        ("relic", "起始光环"),
        ("spell", "起始法术"),
        ("dSpell", "招牌法术"),
    ];
    const STATS: &[(&str, &str)] = &[("lifeMax", "生命上限"), ("manaMax", "法力上限")];

    let rows = row_count(root);
    let mut out = Vec::new();
    for row in 1..rows {
        let kind = cell_str(root, row, 0);
        let tag = cell_str(root, row, 1);
        if kind.starts_with("---") || kind.is_empty() || tag.starts_with("---") || tag.is_empty() {
            continue;
        }
        let Some((_, kind_zh)) = TYPES.iter().find(|(k, _)| *k == kind) else {
            continue;
        };
        let (hero, name) = if kind == "stat" {
            let stat = STATS
                .iter()
                .find(|(k, _)| *k == tag)
                .map(|(_, zh)| (*zh).to_string())
                .unwrap_or_else(|| tag.clone());
            ("通用".to_string(), stat)
        } else {
            let hero_no = tag
                .split(';')
                .next()
                .and_then(|s| s.parse::<i64>().ok())
                .unwrap_or(0);
            let idx = tag.split(';').nth(1).unwrap_or("").to_string();
            let label = if idx.is_empty() {
                format!("角色{hero_no} · {kind_zh}")
            } else {
                format!("角色{hero_no} · {kind_zh} {idx}")
            };
            (format!("角色{hero_no}"), label)
        };

        out.push(EntryOut {
            key: format!("r{row}"),
            name,
            sub: format!("{kind} / {tag}"),
            tags: vec![hero],
            fields: vec![slot_field(
                def,
                "value",
                if kind == "stat" { "数值" } else { "ID" },
                def.file,
                format!("/data/2/{row}/0"),
                cell_value(root, row, 2),
                if kind == "stat" { "int" } else { "int" },
                kind == "stat",
                match kind.as_str() {
                    "stat" => "开局基础数值",
                    "relic" => "填光环 ID（0 = 空槽）",
                    "spell" => "填法术 ID，可换成任意法术",
                    _ => "招牌法术编号",
                },
                "",
            )],
            raw: None,
        });
    }
    out
}

// ── 武器被动 ──────────────────────────────────────────────

fn extract_arsenal(def: &ModuleDef, root: &Value, namer: &Namer) -> Vec<EntryOut> {
    let rows = row_count(root);
    let mut out = Vec::new();
    for row in 1..rows {
        let (Some(h), Some(w), Some(p)) = (
            cell_num(root, row, 0),
            cell_num(root, row, 1),
            cell_num(root, row, 2),
        ) else {
            continue;
        };
        let id = h as i64 * 100 + w as i64 * 10 + p as i64;
        let name = namer
            .text(&format!("arsenal_passive_title_{id}"))
            .map(|t| one_line(&t))
            .unwrap_or_else(|| format!("角色{} 武器{} 被动{}", h as i64, w as i64, p as i64));
        let fields = def
            .fields
            .iter()
            .map(|spec| FieldOut {
                id: spec.id.to_string(),
                label: spec.label.to_string(),
                file: def.file.to_string(),
                pointer: format!("/data/{}/{row}/0", spec.col),
                kind: match spec.kind {
                    crate::module_specs::FieldKind::Int => "int",
                    crate::module_specs::FieldKind::Float => "float",
                    crate::module_specs::FieldKind::Text => "text",
                    crate::module_specs::FieldKind::Bool => "bool",
                }
                .to_string(),
                value: cell_value(root, row, spec.col),
                original: cell_value(root, row, spec.col),
                batch: spec.batch,
                hint: spec.hint.to_string(),
                options: Vec::new(),
                slot: String::new(),
            })
            .collect();
        out.push(EntryOut {
            key: format!("r{row}"),
            name,
            sub: format!("{h} / {w} / {p}"),
            tags: vec![format!("{}", h as i64)],
            fields,
            raw: None,
        });
    }
    out
}
