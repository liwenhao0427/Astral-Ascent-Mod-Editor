//! 「数据 Mod」模块体系的声明式定义。
//!
//! 每个模块 = 一个数据文件 + 一种条目形态 + 名称解析规则 + 可编辑字段清单。
//! 新增模块只需要在 [`crate::module_list::MODULES`] 里加一条，不需要写界面代码：
//! 前端按 `list_module` 返回的结构统一渲染列表、筛选、搜索、多选与详情弹窗。
//!
//! 位置约定：`c2array` 的 `data` 是**列优先**（`data[列][行][单元格]`），
//! 因此所有 `col` 字段都是「第几个列数组」，行号由提取阶段给出。

/// 条目形态。
#[derive(Clone, Copy)]
pub enum Shape {
    /// `c2array`：一行一个条目。`key_col` 是语义键所在列（仅用于展示与名称解析）。
    Rows { key_col: usize },
    /// `c2dictionary`：一个键一个条目，按键名筛选。
    Keys { select: Select },
}

/// `c2dictionary` 的键筛选方式。
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Select {
    /// `dictionary_globalvalues.json` 的全部数值键
    GlobalValues,
    /// `dictionary_spellbook.json` 的 `spell_<数字>` 键
    Spellbook,
    /// 元素效果（`gimmick_*` / `effect_*`）
    RegisterGimmick,
    /// 赐福数值（`perks_*`）
    RegisterPerk,
    /// 召唤数值（`npcSummon_*` / `zodiacSummon_*`）
    RegisterSummon,
    /// 印记数值（`imprint*`）
    RegisterImprint,
    /// 望远镜数值（`telescope_*`）
    RegisterTelescope,
    /// 恶意数值（`malice_*`）
    RegisterMalice,
    /// 被动数值（`passive_*`）
    RegisterPassive,
    /// 法术出现概率（商店各稀有度法术概率、房间结算掉法术概率等），
    /// 由 [`crate::modules::SPELL_CHANCE_KEYS`] 显式列出。
    SpellChance,
}

/// 中文名解析规则。
pub enum NameRule {
    /// 本地化键模板，按顺序尝试；支持 `{key}` / `{row}` / `{id}` 占位符。
    Loca(&'static [&'static str]),
    /// 固定映射：语义键 → 中文。
    Fixed(&'static [(&'static str, &'static str)]),
    /// 多列组合：每项是（列号, 本地化键模板），模板里 `{v}` 是该列原值。
    /// 任一列取不到本地化时退回该列原值。`strip_at` 表示先截掉 `@` 之后的内容。
    Compose {
        cols: &'static [(usize, &'static str)],
        strip_at: bool,
    },
    /// 固定文案模板，支持 `{key}` / `{row}`。
    Pattern(&'static str),
    /// 规则化翻译（内置词典）。
    Derived,
    /// 直接用语义键。
    Raw,
}

/// 复合字符串的处理方式（前端按此重建整串后写回同一个单元格）。
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Rebuild {
    None,
    /// `dictionary_spellbook.json`：`|` 分段，可改法力 / 元素 / 等级区间。
    Spellbook,
    /// `array_capybara.json`：`统计键|阈值_奖励*阈值_奖励`，可改各档奖励与阈值。
    Capybara,
    /// `array_voidcatalyst.json`：`Progression token` 由各档价格与数值拼成，需同步。
    Catalyst,
    /// `array_playerstartingvalues.json`：按角色分块的起始法术 / 光环 / 招牌法术。
    StartValues,
    /// `array_arsenal.json`：名称由 `英雄*100+武器*10+被动` 组成。
    Arsenal,
    /// `array_botanist.json`：各档价格是一串 `100*500*1000`，按档拆成独立字段后可分别编辑。
    PriceList,
    /// `dictionary_globalvalues.json` 的 `xxx_tierLootChance_wN = 90;4;0;6`：
    /// 按 `;` 拆成「普通 / 英雄 / 神话 / 星体」四个概率字段。
    TierChance,
    /// `dictionary_globalvalues.json` 的 `xxx_wN = 3-7`（也可能是单个数字）：
    /// 拆成「最低等级 / 最高等级」两个字段。
    LevelRange,
}

/// 可编辑字段。
pub struct FieldSpec {
    pub id: &'static str,
    pub label: &'static str,
    /// `c2array` 列号；字典模块填 0 并配合 `kind` 使用。
    pub col: usize,
    pub kind: FieldKind,
    /// 是否允许批量设置（纯数值字段才建议开放）。
    pub batch: bool,
    pub hint: &'static str,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FieldKind {
    Int,
    Float,
    Text,
    Bool,
}

/// 列表筛选器。
pub struct FilterDef {
    pub id: &'static str,
    pub label: &'static str,
    pub src: FilterSrc,
}

#[derive(Clone, Copy)]
pub enum FilterSrc {
    /// 该列的去重取值。
    Col(usize),
    /// 该列按 `;` 切分后的第一个片段（用于元素 / 亲和）。
    ColToken(usize),
    /// 固定选项。
    Fixed(&'static [&'static str]),
    /// 由提取逻辑按前缀给出（命中表用）。
    Prefix,
}

/// 一个数据 Mod 模块。
pub struct ModuleDef {
    pub id: &'static str,
    pub group: &'static str,
    pub title: &'static str,
    pub file: &'static str,
    /// 卡片顶部的一句话说明。
    pub desc: &'static str,
    pub shape: Shape,
    pub name: NameRule,
    pub rebuild: Rebuild,
    pub filters: &'static [FilterDef],
    pub fields: &'static [FieldSpec],
}

impl ModuleDef {
    /// 是否允许批量设置。
    ///
    /// 复合字符串模块（法术书 / 水豚 / 催化 / 武器被动 / 概率表）的批量能力
    /// 由提取阶段给出的字段决定，这里按重建类型保守判断；
    /// 起始属性与价格档位不支持批量。
    pub fn has_batch(&self) -> bool {
        if self.fields.iter().any(|f| f.batch) {
            return true;
        }
        matches!(
            self.rebuild,
            Rebuild::Spellbook
                | Rebuild::Capybara
                | Rebuild::Catalyst
                | Rebuild::Arsenal
                | Rebuild::TierChance
                | Rebuild::LevelRange
        )
    }
}

/// 便捷构造：数值字段。
pub const fn num(
    id: &'static str,
    label: &'static str,
    col: usize,
    kind: FieldKind,
    batch: bool,
    hint: &'static str,
) -> FieldSpec {
    FieldSpec {
        id,
        label,
        col,
        kind,
        batch,
        hint,
    }
}

/// 便捷构造：文本字段（不可批量）。
pub const fn text(id: &'static str, label: &'static str, col: usize, hint: &'static str) -> FieldSpec {
    FieldSpec {
        id,
        label,
        col,
        kind: FieldKind::Text,
        batch: false,
        hint,
    }
}

/// 便捷构造：布尔字段（不可批量）。
pub const fn flag(id: &'static str, label: &'static str, col: usize, hint: &'static str) -> FieldSpec {
    FieldSpec {
        id,
        label,
        col,
        kind: FieldKind::Bool,
        batch: false,
        hint,
    }
}
