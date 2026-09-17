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
use crate::module_names::{hero_name, one_line, Namer};
use crate::module_specs::{ModuleDef, Rebuild};
use crate::modules::{plain_field, EntryOut, FieldOut};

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
        Rebuild::PriceList => Ok(extract_botanist(def, root, namer)),
        // 概率页的两个模块逻辑独立、键名固定，实现放在 `module_chance`，这里只转发。
        Rebuild::TierChance => Ok(crate::module_chance::extract_tier_chance(def, root)),
        Rebuild::LevelRange => Ok(crate::module_chance::extract_level_range(def, root)),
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
        group: String::new(),
        inline: false,
        option_source: String::new(),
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
        .filter_map(|key| {
            // 字典键是 `spell_57`，而本地化键用的是**纯数字 ID**（`skill_name_57`）。
            // 早先误拼成 `skill_name_spell_57` 取不到文本，退回规则化翻译，
            // 界面上就只剩「法术 · 57」这种编号，必须取数字部分。
            let id = key.strip_prefix("spell_").unwrap_or(key).to_string();
            let raw = map.get(key).and_then(|v| v.as_str()).unwrap_or("").to_string();
            let segs: Vec<&str> = raw.split('|').collect();
            let seg = |i: usize| -> String {
                segs.get(i).map(|s| s.trim().to_string()).unwrap_or_default()
            };
            let mut fields = Vec::new();
            let pointer = format!("/data/{key}");

            // 法力是法术里唯一可批量的字段，直接在卡片上给输入框，省去逐条开弹窗。
            //
            // 注意：6 个招牌法术（`spell_1`~`spell_6`，即 `uSpell` 特性法术）的法力段
            // 在原版里就是空的 —— 它们靠冷却而不是法力驱动，因此**不参与批量**
            // （`batch = false`）：批量设为/乘/恢复原版都不会碰到它们，
            // 前端也会据此不给这些卡片勾选框。输入框仍保留，需要强行指定时手填即可。
            // 原版为空时存空字符串（而不是伪造 0），这样用户没动它就不会把空段写成 0。
            let mana = seg(SEG_MANA);
            let mana_empty = mana.is_empty();
            let mana_hint = if mana_empty {
                "特性法术：原版没有法力消耗，也不参与批量；需要强行指定时在此填入"
            } else {
                "原版多为 1-3"
            };
            let mana_value = match mana.parse::<f64>() {
                Ok(v) => Value::from(v),
                Err(_) => Value::String(String::new()),
            };
            let mut f = slot_field(
                def,
                "mana",
                "法力消耗",
                def.file,
                pointer.clone(),
                mana_value,
                "int",
                !mana_empty,
                mana_hint,
                &format!("seg:{SEG_MANA}"),
            );
            f.inline = true;
            fields.push(f);
            for (id_field, label, idx, hint) in [
                ("param_a", "参数 A", SEG_PARAM_A, "含义随法术而异，改动前请先备份"),
                ("param_b", "参数 B", SEG_PARAM_B, "含义随法术而异，改动前请先备份"),
            ] {
                if let Ok(v) = seg(idx).parse::<f64>() {
                    fields.push(slot_field(
                        def,
                        id_field,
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
            // 副标题只留关联命中行 ID：原先还带着 `spell_100` 这种原始键，
            // 用户反馈看不懂 —— 中文说明改由 `desc` 承担（见下方 skill_desc_<id>）。
            let mut sub = String::new();
            if let Ok(n) = handler_no.parse::<i64>() {
                if let Some((hid, row)) = handler_rows.first(n) {
                    sub = hid.to_string();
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
                            // 批量只允许调法力消耗（用户要求），伤害只能逐条改。
                            false,
                            "来自关联命中行，与法术伤害直接相关",
                            "",
                        ));
                    }
                }
            }

            // 名称一律取官方本地化；连本地化都没有的条目（如 `spell_0` 这种占位行）
            // 直接丢弃，避免列表里出现一条只有编号、什么都改不了的空白卡片。
            let name = match namer.text(&format!("skill_name_{id}")) {
                Some(text) => one_line(&text),
                None => return None,
            };

            // 卡片上显示游戏内的法术说明（`skill_desc_<id>`），而不是原始键。
            // 说明里会嵌套 `{textHint_uSpell}` / `{heroes_ayla}` / `{effect_aylaMark}`
            // 这类本地化引用，要展开一次；剩下的 `{value_xxx}` 是运行时数值，
            // 游戏里也没有对应文本，原样保留。
            let desc = namer
                .text(&format!("skill_desc_{id}"))
                .map(|t| one_line(&namer.expand(&t, 3)))
                .unwrap_or_default();

            // 元素筛选器给的是单个元素名，而这一段是 `electric;ice;fire;poison;neutral`
            // 这样的列表，取首个片段才能和筛选选项对上（与 FilterSrc::ColToken 同规则）。
            let element_tag = element.split(';').next().unwrap_or("").trim().to_string();

            Some(EntryOut {
                key: key.clone(),
                name,
                sub,
                desc,
                tags: vec![element_tag],
                fields,
                raw: Some(raw),
            })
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
                desc: String::new(),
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
            desc: String::new(),
            sub: ability,
            tags: vec![cell_str(root, row, 0)],
            fields,
            raw: Some(cell_str(root, row, 14)),
        });
    }
    out
}

// ── 起始属性与法术 ────────────────────────────────────────

/// 一个角色段落里的一行：类型 / 段内序号 / 行号 / 值。
struct StartRow {
    kind: String,
    idx: String,
    row: usize,
    value: Value,
}

/// 起始属性按**角色**聚合成一条：4 个起始法术 + 3 个起始光环 + 招牌法术。
///
/// 通用段落（`stat` / `lifeMax` / `manaMax`）不在这里出现——它对应
/// `params.rs` 里的「角色初始属性」，界面上归「初始配置 · 常用数值」卡片。
fn extract_start_values(def: &ModuleDef, root: &Value, namer: &Namer) -> Vec<EntryOut> {
    const KINDS: &[(&str, &str, &str)] = &[
        ("spell", "初始法术", "spell"),
        ("relic", "初始光环", "relic"),
        ("dSpell", "招牌法术", ""),
    ];

    let rows = row_count(root);
    let mut by_hero: std::collections::BTreeMap<i64, Vec<StartRow>> = std::collections::BTreeMap::new();
    for row in 1..rows {
        let kind = cell_str(root, row, 0);
        let tag = cell_str(root, row, 1);
        if kind.starts_with("---") || kind.is_empty() || tag.starts_with("---") || tag.is_empty() {
            continue;
        }
        if !KINDS.iter().any(|(k, _, _)| *k == kind) {
            continue;
        }
        let mut parts = tag.split(';');
        let hero_no = parts
            .next()
            .and_then(|s| s.trim().parse::<i64>().ok())
            .unwrap_or(0);
        if hero_no <= 0 {
            continue;
        }
        by_hero.entry(hero_no).or_default().push(StartRow {
            kind: kind.clone(),
            idx: parts.next().unwrap_or("").trim().to_string(),
            row,
            value: cell_value(root, row, 2),
        });
    }

    by_hero
        .into_iter()
        .map(|(hero_no, items)| {
            let mut fields = Vec::new();
            for (kind, group, source) in KINDS {
                let mut list: Vec<&StartRow> =
                    items.iter().filter(|item| item.kind == *kind).collect();
                list.sort_by_key(|item| idx_order(&item.idx));
                for (n, item) in list.iter().enumerate() {
                    let label = if *kind == "dSpell" {
                        (*group).to_string()
                    } else {
                        format!("{} {}", group, n + 1)
                    };
                    let id = if item.idx.is_empty() {
                        format!("{kind}_{}", n + 1)
                    } else {
                        format!("{kind}_{}", item.idx)
                    };
                    let hint = match *kind {
                        "spell" => "填法术 ID，可换成任意法术",
                        "relic" => "填光环 ID（0 = 空槽）",
                        _ => "招牌法术编号，原版等于角色编号",
                    };
                    let mut f = slot_field(
                        def,
                        &id,
                        &label,
                        def.file,
                        format!("/data/2/{}/0", item.row),
                        item.value.clone(),
                        "int",
                        false,
                        hint,
                        "",
                    );
                    f.group = (*group).to_string();
                    f.inline = true;
                    f.option_source = (*source).to_string();
                    fields.push(f);
                }
            }
            EntryOut {
                key: format!("h{hero_no}"),
                name: hero_name(namer, hero_no),
                sub: format!("角色 {hero_no}"),
                desc: String::new(),
                // 每个角色一张卡，不再需要「角色」筛选器，标签留空。
                tags: Vec::new(),
                fields,
                raw: None,
            }
        })
        .collect()
}

/// 段内序号排序：数字优先（1,2,3…），非数字排到最后。
fn idx_order(idx: &str) -> (i64, String) {
    match idx.parse::<i64>() {
        Ok(n) => (n, String::new()),
        Err(_) => (i64::MAX, idx.to_string()),
    }
}

// ── 植物商人（各档价格） ──────────────────────────────────

/// 每行的价格串（第 1 列）形如 `20*40*60*80*100*200*300*400*500*1000`，
/// 按档拆成独立字段后前端可以逐个编辑，重建时再用 `*` 拼回去。
fn extract_botanist(def: &ModuleDef, root: &Value, namer: &Namer) -> Vec<EntryOut> {
    let rows = row_count(root);
    let mut out = Vec::new();
    for row in 1..rows {
        let tag = cell_str(root, row, 4);
        if tag.is_empty() || tag == "stats tag" {
            continue;
        }
        let raw = cell_str(root, row, 1);
        let mut fields: Vec<FieldOut> = def
            .fields
            .iter()
            .map(|spec| {
                plain_field(
                    def,
                    spec,
                    format!("/data/{}/{row}/0", spec.col),
                    cell_value(root, row, spec.col),
                )
            })
            .collect();
        for (i, price) in raw.split('*').enumerate() {
            let text = price.trim();
            if text.is_empty() {
                continue;
            }
            let Ok(value) = text.parse::<f64>() else {
                continue;
            };
            let mut f = slot_field(
                def,
                &format!("price_{i}"),
                &format!("第 {} 档价格", i + 1),
                def.file,
                format!("/data/1/{row}/0"),
                Value::from(value),
                "int",
                false,
                "买这一档需要的太阳碎片",
                &format!("price:{i}"),
            );
            f.group = "各档价格".to_string();
            f.inline = true;
            fields.push(f);
        }
        let name = namer
            .resolve(&def.name, &tag, row, None, Some(root));
        out.push(EntryOut {
            key: format!("r{row}"),
            name: one_line(&name),
            desc: String::new(),
            sub: tag,
            tags: Vec::new(),
            fields,
            raw: Some(raw),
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
        let hero = hero_name(namer, h as i64);
        let name = namer
            .text(&format!("arsenal_passive_title_{id}"))
            .map(|t| one_line(&t))
            .unwrap_or_else(|| format!("武器被动 {id}"));
        let fields = def
            .fields
            .iter()
            .map(|spec| {
                plain_field(
                    def,
                    spec,
                    format!("/data/{}/{row}/0", spec.col),
                    cell_value(root, row, spec.col),
                )
            })
            .collect();
        out.push(EntryOut {
            key: format!("r{row}"),
            name,
            // 副标题写明「哪个角色的哪把武器的第几个被动」，筛选器也用中文角色名。
            desc: String::new(),
            sub: format!("{hero} · 武器 {} · 被动 {}", w as i64, p as i64),
            tags: vec![hero],
            fields,
            raw: None,
        });
    }
    out
}
