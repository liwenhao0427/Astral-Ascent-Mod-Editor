# -*- coding: utf-8 -*-
"""生成「单项修改」清单 ui/items.json。

研究结论（原 Mod 与 2.6.4 原版数据逐表比对后的真实语义）：

- 这些社区 Mod 大多基于较早的游戏版本，直接整表 diff 会把「版本漂移」
  （旧版的新增行、被改过的数值）误当成作者意图。因此这里不按行号/整表比对，
  而是**按语义键**（Handler ID、ROOM ID、催化 ability 名、法术 key）定位，
  再只提取与该 Mod 名字相符的少量真实改动。
- 每个单项都是「一个可编辑字段」，可以有多个落点 cell（例如虚空催化的
  「解锁等级」同时要改 stats price 列与 Progression token），cell 用模板描述，
  前端把用户填的值代入模板再写盘。

产出结构：
  { "sources": [ { id, name, file, note,
                   items: [ { id, group, label, desc, type,
                              original, suggested,
                              cells: [ { path, template, expected } ] } ] } ] }

type: int / float / text / levels（levels 为数字数组，模板用 {0}、{1}…）
"""
import os
import re
import json
import sys

sys.stdout.reconfigure(encoding="utf-8")

BASE = r"E:\project\Astral.Ascent.Build.25134351\【星界战士】MOD"
GAME = r"E:\project\Astral.Ascent.Build.25134351"
OUT = r"E:\project\Astral.Ascent.Build.25134351\src\AstralAscentModEditor\ui\items.json"


# ── 基础工具 ────────────────────────────────────────────────
def load(path):
    with open(path, "rb") as fh:
        return json.load(fh)


def cell(v):
    while isinstance(v, list) and len(v) == 1:
        v = v[0]
    return v


def col_rows(data):
    """把 c2array 转成 row(r) -> [每列标量]，行列布局为 data[列][行][0]。"""
    ncols = len(data)
    nrows = len(data[0])

    def row(r):
        return [cell(data[ci][r]) for ci in range(ncols)]

    return row, nrows, row(0)


def keymap(data, keycol):
    """按语义键列建索引：key -> 行号（重复键取首次出现）。"""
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


def no_empty(seq):
    return [x for x in seq if x not in (None, "")]


# ── 各来源的单项生成 ───────────────────────────────────────
def build_voidcatalyst():
    """虚空催化：出门给随机灵体（回声），以及把各档解锁等级压到 1。"""
    base = load(os.path.join(GAME, "array_voidcatalyst.json"))["data"]
    row, nrows, hdr = col_rows(base)

    def q(path, template, expected):
        return {"path": path, "template": template, "expected": expected}

    items = []

    # 1) 灵体伙伴：10 级档给 1 个，20 级档原版给 1 个，原 Mod 改成 15/31。
    r = next(r for r in range(1, nrows) if row(r)[2] == "startBuff_randomNPCSummon")
    items.append({
        "id": "vc_spirit_count",
        "group": "灵体伙伴",
        "label": "「灵体伙伴」20 级档召唤数量",
        "desc": "「灵体伙伴」催化在 20 级档提供的随机灵体数量（10 级档固定为 1）。"
                "原 Mod「出门 16/全回声」就是把这里改成 15 / 31。",
        "type": "int",
        "original": cell(base[7][r]),
        "suggested": 15,
        "cells": [
            q("/data/7/%d/0" % r, "{v}", cell(base[7][r])),
            q("/data/14/%d/0" % r, "10_1;20_{v}", cell(base[14][r])),
        ],
    })

    # 2) 低价紫月催化：把每个催化的全部档位解锁等级统一压到 1。
    for r in range(1, nrows):
        ability = row(r)[2]
        if not ability:
            continue
        tiers = [4, 6, 8, 10, 12]
        cols = [c for c in tiers if cell(base[c][r]) not in (None, "")]
        if not cols:
            continue
        token = str(cell(base[14][r]) or "")
        pairs = [p.split("_", 1) for p in token.split(";") if "_" in p]
        levels = [int(cell(base[c][r])) for c in cols]
        stats = [p[1] for p in pairs] if len(pairs) == len(cols) else None
        if stats is None:
            continue  # 结构不符合预期就跳过，避免写坏
        title = NAME("ability_voidCatalyst_%s_title" % ability) or ability
        cells = []
        for i, c in enumerate(cols):
            cells.append(q("/data/%d/%d/0" % (c, r), "{%d}" % i, cell(base[c][r])))
        token_tpl = ";".join("{%d}_%s" % (i, stats[i]) for i in range(len(cols)))
        cells.append(q("/data/14/%d/0" % r, token_tpl, cell(base[14][r])))
        items.append({
            "id": "vc_levels_%d" % r,
            "group": "催化解锁等级",
            "label": "「%s」全部档位解锁等级" % title,
            "desc": "该催化每一档所需的角色等级。原 Mod「低价紫月催化」把所有档位统一改成 1；"
                    "按顺序以分号分隔，可自行调节每一档。",
            "type": "levels",
            "original": levels,
            "suggested": [1] * len(cols),
            "cells": cells,
        })

    return {
        "id": "voidcatalyst",
        "name": "出门催化（虚空催化）",
        "file": "array_voidcatalyst.json",
        "note": "改动下次启动新档时生效。全档等级与 20 级档召唤数量共用同一张表，"
                "两者同时启用时以最后一个生效为准。",
        "items": items,
    }


BOTANIST_ROWS = {
    "relicSlot": (3, "更多力量！", "每购买一级增加的遗物槽位数量。原 Mod「八光环」由 1 改为 2。"),
    "perkReroll": (9, "刷新", "赐福（perk）菜单每级增加的重掷次数。原 Mod「赐福无限刷新」由 1 改为 1000，等于无限。"),
    "telescopeReroll": (15, "专业占星师！", "诅咒望远镜每级增加的重掷次数。原 Mod「诅咒房无限刷新」由 1 改为 1000，等于无限。"),
}


def build_botanist():
    base = load(os.path.join(GAME, "array_botanist.json"))["data"]
    row, nrows, hdr = col_rows(base)
    tags = [row(r)[4] for r in range(nrows)]

    items = []
    for tag, (r, cn, desc) in BOTANIST_ROWS.items():
        assert tags[r] == tag, (tags[r], tag)
        def_v = cell(base[5][r])
        suggest = 2 if tag == "relicSlot" else 1000
        items.append({
            "id": "botanist_%s" % tag,
            "group": "植物商人升级项",
            "label": "「%s」每级数值" % cn,
            "desc": desc,
            "type": "int",
            "original": def_v,
            "suggested": suggest,
            "cells": [{"path": "/data/5/%d/0" % r, "template": "{v}", "expected": def_v}],
        })

    return {
        "id": "botanist",
        "name": "赐福与诅咒房（植物商人）",
        "file": "array_botanist.json",
        "note": "「遗物槽」是按等级线性叠加；重掷次数改成 1000 后 UI 仍按次数显示，属于无限刷。",
        "items": items,
    }


def build_hithandler():
    """命中表：灵剑/灵剑圈标记为法术命中；毒液每次伤害 ×8。"""
    base = load(os.path.join(GAME, "array_hithandler.json"))["data"]
    row, nrows, hdr = col_rows(base)
    index = keymap(base, 0)

    def q(path, template, expected):
        return {"path": path, "template": template, "expected": expected}

    items = []

    for key, label, desc in [
        ("gimmick_spiritSword", "灵剑 · 算作法术命中",
         "把「灵剑」的命中标签加上 spell，使其可以触发法术命中类效果（原 Mod「灵剑增强」核心改动）。"),
        ("obj_gimmick_swordsWhirlwind_hitFX", "灵剑圈 · 算作法术命中",
         "把灵剑圈（剑刃旋风）的命中标签加上 spell。带上这一项就是原 Mod 的「含灵剑圈」版本。"),
    ]:
        r = index.get(key)
        if r is None:
            continue
        cur = str(cell(base[10][r]) or "")
        new = "spell" if not cur else (cur + ";spell")
        items.append({
            "id": "hit_tag_%s" % key,
            "group": "灵剑增强",
            "label": label,
            "desc": desc,
            "type": "text",
            "original": cur,
            "suggested": new,
            "cells": [q("/data/10/%d/0" % r, "{v}", cur)],
        })

    r = index.get("effect_poison")
    if r is not None:
        for ci, field in ((7, "最小伤害"), (8, "最大伤害")):
            cur = cell(base[ci][r])
            items.append({
                "id": "hit_poison_%d" % ci,
                "group": "毒液增强",
                "label": "毒液 · %s" % field,
                "desc": "中毒效果每层跳伤的结算区间。原 Mod「8 倍毒液伤害」把 4/4 改成 32/32。",
                "type": "int",
                "original": cur,
                "suggested": 32,
                "cells": [q("/data/%d/%d/0" % (ci, r), "{v}", cur)],
            })

    return {
        "id": "hithandler",
        "name": "命中与伤害增强",
        "file": "array_hithandler.json",
        "note": "只改目标行的标签/数值，不会像整表覆盖那样把命中表回退到旧版本。",
        "items": items,
    }


ROOM_FIELDS = {
    2: "默认权重", 3: "指定权重", 4: "拾取后冷却", 5: "看见后冷却", 6: "世界冷却",
    7: "解锁条件", 11: "每世界上限", 12: "可出现的房间", 13: "奖励",
}

# (ROOM ID, 列号)：经比对确认的原 Mod 真实改动。
ROOM_SPEC = [
    (2, 4), (2, 6), (2, 11), (2, 12),
    (4, 7),
    (8, 2), (8, 11), (8, 12),
    (9, 13),
    (15, 2), (16, 2), (28, 2),
    (19, 6), (27, 7),
]


def build_roombalancing():
    base = load(os.path.join(GAME, "array_roombalancing.json"))["data"]
    mod = load(os.path.join(BASE, "array_roombalancing无羽毛无鲸鱼无望远镜无限亚力，对资源管理有一定要求，不可无脑入亚力房.json"))["data"]
    brow, bn, hdr = col_rows(base)
    mrow, mn, _ = col_rows(mod)

    bid = keymap(base, 0)
    mid = keymap(mod, 0)

    items = []
    for room, col in ROOM_SPEC:
        key = str(room)
        if key not in bid or key not in mid:
            continue
        r, mr = bid[key], mid[key]
        cur = cell(base[col][r])
        new = cell(mod[col][mr])
        rtype = str(brow(r)[1])
        room_name = NAME("desc_portalType_%s" % rtype) or rtype
        items.append({
            "id": "room_%d_%d" % (room, col),
            "group": "房间权重与冷却",
            "label": "「%s」· %s" % (room_name, ROOM_FIELDS.get(col, hdr[col])),
            "desc": "原 Mod「资源精简」对 %s 的这项调整（原值 %s → %s）。"
                    % (room_name, cur, new),
            "type": "int" if isinstance(new, (int, float)) else "text",
            "original": cur,
            "suggested": new,
            "cells": [{"path": "/data/%d/%d/0" % (col, r), "template": "{v}", "expected": cur}],
        })

    return {
        "id": "roombalancing",
        "name": "资源精简（房间权重）",
        "file": "array_roombalancing.json",
        "note": "关掉羽毛房/望远镜房、放开亚力王国出现次数并取消冷却，会明显改变关卡节奏。",
        "items": items,
    }


def build_spellbook():
    base = load(os.path.join(GAME, "dictionary_spellbook.json"))["data"]
    raw = base["spell_57"]
    fields = str(raw).split("|")
    # 第 3 段（下标 2）是法力消耗，保留原有前后空格。
    tpl = "|".join(re.sub(r"\S+", "{v}", f) if i == 2 else f for i, f in enumerate(fields))
    return {
        "id": "spellbook",
        "name": "一费火焰雨",
        "file": "dictionary_spellbook.json",
        "note": "只改火焰雨（spell_57）的法力消耗字段，不动其他法术。",
        "items": [{
            "id": "spell_57_mana",
            "group": "火焰雨",
            "label": "火焰雨 · 法力消耗",
            "desc": "火焰雨释放一次的蓝耗（spell_57 字符串第 3 段）。原 Mod 由 2 改为 1。",
            "type": "int",
            "original": fields[2].strip(),
            "suggested": 1,
            "cells": [{"path": "/data/spell_57", "template": tpl, "expected": raw}],
        }],
    }


def build_fightroomwaves():
    base = load(os.path.join(GAME, "array_fightroomwaves.json"))["data"]
    mod = load(os.path.join(BASE, "快乐钥匙日食房（萌新勿入）array_fightroomwaves.json"))["data"]
    brow, bn, _ = col_rows(base)
    mrow, mn, _ = col_rows(mod)

    items = []
    for r in range(1, min(bn, mn)):
        cur_combo, new_combo = cell(base[0][r]), cell(mod[0][r])
        cur_w, new_w = cell(base[2][r]), cell(mod[2][r])
        if cur_combo != new_combo:
            items.append({
                "id": "wave_combo_%d" % r,
                "group": "波次组合",
                "label": "第 %d 行 · 波次字母序列" % r,
                "desc": "该行的波次组合（每个字母代表一种敌人波次）。原 Mod 重新编排以偏向钥匙产出。",
                "type": "text",
                "original": cur_combo,
                "suggested": new_combo,
                "cells": [{"path": "/data/0/%d/0" % r, "template": "{v}", "expected": cur_combo}],
            })
        if cur_w != new_w:
            items.append({
                "id": "wave_weight_%d" % r,
                "group": "波次权重",
                "label": "第 %d 行 · 连段权重" % r,
                "desc": "该波次组合被抽中的权重，原 Mod 统一提高到 2。",
                "type": "float",
                "original": cur_w,
                "suggested": new_w,
                "cells": [{"path": "/data/2/%d/0" % r, "template": "{v}", "expected": cur_w}],
            })

    return {
        "id": "fightroomwaves",
        "name": "快乐钥匙日食房（波次重排）",
        "file": "array_fightroomwaves.json",
        "note": "作者标注「萌新勿入」，会重排战斗房波次并整体抬高抽中权重。",
        "items": items,
    }


def build_arsenal():
    base = load(os.path.join(GAME, "array_arsenal.json"))["data"]
    mod = load(os.path.join(BASE, "武器解锁条件全为1array_arsenal.json"))["data"]
    brow, bn, hdr = col_rows(base)
    mrow, mn, _ = col_rows(mod)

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
        items.append({
            "id": "arsenal_%s" % aid,
            "group": "武器被动解锁",
            "label": "「%s」解锁条件值" % pname,
            "desc": "解锁该武器被动需要达到的数值（%s）。原 Mod 全部改成 1。" % (unlock or "见武器说明"),
            "type": "int",
            "original": cur,
            "suggested": new,
            "cells": [{"path": "/data/6/%d/0" % r, "template": "{v}", "expected": cur}],
        })

    return {
        "id": "arsenal",
        "name": "武器解锁条件全为 1",
        "file": "array_arsenal.json",
        "note": "把全部武器被动的解锁门槛改成指定值，等于直接解锁（仍需在对应角色处获得武器）。",
        "items": items,
    }


def build_localisation():
    base = load(os.path.join(GAME, "dictionary_localisation_chinese_simplified.json"))["data"]
    mod = load(os.path.join(BASE, "法术排名显示2.6版本dictionary_localisation_chinese_simplified.json"))["data"]

    items = []
    for key in sorted(base, key=lambda k: (len(k), k)):
        if not key.startswith("skill_name_"):
            continue
        cur, new = base.get(key), mod.get(key)
        if cur is None or new is None or cur == new:
            continue
        items.append({
            "id": "loca_%s" % key,
            "group": "法术名称",
            "label": clean(cur),
            "desc": "在原法术名后追加品阶颜色标注（T0/T1/T2/T3/NO），方便识别强弱。",
            "type": "text",
            "original": cur,
            "suggested": new,
            "cells": [{"path": "/data/" + key, "template": "{v}", "expected": cur}],
        })

    return {
        "id": "localisation",
        "name": "法术排名显示",
        "file": "dictionary_localisation_chinese_simplified.json",
        "note": "只改 skill_name_* 文本；与其它汉化补丁同时使用可能互相覆盖。",
        "items": items,
    }


def build_modificatorsbook():
    base = load(os.path.join(GAME, "array_modificatorsbook.json"))["data"]
    brow, bn, hdr = col_rows(base)

    # 两个诅咒附魔：base 行 231 命中时伤害 -30%，行 232 发射时耗蓝 1。
    # 原 Mod 把两者的「效果」都换成附加毒液（层数 10 / 1）。
    specs = [
        (231, "命中时（原为伤害 -30%）", 10),
        (232, "发射时（原为耗蓝 1）", 1),
    ]
    items = []
    for r, when, stacks in specs:
        assert str(brow(r)[8]).upper() == "TRUE", (r, brow(r)[8])
        items.append({
            "id": "modbook_effect_%d" % r,
            "group": "诅咒附魔",
            "label": "诅咒附魔 · %s" % when,
            "desc": "把这条诅咒附魔的触发效果改成「附加毒液」，并设置附加层数。",
            "type": "int",
            "original": cell(base[3][r]),
            "suggested": stacks,
            "cells": [
                {"path": "/data/2/%d/0" % r, "template": "modEffect_addEffect_poison",
                 "expected": cell(base[2][r])},
                {"path": "/data/3/%d/0" % r, "template": "{v}", "expected": cell(base[3][r])},
            ],
        })

    return {
        "id": "modificatorsbook",
        "name": "诅咒附魔变成附加毒液",
        "file": "array_modificatorsbook.json",
        "note": "配合毒液流派使用；原 Mod 只改这两条诅咒附魔。",
        "items": items,
    }


def main():
    sources = [
        build_voidcatalyst(),
        build_botanist(),
        build_hithandler(),
        build_roombalancing(),
        build_spellbook(),
        build_fightroomwaves(),
        build_arsenal(),
        build_localisation(),
        build_modificatorsbook(),
    ]
    total = sum(len(s["items"]) for s in sources)
    with open(OUT, "w", encoding="utf-8") as fh:
        json.dump({"sources": sources}, fh, ensure_ascii=False, indent=1)
    for s in sources:
        print("%-24s %-44s 单项 %3d" % (s["name"], s["file"], len(s["items"])))
    print("共 %d 个来源，%d 个单项，%.1f KB" % (len(sources), total, os.path.getsize(OUT) / 1024.0))
    return 0


if __name__ == "__main__":
    sys.exit(main())
