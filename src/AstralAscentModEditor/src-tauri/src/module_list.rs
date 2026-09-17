//! 全部「数据 Mod」模块的注册表。
//!
//! 新增模块 = 在这里加一条。字段含义见 [`crate::module_specs`]。
//! 顺序决定左侧导航里同组内的展示顺序。

use crate::module_specs::*;

/// 全局数值里语义不明显、需要人工定名的键（其余走规则化翻译）。
const GLOBAL_FIXED: &[(&str, &str)] = &[
    ("littleChest_crystalAmount", "小宝箱 · 水晶数量"),
    ("littleChest_crystalOdd", "小宝箱 · 水晶概率"),
    ("littleChest_keyAmount", "小宝箱 · 钥匙数量"),
    ("littleChest_keyOdd", "小宝箱 · 钥匙概率"),
    ("littleChest_starAmount", "小宝箱 · 星数量"),
    ("littleChest_starOdd", "小宝箱 · 星概率"),
    ("finishReward_crystalMin", "结算奖励 · 水晶下限"),
    ("finishReward_crystalMax", "结算奖励 · 水晶上限"),
    ("finishReward_crystalBonus", "结算奖励 · 水晶额外加成"),
    ("endOfLevelReward_crystal", "关卡结算 · 水晶概率"),
    ("endOfLevelReward_feather", "关卡结算 · 羽毛概率"),
    ("endOfLevelReward_modificator", "关卡结算 · 策略概率"),
    ("endOfLevelReward_spell", "关卡结算 · 法术概率"),
    ("rewardTier_feather_1", "羽毛档位 · 1 级概率"),
    ("rewardTier_feather_2", "羽毛档位 · 2 级概率"),
    ("rewardTier_feather_3", "羽毛档位 · 3 级概率"),
    ("maxRooms", "每世界房间数上限"),
    ("maxPortals", "传送门数量上限"),
    ("minPortals", "传送门数量下限"),
    ("merchant_spellCost_base", "商店 · 法术基础价"),
    ("merchant_spellCost_level", "商店 · 法术每级加价"),
    ("merchant_spellCost_extraGambits", "商店 · 法术额外词缀价"),
    ("merchant_uSpellCost_base", "商店 · 招牌法术基础价"),
    ("merchant_uSpellCost_variation", "商店 · 招牌法术价格浮动"),
    ("merchant_modificatorCost_tier1", "商店 · 策略 1 档价"),
    ("merchant_modificatorCost_tier2", "商店 · 策略 2 档价"),
    ("merchant_modificatorCost_tier3", "商店 · 策略 3 档价"),
    ("merchant_modificatorCost_tier4", "商店 · 策略 4 档价"),
    ("merchant_modificatorCost_slotUnlocker", "商店 · 槽位解锁器逐世界价"),
    ("merchant_altar_cSpellChance", "商店 · 普通法术栏出现概率"),
    ("merchant_altar_sSpellChance", "商店 · 稀有法术栏出现概率"),
    ("merchant_altar_uSpellChance", "商店 · 招牌法术栏出现概率"),
    ("merchant_altar_modificator", "商店 · 策略栏出现概率"),
    ("merchant_altar_slotUnlocker", "商店 · 槽位解锁器出现概率"),
    ("shardAltar_basePrice", "碎片祭坛 · 基础价"),
    ("shardAltar_increasePrice", "碎片祭坛 · 每次涨价"),
    ("aura_salvage_star1", "光环拆解 · 1 档得星"),
    ("aura_salvage_star2", "光环拆解 · 2 档得星"),
    ("aura_salvage_star3", "光环拆解 · 3 档得星"),
    ("aura_salvage_star4", "光环拆解 · 4 档得星"),
    ("aura_salvage_upgrader", "光环升级器 · 得星"),
    ("gambit_salvage_crystal", "策略拆解 · 水晶"),
    ("gambit_salvage_rarityBonus", "策略拆解 · 稀有度加成"),
    ("spell_salvage_crystal", "法术拆解 · 水晶"),
    ("spell_salvage_gambitBonus", "法术拆解 · 词缀加成"),
    ("spell_salvage_levelBonus", "法术拆解 · 等级加成"),
    ("feather_salvage_crystal", "羽毛拆解 · 水晶"),
    ("unlocker_salvage_crystal", "槽位解锁器拆解 · 水晶"),
    ("equipableStone_lifeMax", "属性石 · 生命上限"),
    ("equipableStone_damageBoost", "属性石 · 伤害加成"),
    ("equipableStone_attackSpeed", "属性石 · 攻速"),
    ("equipableStone_critic", "属性石 · 暴击率"),
    ("equipableStone_armor", "属性石 · 护甲"),
    ("equipableStone_armor_max", "属性石 · 护甲上限"),
    ("enemy_eliteLifeBoost_w1", "精英敌人生命加成 · 世界1"),
    ("enemy_eliteLifeBoost_w2", "精英敌人生命加成 · 世界2"),
    ("enemy_eliteLifeBoost_w3", "精英敌人生命加成 · 世界3"),
    ("enemy_eliteLifeBoost_w4", "精英敌人生命加成 · 世界4"),
    ("enemy_eliteAditionalCost", "精英敌人额外生成成本"),
    ("enemy_multiplayerLifeBoost", "多人模式敌人生命加成"),
    ("value_pacificationDamage", "安抚状态额外受伤"),
    ("value_targetDamage", "标记状态额外受伤"),
    ("value_vulnerabilityDamage", "易伤状态额外受伤"),
    ("sp_randomGain", "随机法术增益"),
    ("spell_modQuantRate_0", "法术带 0 词缀概率"),
    ("spell_modQuantRate_1", "法术带 1 词缀概率"),
    ("spell_modQuantRate_2", "法术带 2 词缀概率"),
    ("spell_modQuantRate_3", "法术带 3 词缀概率"),
    ("spell_modQuantRate_4", "法术带 4 词缀概率"),
    ("imprint_maxImprintsPerRun", "每局印记上限"),
    ("blueprint_amountToUnlock_imprintAltar", "解锁印记祭坛所需蓝图"),
    ("blueprint_dropMetterRate_elite", "蓝图掉率 · 精英"),
    ("blueprint_dropMetterRate_miniboss", "蓝图掉率 · 小首领"),
    ("blueprint_dropMetterRate_zodiac", "蓝图掉率 · 黄道"),
    ("blueprint_maxDropsPerRun", "每局蓝图上限"),
    ("telescope_normal_rerollCost", "望远镜 · 重掷费用"),
    ("bar_zodiacsOnBar_chance", "酒吧 · 黄道出现概率"),
    ("portal_sunMoon_chance", "太阳/月亮门出现概率"),
    ("puzzleTeleporters_spawnChances", "谜题传送门出现概率"),
    ("puzzleTeleporters_spawnLimit", "谜题传送门数量上限"),
    ("ldi_keyReward_min", "战斗房钥匙奖励下限"),
    ("ldi_keyReward_max", "战斗房钥匙奖励上限"),
    ("ldi_keyRewardAmount", "钥匙奖励单次数量"),
    ("ldi_lottery_rewardAmount_crystal", "彩票 · 水晶固定奖励"),
    ("ldi_lottery_rewardAmount_key", "彩票 · 钥匙固定奖励"),
    ("ldi_lottery_rewardAmount_star", "彩票 · 星固定奖励"),
    ("ldi_lottery_rewardRandom_crystal", "彩票 · 水晶随机上限"),
    ("ldi_lottery_rewardRandom_key", "彩票 · 钥匙随机上限"),
    ("ldi_lottery_rewardRandom_star", "彩票 · 星随机上限"),
    ("ldi_lottery_baseChance_crystal", "彩票 · 水晶基础概率"),
    ("ldi_lottery_baseChance_key", "彩票 · 钥匙基础概率"),
    ("ldi_lottery_baseChance_stars", "彩票 · 星基础概率"),
    ("ldi_lottery_extraChance", "彩票 · 额外机会概率"),
    ("ldi_astralTree_chance", "星界树出现概率"),
    ("ldi_astralTree_maxSpawn", "星界树每世界上限"),
    ("ldi_capturedYalee_baseChance", "被俘雅利基础概率"),
    ("ldi_capturedYalee_extraChance", "被俘雅利额外概率"),
    ("ldi_fightChallengeChance", "战斗房星座挑战概率"),
    ("ldi_fightChallengeFilter", "战斗房星座挑战过滤"),
    ("ldi_friendlyZodiac_chance", "友好黄道出现概率"),
    ("ldi_maxPerWorld_spellLoot", "每世界法术掉落上限"),
    ("ldi_pinataChance", "皮纳塔出现概率"),
    ("ldi_barRoom_drinkCost_base", "酒吧饮品基础价"),
    ("ldi_barRoom_drinkCost_bonus", "酒吧饮品加价"),
    ("ldi_featherRoom_sacrificeCost_base", "羽毛房生命代价基础值"),
    ("ldi_featherRoom_sacrificeCost_bonus", "羽毛房生命代价递增"),
    ("petDig_chance", "水豚挖掘触发概率"),
    ("petDig_crystal_amount", "水豚挖掘水晶数量"),
    ("petDig_crystal_chance", "水豚挖掘水晶概率"),
    ("petDig_key_amount", "水豚挖掘钥匙数量"),
    ("petDig_key_chance", "水豚挖掘钥匙概率"),
    ("petDig_stars_amount", "水豚挖掘星数量"),
    ("petDig_stars_chance", "水豚挖掘星概率"),
    ("petDig_stone_amount", "水豚挖掘属性石数量"),
    ("petDig_stone_chance", "水豚挖掘属性石概率"),
    ("petDig_xp_amount", "水豚挖掘经验数量"),
    ("petDig_xp_chance", "水豚挖掘经验概率"),
    ("petDig_world_limit", "水豚挖掘每世界次数"),
    ("petDig_room_excluded", "水豚挖掘排除房间"),
    ("ravenRoom_gambitIncrease_2", "乌鸦房策略升级价 · 2 档"),
    ("ravenRoom_gambitIncrease_3", "乌鸦房策略升级价 · 3 档"),
    ("ravenRoom_gambitIncrease_4", "乌鸦房策略升级价 · 4 档"),
    ("lootAffinity_global", "掉落亲和 · 全局"),
    ("lootAffinity_gimmickMultiplier", "掉落亲和 · 元素效果倍率"),
    ("talentTree_bossDefeatNeeded_W1", "天赋树解锁需击败首领 · 世界1"),
    ("talentTree_bossDefeatNeeded_W2", "天赋树解锁需击败首领 · 世界2"),
    ("talentTree_bossDefeatNeeded_W3", "天赋树解锁需击败首领 · 世界3"),
    ("talentTree_bossDefeatNeeded_W4", "天赋树解锁需击败首领 · 世界4"),
    ("talentTree_bossDefeatNeeded_W5", "天赋树解锁需击败首领 · 世界5"),
    ("ngp_fragmentDrop_zodiac", "命运碎片掉落 · 黄道"),
    ("ngp_fragmentDrop_ophiucus", "命运碎片掉落 · 蛇夫座"),
];

/// 全局数值里「按世界 / 按档位」成组的高频键，给出统一中文名。
const GLOBAL_WORLDS: &[(&str, &str)] = &[
    ("aura_tierLootChance", "光环稀有度权重"),
    ("gambit_tierLootChance", "策略稀有度权重"),
    ("spell_merchantSpellLevel", "商店法术等级区间"),
    ("spell_worldSpellLevel", "掉落法术等级区间"),
    ("spell_zodiacSpellLevel", "黄道法术等级区间"),
    ("spell_sunMoonSpellLevel", "日月法术等级"),
    ("spell_merchantSpellGambitAmountChance", "商店法术词缀数量概率"),
    ("spell_merchantSpellGambitSlotChance", "商店法术槽位档位概率"),
];

/// 各模块的筛选器。
const F_ELEMENT: &[FilterDef] = &[FilterDef {
    id: "element",
    label: "元素",
    src: FilterSrc::ColToken(11),
}];
/// 赐福池按第 10 列（所属角色）筛选。
const F_PERK_HERO: &[FilterDef] = &[FilterDef {
    id: "hero",
    label: "角色",
    src: FilterSrc::Col(10),
}];
const F_HIT_PREFIX: &[FilterDef] = &[
    FilterDef {
        id: "kind",
        label: "来源",
        src: FilterSrc::Prefix,
    },
    FilterDef {
        id: "tag",
        label: "标签",
        src: FilterSrc::Col(10),
    },
];

pub const MODULES: &[ModuleDef] = &[
    // ── 角色成长 ────────────────────────────────────────────
    ModuleDef {
        id: "start_values",
        group: "角色成长",
        title: "起始属性与法术",
        file: "array_playerstartingvalues.json",
        desc: "6 个角色各自的 4 个起始法术、3 个起始光环与招牌法术。生命 / 法力上限在「常用数值」卡片里。",
        shape: Shape::Rows { key_col: 1 },
        name: NameRule::Derived,
        rebuild: Rebuild::StartValues,
        filters: &[],
        fields: &[],
    },
    ModuleDef {
        id: "level_curve",
        group: "角色成长",
        title: "等级曲线",
        file: "array_levelcurve.json",
        desc: "角色 1-12 级的升级所需经验、每级生命加成与普攻伤害加成。对应赐福（Prowess）系统的等级。",
        shape: Shape::Rows { key_col: 0 },
        name: NameRule::Pattern("等级 {key}"),
        rebuild: Rebuild::None,
        filters: &[],
        fields: &[
            num("xp", "升级所需经验", 1, FieldKind::Int, true, "升到下一级需要的经验"),
            num("life", "生命加成", 2, FieldKind::Int, true, "每级固定加的生命（绝对值）"),
            num("atk", "普攻加成", 3, FieldKind::Float, true, "每级普攻伤害加成，0.15 = +15%"),
        ],
    },
    ModuleDef {
        id: "botanist",
        group: "角色成长",
        title: "植物商人",
        file: "array_botanist.json",
        desc: "花园里 Zim-Zim 卖的 15 项永久升级。每项的各档价格与每档效果值都可单独改。",
        shape: Shape::Rows { key_col: 4 },
        name: NameRule::Loca(&["botanist_ability_name_ID{row}", "botanist_ability_name_ID{key}"]),
        rebuild: Rebuild::PriceList,
        filters: &[],
        fields: &[
            text("comment", "原版备注", 0, "官方说明，仅供参考"),
            num("value", "每档效果值", 5, FieldKind::Float, false, "每买一档获得的加成"),
        ],
    },
    ModuleDef {
        id: "passives",
        group: "角色成长",
        title: "被动与召唤",
        file: "array_passiveskills.json",
        desc: "条件触发的召唤与被动效果。具体强度数值在「召唤数值」模块里。",
        shape: Shape::Rows { key_col: 1 },
        name: NameRule::Derived,
        rebuild: Rebuild::None,
        filters: &[FilterDef {
            id: "trigger",
            label: "触发方式",
            src: FilterSrc::Col(3),
        }],
        fields: &[
            num("cd", "冷却值", 5, FieldKind::Float, true, "配合「冷却类型」，0 = 无冷却"),
            num("value", "数量", 2, FieldKind::Int, true, "触发时产生的数量"),
            text("trigger", "触发条件", 3, "如 onBossStarted / onUSpellCast / auto"),
            text("cd_tag", "冷却类型", 4, "onTimer / onNewRoom / onNewWorld / none"),
            flag("start_cd", "开局进冷却", 7, "TRUE 表示开局就处于冷却中"),
        ],
    },
    ModuleDef {
        id: "arsenal",
        group: "角色成长",
        title: "武器被动",
        file: "array_arsenal.json",
        desc: "军械库：每角色 4 把武器 × 3 个被动的解锁门槛与价格。",
        shape: Shape::Rows { key_col: 0 },
        name: NameRule::Raw,
        rebuild: Rebuild::Arsenal,
        filters: &[FilterDef {
            id: "hero",
            label: "角色",
            src: FilterSrc::Col(0),
        }],
        fields: &[
            num("unlock", "解锁阈值", 6, FieldKind::Int, true, "改成 1 即立刻可解锁"),
            num("price", "解锁价格", 7, FieldKind::Int, true, "太阳碎片价格"),
        ],
    },

    // ── 战斗数值 ────────────────────────────────────────────
    ModuleDef {
        id: "spells",
        group: "战斗数值",
        title: "法术调整",
        file: "dictionary_spellbook.json",
        desc: "每个法术的法力消耗（可批量）、参数 A/B、元素亲和、可出等级区间，以及关联命中行的基础伤害。\
               卡片上显示法术的中文说明；6 个招牌法术（特性法术）没有法力消耗，不参与批量。",
        shape: Shape::Keys {
            select: Select::Spellbook,
        },
        name: NameRule::Loca(&["skill_name_{key}"]),
        rebuild: Rebuild::Spellbook,
        filters: &[FilterDef {
            id: "element",
            label: "元素",
            src: FilterSrc::Fixed(&["neutral", "poison", "fire", "ice", "electric"]),
        }],
        fields: &[],
    },
    ModuleDef {
        id: "hithandler",
        group: "战斗数值",
        title: "命中与伤害",
        file: "array_hithandler.json",
        desc: "全游戏所有攻击的伤害与命中参数：法术、普攻、武器、赐福效果、敌人攻击都在这张表里。",
        shape: Shape::Rows { key_col: 0 },
        name: NameRule::Compose {
            cols: &[(15, "{v}")],
            strip_at: false,
        },
        rebuild: Rebuild::None,
        filters: F_HIT_PREFIX,
        fields: &[
            num("min_dmg", "最小伤害", 7, FieldKind::Int, true, "与最大伤害构成伤害区间"),
            num("max_dmg", "最大伤害", 8, FieldKind::Int, true, ""),
            num("hit_cd", "重复命中间隔", 3, FieldKind::Float, true, "调小 = 多段伤害更密"),
            num("push_x", "击退 X", 5, FieldKind::Float, false, "过大会把敌人打出屏"),
            num("push_y", "击退 Y", 6, FieldKind::Float, false, ""),
            num("shared_cd", "共享冷却", 12, FieldKind::Float, false, ""),
            flag("destroy", "命中后销毁", 4, ""),
            text("tag", "命中标签", 10, "追加 spell 可让该攻击算作法术命中"),
        ],
    },
    ModuleDef {
        id: "elemental_effects",
        group: "战斗数值",
        title: "元素效果数值",
        file: "dictionary_registervalues.json",
        desc: "燃烧 / 冰冻 / 中毒 / 感电等元素效果的层数、概率与持续时间。改动会直接改变元素流手感。",
        shape: Shape::Keys {
            select: Select::RegisterGimmick,
        },
        name: NameRule::Derived,
        rebuild: Rebuild::None,
        filters: &[],
        fields: &[num("value", "数值", 0, FieldKind::Float, true, "")],
    },
    ModuleDef {
        id: "perk_values",
        group: "战斗数值",
        title: "赐福数值",
        file: "dictionary_registervalues.json",
        desc: "每条赐福的实际数值（伤害增加、持续时间、触发概率等）。赐福池的「是否出现」在「赐福池」模块里。",
        shape: Shape::Keys {
            select: Select::RegisterPerk,
        },
        name: NameRule::Derived,
        rebuild: Rebuild::None,
        filters: &[],
        fields: &[num("value", "数值", 0, FieldKind::Float, true, "")],
    },
    ModuleDef {
        id: "summon_values",
        group: "战斗数值",
        title: "召唤数值",
        file: "dictionary_registervalues.json",
        desc: "NPC 召唤与黄道召唤的持续时间、数量、伤害等数值。",
        shape: Shape::Keys {
            select: Select::RegisterSummon,
        },
        name: NameRule::Derived,
        rebuild: Rebuild::None,
        filters: &[],
        fields: &[num("value", "数值", 0, FieldKind::Float, true, "")],
    },
    ModuleDef {
        id: "imprint_values",
        group: "战斗数值",
        title: "印记数值",
        file: "dictionary_registervalues.json",
        desc: "印记相关效果的持续时间、层数、百分比等数值。印记池的「是否出现」在「印记池」模块里。",
        shape: Shape::Keys {
            select: Select::RegisterImprint,
        },
        name: NameRule::Derived,
        rebuild: Rebuild::None,
        filters: &[],
        fields: &[num("value", "数值", 0, FieldKind::Float, true, "")],
    },
    ModuleDef {
        id: "passive_values",
        group: "战斗数值",
        title: "被动数值",
        file: "dictionary_registervalues.json",
        desc: "角色被动技能的数量、层数、冷却与触发概率。被动池在「被动与召唤」模块里。",
        shape: Shape::Keys {
            select: Select::RegisterPassive,
        },
        name: NameRule::Derived,
        rebuild: Rebuild::None,
        filters: &[],
        fields: &[num("value", "数值", 0, FieldKind::Float, true, "")],
    },
    ModuleDef {
        id: "enemies",
        group: "战斗数值",
        title: "敌人属性",
        file: "array_enemies.json",
        desc: "每个敌人的生命、掉落与经验。生命调低是最直接的降难度手段。",
        shape: Shape::Rows { key_col: 0 },
        name: NameRule::Loca(&["obj_enemy_{key}"]),
        rebuild: Rebuild::None,
        filters: &[FilterDef {
            id: "world",
            label: "世界",
            src: FilterSrc::Col(1),
        }],
        fields: &[
            num("hp", "生命值", 15, FieldKind::Int, true, "调低 = 敌人更脆"),
            num("feathers", "掉落羽毛", 18, FieldKind::Int, true, ""),
            num("crystal_min", "石英下限", 19, FieldKind::Int, true, ""),
            num("crystal_max", "石英上限", 20, FieldKind::Int, true, ""),
            num("xp_min", "经验下限", 21, FieldKind::Int, true, ""),
            num("xp_max", "经验上限", 22, FieldKind::Int, true, ""),
            num("loot_spell", "法术掉落概率", 23, FieldKind::Float, true, "0.05 = 5%"),
            num("loot_life", "生命掉落概率", 24, FieldKind::Float, true, ""),
            num("loot_mana", "法力掉落概率", 25, FieldKind::Float, true, ""),
            num("loot_potion", "药水掉落概率", 26, FieldKind::Float, true, ""),
        ],
    },
    ModuleDef {
        id: "elemental_affinity",
        group: "战斗数值",
        title: "元素亲和倍率",
        file: "array_elementalaffinity.json",
        desc: "五系元素的基础倍率，是「同亲和策略加伤」的计算基础。",
        shape: Shape::Rows { key_col: 0 },
        name: NameRule::Loca(&["elementalAffinity_{key}"]),
        rebuild: Rebuild::None,
        filters: &[],
        fields: &[num("rate", "倍率", 1, FieldKind::Float, true, "原版全为 1")],
    },

    // ── 构筑池 ──────────────────────────────────────────────
    ModuleDef {
        id: "auras",
        group: "构筑池",
        title: "光环池",
        file: "array_relicsbook.json",
        desc: "416 个光环的效果数值、出现权重与档位。权重填 0 即从池中移除。\
               卡片上的中文描述由 `auraEffect_<语义标签>` 本地化模板拼出，即游戏内的效果说明。",
        shape: Shape::Rows { key_col: 0 },
        name: NameRule::Loca(&["relic_name_{row}"]),
        rebuild: Rebuild::None,
        filters: F_ELEMENT,
        fields: &[
            num("spawn", "出现权重", 6, FieldKind::Int, true, "0 = 不再出现"),
            num("tier", "档位", 9, FieldKind::Int, true, "1-4 对应普通/英雄/神话/星界"),
            num("v1", "效果值 1", 1, FieldKind::Float, false, ""),
            num("v2", "效果值 2", 3, FieldKind::Float, false, ""),
            num("v3", "效果值 3", 5, FieldKind::Float, false, ""),
        ],
    },
    ModuleDef {
        id: "gambits",
        group: "构筑池",
        title: "策略池",
        file: "array_modificatorsbook.json",
        desc: "232 个策略（词缀）的触发、条件、效果与出现权重。",
        shape: Shape::Rows { key_col: 2 },
        name: NameRule::Compose {
            cols: &[(0, "modTrigger_{v}"), (1, "modCondition_{v}"), (2, "modEffect_{v}")],
            strip_at: false,
        },
        rebuild: Rebuild::None,
        filters: &[
            FilterDef {
                id: "element",
                label: "元素",
                src: FilterSrc::Col(6),
            },
            FilterDef {
                id: "tier",
                label: "档位",
                src: FilterSrc::Col(5),
            },
        ],
        fields: &[
            num("spawn", "出现权重", 4, FieldKind::Int, true, "0 = 不再出现"),
            num("tier", "档位", 5, FieldKind::Int, true, ""),
            text("effect", "效果", 2, "改效果键即换词缀本质"),
            text("value", "效果值", 3, "可为百分比、层数或倍率"),
            flag("cursed", "诅咒类", 8, "改成 FALSE 可让诅咒词缀变正面"),
        ],
    },
    ModuleDef {
        id: "perks",
        group: "构筑池",
        title: "赐福池",
        file: "array_levelperk.json",
        desc: "517 条赐福的出现权重、叠加次数与依赖关系。数值本身在「赐福数值」模块里。\
               「效果值 1」就是游戏内显示的那个数字（例如特性法术冷却减少的秒数）。",
        shape: Shape::Rows { key_col: 0 },
        // 本地化键就是第 3 列原值（如 `uspell_cdDecrease`），**不能**再加 `uspell_` 前缀，
        // 否则键不存在、只能退回显示原始标签。
        name: NameRule::Compose {
            cols: &[(3, "{v}")],
            strip_at: true,
        },
        rebuild: Rebuild::None,
        filters: F_PERK_HERO,
        fields: &[
            num("spawn", "出现权重", 11, FieldKind::Float, true, "0 = 不再出现；1 = 必定候选"),
            num("stack", "可叠加次数", 9, FieldKind::Int, true, ""),
            num("v1", "效果值 1", 4, FieldKind::Float, false, ""),
            num("v2", "效果值 2", 6, FieldKind::Float, false, ""),
            num("v3", "效果值 3", 8, FieldKind::Float, false, ""),
            flag("root", "无需前置", 14, "TRUE = 直接可拿"),
        ],
    },
    ModuleDef {
        id: "imprints",
        group: "构筑池",
        title: "印记池",
        file: "array_imprintbook.json",
        desc: "90 个印记的主效果与超越效果数值、概率，以及是否默认解锁。",
        shape: Shape::Rows { key_col: 1 },
        name: NameRule::Loca(&["imprint_desc_{row}"]),
        rebuild: Rebuild::None,
        filters: &[FilterDef {
            id: "element",
            label: "元素",
            src: FilterSrc::Col(0),
        }],
        fields: &[
            num("v_main", "主效果值", 6, FieldKind::Float, false, ""),
            num("c_main", "主效果概率", 7, FieldKind::Float, false, ""),
            num("v_tr", "超越效果值", 13, FieldKind::Float, false, ""),
            num("c_tr", "超越效果概率", 14, FieldKind::Float, false, ""),
            flag("default", "默认解锁", 16, "TRUE = 无需蓝图即可出现"),
        ],
    },
    ModuleDef {
        id: "catalysts",
        group: "构筑池",
        title: "虚空催化",
        file: "array_voidcatalyst.json",
        desc: "24 个催化剂的各档解锁价格与效果数值。价格与数值改动会自动同步 Progression token。",
        shape: Shape::Rows { key_col: 2 },
        name: NameRule::Loca(&["ability_voidCatalyst_{key}_title"]),
        rebuild: Rebuild::Catalyst,
        filters: &[FilterDef {
            id: "row",
            label: "所在行",
            src: FilterSrc::Col(0),
        }],
        fields: &[],
    },

    // ── 经济与房间 ──────────────────────────────────────────
    ModuleDef {
        id: "global_values",
        group: "经济与房间",
        title: "全局数值",
        file: "dictionary_globalvalues.json",
        desc: "掉落概率、稀有度权重、宝箱、结算、商店价格、探索设施、水豚挖掘等 200 项经济与概率参数。",
        shape: Shape::Keys {
            select: Select::GlobalValues,
        },
        name: NameRule::Fixed(GLOBAL_FIXED),
        rebuild: Rebuild::None,
        filters: &[FilterDef {
            id: "family",
            label: "类别",
            src: FilterSrc::Fixed(&[
                "稀有度权重",
                "宝箱与结算",
                "商店与价格",
                "拆解与属性石",
                "探索设施",
                "法术等级与词缀",
                "敌人与战斗",
                "局外与命运",
                "其它",
            ]),
        }],
        fields: &[num("value", "数值", 0, FieldKind::Float, false, "")],
    },
    ModuleDef {
        id: "rooms",
        group: "经济与房间",
        title: "房间生成",
        file: "array_roombalancing.json",
        desc: "每种房间的出现权重、每世界上限、冷却、解锁条件与奖励。权重填 0 即关闭该房间。",
        shape: Shape::Rows { key_col: 1 },
        name: NameRule::Loca(&["desc_portalType_{key}"]),
        rebuild: Rebuild::None,
        filters: &[],
        fields: &[
            num("odd", "出现权重", 2, FieldKind::Float, true, "0 = 不再出现"),
            num("max_world", "每世界上限", 11, FieldKind::Int, true, "调高可一世界多次进入"),
            num("world_cd", "跨世界冷却", 6, FieldKind::Int, true, ""),
            num("max_choice", "候选显示数", 16, FieldKind::Int, true, ""),
            text("cd_pick", "选中后冷却", 4, "形如 1_2"),
            text("unlock", "解锁条件", 7, "清空 = 无条件出现"),
            text("reward", "奖励", 13, "形如 aura_0.4_3"),
            text("price", "进入价格", 14, "形如 life;{moonPrice}"),
        ],
    },
    ModuleDef {
        id: "fight_waves",
        group: "经济与房间",
        title: "战斗房波次",
        file: "array_fightroomwaves.json",
        desc: "战斗房里敌人波次的组合序列与抽取权重。字母越靠后越难，XYZ 为精英波次。",
        shape: Shape::Rows { key_col: 0 },
        name: NameRule::Pattern("波次 {key}"),
        rebuild: Rebuild::None,
        filters: &[],
        fields: &[
            num("weight", "抽取权重", 2, FieldKind::Float, true, ""),
            text("difficulty", "难度档", 1, "1-6 或 elite"),
        ],
    },
    ModuleDef {
        id: "room_spawners",
        group: "经济与房间",
        title: "精英出现率",
        file: "array_roomspawners.json",
        desc: "各生成点的精英敌人出现概率。调高 = 更多星与奖励，也更危险。",
        shape: Shape::Rows { key_col: 0 },
        name: NameRule::Pattern("生成点 {key}"),
        rebuild: Rebuild::None,
        filters: &[],
        fields: &[num(
            "elite",
            "精英概率",
            1,
            FieldKind::Float,
            true,
            "0.05 = 5%，填 1 = 必定精英",
        )],
    },
    ModuleDef {
        id: "capybara",
        group: "经济与房间",
        title: "太阳碎片奖励",
        file: "array_capybara.json",
        desc: "花园水豚挑战的 66 项：每档阈值与对应的太阳碎片奖励。整体按倍率放大即可成倍加速局外成长。",
        shape: Shape::Rows { key_col: 0 },
        name: NameRule::Loca(&["capy_cate{col}_{row}_title"]),
        rebuild: Rebuild::Capybara,
        filters: &[FilterDef {
            id: "cate",
            label: "分类",
            src: FilterSrc::Fixed(&["战斗", "探索", "星宫", "花园"]),
        }],
        fields: &[],
    },
    ModuleDef {
        id: "telescope",
        group: "经济与房间",
        title: "望远镜修正",
        file: "array_telescope.json",
        desc: "每日刷新的 166 项全局增益。出现概率填 0 即从抽取池移除。",
        shape: Shape::Rows { key_col: 0 },
        name: NameRule::Loca(&["telescope_ability_title_{key}"]),
        rebuild: Rebuild::None,
        filters: &[FilterDef {
            id: "tag",
            label: "抽取池",
            src: FilterSrc::Col(5),
        }],
        fields: &[
            num("value", "效果数值", 2, FieldKind::Float, true, ""),
            num("chance", "出现概率", 3, FieldKind::Float, true, "0 = 不再出现"),
            num("tier", "档位", 4, FieldKind::Int, true, ""),
            text("tag", "抽取池", 5, "default / cursed"),
        ],
    },
    ModuleDef {
        id: "telescope_values",
        group: "经济与房间",
        title: "望远镜数值",
        file: "dictionary_registervalues.json",
        desc: "望远镜修正的具体数值（斩杀阈值、持续时间、触发概率等）。",
        shape: Shape::Keys {
            select: Select::RegisterTelescope,
        },
        name: NameRule::Derived,
        rebuild: Rebuild::None,
        filters: &[],
        fields: &[num("value", "数值", 0, FieldKind::Float, true, "")],
    },
    ModuleDef {
        id: "telescope_malus",
        group: "经济与房间",
        title: "望远镜负面",
        file: "array_telescope_malus.json",
        desc: "诅咒望远镜附带的 15 种负面效果。数值调 0 即可把诅咒望远镜变成纯福利。",
        shape: Shape::Rows { key_col: 0 },
        name: NameRule::Derived,
        rebuild: Rebuild::None,
        filters: &[],
        fields: &[num("value", "负面数值", 2, FieldKind::Float, true, "调 0 = 无代价")],
    },

    // ── 难度与局外 ──────────────────────────────────────────
    ModuleDef {
        id: "malice",
        group: "难度与局外",
        title: "命运等级恶意",
        file: "array_destinylevel.json",
        desc: "每个命运等级激活的恶意修正及其数值。调小数值可显著降低高命运等级的压迫感。",
        shape: Shape::Rows { key_col: 2 },
        name: NameRule::Loca(&["ngplus_malice_{key}_title"]),
        rebuild: Rebuild::None,
        filters: &[],
        fields: &[
            num("stat1", "效果数值 1", 3, FieldKind::Float, true, ""),
            num("stat2", "效果数值 2", 5, FieldKind::Float, true, ""),
            num("levels", "消耗等级数", 6, FieldKind::Int, true, ""),
            num("unlock", "解锁所需等级", 8, FieldKind::Int, true, "调低 = 更快解锁"),
        ],
    },
    ModuleDef {
        id: "malice_values",
        group: "难度与局外",
        title: "恶意数值",
        file: "dictionary_registervalues.json",
        desc: "恶意修正的节奏参数（幽灵持续时间、受击惩罚冷却等）。",
        shape: Shape::Keys {
            select: Select::RegisterMalice,
        },
        name: NameRule::Derived,
        rebuild: Rebuild::None,
        filters: &[],
        fields: &[num("value", "数值", 0, FieldKind::Float, true, "")],
    },
    ModuleDef {
        id: "dl_stats",
        group: "难度与局外",
        title: "命运等级强度",
        file: "array_destinylevel_stats.json",
        desc: "命运等级 1-100 对应的敌人与首领生命 / 伤害系数，是全局难度成长曲线。",
        shape: Shape::Rows { key_col: 0 },
        name: NameRule::Pattern("命运等级 {row}"),
        rebuild: Rebuild::None,
        filters: &[],
        fields: &[
            num("enemy_hp", "敌人生命", 0, FieldKind::Int, true, ""),
            num("enemy_dmg", "敌人伤害", 1, FieldKind::Int, true, ""),
            num("boss_hp", "首领生命", 2, FieldKind::Int, true, ""),
            num("boss_dmg", "首领伤害", 3, FieldKind::Int, true, ""),
        ],
    },
    ModuleDef {
        id: "difficulty",
        group: "难度与局外",
        title: "世界难度分配",
        file: "array_difficultyprogression.json",
        desc: "把 6 档难度分配到 12 个房间序号上，决定一局内的难度爬升曲线。",
        shape: Shape::Rows { key_col: 0 },
        name: NameRule::Pattern("房间 {row}"),
        rebuild: Rebuild::None,
        filters: &[],
        fields: &[
            num("dif1", "难度 1 权重", 0, FieldKind::Float, true, ""),
            num("dif2", "难度 2 权重", 1, FieldKind::Float, true, ""),
            num("dif3", "难度 3 权重", 2, FieldKind::Float, true, ""),
            num("dif4", "难度 4 权重", 3, FieldKind::Float, true, ""),
            num("dif5", "难度 5 权重", 4, FieldKind::Float, true, ""),
            num("dif6", "难度 6 权重", 5, FieldKind::Float, true, ""),
        ],
    },

    // ── 概率与稀有度 ────────────────────────────────────────
    //
    // 需求：单独一个「概率」tab，按稀有度调整光环 / 法术 / 附魔的出现概率。
    //
    // 结论（见 `module_chance.rs` 的模块文档）：
    //   · 光环与附魔有官方稀有度概率表 `*_tierLootChance_wN = 90;4;0;6`，
    //     直接改它最精确，因此这两个模块是「按稀有度批量改权重」而不是
    //     用植物商人的「稀有度提升！」（那是运行时把普通概率换成稀有概率的加成）。
    //   · 法术没有稀有度权重表，只能用「等级区间 + 出现概率」近似表达。
    ModuleDef {
        id: "chance_aura",
        group: "概率与稀有度",
        title: "光环稀有度概率",
        file: "dictionary_globalvalues.json",
        desc: "每个世界里光环按稀有度抽取的百分比，一行四个数，顺序是 普通 / 英雄 / 神话 / 星体。\
               想更容易出高稀有度光环就把后面的数调大；四格之和按 100 理解即可。",
        shape: Shape::Rows { key_col: 0 },
        name: NameRule::Raw,
        rebuild: Rebuild::TierChance,
        filters: &[],
        fields: &[],
    },
    ModuleDef {
        id: "chance_gambit",
        group: "概率与稀有度",
        title: "附魔稀有度概率",
        file: "dictionary_globalvalues.json",
        desc: "每个世界里附魔（策略）按稀有度抽取的百分比，格式与光环那一组相同。\
               附魔的单个物品权重在「附魔编辑」页，这里是按稀有度整体调配。",
        shape: Shape::Rows { key_col: 0 },
        name: NameRule::Raw,
        rebuild: Rebuild::TierChance,
        filters: &[],
        fields: &[],
    },
    ModuleDef {
        id: "chance_spell",
        group: "概率与稀有度",
        title: "法术出现概率",
        file: "dictionary_globalvalues.json",
        desc: "与法术出现相关的几个全局概率：房间结算掉落、地图生成法术房、\
               每世界掉落上限、商店各档法术的出现概率。",
        shape: Shape::Keys {
            select: Select::SpellChance,
        },
        name: NameRule::Fixed(crate::module_chance::SPELL_CHANCE_KEYS),
        rebuild: Rebuild::None,
        filters: &[],
        fields: &[num("value", "数值", 0, FieldKind::Float, true, "0 = 不再出现；1 = 必定")],
    },
    ModuleDef {
        id: "spell_level",
        group: "概率与稀有度",
        title: "法术等级区间",
        file: "dictionary_globalvalues.json",
        desc: "法术**没有**按稀有度的抽取权重表，能不能出某种法术由它的等级区间决定；\
               这里按世界设置掉落 / 黄道 / 日月三个来源的法术等级范围。",
        shape: Shape::Rows { key_col: 0 },
        name: NameRule::Fixed(crate::module_chance::SPELL_LEVEL_KEYS),
        rebuild: Rebuild::LevelRange,
        filters: &[],
        fields: &[],
    },
];

/// 全局数值模块的「类别」归类（供筛选器使用）。
pub fn global_family(key: &str) -> &'static str {
    if key.starts_with("aura_tierLootChance") || key.starts_with("gambit_tierLootChance") {
        return "稀有度权重";
    }
    if key.starts_with("lootAffinity") {
        return "稀有度权重";
    }
    if key.starts_with("littleChest")
        || key.starts_with("finishReward")
        || key.starts_with("endOfLevelReward")
        || key.starts_with("rewardTier")
        || key.starts_with("ldi_keyReward")
        || key.starts_with("ldi_lottery")
    {
        return "宝箱与结算";
    }
    if key.starts_with("merchant") || key.starts_with("shardAltar") || key.contains("Cost") {
        return "商店与价格";
    }
    if key.contains("salvage") || key.starts_with("equipableStone") {
        return "拆解与属性石";
    }
    if key.starts_with("ldi_") || key.starts_with("petDig") || key.starts_with("portal_") {
        return "探索设施";
    }
    if key.starts_with("spell_") {
        return "法术等级与词缀";
    }
    if key.starts_with("enemy_") || key.starts_with("value_") || key.starts_with("ravenRoom") {
        return "敌人与战斗";
    }
    if key.starts_with("talentTree") || key.starts_with("ngp_") || key.starts_with("blueprint") {
        return "局外与命运";
    }
    "其它"
}

/// 全局数值里按世界 / 档位成组的键，取统一中文名。
pub fn global_world_name(key: &str) -> Option<String> {
    for (prefix, label) in GLOBAL_WORLDS {
        if let Some(rest) = key.strip_prefix(&format!("{prefix}_")) {
            let suffix = rest.replace('w', "世界").replace('_', " ");
            return Some(format!("{label} · {suffix}"));
        }
    }
    None
}

/// 按 id 查模块定义。
pub fn find_module(id: &str) -> Option<&'static ModuleDef> {
    MODULES.iter().find(|m| m.id == id)
}

/// 全部模块会写入的数据文件（去重、排序）。
///
/// 备份 / 基准 / 还原都必须覆盖这些文件：早先只列了「参数页 + 旧数据 Mod 页面」用到的
/// 11 个文件，模块化页面新增的表（等级曲线、太阳碎片奖励、光环书、寄存器数值、赐福表……）
/// 从来没被备份过 —— 于是 `load_source()` 只能退回读磁盘现状，
/// 而「还原全部」也还原不到它们。
pub fn module_files() -> Vec<&'static str> {
    let mut files: Vec<&'static str> = MODULES.iter().map(|d| d.file).collect();
    files.sort_unstable();
    files.dedup();
    files
}

/// 模块在左侧导航里的归属。
///
/// 已被专门页面接管的模块（`config` = 初始配置 / `spells` = 法术调整 /
/// `botanist` = 植物商人 / `auras` = 光环池）不再出现在「其他」tab 里；
/// 表里没写的一律归 `other`，由「其他」tab 以卡片形式列出。
const HOMES: &[(&str, &str)] = &[
    ("start_values", "config"),
    ("level_curve", "config"),
    ("global_values", "config"),
    ("capybara", "config"),
    ("spells", "spells"),
    ("arsenal", "weapons"),
    ("botanist", "botanist"),
    ("auras", "auras"),
    ("chance_aura", "chance"),
    ("chance_gambit", "chance"),
    ("chance_spell", "chance"),
    ("spell_level", "chance"),
];

pub fn module_home(id: &str) -> &'static str {
    HOMES
        .iter()
        .find(|(key, _)| *key == id)
        .map(|(_, home)| *home)
        .unwrap_or("other")
}
