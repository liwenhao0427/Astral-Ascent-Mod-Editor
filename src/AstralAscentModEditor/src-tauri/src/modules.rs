//! 「数据 Mod」模块体系：把 [`crate::module_list::MODULES`] 里声明的模块
//! 提取成前端可直接渲染的条目列表（含中文名、可编辑字段、筛选标签）。
//!
//! 与既有页面的关系：`catalog.rs` 负责社区 Mod 那七个专用页面，
//! 本模块负责「每个数据表一个 tab」的通用页面。两者共用 `Edits` 载荷，
//! 写入时都从「原始备份」重建，因此取消编辑能干净回到原版。
//!
//! 复合字符串（法术书 / 水豚挑战 / 虚空催化 / 起始属性 / 武器被动）由
//! [`crate::modules_special`] 生成字段，前端按 `rebuild` 规则重建整串后写回同一格。

use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::backup;
use crate::catalog::{cell_text, cell_value};
use crate::module_list::{find_module, global_family, global_world_name, MODULES};
use crate::module_names::{one_line, Namer};
use crate::module_specs::*;

/// 一次模块编辑：直接落到某个文件的某个 JSON Pointer。
#[derive(Deserialize, Serialize, Clone)]
pub struct ModuleEdit {
    pub module: String,
    pub label: String,
    pub file: String,
    pub pointer: String,
    pub value: Value,
}

#[derive(Serialize)]
pub struct ModuleInfo {
    pub id: String,
    pub group: String,
    pub title: String,
    pub file: String,
    pub desc: String,
    pub count: usize,
    pub batch: bool,
    /// 归属页面：`config` / `spells` / `botanist` / `auras` / `other`。
    pub home: String,
}

#[derive(Serialize)]
pub struct FilterOptionSet {
    pub id: String,
    pub label: String,
    pub options: Vec<String>,
}

#[derive(Serialize, Clone)]
pub struct FieldOut {
    pub id: String,
    pub label: String,
    pub file: String,
    pub pointer: String,
    /// `int` / `float` / `text` / `bool`
    pub kind: String,
    pub value: Value,
    pub original: Value,
    pub batch: bool,
    pub hint: String,
    /// 枚举字段的可选值（元素等），普通字段为空。
    pub options: Vec<String>,
    /// 复合字段的槽位标识（前端按它重建整串），普通字段为空。
    pub slot: String,
    /// 卡片上的分组名（如「初始法术」「初始光环」「各档价格」），空表示不分组。
    pub group: String,
    /// 是否在卡片上直接渲染输入控件（否则只在详情弹窗里编辑）。
    pub inline: bool,
    /// 搜索下拉的候选来源：`spell` / `relic`，空表示普通输入框。
    pub option_source: String,
}

#[derive(Serialize, Clone)]
pub struct EntryOut {
    /// 稳定标识（行号或字典键）。
    pub key: String,
    pub name: String,
    /// 副标题：原始语义键。
    pub sub: String,
    /// 条目的人话说明（可选，空串表示没有）。
    ///
    /// 目前只有光环池用到：`array_relicsbook.json` 没有描述列，但每一行的
    /// 语义标签在本地化里都有 `auraEffect_<标签>` 模板，拼起来就是游戏内
    /// 显示的那段效果说明，见 [`crate::module_names::aura_desc`]。
    pub desc: String,
    /// 与 `ModuleData::filters` 顺序一一对应的筛选标签。
    pub tags: Vec<String>,
    pub fields: Vec<FieldOut>,
    /// 复合模块的原始字符串（供前端重建）。
    pub raw: Option<String>,
}

#[derive(Serialize)]
pub struct ModuleData {
    pub info: ModuleInfo,
    pub filters: Vec<FilterOptionSet>,
    pub entries: Vec<EntryOut>,
    pub rebuild: String,
    /// 当前磁盘文件是否已偏离初始化原版（说明有改动生效中）。
    pub file_changed: bool,
}

fn kind_name(kind: FieldKind) -> &'static str {
    match kind {
        FieldKind::Int => "int",
        FieldKind::Float => "float",
        FieldKind::Text => "text",
        FieldKind::Bool => "bool",
    }
}

/// 由声明式字段定义构造输出字段（普通模块与武器被动共用）。
pub fn plain_field(def: &ModuleDef, spec: &FieldSpec, pointer: String, value: Value) -> FieldOut {
    FieldOut {
        id: spec.id.to_string(),
        label: spec.label.to_string(),
        file: def.file.to_string(),
        pointer,
        kind: kind_name(spec.kind).to_string(),
        value: value.clone(),
        original: value,
        batch: spec.batch,
        hint: spec.hint.to_string(),
        options: Vec::new(),
        slot: String::new(),
        group: String::new(),
        inline: false,
        option_source: String::new(),
    }
}

fn rebuild_name(rebuild: Rebuild) -> &'static str {
    match rebuild {
        Rebuild::None => "none",
        Rebuild::Spellbook => "spellbook",
        Rebuild::Capybara => "capybara",
        Rebuild::Catalyst => "catalyst",
        Rebuild::StartValues => "startValues",
        Rebuild::Arsenal => "arsenal",
        Rebuild::PriceList => "prices",
        Rebuild::TierChance => "tierChance",
        Rebuild::LevelRange => "levelRange",
    }
}

/// 命中表按 Handler ID 前缀归类，用于「来源」筛选。
pub fn hit_kind(handler_id: &str) -> &'static str {
    let head = handler_id.split('_').next().unwrap_or("");
    match head {
        "obj" => {
            if handler_id.contains("weapon") {
                "武器"
            } else if handler_id.contains("perks") {
                "赐福"
            } else if handler_id.contains("player_skin") {
                "玩家皮肤"
            } else if handler_id.contains("gimmick") {
                "元素效果"
            } else {
                "法术"
            }
        }
        "cspell" => "法术",
        "ayla" | "kiran" | "calie" | "octave" | "yamat" | "arven" => "普攻与招牌",
        "fastFall" => "下落攻击",
        _ => "其它",
    }
}

/// 字典模块的键筛选。
pub fn select_key(select: Select, key: &str) -> bool {
    match select {
        Select::GlobalValues => {
            // 跳过 `-----` 之类的分区注释键。
            !key.is_empty() && !key.starts_with('-') && !key.chars().all(|c| c == '-' || c == ' ')
        }
        Select::Spellbook => {
            key.strip_prefix("spell_")
                .map(|rest| !rest.is_empty() && rest.chars().all(|c| c.is_ascii_digit()))
                .unwrap_or(false)
        }
        Select::RegisterGimmick => key.starts_with("gimmick_") || key.starts_with("effect_"),
        Select::RegisterPerk => key.starts_with("perks_"),
        Select::RegisterSummon => key.starts_with("npcSummon_") || key.starts_with("zodiacSummon_"),
        Select::RegisterImprint => key.starts_with("imprint"),
        Select::RegisterTelescope => key.starts_with("telescope_"),
        Select::RegisterMalice => key.starts_with("malice_"),
        Select::RegisterPassive => key.starts_with("passive_"),
        Select::SpellChance => crate::module_chance::SPELL_CHANCE_KEYS
            .iter()
            .any(|(k, _)| *k == key),
    }
}

/// 列出全部模块的概要（左侧导航用）。`count` 需要读取数据，失败时记 0。
pub fn list_modules(game_dir: &Path) -> Vec<ModuleInfo> {
    let mut out = Vec::new();
    for def in MODULES {
        let count = count_entries(game_dir, def).unwrap_or(0);
        out.push(ModuleInfo {
            id: def.id.to_string(),
            group: def.group.to_string(),
            title: def.title.to_string(),
            file: def.file.to_string(),
            desc: def.desc.to_string(),
            count,
            batch: def.has_batch(),
            home: crate::module_list::module_home(def.id).to_string(),
        });
    }
    out
}

fn count_entries(game_dir: &Path, def: &ModuleDef) -> Result<usize, String> {
    let root = backup::load_source(game_dir, def.file)?;

    // 概率表的条目是「一整串分号分隔的文本」，按行 / 按数值统计都会得到 0，
    // 必须按键统计。
    if def.rebuild == Rebuild::TierChance {
        let Some(prefix) = crate::module_chance::tier_chance_prefix(def.id) else {
            return Ok(0);
        };
        return Ok(root
            .get("data")
            .and_then(|d| d.as_object())
            .map(|m| m.keys().filter(|k| k.starts_with(prefix)).count())
            .unwrap_or(0));
    }
    if def.rebuild == Rebuild::LevelRange {
        return Ok(root
            .get("data")
            .and_then(|d| d.as_object())
            .map(|m| {
                crate::module_chance::SPELL_LEVEL_KEYS
                    .iter()
                    .filter(|(k, _)| m.contains_key(*k))
                    .count()
            })
            .unwrap_or(0));
    }

    Ok(match def.shape {
        Shape::Rows { key_col } => {
            let rows = row_count(&root);
            (1..rows)
                .filter(|r| !cell_text(&root, *r, key_col).trim().is_empty())
                .count()
        }
        Shape::Keys { select } => root
            .get("data")
            .and_then(|d| d.as_object())
            .map(|map| {
                map.keys()
                    .filter(|k| select_key(select, k))
                    .filter(|k| map.get(*k).map(|v| v.is_number()).unwrap_or(false))
                    .count()
            })
            .unwrap_or(0),
    })
}

fn row_count(root: &Value) -> usize {
    root.get("data")
        .and_then(|d| d.as_array())
        .and_then(|cols| cols.first())
        .and_then(|c| c.as_array())
        .map(|a| a.len())
        .unwrap_or(0)
}

/// 读取单个模块的全部条目。
pub fn list_module(game_dir: &Path, id: &str) -> Result<ModuleData, String> {
    let def = find_module(id).ok_or_else(|| format!("未知模块：{id}"))?;
    let root = backup::load_source(game_dir, def.file)?;
    let loca = backup::load_source(game_dir, "dictionary_localisation_chinese_simplified.json")?;
    let empty = serde_json::Map::new();
    let loca_map = loca
        .get("data")
        .and_then(|d| d.as_object())
        .unwrap_or(&empty);
    let namer = Namer::new(loca_map);

    let entries = if def.rebuild != Rebuild::None {
        crate::modules_special::extract(def, &root, &namer, game_dir)?
    } else {
        match def.shape {
            Shape::Rows { key_col } => extract_rows(def, &root, &namer, key_col),
            Shape::Keys { select } => extract_keys(def, &root, &namer, select),
        }
    };

    let filters = build_filters(def, &entries);
    let file_changed = current_differs(game_dir, def.file);

    Ok(ModuleData {
        info: ModuleInfo {
            id: def.id.to_string(),
            group: def.group.to_string(),
            title: def.title.to_string(),
            file: def.file.to_string(),
            desc: def.desc.to_string(),
            count: entries.len(),
            batch: def.has_batch(),
            home: crate::module_list::module_home(def.id).to_string(),
        },
        filters,
        entries,
        rebuild: rebuild_name(def.rebuild).to_string(),
        file_changed,
    })
}

/// 当前磁盘文件是否与初始化原版不同。
fn current_differs(game_dir: &Path, file: &str) -> bool {
    match (
        backup::load_source(game_dir, file),
        crate::game_data::load(game_dir, file),
    ) {
        (Ok(source), Ok(current)) => source != current,
        _ => false,
    }
}

fn build_filters(def: &ModuleDef, entries: &[EntryOut]) -> Vec<FilterOptionSet> {
    def.filters
        .iter()
        .enumerate()
        .map(|(idx, f)| {
            let mut options: Vec<String> = match f.src {
                FilterSrc::Fixed(list) => list.iter().map(|s| s.to_string()).collect(),
                _ => {
                    let mut seen: Vec<String> = Vec::new();
                    for e in entries {
                        if let Some(v) = e.tags.get(idx) {
                            if !v.is_empty() && !seen.contains(v) {
                                seen.push(v.clone());
                            }
                        }
                    }
                    seen
                }
            };
            options.sort();
            FilterOptionSet {
                id: f.id.to_string(),
                label: f.label.to_string(),
                options,
            }
        })
        .collect()
}

fn entry_tags(def: &ModuleDef, root: &Value, row: usize, key: &str) -> Vec<String> {
    def.filters
        .iter()
        .map(|f| match f.src {
            FilterSrc::Col(col) => cell_text(root, row, col),
            FilterSrc::ColToken(col) => {
                let raw = cell_text(root, row, col);
                raw.split(|c| c == ';' || c == '!')
                    .next()
                    .unwrap_or("")
                    .trim()
                    .to_string()
            }
            FilterSrc::Prefix => hit_kind(key).to_string(),
            FilterSrc::Fixed(_) => String::new(),
        })
        .collect()
}

fn extract_rows(def: &ModuleDef, root: &Value, namer: &Namer, key_col: usize) -> Vec<EntryOut> {
    let rows = row_count(root);
    let mut out = Vec::new();
    for row in 1..rows {
        let key = cell_text(root, row, key_col);
        if key.trim().is_empty() || key.starts_with("---") {
            continue;
        }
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
            name: fill_name(namer, def, root, row, &namer.resolve(&def.name, &key, row, None, Some(root))),
            tags: entry_tags(def, root, row, &key),
            desc: entry_desc(def, root, namer, row),
            sub: key,
            fields,
            raw: None,
        });
    }
    out
}

/// 名称模板里可以用 `{effectValue}` 引用同一行的「效果值」列。
///
/// 目前只有赐福池（`array_levelperk.json`，效果值在 col 4）用到：
/// 不填的话名字会显示成「特性法术冷却时间减少{effectValue}秒」。
fn name_value_col(def: &ModuleDef) -> Option<usize> {
    match def.id {
        "perks" => Some(4),
        _ => None,
    }
}

/// 把名称里残留的 `{effectValue}` 换成同一行的效果值，再展开嵌套的本地化引用。
fn fill_name(namer: &Namer, def: &ModuleDef, root: &Value, row: usize, name: &str) -> String {
    let mut text = name.to_string();
    if let Some(col) = name_value_col(def) {
        if text.contains("{effectValue}") {
            text = text.replace("{effectValue}", cell_text(root, row, col).trim());
        }
    }
    if text.contains('{') {
        text = namer.expand(&text, 3);
    }
    one_line(&text)
}

/// 少数模块在通用字段之外还要补一段人话说明。
///
/// - 光环池：`array_relicsbook.json` 没有描述列，说明文字要靠
///   `auraEffect_<语义标签>` 本地化模板拼出来（见 [`crate::module_names::aura_desc`]）。
/// - 赐福池：标题已经是中文了，但排错 / 对照数据时还需要原始语义标签
///   （如 `uspell_cdDecrease`），把它放在说明行里，也顺带能搜到。
///
/// 用一张小表按模块 id 分派，避免为个别模块给 `ModuleDef` 加字段、
/// 进而改动全部 35 个模块定义。
fn entry_desc(def: &ModuleDef, root: &Value, namer: &Namer, row: usize) -> String {
    match def.id {
        "auras" => crate::module_names::aura_desc(namer, root, row),
        "perks" => cell_text(root, row, 3).trim().to_string(),
        _ => String::new(),
    }
}

fn extract_keys(def: &ModuleDef, root: &Value, namer: &Namer, select: Select) -> Vec<EntryOut> {
    let Some(map) = root.get("data").and_then(|d| d.as_object()) else {
        return Vec::new();
    };
    let mut keys: Vec<&String> = map
        .keys()
        .filter(|k| select_key(select, k))
        .filter(|k| map.get(*k).map(|v| v.is_number()).unwrap_or(false))
        .collect();
    keys.sort();

    keys.into_iter()
        .map(|key| {
            let value = map.get(key).cloned().unwrap_or(Value::Null);
            let fields = def
                .fields
                .iter()
                .map(|spec| plain_field(def, spec, format!("/data/{key}"), value.clone()))
                .collect();
            let tags = def
                .filters
                .iter()
                .map(|f| match f.src {
                    FilterSrc::Fixed(_) => global_family(key).to_string(),
                    _ => String::new(),
                })
                .collect();
            EntryOut {
                key: key.clone(),
                name: dict_display_name(def, namer, key),
                sub: key.clone(),
                desc: String::new(),
                tags,
                fields,
                raw: None,
            }
        })
        .collect()
}

/// 字典模块的中文名：固定映射 → 按世界成组 → 规则化。
fn dict_display_name(def: &ModuleDef, namer: &Namer, key: &str) -> String {
    if let NameRule::Fixed(map) = def.name {
        if let Some((_, zh)) = map.iter().find(|(k, _)| *k == key) {
            return (*zh).to_string();
        }
    }
    if let Some(name) = global_world_name(key) {
        return name;
    }
    if let NameRule::Loca(templates) = def.name {
        for tpl in templates {
            if let Some(text) = namer.text(&tpl.replace("{key}", key)) {
                return one_line(&text);
            }
        }
    }
    one_line(&namer.derived(key))
}

/// 供 `Edits::touched_files` 使用：模块编辑涉及的文件。
pub fn module_edit_files(edits: &[ModuleEdit]) -> Vec<String> {
    let mut files: Vec<String> = Vec::new();
    for e in edits {
        if !files.contains(&e.file) {
            files.push(e.file.clone());
        }
    }
    files
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    const REAL_GAME: &str = r"E:\project\Astral.Ascent.Build.25134351";

    fn game() -> Option<&'static Path> {
        let dir = Path::new(REAL_GAME);
        dir.is_dir().then_some(dir)
    }

    /// 每个模块都必须能读出来，且条目不为空、条目字段路径可达。
    #[test]
    fn every_module_loads() {
        let Some(dir) = game() else { return };
        for def in MODULES {
            let data = list_module(dir, def.id).unwrap_or_else(|e| panic!("{} 读取失败：{e}", def.id));
            assert!(
                !data.entries.is_empty(),
                "{} 应有条目（文件 {}）",
                def.id,
                def.file
            );
            for entry in &data.entries {
                assert!(!entry.name.is_empty(), "{} 的条目 {} 缺中文名", def.id, entry.key);
                assert_eq!(
                    entry.tags.len(),
                    def.filters.len(),
                    "{} 的筛选标签数量不匹配",
                    def.id
                );
                for f in &entry.fields {
                    assert!(
                        f.pointer.starts_with("/data/"),
                        "{} 的字段 {} 指针异常：{}",
                        def.id,
                        f.id,
                        f.pointer
                    );
                }
            }
        }
    }

    /// 声明的字段指针必须真的能读到值（普通模块）。
    #[test]
    fn field_pointers_resolve() {
        let Some(dir) = game() else { return };
        for def in MODULES {
            if def.rebuild != Rebuild::None {
                continue;
            }
            let root = backup::load_source(dir, def.file).unwrap();
            let data = list_module(dir, def.id).unwrap();
            for entry in &data.entries {
                for f in &entry.fields {
                    assert!(
                        crate::features::get_pointer(&root, &f.pointer).is_some(),
                        "{} 的字段 {} 指针不可达：{}",
                        def.id,
                        f.id,
                        f.pointer
                    );
                }
            }
        }
    }

    /// 全局数值的「类别」筛选不能把绝大多数条目丢进「其它」。
    #[test]
    fn global_family_covers_most() {
        let Some(dir) = game() else { return };
        let data = list_module(dir, "global_values").unwrap();
        let other = data
            .entries
            .iter()
            .filter(|e| e.tags.first().map(|t| t == "其它").unwrap_or(false))
            .count();
        assert!(
            other * 2 < data.entries.len(),
            "归入「其它」的条目过多：{other}/{}",
            data.entries.len()
        );
    }

    /// 起始属性必须按角色聚合成 6 条，法术 / 光环字段带搜索下拉来源。
    #[test]
    fn start_values_grouped_by_hero() {
        let Some(dir) = game() else { return };
        let data = list_module(dir, "start_values").unwrap();
        assert_eq!(data.entries.len(), 6, "6 个角色各一条");
        for entry in &data.entries {
            assert!(
                entry.name.chars().any(|c| !c.is_ascii()),
                "角色名应是游戏内中文名：{}",
                entry.name
            );
            let spells = entry
                .fields
                .iter()
                .filter(|f| f.option_source == "spell")
                .count();
            let relics = entry
                .fields
                .iter()
                .filter(|f| f.option_source == "relic")
                .count();
            assert_eq!(spells, 4, "{} 应有 4 个起始法术", entry.name);
            assert_eq!(relics, 3, "{} 应有 3 个起始光环", entry.name);
            assert!(
                entry.fields.iter().all(|f| f.inline),
                "起始属性字段都应能在卡片上直接编辑"
            );
            // 初始法术与初始光环必须分属不同的分组，界面上才是两张不同的卡。
            assert!(entry.fields.iter().any(|f| f.group == "初始法术"));
            assert!(entry.fields.iter().any(|f| f.group == "初始光环"));
        }
    }

    /// 植物商人的各档价格必须拆成独立字段，档数与原串一致，且不支持批量。
    #[test]
    fn botanist_prices_split() {
        let Some(dir) = game() else { return };
        let data = list_module(dir, "botanist").unwrap();
        assert_eq!(data.entries.len(), 15, "15 项永久升级");
        assert!(!data.info.batch, "植物商人不应有批量操作");
        for entry in &data.entries {
            let raw = entry.raw.clone().unwrap_or_default();
            let tiers = raw.split('*').filter(|s| !s.trim().is_empty()).count();
            let prices = entry
                .fields
                .iter()
                .filter(|f| f.slot.starts_with("price:"))
                .count();
            assert_eq!(prices, tiers, "{} 的各档价格数量与原始串不一致", entry.name);
            assert!(prices > 0, "{} 应有各档价格字段", entry.name);
            assert!(
                entry
                    .fields
                    .iter()
                    .filter(|f| f.slot.starts_with("price:"))
                    .all(|f| f.inline && f.group == "各档价格"),
                "{} 的各档价格应能在卡片上直接编辑",
                entry.name
            );
        }
    }

    /// 法术名必须取官方本地化（`skill_name_<数字>`），不能退化成「法术 · 57」这种编号；
    /// 且每个法术都要有可批量的法力消耗输入项（招牌法术原版该段为空，也要能改）。
    #[test]
    fn spell_names_are_localized() {
        let Some(dir) = game() else { return };
        let loca =
            backup::load_source(dir, "dictionary_localisation_chinese_simplified.json").unwrap();
        let map = loca.get("data").and_then(|d| d.as_object()).unwrap();

        let data = list_module(dir, "spells").unwrap();
        assert!(data.entries.len() > 200, "法术条目偏少：{}", data.entries.len());
        for entry in &data.entries {
            let id = entry.key.strip_prefix("spell_").unwrap_or(&entry.key);
            let key = format!("skill_name_{id}");
            assert!(
                map.get(&key).and_then(|v| v.as_str()).is_some(),
                "{} 缺少本地化键 {key}",
                entry.key
            );
            assert_ne!(
                entry.name,
                format!("法术 · {id}"),
                "{} 的名称退化成了规则化翻译",
                entry.key
            );
            let mana = entry
                .fields
                .iter()
                .find(|f| f.id == "mana")
                .unwrap_or_else(|| panic!("{} 缺少法力消耗字段", entry.key));
            assert!(
                mana.inline,
                "{} 的法力消耗应能在卡片上直接编辑",
                entry.key
            );
            // 招牌法术（uSpell 特性法术）原版法力段为空、靠冷却驱动，
            // 不参与批量；其余法术的法力是唯一可批量字段。
            let raw = entry.raw.clone().unwrap_or_default();
            let seg = raw.split('|').nth(2).unwrap_or("").trim().to_string();
            if seg.is_empty() {
                assert!(!mana.batch, "{} 是特性法术，法力不应参与批量", entry.key);
                assert!(
                    !entry.fields.iter().any(|f| f.batch),
                    "{} 不应有任何可批量字段（否则会被全选勾上）",
                    entry.key
                );
            } else {
                assert!(mana.batch, "{} 的法力消耗应可批量", entry.key);
            }
        }
    }

    /// 光环池要显示中文效果描述（由 `auraEffect_<语义标签>` 模板拼出）。
    #[test]
    fn aura_descriptions_are_composed() {
        let Some(dir) = game() else { return };
        let data = list_module(dir, "auras").unwrap();
        let with_desc = data.entries.iter().filter(|e| !e.desc.is_empty()).count();
        assert!(
            with_desc * 2 > data.entries.len(),
            "能拼出描述的光环太少：{with_desc}/{}",
            data.entries.len()
        );
        for entry in &data.entries {
            assert!(
                !entry.desc.contains("{aura_effectValue}"),
                "{} 的描述还留着未替换的占位符：{}",
                entry.key,
                entry.desc
            );
            assert!(
                !entry.desc.contains("%%"),
                "{} 的描述里百分比重复了：{}",
                entry.key,
                entry.desc
            );
        }
        // 少量光环的模板本身引用了游戏里不存在的键（如 `{playerLife_high_value}`），
        // 那几条会原样留着花括号 —— 这是数据的问题，不是拼接逻辑的问题，只做上限约束。
        let unresolved = data
            .entries
            .iter()
            .filter(|e| e.desc.contains('{'))
            .count();
        assert!(
            unresolved < 20,
            "有 {unresolved} 条描述没展开干净，拼接逻辑可能退化"
        );
        // 抽查一条已知结果，防止模板拼接逻辑悄悄退化。
        let fire = data
            .entries
            .iter()
            .find(|e| e.name == "烈火报应II")
            .expect("应有「烈火报应II」");
        for expect in ["火盾", "点燃", "30%"] {
            assert!(
                fire.desc.contains(expect),
                "「烈火报应II」的描述缺少「{expect}」：{}",
                fire.desc
            );
        }
    }

    /// 概率表要按稀有度拆成 4 个可批量字段，法术等级区间拆成最低 / 最高两个。
    #[test]
    fn chance_tables_split() {
        let Some(dir) = game() else { return };

        for id in ["chance_aura", "chance_gambit"] {
            let data = list_module(dir, id).unwrap();
            assert_eq!(data.entries.len(), 6, "{id} 应有 6 个世界");
            assert!(data.info.batch, "{id} 应支持批量");
            assert_eq!(data.rebuild, "tierChance", "{id} 的重建方式不对");
            for entry in &data.entries {
                assert_eq!(entry.fields.len(), 4, "{} 应有 4 个稀有度字段", entry.key);
                assert!(
                    entry.fields.iter().all(|f| f.inline && f.batch),
                    "{} 的稀有度字段应可直接编辑且可批量",
                    entry.key
                );
                let raw = entry.raw.clone().unwrap_or_default();
                assert_eq!(raw.split(';').count(), 4, "{} 原串应有 4 段：{raw}", entry.key);
            }
        }

        let levels = list_module(dir, "spell_level").unwrap();
        assert_eq!(levels.entries.len(), 12, "掉落 / 黄道 / 日月各 4 个世界");
        for entry in &levels.entries {
            let ids: Vec<&str> = entry.fields.iter().map(|f| f.id.as_str()).collect();
            assert_eq!(ids, vec!["min", "max"], "{} 应拆成最低 / 最高等级", entry.key);
        }

        let spells = list_module(dir, "chance_spell").unwrap();
        assert_eq!(spells.entries.len(), 6, "6 个与法术出现相关的全局键");
    }

    /// 「概率」页靠 `list_modules` 返回的 `home == "chance"` 找到自己的模块，
    /// 这一条保证导航归属不会因为改 HOMES 而悄悄失效（页面会整页空白）。
    #[test]
    fn chance_modules_are_routed_to_chance_page() {
        let Some(dir) = game() else { return };
        let infos = list_modules(dir);
        let ids: Vec<&str> = infos
            .iter()
            .filter(|i| i.home == "chance")
            .map(|i| i.id.as_str())
            .collect();
        assert_eq!(
            ids,
            vec!["chance_aura", "chance_gambit", "chance_spell", "spell_level"],
            "概率页的 4 个模块必须都归入 chance"
        );
        for info in infos.iter().filter(|i| i.home == "chance") {
            assert!(info.count > 0, "{} 的条目数为 0，页面上会是空的", info.id);
        }
    }

    /// 赐福池的名称要用第 3 列原值当本地化键。
    ///
    /// 早先模板写成了 `uspell_{v}`（多一层前缀），而列里已经是 `uspell_cdDecrease`
    /// 这种完整键，于是 224 条全部取不到中文、只能显示原始标签。
    /// 顺带验证 `{effectValue}` 被同一行的效果值填上（否则名字里会留占位符）。
    #[test]
    fn perk_names_use_direct_loca_key() {
        let Some(dir) = game() else { return };
        let data = list_module(dir, "perks").unwrap();
        let cd: Vec<&EntryOut> = data
            .entries
            .iter()
            .filter(|e| e.name.contains("特性法术冷却时间减少"))
            .collect();
        assert!(
            cd.len() >= 5,
            "应能按中文名找到「特性法术冷却时间减少」的赐福，实际 {}",
            cd.len()
        );
        for entry in &cd {
            assert!(
                !entry.name.contains("{effectValue}"),
                "{} 的名称没把效果值填进去：{}",
                entry.key,
                entry.name
            );
            assert_eq!(
                entry.desc, "uspell_cdDecrease",
                "原始语义标签应保留在说明行里，便于对照数据"
            );
        }
    }

    /// 武器被动要显示所属角色（游戏内中文名），并且能按角色筛选。
    #[test]
    fn arsenal_shows_hero_name() {
        let Some(dir) = game() else { return };
        let data = list_module(dir, "arsenal").unwrap();
        assert!(!data.entries.is_empty(), "武器被动不应为空");
        assert_eq!(data.filters.len(), 1, "应有「角色」筛选器");
        let mut heroes: Vec<String> = Vec::new();
        for entry in &data.entries {
            assert_eq!(entry.tags.len(), 1, "{} 的角色标签数量不对", entry.key);
            let hero = entry.tags[0].clone();
            assert!(
                hero.chars().any(|c| !c.is_ascii()),
                "角色标签应是中文名而不是编号：{}",
                hero
            );
            assert!(
                entry.sub.starts_with(&hero),
                "{} 的副标题应写明所属角色：{}",
                entry.key,
                entry.sub
            );
            if !heroes.contains(&hero) {
                heroes.push(hero);
            }
        }
        assert_eq!(heroes.len(), 6, "6 个角色各应有武器被动，实际：{heroes:?}");
        assert_eq!(data.filters[0].options.len(), 6, "角色筛选应有 6 个选项");
    }

    /// 法术卡片要显示游戏内的中文说明（`skill_desc_<id>`），不再显示 `spell_x` 原始键。
    #[test]
    fn spell_entries_show_chinese_desc() {
        let Some(dir) = game() else { return };
        let data = list_module(dir, "spells").unwrap();
        let with_desc = data.entries.iter().filter(|e| !e.desc.is_empty()).count();
        assert!(
            with_desc * 10 >= data.entries.len() * 9,
            "九成以上法术都应有中文说明，实际 {with_desc}/{}",
            data.entries.len()
        );
        for entry in &data.entries {
            // 旧格式是 `spell_100 → obj_spell_147`，现在副标题只留关联命中行 ID。
            assert!(
                !entry.sub.starts_with(&entry.key) && !entry.sub.contains(" → "),
                "{} 的副标题不该再带原始键：{}",
                entry.key,
                entry.sub
            );
        }
        // 说明里嵌套的本地化引用（`{textHint_uSpell}` 等）必须展开；
        // 只剩 3 条特性法术带 `{value_xxx}` —— 那是运行时数值，游戏里也没有文本。
        let unresolved = data.entries.iter().filter(|e| e.desc.contains('{')).count();
        assert!(
            unresolved <= 5,
            "有 {unresolved} 条说明没展开干净，嵌套引用可能没处理"
        );
    }
}
