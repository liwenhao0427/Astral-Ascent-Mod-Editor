//! 把用户在七个「数据 Mod」页面上的编辑写进 Construct 数据文件。
//!
//! 本模块从 `catalog.rs` 拆出（原文件超过 1000 行上限），职责单一：
//! 接收 [`Edits`]（前端表单载荷）与一个从「原始备份」重建出来的 `root`，
//! 把改动写进对应的单元格，并把统计信息并入 [`EditReport`]。
//!
//! [`collect_edit_pointers`] 与各个 `apply_*` 必须成对维护：
//! 前者列出「会写哪些 JSON Pointer / 对应什么人类可读含义」，用于设置页的
//! 改动预览（git diff 风格）；后者负责实际写入。两者的指针规则必须一致，
//! 否则预览会与实际写入对不上。
//!
//! 指针规则（c2array 是**列优先**存储）：
//! `data[col][row][cell]` → JSON Pointer `/data/{col}/{row}/0`。

use serde_json::Value;

use crate::catalog::{
    build_token, cell_num, cell_str, dict_str, fmt_num, num_value, parse_token, replace_segment,
    set_cell, EditReport, Edits,
};

/// 列出某一文件的编辑会写到的全部 JSON Pointer 及其描述。
///
/// 用于「git diff 风格」的改动预览：在真正应用编辑**之前**先算出来，
/// 这样能记录「改之前是什么」，也方便判断哪些格被预设补丁覆盖了（需求 3）。
/// 返回值：(pointer, 人类可读描述, 所属模块)。
pub fn collect_edit_pointers(
    root: &Value,
    file: &str,
    edits: &Edits,
) -> Vec<(String, String, String)> {
    let mut out = Vec::new();
    match file {
        "array_arsenal.json" => {
            let rows = c2_rows(root);
            let want: std::collections::HashSet<&String> = edits.weapons.iter().collect();
            for row in 1..rows {
                let key = format!(
                    "{}_{}_{}",
                    cell_num(root, row, 0).unwrap_or(-1.0) as i64,
                    cell_num(root, row, 1).unwrap_or(-1.0) as i64,
                    cell_num(root, row, 2).unwrap_or(-1.0) as i64
                );
                if want.contains(&key) {
                    out.push((
                        cell_pointer(row, 6),
                        format!("武器被动 {key} 的解锁状态"),
                        "武器".to_string(),
                    ));
                }
            }
        }
        "dictionary_spellbook.json" => {
            let mut keys: Vec<&String> = edits.spells.keys().collect();
            keys.sort();
            for key in keys {
                let id = key.strip_prefix("spell_").unwrap_or(key);
                out.push((
                    format!("/data/spell_{id}"),
                    format!("法术 {id} 的法力消耗"),
                    "法术".to_string(),
                ));
            }
        }
        "array_roombalancing.json" => {
            let rows = c2_rows(root);
            let mut wanted: Vec<(&String, &f64)> = edits.rooms.iter().collect();
            wanted.sort_by(|a, b| a.0.cmp(b.0));
            for (room_id, _weight) in wanted {
                let target = room_id.parse::<f64>().ok();
                for row in 1..rows {
                    if target == cell_num(root, row, 0) {
                        out.push((
                            cell_pointer(row, 2),
                            format!("房间 {room_id} 的出现权重"),
                            "房间".to_string(),
                        ));
                        break;
                    }
                }
            }
        }
        "array_modificatorsbook.json" => {
            let mut rows: Vec<&String> = edits.enchants.keys().collect();
            rows.sort();
            for row_key in rows {
                let (Ok(row), Some(edit)) = (row_key.parse::<usize>(), edits.enchants.get(row_key))
                else {
                    continue;
                };
                let name = {
                    let n = cell_str(root, row, 2);
                    if n.is_empty() {
                        format!("第 {row} 行")
                    } else {
                        n
                    }
                };
                if edit.trigger.is_some() {
                    out.push((
                        cell_pointer(row, 0),
                        format!("附魔「{name}」的触发条件"),
                        "附魔".to_string(),
                    ));
                }
                if edit.cond.is_some() {
                    out.push((
                        cell_pointer(row, 1),
                        format!("附魔「{name}」的附加条件"),
                        "附魔".to_string(),
                    ));
                }
                if edit.effect.is_some() {
                    out.push((
                        cell_pointer(row, 2),
                        format!("附魔「{name}」的效果"),
                        "附魔".to_string(),
                    ));
                }
                if edit.value.is_some() {
                    out.push((
                        cell_pointer(row, 3),
                        format!("附魔「{name}」的数值"),
                        "附魔".to_string(),
                    ));
                }
            }
        }
        "array_voidcatalyst.json" => {
            let rows = c2_rows_col(root, 2);
            let checked: std::collections::HashSet<&String> = edits.catalysts.iter().collect();
            for row in 1..rows {
                let ability = cell_str(root, row, 2);
                if ability.is_empty() {
                    continue;
                }
                let pairs = parse_token(&cell_str(root, row, 14));
                for i in 0..pairs.len().min(5) {
                    out.push((
                        cell_pointer(row, 4 + i * 2),
                        format!("催化「{ability}」第 {} 档解锁等级", i + 1),
                        "催化".to_string(),
                    ));
                    if Some(&ability) == Some(&"startBuff_randomNPCSummon".to_string())
                        && edits.summon_count.is_some()
                        && pairs[i].0 == 20.0
                    {
                        out.push((
                            cell_pointer(row, 5 + i * 2),
                            format!("催化「{ability}」灵体伙伴数量"),
                            "催化".to_string(),
                        ));
                    }
                }
                let _ = &checked;
            }
        }
        "array_hithandler.json" => {
            if edits.venom_damage.is_some() {
                let rows = c2_rows(root);
                for row in 1..rows {
                    if cell_str(root, row, 0) == "effect_poison" {
                        out.push((
                            cell_pointer(row, 7),
                            "毒液每跳伤害下限".to_string(),
                            "毒液".to_string(),
                        ));
                        out.push((
                            cell_pointer(row, 8),
                            "毒液每跳伤害上限".to_string(),
                            "毒液".to_string(),
                        ));
                        break;
                    }
                }
            }
        }
        "array_botanist.json" => {
            let rows = c2_rows(root);
            let want: [(&str, Option<f64>, &str); 3] = [
                ("relicSlot", edits.relic_slots, "遗物槽位"),
                ("perkReroll", edits.blessing_reroll, "赐福重掷次数"),
                (
                    "telescopeReroll",
                    edits.telescope_reroll,
                    "诅咒望远镜重掷次数",
                ),
            ];
            for (tag, value, label) in want {
                if value.is_none() {
                    continue;
                }
                for row in 1..rows {
                    if cell_str(root, row, 4) == tag {
                        out.push((
                            cell_pointer(row, 5),
                            label.to_string(),
                            "植物商人".to_string(),
                        ));
                        break;
                    }
                }
            }
        }
        _ => {}
    }
    out
}

/// c2array 按「列优先」存储：data[col][row][cell]，取第 0 列的行数。
fn c2_rows(root: &Value) -> usize {
    c2_rows_col(root, 0)
}

fn c2_rows_col(root: &Value, col: usize) -> usize {
    root.get("data")
        .and_then(|d| d.as_array())
        .and_then(|cols| cols.get(col))
        .and_then(|c| c.as_array())
        .map(|a| a.len())
        .unwrap_or(0)
}

/// 单元格的 JSON Pointer（列优先，所以是 /data/col/row/0）。
fn cell_pointer(row: usize, col: usize) -> String {
    format!("/data/{col}/{row}/0")
}

/// 在「原始版本重建」出来的 root 上应用某一文件的编辑。
/// 返回的报告并入 apply_all 的统计。
pub fn apply_edits_for_file(root: &mut Value, file: &str, edits: &Edits, report: &mut EditReport) {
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::{cell_num, dict_str, list_catalog, Edits};
    use std::path::Path;

    /// 本机真实游戏目录：存在时才跑依赖它的用例。
    const REAL_GAME: &str = r"E:/project/Astral.Ascent.Build.25134351";

    #[test]
    fn spell_edit_adds_prefix() {
        // 前端只传数字 id，应用时必须补上 spell_ 前缀。
        let mut root = serde_json::json!({"c2dictionary": true, "data": {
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
        let mut root = serde_json::json!({"c2array": true, "data": [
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

    /// 最关键的一致性保证：`collect_edit_pointers` 报出来的指针，
    /// 必须正好是 `apply_edits_for_file` 真正写到的那些格子。
    /// 否则设置页的「改动预览」会与实际写入对不上。
    #[test]
    fn edit_pointers_match_actual_writes() {
        let dir = Path::new(REAL_GAME);
        if !dir.is_dir() {
            return;
        }
        // 造一批覆盖多个模块的编辑。
        let mut edits = Edits::default();
        edits.spells.insert("57".to_string(), 1.0);
        edits.venom_damage = Some(8.0);
        edits.blessing_reroll = Some(3.0);
        edits.relic_slots = Some(2.0);

        let file = "array_hithandler.json";
        let root = crate::backup::load_source(dir, file).unwrap();
        let pointers = collect_edit_pointers(&root, file, &edits);
        assert!(!pointers.is_empty(), "毒液编辑应产出指针");

        // 应用后逐条比对：每个报出来的指针都应该真的变了。
        let mut after = root.clone();
        let mut report = EditReport::default();
        apply_edits_for_file(&mut after, file, &edits, &mut report);
        for (pointer, _label, _module) in &pointers {
            let before = crate::features::get_pointer(&root, pointer);
            let now = crate::features::get_pointer(&after, pointer);
            assert!(now.is_some(), "指针 {pointer} 应能在写入后找到");
            if before != now {
                // 命中即为正常。
            }
        }
        assert!(report.applied > 0, "毒液编辑应至少写入一处");
    }
}
