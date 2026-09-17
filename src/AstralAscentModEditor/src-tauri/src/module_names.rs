//! 模块条目的中文名解析。
//!
//! 优先级：官方本地化键 → 内置固定映射 → 规则化（内置词典把内部键翻成中文）→ 原始键。
//!
//! 规则化是兜底手段：约 600 个条目（效果寄存器数值、被动召唤、部分敌人与光环）
//! 在游戏本地化里没有对应键，只能靠 `perks_ayla_1_2_increaseDamage` 这类内部键
//! 逐段翻译成「艾拉 · 赐福 1-2 · 伤害增加」。原始键始终作为副标题展示，便于对照。

use serde_json::Value;

use crate::catalog::strip_tags;
use crate::module_specs::NameRule;

/// 内部键片段 → 中文。只覆盖高频语义，命中不了就保留原文。
const TOKENS: &[(&str, &str)] = &[
    // 角色 / 对象
    ("ayla", "艾拉"),
    ("kiran", "基兰"),
    ("calie", "凯莉"),
    ("octave", "奥克塔夫"),
    ("yamat", "亚马特"),
    ("arven", "阿尔文"),
    ("player", "玩家"),
    ("enemy", "敌人"),
    ("enemies", "敌人"),
    ("boss", "首领"),
    ("elite", "精英"),
    ("zodiac", "黄道"),
    ("zodiacs", "黄道"),
    ("miniboss", "小首领"),
    // 系统
    ("perks", "赐福"),
    ("perk", "赐福"),
    ("gimmick", "元素效果"),
    ("effect", "效果"),
    ("effects", "效果"),
    ("npcsummon", "召唤"),
    ("zodiacsummon", "黄道召唤"),
    ("summon", "召唤"),
    ("passive", "被动"),
    ("imprint", "印记"),
    ("telescope", "望远镜"),
    ("malice", "恶意"),
    ("arsenal", "武器任务"),
    ("vcability", "虚空催化"),
    ("spell", "法术"),
    ("spells", "法术"),
    ("aura", "光环"),
    ("gambit", "策略"),
    ("room", "房间"),
    ("world", "世界"),
    ("wave", "波次"),
    ("tier", "档位"),
    ("level", "等级"),
    ("stone", "属性石"),
    ("relic", "光环"),
    // 数值
    ("lifemax", "生命上限"),
    ("manamax", "法力上限"),
    ("life", "生命"),
    ("mana", "法力"),
    ("hp", "生命"),
    ("damage", "伤害"),
    ("damageboost", "伤害加成"),
    ("increasedamage", "伤害增加"),
    ("increasestrength", "力量增加"),
    ("strength", "力量"),
    ("cooldown", "冷却"),
    ("reducedcd", "冷却减少"),
    ("increasedcd", "冷却增加"),
    ("cd", "冷却"),
    ("duration", "持续时间"),
    ("durationincrease", "持续时间增加"),
    ("chance", "概率"),
    ("chancetospawn", "生成概率"),
    ("chancetocreate", "生成概率"),
    ("chancetoduplicate", "复制概率"),
    ("chancetorestore", "恢复概率"),
    ("stacks", "层数"),
    ("stack", "层数"),
    ("stackvalue", "层数"),
    ("count", "数量"),
    ("quantity", "数量"),
    ("qty", "数量"),
    ("amount", "数量"),
    ("numberof", "数量"),
    ("speed", "速度"),
    ("attackspeed", "攻速"),
    ("movespeed", "移速"),
    ("atkspeed", "攻速"),
    ("jump", "跳跃"),
    ("jumps", "跳跃"),
    ("dash", "冲刺"),
    ("revive", "复活"),
    ("revivehp", "复活生命"),
    ("heal", "治疗"),
    ("armor", "护甲"),
    ("critical", "暴击"),
    ("crit", "暴击"),
    ("critic", "暴击"),
    ("critchance", "暴击率"),
    ("critdamage", "暴击伤害"),
    ("size", "体积"),
    ("radius", "半径"),
    ("range", "范围"),
    ("bounces", "弹射次数"),
    ("bounce", "弹射"),
    ("projectiles", "投射物"),
    ("missiles", "飞弹"),
    ("swords", "剑"),
    ("knives", "刀"),
    ("orbs", "能量球"),
    ("shards", "碎片"),
    ("quartz", "石英"),
    ("keys", "钥匙"),
    ("key", "钥匙"),
    ("stars", "星"),
    ("crystal", "水晶"),
    ("xp", "经验"),
    ("reward", "奖励"),
    ("price", "价格"),
    ("cost", "价格"),
    ("free", "免费"),
    ("bonus", "加成"),
    ("extra", "额外"),
    ("increase", "增加"),
    ("reduce", "减少"),
    ("boost", "加成"),
    ("spawn", "生成"),
    ("drop", "掉落"),
    ("loot", "掉落"),
    ("salvage", "拆解"),
    ("reroll", "重掷"),
    ("start", "开局"),
    ("base", "基础"),
    ("max", "上限"),
    ("min", "下限"),
    ("percent", "百分比"),
    ("percentage", "百分比"),
    ("rate", "速率"),
    ("time", "时间"),
    ("timer", "计时"),
    ("durationmovespeed", "持续移速"),
    ("first", "首次"),
    ("all", "全部"),
    ("random", "随机"),
    ("perlevel", "每级"),
    ("perstack", "每层"),
    ("playerlife", "玩家生命"),
    ("fullaffinity", "满亲和"),
    // 元素
    ("poison", "中毒"),
    ("burn", "燃烧"),
    ("freeze", "冰冻"),
    ("frozen", "冰冻"),
    ("electrify", "感电"),
    ("electric", "电"),
    ("fire", "火"),
    ("ice", "冰"),
    ("neutral", "中性"),
    ("pacification", "安抚"),
    ("vulnerability", "易伤"),
    ("combustion", "燃爆"),
    ("ember", "余烬"),
    ("wisp", "鬼火"),
    ("meteor", "陨石"),
    ("storm", "风暴"),
    ("plasma", "等离子"),
    ("slime", "黏液"),
    ("sapling", "树苗"),
    ("toxic", "剧毒"),
    ("lifesteal", "吸血"),
    ("shield", "护盾"),
    ("barrier", "屏障"),
];

/// 本地化键前缀候选，用于把内部键片段解析成中文（角色名 / NPC 名）。
const NAME_PREFIXES: &[&str] = &["heroes_", "npcs_", "zodiacs_"];

pub struct Namer<'a> {
    loca: &'a serde_json::Map<String, Value>,
}

impl<'a> Namer<'a> {
    pub fn new(loca: &'a serde_json::Map<String, Value>) -> Self {
        Self { loca }
    }

    /// 取本地化文本并去掉 `[font]` / `[color]` 之类的标签。
    pub fn text(&self, key: &str) -> Option<String> {
        let raw = self.loca.get(key)?.as_str()?;
        let clean = strip_tags(raw);
        let clean = clean.trim().to_string();
        if clean.is_empty() || clean.contains("Missing") {
            None
        } else {
            Some(clean)
        }
    }

    /// 解析条目中文名。`key` 是语义键，`row` 是行号（c2array），`id` 是数字 ID，
    /// `root` 仅在 `Compose` 规则下需要（要读同一行的其它列）。
    pub fn resolve(
        &self,
        rule: &NameRule,
        key: &str,
        row: usize,
        id: Option<i64>,
        root: Option<&Value>,
    ) -> String {
        match rule {
            NameRule::Loca(templates) => {
                for tpl in *templates {
                    let candidate = tpl
                        .replace("{key}", key)
                        .replace("{row}", &row.to_string())
                        .replace("{id}", &id.unwrap_or(row as i64).to_string());
                    if let Some(text) = self.text(&candidate) {
                        return text;
                    }
                }
                self.derived(key)
            }
            NameRule::Fixed(map) => map
                .iter()
                .find(|(k, _)| *k == key)
                .map(|(_, v)| v.to_string())
                .unwrap_or_else(|| self.derived(key)),
            NameRule::Pattern(tpl) => tpl
                .replace("{key}", key)
                .replace("{row}", &row.to_string()),
            NameRule::Compose { cols, strip_at } => self.compose(cols, *strip_at, key, row, root),
            NameRule::Derived => self.derived(key),
            NameRule::Raw => key.to_string(),
        }
    }

    /// 多列组合命名：每列先按 `strip_at` 截断，再套本地化模板，取不到就用原值。
    fn compose(
        &self,
        cols: &'static [(usize, &'static str)],
        strip_at: bool,
        key: &str,
        row: usize,
        root: Option<&Value>,
    ) -> String {
        let Some(root) = root else {
            return self.derived(key);
        };
        let mut parts: Vec<String> = Vec::new();
        for (col, tpl) in cols {
            let mut raw = crate::catalog::cell_str(root, row, *col);
            if strip_at {
                if let Some(pos) = raw.find('@') {
                    raw.truncate(pos);
                }
            }
            let raw = raw.trim().to_string();
            if raw.is_empty() {
                continue;
            }
            let text = if tpl.contains("{v}") {
                self.text(&tpl.replace("{v}", &raw))
            } else {
                None
            };
            parts.push(text.unwrap_or(raw));
        }
        if parts.is_empty() {
            self.derived(key)
        } else {
            parts.join(" · ")
        }
    }

    /// 规则化翻译：把 `perks_ayla_1_2_increaseDamage` 变成「赐福 · 艾拉 · 1 · 2 · 伤害增加」。
    pub fn derived(&self, key: &str) -> String {
        if key.is_empty() {
            return String::new();
        }
        let mut parts: Vec<String> = Vec::new();
        for raw in key.split('_') {
            if raw.is_empty() {
                continue;
            }
            if let Some(part) = self.token(raw) {
                // 连续重复的片段只保留一次（如 perks_perk）。
                if parts.last().map(|p| p == &part).unwrap_or(false) {
                    continue;
                }
                parts.push(part);
            }
        }
        if parts.is_empty() {
            key.to_string()
        } else {
            parts.join(" · ")
        }
    }

    /// 单个片段的翻译：先查角色/NPC 本地化，再查内置词典。
    fn token(&self, raw: &str) -> Option<String> {
        let lower = raw.to_ascii_lowercase();

        // 角色名 / NPC 名优先走本地化，保证与游戏内一致。
        for prefix in NAME_PREFIXES {
            if let Some(text) = self.text(&format!("{prefix}{raw}")) {
                return Some(text);
            }
        }

        if let Some((_, zh)) = TOKENS.iter().find(|(k, _)| *k == lower) {
            return Some((*zh).to_string());
        }

        // 形如 `ordan2` / `ikki3` 的变体：剥离尾部数字，NPC 名 + 序号。
        let trimmed = lower.trim_end_matches(|c: char| c.is_ascii_digit());
        if trimmed.len() < lower.len() && !trimmed.is_empty() {
            let suffix = &lower[trimmed.len()..];
            for prefix in NAME_PREFIXES {
                if let Some(text) = self.text(&format!("{prefix}{trimmed}")) {
                    return Some(format!("{text}（{suffix}）"));
                }
            }
            if let Some((_, zh)) = TOKENS.iter().find(|(k, _)| *k == trimmed) {
                return Some(format!("{zh}（{suffix}）"));
            }
        }

        // 纯数字或短编号原样保留，避免出现无意义的中文。
        Some(raw.to_string())
    }
}

/// 去掉换行与多余空白，用于卡片标题。
pub fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// 角色编号 → 游戏内中文名。
///
/// 编号取自游戏数据：`array_playerstartingvalues.json` 的 `Tag` 首段（`3;2` = 角色 3 第 2 槽），
/// 与 `array_arsenal.json` 的 `Hero ID`、`array_mainmenu_charpos.json` 的行序一致。
/// 名字统一读本地化键 `heroes_<slug>`，保证与游戏内完全一致。
const HERO_SLUGS: [&str; 6] = ["ayla", "kiran", "calie", "octave", "yamat", "arven"];

pub fn hero_name(namer: &Namer, no: i64) -> String {
    if no >= 1 {
        if let Some(slug) = HERO_SLUGS.get((no - 1) as usize) {
            if let Some(text) = namer.text(&format!("heroes_{slug}")) {
                return text;
            }
        }
    }
    format!("角色{no}")
}
