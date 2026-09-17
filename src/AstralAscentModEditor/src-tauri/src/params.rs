//! 受管参数表：编辑器能改的每一项数据，以及它在游戏数据文件中的位置。
//!
//! 位置只有两种：
//! - `Dict(key)`：Construct `c2dictionary` 的 `data.<key>`
//! - `Cell(col, row)`：Construct `c2array` 的 `data[列][行][0]`
//!
//! ⚠️ `c2array` 的 `data` 是**列优先**的（`data[列][行][单元格]`），
//! 所以第一个字段是列号、第二个才是行号。第 0 行是表头，数据从第 1 行开始。

#[derive(Clone, Copy)]
pub enum Loc {
    Dict(&'static str),
    /// (列号, 行号)：对应 `data[列][行][0]`。
    Cell(usize, usize),
}

#[derive(Clone, Copy)]
pub struct ParamDef {
    pub id: &'static str,
    pub group: &'static str,
    pub label: &'static str,
    pub file: &'static str,
    /// 写入时的取整方式：整数参数会四舍五入。
    pub is_int: bool,
    pub hint: &'static str,
    pub loc: Loc,
}

/// 分组顺序（界面按这个顺序渲染卡片）。
pub const GROUPS: [&str; 3] = ["角色初始属性", "资源与奖励", "商店价格"];

pub const PARAMS: &[ParamDef] = &[
    // ── 角色初始属性：array_playerstartingvalues.json ──────────────
    // data[0] = Type、data[1] = Tag、data[2] = Value，col 4/5 经实测为 lifeMax / manaMax。
    ParamDef {
        id: "life_max",
        group: "角色初始属性",
        label: "生命上限",
        file: "array_playerstartingvalues.json",
        is_int: true,
        hint: "原值 150；过大（>9999）可能让血条 UI 溢出。",
        loc: Loc::Cell(2, 4),
    },
    ParamDef {
        id: "mana_max",
        group: "角色初始属性",
        label: "法力上限",
        file: "array_playerstartingvalues.json",
        is_int: true,
        hint: "原值 4。",
        loc: Loc::Cell(2, 5),
    },
    // ── 资源与奖励：dictionary_globalvalues.json ──────────────────
    ParamDef {
        id: "little_chest_crystal",
        group: "资源与奖励",
        label: "小宝箱水晶",
        file: "dictionary_globalvalues.json",
        is_int: true,
        hint: "原值 10。",
        loc: Loc::Dict("littleChest_crystalAmount"),
    },
    ParamDef {
        id: "little_chest_key",
        group: "资源与奖励",
        label: "小宝箱钥匙",
        file: "dictionary_globalvalues.json",
        is_int: true,
        hint: "原值 2。",
        loc: Loc::Dict("littleChest_keyAmount"),
    },
    ParamDef {
        id: "finish_crystal_min",
        group: "资源与奖励",
        label: "结算水晶下限",
        file: "dictionary_globalvalues.json",
        is_int: true,
        hint: "原值 40。",
        loc: Loc::Dict("finishReward_crystalMin"),
    },
    ParamDef {
        id: "finish_crystal_max",
        group: "资源与奖励",
        label: "结算水晶上限",
        file: "dictionary_globalvalues.json",
        is_int: true,
        hint: "原值 45，建议不低于下限。",
        loc: Loc::Dict("finishReward_crystalMax"),
    },
    ParamDef {
        id: "lottery_crystal",
        group: "资源与奖励",
        label: "抽奖水晶奖励",
        file: "dictionary_globalvalues.json",
        is_int: true,
        hint: "原值 100。",
        loc: Loc::Dict("ldi_lottery_rewardAmount_crystal"),
    },
    ParamDef {
        id: "feather_chance",
        group: "资源与奖励",
        label: "羽毛出现概率",
        file: "dictionary_globalvalues.json",
        is_int: false,
        hint: "原值 0.6；填 1 即必定出现。",
        loc: Loc::Dict("endOfLevelReward_feather"),
    },
    // ── 商店价格：dictionary_globalvalues.json ────────────────────
    ParamDef {
        id: "merchant_spell_base",
        group: "商店价格",
        label: "法术基础价",
        file: "dictionary_globalvalues.json",
        is_int: true,
        hint: "原值 0。",
        loc: Loc::Dict("merchant_spellCost_base"),
    },
    ParamDef {
        id: "merchant_spell_level",
        group: "商店价格",
        label: "法术每级加价",
        file: "dictionary_globalvalues.json",
        is_int: true,
        hint: "原值 50；填 0 即法术免费。",
        loc: Loc::Dict("merchant_spellCost_level"),
    },
    ParamDef {
        id: "merchant_relic_t1",
        group: "商店价格",
        label: "遗物 1 级价",
        file: "dictionary_globalvalues.json",
        is_int: true,
        hint: "原值 50。",
        loc: Loc::Dict("merchant_modificatorCost_tier1"),
    },
    ParamDef {
        id: "merchant_relic_t2",
        group: "商店价格",
        label: "遗物 2 级价",
        file: "dictionary_globalvalues.json",
        is_int: true,
        hint: "原值 100。",
        loc: Loc::Dict("merchant_modificatorCost_tier2"),
    },
    ParamDef {
        id: "merchant_relic_t3",
        group: "商店价格",
        label: "遗物 3 级价",
        file: "dictionary_globalvalues.json",
        is_int: true,
        hint: "原值 250。",
        loc: Loc::Dict("merchant_modificatorCost_tier3"),
    },
    ParamDef {
        id: "merchant_relic_t4",
        group: "商店价格",
        label: "遗物 4 级价",
        file: "dictionary_globalvalues.json",
        is_int: true,
        hint: "原值 500。",
        loc: Loc::Dict("merchant_modificatorCost_tier4"),
    },
    ParamDef {
        id: "shard_altar_price",
        group: "商店价格",
        label: "碎片祭坛基础价",
        file: "dictionary_globalvalues.json",
        is_int: true,
        hint: "原值 2。",
        loc: Loc::Dict("shardAltar_basePrice"),
    },
];

/// 受管的数据文件（去重，用于备份与校验）。
pub fn managed_files() -> Vec<&'static str> {
    let mut files: Vec<&'static str> = PARAMS.iter().map(|p| p.file).collect();
    files.sort_unstable();
    files.dedup();
    files
}

pub fn find(id: &str) -> Option<&'static ParamDef> {
    PARAMS.iter().find(|p| p.id == id)
}

/// 参数位置对应的 JSON Pointer，用于 diff 展示与冲突比对。
///
/// `c2array` 的 `data` 是列优先存储（`data[列][行][单元格]`），
/// 所以 `Cell(col, row)` 映射成 `/data/{col}/{row}/0`。
pub fn pointer_of(def: &ParamDef) -> String {
    match def.loc {
        Loc::Dict(key) => format!("/data/{key}"),
        Loc::Cell(col, row) => format!("/data/{col}/{row}/0"),
    }
}
