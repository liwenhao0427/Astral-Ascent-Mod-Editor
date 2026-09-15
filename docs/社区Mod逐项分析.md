# 社区 Mod 逐项分析（原版 2.6.4）

> 本文记录 `【星界战士】MOD/` 里社区分享的 9 份数据 Mod 在 2.6.4 原版数据上的**真实改动**，
> 以及编辑器如何据此生成「单项修改」清单（`ui/items.json`）与「功能模组」精准补丁
> （`ui/presets/*.json`）。所有结论都由 `scripts/mod_semantics.py` 代码化，并由
> `scripts/verify-mod-semantics.py` 自动校验。
>
> 对应改动：编辑器 v0.4.0。

## 0. 结论摘要

| 来源 Mod | 数据文件 | 真实改动 | 单项数 |
| --- | --- | --- | --- |
| 出门 16/全回声、低价紫月催化 | `array_voidcatalyst.json` | 灵体伙伴最高档数量 1→15/31；24 个催化共 109 个档位的解锁等级→1 | 24 |
| 八光环 / 赐福 / 诅咒房刷新 | `array_botanist.json` | 遗物槽每级 +1（1→2）、赐福重掷 1→1000、诅咒望远镜重掷 1→1000（组合版为 100） | 3 |
| 灵剑增强（±灵剑圈）、8 倍毒液 | `array_hithandler.json` | 2 个命中行 Tag 加 `spell`；`effect_poison` 伤害 4→32 | 4 |
| 资源精简（无羽毛/鲸鱼/望远镜，无限亚力） | `array_roombalancing.json` | 14 处房间权重/冷却/解锁条件/奖励 | 14 |
| 一费火焰雨 | `dictionary_spellbook.json` | `spell_57` 第 3 段法力消耗 2→1 | 1 |
| 快乐钥匙日食房 | `array_fightroomwaves.json` | 31 行波次字母序列重排 + 31 处连段权重→2 | 62 |
| 武器解锁条件全为 1 | `array_arsenal.json` | 48 个武器被动解锁值→1 | 48 |
| 法术排名显示 | `dictionary_localisation_chinese_simplified.json` | 202 个 `skill_name_*` 追加品阶标注 | 202 |
| 诅咒附魔变成附加毒液 | `array_modificatorsbook.json` | 两条诅咒附魔的触发时机 + 效果 + 层数 | 2 |
| **合计** | | | **360** |

## 1. 为什么不能整表 diff

`【星界战士】MOD/` 里的文件几乎都来自**较早的游戏版本**（例：命中表 688 行 vs 现版
877 行；武器表 61 行 vs 现版 67 行；附魔表 10 列 vs 现版 12 列）。Construct 的
`c2array` 是 `data[列][行][单元格]` 的三层数组，整表比对会遇到两类假象：

1. **数值漂移**：旧版到现版之间官方做过平衡调整，这些差异不是作者意图。命中表按
   Handler ID 对齐后，灵剑 Mod 有 53 格差异、毒液 Mod 有 288 格差异，但真正与 Mod
   名字相符的只有少数几格。
2. **整表回退（最危险）**：序列化 diff 遇到数组长度不同会退化成「用旧数组整体替换
   新数组」。旧的 `build-presets.py` 正是如此，于是应用「灵剑增强」会把命中表整体
   退回 688 行的旧版、应用「资源精简」会把房间表退回 22 行、应用「诅咒附魔」会把附魔
   表退成 10 列。这会丢失现版本新增内容，甚至改写无关数据。

因此 v0.4.0 起改为**按语义键定位**：

- `array_hithandler.json` → `Handler ID`（第 0 列）
- `array_roombalancing.json` → `ROOM ID`（第 0 列）
- `array_arsenal.json` → `(Hero ID, Weapon ID, Arsenal ID)` 复合键
- `array_voidcatalyst.json` → `ability name`（第 2 列）
- `dictionary_spellbook.json` / `dictionary_localisation_*.json` → 键名

## 2. 逐来源说明

### 2.1 虚空催化（`array_voidcatalyst.json`）

表结构：`data[列][行][0]`，`列 0=row id, 1=col id, 2=ability name, 3=stats tag,
4/6/8/10/12=各档"stats price"(解锁等级), 5/7/9/11/13=各档"stats value"(效果数值),
14=Progression token`。token 形如 `10_1;20_1`，即「解锁等级_效果数值」逐档拼接。

真实改动：

- `startBuff_randomNPCSummon`（灵体伙伴）：`value[2]` 1→15（出门 16）或 1→31（全回声），
  同时 token 的 `20_1`→`20_15` / `20_31`。
- 低价紫月催化：24 个催化的每个档位「解锁等级」→1（共 109 档），token 里对应等级也→1，
  例如 `2_0.1;4_0.1;…`→`1_0.1;1_0.1;…`。

实现要点：**等级列与 token 必须一致**。若把「解锁等级」和「效果数值」拆成两个单项，
两者会分别写同一个 token，出现「谁后写谁生效」的冲突。故编辑器把**每一行的全部档位
（等级+数值）合成一个 `tiers` 字段**，cells 由列值生成 token 模板（`{0}_{1};{2}_{3}`），
从根本上保证两处一致。单项页表现为「档 N 等级 / 档 N 数值」成对输入。

### 2.2 植物商人（`array_botanist.json`）

表结构：`列 4=stats tag, 列 5=stats value`，每行一个可购买的升级项。

- `relicSlot`（行 3「更多力量！」）1→2 —— 即所谓「八光环」的真面目：每级多给 1 个
  遗物槽位（遗物在游戏里就是光环），并非「赐福选项改为 8 个」。
- `perkReroll`（行 9「刷新」）1→1000 —— 赐福菜单每级重掷次数。
- `telescopeReroll`（行 15「专业占星师！」）1→1000（独立「诅咒房无限刷新」）或
  **100**（「八光环 + 赐福池 / 诅咒房无限刷新」这一份组合 Mod 用的是 100）。

单项页默认建议值为 1000；组合 Mod 的 100 通过对应功能补丁体现。

### 2.3 命中与伤害（`array_hithandler.json`）

按 `Handler ID` 对齐后，与 Mod 名字相符的真实改动只有：

- `gimmick_spiritSword`：`Tag` 追加 `spell`（灵剑可触发法术命中）。
- `obj_gimmick_swordsWhirlwind_hitFX`：`Tag` 追加 `spell`（含灵剑圈的版本）。
- `effect_poison`：`Min/Max Damage` 4/4→32/32（8 倍毒液）。

其余差异（灵剑 Mod 53 格、毒液 Mod 288 格，涉及大量法术/武器伤害、`Basic Atack`、
`Tag` 里的 `manaSteal` 等）经核对全部是旧版→现版的官方平衡改动，**不纳入**，否则会把
这些数值一起回退。

> 备注：毒液 Mod 的文件里 `gimmick_spiritSword` 也被加了 `spell`。考虑到它与灵剑 Mod
> 明显同源，且「8 倍毒液」的名称与灵剑无关，判定为漂移/作者复用，未纳入毒液意图；
> 需要时可在单项页单独勾选「灵剑 · 算作法术命中」。

### 2.4 房间权重（`array_roombalancing.json`）

按 `ROOM ID` 对齐，原 Mod「资源精简」共 14 处改动：

| ROOM ID | 房间类型 | 列 | 原版 → Mod |
| --- | --- | --- | --- |
| 2 | yaleeKingdom（亚力王国） | 拾取后冷却 / 世界冷却 / 每世界上限 / 可出现的房间 | `99`→`1_2`；`2`→`0`；`1`→`4`；`4;8`→`1;2;3;4;5;6;7;8;9` |
| 4 | miniBoss | 解锁条件 | 去掉 `spawnedMorphingRoom` 等旧标记 |
| 8 | intro | 默认权重 / 每世界上限 / 可出现的房间 | `999999`→`1`；`2`→`1`；`0;12`→`12` |
| 9 | exploration | 奖励 | 去掉 `imprint_0.5_3` |
| 15 | gambitRoom | 默认权重 | `1`→`0` |
| 16 | featherRoom（羽毛房） | 默认权重 | `1`→`0`（关闭） |
| 19 | npcRoom | 世界冷却 | `2`→`0` |
| 27 | eliteBoss | 解锁条件 | 去掉 `spawnedMorphingRoom` |
| 28 | cursedTelescope（望远镜房） | 默认权重 | `1`→`0`（关闭） |

Mod 文件比现版少 6 行（缺 ROOM ID 29/30/35/36/37/38），那是版本漂移，不删。

### 2.5 一费火焰雨（`dictionary_spellbook.json`）

`spell_57` 是火焰雨，字符串用 `|` 分段，第 3 段是法力消耗：`2`→`1`。
Mod 文件里另一处键名 `spell_`（空后缀）指向 `Anim_ARVEN_279`，而现版改指
`Anim_YAMAT_244`，属版本漂移，不纳入。

### 2.6 快乐钥匙日食房（`array_fightroomwaves.json`）

两版均为 32 行，逐行对齐：31 行的「波次字母序列」被重新编排（例如 `BAB`→`BABEFXYZBA`，
`XYZ`→`XYZABCDEFXYZ`），31 行的「连段权重」统一改为 `2`（原版为 1 / 0.7 / 0.5）。
共 62 个单项。

### 2.7 武器解锁全为 1（`array_arsenal.json`）

用 `(Hero ID, Weapon ID, Arsenal ID)` 复合键对齐，48 个「Unlock value」→1。现版多出的
6 行（新增武器被动）不受影响，也不会被误删。

### 2.8 法术排名显示（`dictionary_localisation_chinese_simplified.json`）

202 个 `skill_name_*` 在原法术名后追加 `[color=…]（T1/T2/T3/NO）[/color]` 品阶标注。
另有 2 处 `skill_desc_141/232` 去掉了 `\[{effect_dodge}]` 前缀，是旧版文案格式差异，
不是「排名显示」的意图，不纳入。

### 2.9 诅咒附魔变成附加毒液（`array_modificatorsbook.json`）

现版 12 列、Mod 文件 10 列。只改两行（行号在两版中一致）：

| 行 | 触发 | 效果 | 效果值 |
| --- | --- | --- | --- |
| 231 | `modTrigger_onHit` → **`modTrigger_onLaunch`** | `modEffect_bonusDamage` → **`modEffect_addEffect_poison`** | `-30%` → **1 层** |
| 232 | `modTrigger_onLaunch` → **`modTrigger_onHit`** | `modEffect_manaLose` → **`modEffect_addEffect_poison`** | `1` → **10 层** |

注意两点（v0.3.0 曾弄错，v0.4.0 修正）：

1. **触发时机也对调了**：作者把两条附魔的触发从 onHit/onLaunch 互换，单项必须同时
   写入触发列，否则游戏行为与原 Mod 不一致。
2. **层数不要写反**：行 231 是 1 层、行 232 是 10 层。

Mod 文件在第 9 列 `Loot affinities` 还有 16 处 `poison;poisonapp`→`poison`、
`fire;combustion`→`fire`、`ice;frostbite`→`ice` 的差异，涉及整个毒/火/冰系列，是版本
漂移，不纳入。

## 3. 生成物与维护

- `scripts/mod_semantics.py`：把上述结论写成 `Field`（含 `original` / `suggested` /
  `cells` / `presets`）。`cells` 用 JSON Pointer + 模板描述落点，`presets` 记录每个
  功能补丁该写什么值。
- `scripts/build-items.py`：导出 `ui/items.json`（360 个单项）。
  `type`：`int` / `float` / `text` / `levels` / `tiers`（成对档位）。
- `scripts/build-presets.py`：导出 `ui/presets/*.json`（16 个功能补丁），不再整表 diff。
- `scripts/verify-mod-semantics.py`：校验
  1. 每个 cell 路径可达且现值 == `expected`；
  2. 功能补丁每条改动路径可达、`expected` 相符、非空写入；**没有任何整表覆盖**；
  3. 每个「字段 × 功能」写出的值与该功能对应的社区 Mod 文件逐格一致（旧版行数不同者
     按语义键重新映射行号）。

维护流程（改了社区 Mod 或游戏版本后）：

```powershell
python scripts\build-items.py
python scripts\build-presets.py
python scripts\verify-mod-semantics.py
```

## 4. 已知取舍

- **档位合并**：虚空催化把「解锁等级」与「效果数值」合并在一个 `tiers` 单项内（同一行
  的 token 只能有一个来源）。因此单项页对催化的启用/禁用粒度是「一行」而非「一个数值」，
  但行内每个数字都可单独编辑。
- **毒液 Mod 里的灵剑 Tag**：见 2.3 备注，未纳入毒液意图。
- **版本漂移不还原**：所有「旧版有、现版没有」的行/列都保留现版，不会被 Mod 覆盖。
