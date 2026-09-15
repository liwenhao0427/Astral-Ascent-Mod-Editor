# -*- coding: utf-8 -*-
"""生成最终补丁：每条改动带「期望原值」用于应用前校验，并过滤旧版本残留的删除项。"""
import os
import json
import re
import sys

BASE = r"E:\project\Astral.Ascent.Build.25134351\【星界战士】MOD"
GAME = r"E:\project\Astral.Ascent.Build.25134351"
OUT = r"E:\project\Astral.Ascent.Build.25134351\src\AstralAscentModEditor\ui\presets"

# 补丁 id -> (MOD 目录下的相对路径, 只保留这些路径前缀的可选列表)
SPEC = {
    "roombalancing_less_resources": ("array_roombalancing无羽毛无鲸鱼无望远镜无限亚力，对资源管理有一定要求，不可无脑入亚力房.json", None),
    "voidcatalyst_echo16": ("array_voidcatalyst.json出门16回声，请备份好存档跟原文件", None),
    "voidcatalyst_echo_all": ("array_voidcatalyst.json出门全回声，请小心烧电脑", None),
    "voidcatalyst_cheap": ("array_voidcatalyst.json新档快速成型，低价紫月催化", None),
    "spellbook_cheap_flame_rain": ("一费火焰雨dictionary_spellbook.json", ["/data/spell_57"]),
    "botanist_halo8": ("八光环array_botanist.json", None),
    "botanist_halo8_refresh": ("八光环赐福池诅咒房无限刷新array_botanist.json", None),
    "botanist_curse_refresh": ("诅咒房无限刷新array_botanist.json", None),
    "botanist_blessing_refresh": ("赐福无限刷新array_botanist.json", None),
    "fightroom_happy_key": ("快乐钥匙日食房（萌新勿入）array_fightroomwaves.json", None),
    "arsenal_unlock1": ("武器解锁条件全为1array_arsenal.json", None),
    "localisation_spell_rank": ("法术排名显示2.6版本dictionary_localisation_chinese_simplified.json", ["/data/skill_name_"]),
    "hithandler_sword_no_circle": ("灵剑增强，能触发法术命中（不包括灵剑圈）array_hithandler.json", None),
    "hithandler_sword_with_circle": ("灵剑增强，触发法术命中(包括灵剑圈)array_hithandler.json", None),
    "hithandler_venom8x": (os.path.join("毒液增强", "8倍毒液伤害array_hithandler.json"), None),
    "modificatorsbook_curse_venom": (os.path.join("毒液增强", "诅咒附魔变成附加毒液array_modificatorsbook.json"), None),
}


def canon(name):
    m = re.search(r"((?:array|dictionary|preset|data|bestiary)_[a-z0-9_]+)", name)
    return (m.group(1) + ".json") if m else None


def load(path):
    with open(path, "rb") as fh:
        return json.load(fh)


def escape(token):
    return str(token).replace("~", "~0").replace("/", "~1")


def collect(a, b, path, out):
    """a=mod 值（新），b=原值（旧）。长度不一致的容器整体替换。"""
    if type(a) != type(b):
        out.append([path, a, b])
        return
    if isinstance(a, dict):
        for key in sorted(set(a) | set(b)):
            collect(a.get(key), b.get(key), path + "/" + escape(key), out)
        return
    if isinstance(a, list):
        if len(a) != len(b):
            out.append([path, a, b])
            return
        for i, (x, y) in enumerate(zip(a, b)):
            collect(x, y, path + "/" + str(i), out)
        return
    if a != b:
        out.append([path, a, b])


def main():
    os.makedirs(OUT, exist_ok=True)
    summary = []
    for pid, (rel, keep_prefixes) in SPEC.items():
        src = os.path.join(BASE, rel)
        if not os.path.isfile(src):
            print("  [缺失] " + rel)
            continue
        target = canon(os.path.basename(rel))
        game_path = os.path.join(GAME, target)
        if not os.path.isfile(game_path):
            print("  [无原文件] " + rel)
            continue

        raw = []
        collect(load(src), load(game_path), "", raw)

        # 过滤：丢弃「把原值删掉」的改动（旧版本残留），以及不需要的路径。
        changes = []
        dropped_null = 0
        dropped_path = 0
        for path, new, old in raw:
            if new is None and old is not None:
                dropped_null += 1
                continue
            if keep_prefixes and not any(path.startswith(p) for p in keep_prefixes):
                dropped_path += 1
                continue
            changes.append([path, new, old])

        payload = {"id": pid, "target": target, "changes": changes}
        with open(os.path.join(OUT, pid + ".json"), "w", encoding="utf-8") as fh:
            json.dump(payload, fh, ensure_ascii=False, indent=1)

        size = os.path.getsize(os.path.join(OUT, pid + ".json"))
        print("%-32s %-46s 保留 %3d 条（丢弃删除 %d / 无关 %d） %6.1f KB"
              % (pid, target, len(changes), dropped_null, dropped_path, size / 1024.0))
        summary.append({"id": pid, "target": target, "changes": len(changes)})

    with open(os.path.join(OUT, "_summary.json"), "w", encoding="utf-8") as fh:
        json.dump(summary, fh, ensure_ascii=False, indent=1)
    print("共 %d 个补丁" % len(summary))
    return 0


if __name__ == "__main__":
    sys.exit(main())
