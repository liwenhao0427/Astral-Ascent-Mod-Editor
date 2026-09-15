# -*- coding: utf-8 -*-
"""社区 Mod 语义改动提取（研究结论的代码化，供 build-items / build-presets / verify 共用）。

背景
----
`【星界战士】MOD/` 里的社区 Mod 大多基于**较早的游戏版本**。直接整表 diff 会把
「版本漂移」（旧版新增行、旧版平衡数值）误当成作者意图；更糟的是 Construct 的
c2array 在列数/行数变化时整表长度不一致，整表 diff 会退化成「用旧表覆盖整张表」，
把命中表（688 vs 877 行）、房间表（22 vs 28 行）、附魔表（10 vs 12 列）等整体回退到旧版。

因此这里**按语义键定位**（Handler ID / ROOM ID / 催化 ability 名 / 法术 key），
只提取与 Mod 名称相符的少量真实改动，并把每个改动抽象成一个 Field：

    Field = {
        id, group, label, desc, type,
        original,            # 原版值（用于展示与 expected 校验）
        suggested,           # 单项页的默认建议值
        cells = [ {path, template, expected} ],   # 落点（JSON Pointer + 模板）
        presets = { 功能 id: 该功能要写入的值 },
    }

模板占位符：
    {v}     标量值
    {0} {1} 数组第 n 项（数组整体作为 value 时）
`type` 取值：int / float / text / levels（数字数组）/ tiers（扁平数组：等级0,数值0,等级1,…）。

注意
----
- 虚空催化的「解锁等级」与「效果数值」必须与 Progression token 一致，所以把整行
  的每一档（等级+数值）合成一个 `tiers` 字段，由列值生成 token 模板，避免两处
  改动同时写同一个 token、谁后写谁生效的问题。
- 命中表只认 Tag / 毒液伤害三处语义改动，其余上千处差异是版本漂移，不提取。
"""

import os
import re
import sys
import json

sys.stdout.reconfigure(encoding="utf-8")

GAME = r"E:\project\Astral.Ascent.Build.25134351"
BASE = os.path.join(GAME, "【星界战士】MOD")

# 虚空催化：5 个档位的「解锁等级」列（与之相邻的 +1 列是「效果数值」）。
VOID_TIER_COLS = [4, 6, 8, 10, 12]

# 社区 Mod 文件（相对 BASE）。
F_VOID_ECHO16 = "array_voidcatalyst.json出门16回声，请备份好存档跟原文件"
F_VOID_ECHO_ALL = "array_voidcatalyst.json出门全回声，请小心烧电脑"
F_VOID_CHEAP = "array_voidcatalyst.json新档快速成型，低价紫月催化"
F_BOTANIST_HALO8 = "八光环array_botanist.json"
F_BOTANIST_HALO8_REFRESH = "八光环赐福池诅咒房无限刷新array_botanist.json"
F_BOTANIST_CURSE = "诅咒房无限刷新array_botanist.json"
F_BOTANIST_BLESS = "赐福无限刷新array_botanist.json"
F_HIT_SWORD_NO_CIRCLE = "灵剑增强，能触发法术命中（不包括灵剑圈）array_hithandler.json"
F_HIT_SWORD_CIRCLE = "灵剑增强，触发法术命中(包括灵剑圈)array_hithandler.json"
F_HIT_VENOM = os.path.join("毒液增强", "8倍毒液伤害array_hithandler.json")
F_ROOM = "array_roombalancing无羽毛无鲸鱼无望远镜无限亚力，对资源管理有一定要求，不可无脑入亚力房.json"
F_SPELL = "一费火焰雨dictionary_spellbook.json"
F_WAVE = "快乐钥匙日食房（萌新勿入）array_fightroomwaves.json"
F_ARSENAL = "武器解锁条件全为1array_arsenal.json"
F_LOCA = "法术排名显示2.6版本dictionary_localisation_chinese_simplified.json"
F_MODBOOK = os.path.join("毒液增强", "诅咒附魔变成附加毒液array_modificatorsbook.json")

# 功能补丁 id（与 ui/presets/manifest.json 对应）。
FEATURES = [
    "voidcatalyst_echo16",
    "voidcatalyst_echo_all",
    "voidcatalyst_cheap",
    "botanist_halo8",
    "botanist_halo8_refresh",
    "botanist_curse_refresh",
    "botanist_blessing_refresh",
    "hithandler_sword_no_circle",
    "hithandler_sword_with_circle",
    "hithandler_venom8x",
    "roombalancing_less_resources",
    "spellbook_cheap_flame_rain",
    "fightroom_happy_key",
    "arsenal_unlock1",
    "localisation_spell_rank",
    "modificatorsbook_curse_venom",
]


# ── 基础工具 ────────────────────────────────────────────────
def load(path):
    with open(path, "rb") as fh:
        return json.load(fh)


def cell(v):
    """c2array 的叶子是 [值]，逐层剥掉单元素列表。"""
    while isinstance(v, list) and len(v) == 1:
        v = v[0]
    return v


def col_rows(data):
    """把 c2array 转成 row(r) -> [每列标量]（布局 data[列][行][0]）。"""
    def row(r):
        return [cell(data[ci][r]) for ci in range(len(data))]

    return row, len(data[0])


def keymap(data, keycol):
    """按语义键列建索引：key -> 行号（重复键取首次出现，忽略分隔行）。"""
    out = {}
    for r in range(1, len(data[0])):
        k = cell(data[keycol][r])
        if k not in (None, "", "----------"):
            out.setdefault(str(k), r)
    return out


def clean(text):
    return re.sub(r"\[/?[^\]]+\]", "", str(text)).strip()


def loc_names():
    d = load(os.path.join(GAME, "dictionary_localisation_chinese_simplified.json"))["data"]

    def name(key):
        v = d.get(key)
        return clean(v) if v else None

    return name


NAME = loc_names()


def resolve(template, value):
    """把模板里的占位符换成 value（与前端 resolveCell 保持一致）。"""
    if isinstance(value, list):
        m = re.fullmatch(r"\{(\d+)\}", template)
        if m:
            return value[int(m.group(1))]
        return re.sub(r"\{(\d+)\}", lambda mm: str(value[int(mm.group(1))]), template)
    if template == "{v}":
        return value
    return template.replace("{v}", str(value))


def q(path, template, expected):
    return {"path": path, "template": template, "expected": expected}


def fld(fid, group, label, desc, typ, original, suggested, cells, presets):
    return {
        "id": fid,
        "group": group,
        "label": label,
        "desc": desc,
        "type": typ,
        "original": original,
        "suggested": suggested,
        "cells": cells,
        "presets": presets,
    }


def scalar(fid, group, label, desc, typ, path, current, suggested, presets, template="{v}"):
    return fld(fid, group, label, desc, typ, current, suggested,
               [q(path, template, current)], presets)


# ── 各来源 ─────────────────────────────────────────────────
def source_voidcatalyst():
    """虚空催化：出门回声（灵体伙伴数量）与低价紫月（各档解锁等级）。"""
    base = load(os.path.join(GAME, "array_voidcatalyst.json"))["data"]
    cheap = load(os.path.join(BASE, F_VOID_CHEAP))["data"]
    row, nrows = col_rows(base)
    crow, _ = col_rows(cheap)

    spirit_row = next(r for r in range(1, nrows) if row(r)[2] == "startBuff_randomNPCSummon")
    items = []
    for r in range(1, nrows):
        ability = row(r)[2]
        if not ability:
            continue
        tcols = [c for c in VOID_TIER_COLS if cell(base[c][r]) not in (None, "")]
        if not tcols:
            continue
        levels = [int(cell(base[c][r])) for c in tcols]
        values = [cell(base[c + 1][r]) for c in tcols]
        cheap_levels = [int(cell(crow(r)[c])) for c in tcols]

        def flat(level_list, value_list):
            out = []
            for i in range(len(tcols)):
                out += [level_list[i], value_list[i]]
            return out

        presets = {"voidcatalyst_cheap": flat(cheap_levels, values)}
        suggested_values = values[:]
        if r == spirit_row:
            top = levels.index(max(levels))
            for fid, count in (("voidcatalyst_echo16", 15), ("voidcatalyst_echo_all", 31)):
                v = values[:]
                v[top] = count
                presets[fid] = flat(levels, v)
            suggested_values[top] = 15

        cells = []
        for i, c in enumerate(tcols):
            cells.append(q("/data/%d/%d/0" % (c, r), "{%d}" % (2 * i), cell(base[c][r])))
            cells.append(q("/data/%d/%d/0" % (c + 1, r), "{%d}" % (2 * i + 1), cell(base[c + 1][r])))
        token_tpl = ";".join("{%d}_{%d}" % (2 * i, 2 * i + 1) for i in range(len(tcols)))
        cells.append(q("/data/14/%d/0" % r, token_tpl, cell(base[14][r])))

        title = NAME("ability_voidCatalyst_%s_title" % ability) or ability
        tier_txt = " / ".join("Lv%s→%s" % (levels[i], values[i]) for i in range(len(tcols)))
        items.append(fld(
            "vc_r%d" % r, "催化档位",
            "「%s」%d 档解锁等级与效果" % (title, len(tcols)),
            "每档的解锁等级与该档效果数值（原版 %s）。等级列与 Progression token 会同步写入，" % tier_txt +
            "保证「解锁等级」和「效果数值」两处一致。原 Mod「低价紫月催化」把全部等级压到 1；" +
            "「出门回声」把灵体伙伴最高档的数量改成 15 / 31。",
            "tiers", flat(levels, values), flat(cheap_levels, suggested_values),
            cells, presets,
        ))

    return {
        "id": "voidcatalyst",
        "name": "出门催化（虚空催化）",
        "file": "array_voidcatalyst.json",
        "note": "改动下次启动新档时生效。等级与效果合并在同一项内，避免 Progression token 被两处改动互相覆盖。",
        "items": items,
    }


BOTANIST_SPEC = [
    ("relicSlot", 3, "「更多力量！」遗物槽位每级增量", 2,
     {"botanist_halo8": 2, "botanist_halo8_refresh": 2}),
    ("perkReroll", 9, "「刷新」赐福菜单每级重掷次数", 1000,
     {"botanist_blessing_refresh": 1000, "botanist_halo8_refresh": 1000}),
    ("telescopeReroll", 15, "「专业占星师！」诅咒望远镜每级重掷次数", 1000,
     {"botanist_curse_refresh": 1000, "botanist_halo8_refresh": 100}),
]


def source_botanist():
    """植物商人升级项：遗物槽、赐福重掷、诅咒望远镜重掷。"""
    base = load(os.path.join(GAME, "array_botanist.json"))["data"]
    row, nrows = col_rows(base)
    tags = [row(r)[4] for r in range(nrows)]

    items = []
    for tag, r, label, suggest, presets in BOTANIST_SPEC:
        assert tags[r] == tag, (tags[r], tag)
        cur = cell(base[5][r])
        items.append(scalar(
            "botanist_%s" % tag, "植物商人升级项", label,
            "购买每一级该升级项时叠加的数值（stats value 列）。原版 %s。"
            "「八光环」= 遗物槽 1→2；「赐福无限刷新」= 赐福重掷 1→1000；"
            "「诅咒房无限刷新」= 诅咒望远镜重掷 1→1000。" % cur,
            "int", "/data/5/%d/0" % r, cur, suggest, presets,
        ))

    return {
        "id": "botanist",
        "name": "赐福与诅咒房（植物商人）",
        "file": "array_botanist.json",
        "note": "重掷次数改成 1000 后 UI 仍按次数显示，属于无限刷；「八光环」实为遗物槽位 +1。",
        "items": items,
    }


def source_hithandler():
    """命中表：灵剑/灵剑圈标记为法术命中；毒液每次伤害 ×8。"""
    base = load(os.path.join(GAME, "array_hithandler.json"))["data"]
    index = keymap(base, 0)
    items = []

    for key, label, desc, presets in [
        ("gimmick_spiritSword", "灵剑 · 算作法术命中",
         "把「灵剑」的命中标签加上 spell，使其可以触发法术命中类效果（原 Mod「灵剑增强」核心改动）。",
         {"hithandler_sword_no_circle": "spell", "hithandler_sword_with_circle": "spell"}),
        ("obj_gimmick_swordsWhirlwind_hitFX", "灵剑圈 · 算作法术命中",
         "把灵剑圈（剑刃旋风）的命中标签加上 spell。勾上这一项就是原 Mod 的「含灵剑圈」版本。",
         {"hithandler_sword_with_circle": "spell"}),
    ]:
        r = index.get(key)
        if r is None:
            continue
        cur = str(cell(base[10][r]) or "")
        new = "spell" if not cur else (cur + ";spell")
        items.append(scalar("hit_tag_%s" % key, "灵剑增强", label, desc, "text",
                            "/data/10/%d/0" % r, cur, new, presets))

    r = index.get("effect_poison")
    if r is not None:
        for ci, field in ((7, "最小伤害"), (8, "最大伤害")):
            cur = cell(base[ci][r])
            items.append(scalar(
                "hit_poison_%d" % ci, "毒液增强", "毒液 · %s" % field,
                "中毒效果每层跳伤的结算区间。原版 %s；原 Mod「8 倍毒液伤害」把 4/4 改成 32/32。" % cur,
                "int", "/data/%d/%d/0" % (ci, r), cur, 32, {"hithandler_venom8x": 32},
            ))

    return {
        "id": "hithandler",
        "name": "命中与伤害增强",
        "file": "array_hithandler.json",
        "note": "只改目标行（按 Handler ID 定位）的标签/数值；原整表补丁会把命中表整体回退到旧版，已弃用。",
        "items": items,
    }


ROOM_FIELDS = {
    2: "默认权重", 4: "拾取后冷却", 6: "世界冷却", 7: "解锁条件",
    11: "每世界上限", 12: "可出现的房间", 13: "奖励",
}

# (ROOM ID, 列号)：经按 ROOM ID 比对确认的原 Mod 真实改动。
ROOM_SPEC = [
    (2, 4), (2, 6), (2, 11), (2, 12),
    (4, 7),
    (8, 2), (8, 11), (8, 12),
    (9, 13),
    (15, 2), (16, 2), (28, 2),
    (19, 6), (27, 7),
]


def source_roombalancing():
    """房间权重表：原 Mod 的 14 处改动（按 ROOM ID 定位）。"""
    base = load(os.path.join(GAME, "array_roombalancing.json"))["data"]
    mod = load(os.path.join(BASE, F_ROOM))["data"]
    brow, bn = col_rows(base)
    mrow, mn = col_rows(mod)
    bid, mid = keymap(base, 0), keymap(mod, 0)

    items = []
    for room, col in ROOM_SPEC:
        key = str(room)
        if key not in bid or key not in mid:
            continue
        r, mr = bid[key], mid[key]
        cur, new = cell(base[col][r]), cell(mod[col][mr])
        rtype = str(brow(r)[1])
        room_name = NAME("desc_portalType_%s" % rtype) or rtype
        items.append(scalar(
            "room_%d_%d" % (room, col), "房间权重与冷却",
            "「%s」· %s" % (room_name, ROOM_FIELDS.get(col, "列 %d" % col)),
            "原 Mod「资源精简」对 %s 的这项调整（原版 %s → %s）。" % (room_name, cur, new),
            "int" if isinstance(new, (int, float)) else "text",
            "/data/%d/%d/0" % (col, r), cur, new, {"roombalancing_less_resources": new},
        ))

    return {
        "id": "roombalancing",
        "name": "资源精简（房间权重）",
        "file": "array_roombalancing.json",
        "note": "关掉羽毛房/望远镜房、放开亚力王国出现次数并取消冷却，会明显改变关卡节奏。",
        "items": items,
    }


def source_spellbook():
    """一费火焰雨：只改 spell_57 的法力消耗字段。"""
    base = load(os.path.join(GAME, "dictionary_spellbook.json"))["data"]
    raw = base["spell_57"]
    fields = str(raw).split("|")
    tpl = "|".join(re.sub(r"\S+", "{v}", f) if i == 2 else f for i, f in enumerate(fields))
    return {
        "id": "spellbook",
        "name": "一费火焰雨",
        "file": "dictionary_spellbook.json",
        "note": "只改火焰雨（spell_57）字符串的第 3 段法力消耗，不动其他法术。",
        "items": [fld(
            "spell_57_mana", "火焰雨", "火焰雨 · 法力消耗",
            "火焰雨释放一次的蓝耗（spell_57 字符串第 3 段）。原 Mod 由 2 改为 1。",
            "int", fields[2].strip(), 1,
            [q("/data/spell_57", tpl, raw)],
            {"spellbook_cheap_flame_rain": 1},
        )],
    }


def source_fightroomwaves():
    """快乐钥匙日食房：重排波次字母序列 + 连段权重统一为 2。"""
    base = load(os.path.join(GAME, "array_fightroomwaves.json"))["data"]
    mod = load(os.path.join(BASE, F_WAVE))["data"]
    brow, bn = col_rows(base)
    mrow, mn = col_rows(mod)

    items = []
    for r in range(1, min(bn, mn)):
        cur_combo, new_combo = cell(base[0][r]), cell(mod[0][r])
        cur_w, new_w = cell(base[2][r]), cell(mod[2][r])
        if cur_combo != new_combo:
            items.append(scalar(
                "wave_combo_%d" % r, "波次组合", "第 %d 行 · 波次字母序列" % r,
                "该行的波次组合（每个字母代表一种敌人波次，XYZ 为精英波）。原 Mod 重新编排以偏向钥匙产出。",
                "text", "/data/0/%d/0" % r, cur_combo, new_combo,
                {"fightroom_happy_key": new_combo},
            ))
        if cur_w != new_w:
            items.append(scalar(
                "wave_weight_%d" % r, "波次权重", "第 %d 行 · 连段权重" % r,
                "该波次组合被抽中的权重，原 Mod 统一提高到 2。",
                "float", "/data/2/%d/0" % r, cur_w, new_w,
                {"fightroom_happy_key": new_w},
            ))

    return {
        "id": "fightroomwaves",
        "name": "快乐钥匙日食房（波次重排）",
        "file": "array_fightroomwaves.json",
        "note": "作者标注「萌新勿入」，会重排战斗房波次并整体抬高抽中权重。",
        "items": items,
    }


def source_arsenal():
    """武器解锁条件全为 1：按 (Hero, Weapon, Arsenal) 复合键对齐 48 个解锁值。"""
    base = load(os.path.join(GAME, "array_arsenal.json"))["data"]
    mod = load(os.path.join(BASE, F_ARSENAL))["data"]
    brow, bn = col_rows(base)
    mrow, mn = col_rows(mod)

    def ckey(r, get):
        v = get(r)
        return (str(v[0]), str(v[1]), str(v[3]))

    bm = {ckey(r, brow): r for r in range(1, bn)}
    mm = {ckey(r, mrow): r for r in range(1, mn)}

    items = []
    for k in sorted(set(bm) & set(mm)):
        r, mr = bm[k], mm[k]
        cur, new = cell(base[6][r]), cell(mod[6][mr])
        if cur == new:
            continue
        aid = str(brow(r)[3])
        pname = NAME("arsenal_passive_title_%s" % aid) or ("武器被动 %s" % aid)
        unlock = clean(brow(r)[5]) if brow(r)[5] else ""
        items.append(scalar(
            "arsenal_%s" % aid, "武器被动解锁", "「%s」解锁条件值" % pname,
            "解锁该武器被动需要达到的数值（%s）。原 Mod 全部改成 1。" % (unlock or "见武器说明"),
            "int", "/data/6/%d/0" % r, cur, new, {"arsenal_unlock1": new},
        ))

    return {
        "id": "arsenal",
        "name": "武器解锁条件全为 1",
        "file": "array_arsenal.json",
        "note": "把全部武器被动的解锁门槛改成指定值，等于直接解锁（仍需在对应角色处获得武器）。",
        "items": items,
    }


def source_localisation():
    """法术排名显示：202 个 skill_name_* 追加品阶标注。"""
    base = load(os.path.join(GAME, "dictionary_localisation_chinese_simplified.json"))["data"]
    mod = load(os.path.join(BASE, F_LOCA))["data"]

    items = []
    for key in sorted(base, key=lambda k: (len(k), k)):
        if not key.startswith("skill_name_"):
            continue
        cur, new = base.get(key), mod.get(key)
        if cur is None or new is None or cur == new:
            continue
        items.append(scalar(
            "loca_%s" % key, "法术名称", clean(cur),
            "在原法术名后追加品阶颜色标注（T0/T1/T2/T3/NO），方便识别强弱。",
            "text", "/data/" + key, cur, new, {"localisation_spell_rank": new},
        ))

    return {
        "id": "localisation",
        "name": "法术排名显示",
        "file": "dictionary_localisation_chinese_simplified.json",
        "note": "只改 skill_name_* 文本；与其它汉化补丁同时使用可能互相覆盖。",
        "items": items,
    }


MODBOOK_SPEC = [
    # 行号, 原触发, 新触发, 原效果, 新效果, 原效果值, 附加毒液层数
    (231, "modTrigger_onHit", "modTrigger_onLaunch",
     "modEffect_bonusDamage", "modEffect_addEffect_poison", "-30%", 1),
    (232, "modTrigger_onLaunch", "modTrigger_onHit",
     "modEffect_manaLose", "modEffect_addEffect_poison", 1, 10),
]


def source_modificatorsbook():
    """诅咒附魔变成附加毒液：两条诅咒附魔的触发 + 效果 + 层数。

    原 Mod 把 row231 由「命中时 伤害 -30%」改成「发射时 附加毒液 1 层」，
    row232 由「发射时 耗蓝 1」改成「命中时 附加毒液 10 层」（触发与数值都做了对调）。
    """
    base = load(os.path.join(GAME, "array_modificatorsbook.json"))["data"]
    row, _ = col_rows(base)
    items = []
    for r, trig_old, trig_new, eff_old, eff_new, val_old, stacks in MODBOOK_SPEC:
        assert cell(base[0][r]) == trig_old, (r, cell(base[0][r]))
        assert cell(base[2][r]) == eff_old, (r, cell(base[2][r]))
        when_old = "命中时" if trig_old.endswith("onHit") else "发射时"
        when_new = "发射时" if trig_new.endswith("onLaunch") else "命中时"
        items.append(fld(
            "modbook_%d" % r, "诅咒附魔",
            "诅咒附魔 · %s附加毒液（原为%s）" % (when_new, when_old),
            "把这条诅咒附魔改成「%s 附加毒液」，并设置附加层数。原版效果：%s（%s）；" % (when_new, eff_old, val_old) +
            "原 Mod 同时把触发时机从「%s」改成「%s」。" % (when_old, when_new),
            "int", val_old, stacks,
            [
                q("/data/0/%d/0" % r, trig_new, cell(base[0][r])),
                q("/data/2/%d/0" % r, eff_new, cell(base[2][r])),
                q("/data/3/%d/0" % r, "{v}", cell(base[3][r])),
            ],
            {"modificatorsbook_curse_venom": stacks},
        ))
    return {
        "id": "modificatorsbook",
        "name": "诅咒附魔变成附加毒液",
        "file": "array_modificatorsbook.json",
        "note": "配合毒液流派使用；原 Mod 只改这两条诅咒附魔（触发时机 + 效果 + 层数）。",
        "items": items,
    }


def build_sources():
    return [
        source_voidcatalyst(),
        source_botanist(),
        source_hithandler(),
        source_roombalancing(),
        source_spellbook(),
        source_fightroomwaves(),
        source_arsenal(),
        source_localisation(),
        source_modificatorsbook(),
    ]


def build_presets(sources=None):
    """按功能 id 汇总补丁：changes = [[path, 新值, 期望原值], ...]。"""
    sources = sources if sources is not None else build_sources()
    out = {}
    for src in sources:
        for it in src["items"]:
            for fid, value in it["presets"].items():
                out.setdefault(fid, []).append((src["file"], it, value))

    presets = {}
    for fid, entries in out.items():
        changes = []
        for target, it, value in entries:
            for c in it["cells"]:
                new = resolve(c["template"], value)
                if new == c["expected"]:
                    continue  # 该功能不改这一格，跳过空写入
                changes.append([c["path"], new, c["expected"]])
        presets[fid] = {"id": fid, "target": entries[0][0], "changes": changes}
    return presets


def main():
    sources = build_sources()
    total = 0
    for s in sources:
        total += len(s["items"])
        print("%-24s %-46s 单项 %3d" % (s["name"], s["file"], len(s["items"])))
    print("共 %d 来源 / %d 单项" % (len(sources), total))

    presets = build_presets(sources)
    print("\n功能补丁：")
    for fid in FEATURES:
        p = presets.get(fid)
        if p is None:
            print("  [缺失] %s" % fid)
            continue
        print("  %-32s %-46s %3d 处" % (fid, p["target"], len(p["changes"])))
    return 0


if __name__ == "__main__":
    sys.exit(main())
