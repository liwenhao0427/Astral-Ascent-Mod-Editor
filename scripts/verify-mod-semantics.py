# -*- coding: utf-8 -*-
"""校验语义提取结果，防止「整表回退旧版」和错误的期望原值再次出现。

检查项：
1. items.json 里每个 cell 的 JSON Pointer 在当前游戏数据中可达，且现值 == expected。
2. 每个功能补丁的每条改动同样可达且现值 == expected，且新值 != 期望值（不做空写入）。
3. 没有任何一条改动把整张 c2array/c2dictionary 的 data 整体替换（旧版回退的根因）。
4. 每个（字段, 功能）组合写出的值，与该功能对应的社区 Mod 文件里的值逐格一致。
"""
import os
import sys
import json

import mod_semantics as sem

sys.stdout.reconfigure(encoding="utf-8")

ITEMS = os.path.join(sem.GAME, "src", "AstralAscentModEditor", "ui", "items.json")
PRESETS = os.path.join(sem.GAME, "src", "AstralAscentModEditor", "ui", "presets")

FEATURE_MOD = {
    "voidcatalyst_echo16": sem.F_VOID_ECHO16,
    "voidcatalyst_echo_all": sem.F_VOID_ECHO_ALL,
    "voidcatalyst_cheap": sem.F_VOID_CHEAP,
    "botanist_halo8": sem.F_BOTANIST_HALO8,
    "botanist_halo8_refresh": sem.F_BOTANIST_HALO8_REFRESH,
    "botanist_curse_refresh": sem.F_BOTANIST_CURSE,
    "botanist_blessing_refresh": sem.F_BOTANIST_BLESS,
    "hithandler_sword_no_circle": sem.F_HIT_SWORD_NO_CIRCLE,
    "hithandler_sword_with_circle": sem.F_HIT_SWORD_CIRCLE,
    "hithandler_venom8x": sem.F_HIT_VENOM,
    "roombalancing_less_resources": sem.F_ROOM,
    "spellbook_cheap_flame_rain": sem.F_SPELL,
    "fightroom_happy_key": sem.F_WAVE,
    "arsenal_unlock1": sem.F_ARSENAL,
    "localisation_spell_rank": sem.F_LOCA,
    "modificatorsbook_curse_venom": sem.F_MODBOOK,
}

ERRORS = []


def fail(msg):
    ERRORS.append(msg)


def unescape(token):
    return token.replace("~1", "/").replace("~0", "~")


def get_pointer(root, pointer):
    cur = root
    for raw in pointer.split("/")[1:]:
        token = unescape(raw)
        if isinstance(cur, dict):
            if token not in cur:
                return None
            cur = cur[token]
        elif isinstance(cur, list):
            try:
                cur = cur[int(token)]
            except (ValueError, IndexError):
                return None
        else:
            return None
    return cur


def load(path):
    with open(path, "rb") as fh:
        return json.load(fh)


def check_cells(tag, target, changes, base_cache, allow_noop=False):
    root = base_cache.get(target)
    if root is None:
        root = load(os.path.join(sem.GAME, target))
        base_cache[target] = root
    for path, new, expected in changes:
        cur = get_pointer(root, path)
        if cur is None:
            fail("%s：路径不可达 %s" % (tag, path))
            continue
        if cur != expected:
            fail("%s：期望原值不符 %s（数据=%r 期望=%r）" % (tag, path, cur, expected))
        if isinstance(new, (list, dict)):
            fail("%s：疑似整表覆盖 %s -> %r" % (tag, path, new))
        if new == expected and not allow_noop:
            fail("%s：空写入 %s" % (tag, path))


def cells_to_changes(cells, value):
    return [[c["path"], sem.resolve(c["template"], value), c["expected"]] for c in cells]


# ── 社区 Mod 行对齐（旧版行数/行序与现版不同，需按键重新映射）──────
HIT_FEATURES = {"hithandler_sword_no_circle", "hithandler_sword_with_circle",
                "hithandler_venom8x"}


def composite_keymap(data):
    out = {}
    for r in range(1, len(data[0])):
        out[(str(sem.cell(data[0][r])), str(sem.cell(data[1][r])),
             str(sem.cell(data[3][r])))] = r
    return out


def key_row_map(base_root, mod_root, keymap_fn):
    b, m = keymap_fn(base_root["data"]), keymap_fn(mod_root["data"])
    return {row: m.get(key) for key, row in b.items()}


def row_map_for(fid, base_root, mod_root):
    if fid in HIT_FEATURES or fid == "roombalancing_less_resources":
        return key_row_map(base_root, mod_root, lambda d: sem.keymap(d, 0))
    if fid == "arsenal_unlock1":
        return key_row_map(base_root, mod_root, composite_keymap)
    return {}  # 行对齐，直接用原路径


def remap_row(path, rmap):
    if not rmap:
        return path
    parts = path.split("/")
    if len(parts) == 5 and parts[1] == "data" and parts[4] == "0":
        try:
            row = int(parts[3])
        except ValueError:
            return path
        target = rmap.get(row)
        if target is None:
            return None
        parts[3] = str(target)
        return "/".join(parts)
    return path


def main():
    # 1 + 2 + 3：单项与功能补丁的落点
    items = load(ITEMS)
    base_cache = {}
    cell_total = 0
    for src in items["sources"]:
        for it in src["items"]:
            for c in it["cells"]:
                cell_total += 1
            check_cells("单项 " + it["id"], src["file"],
                        cells_to_changes(it["cells"], it["suggested"]), base_cache,
                        allow_noop=True)

    presets = sem.build_presets()
    for fid in sem.FEATURES:
        p = presets.get(fid)
        if not p:
            fail("功能补丁缺失：%s" % fid)
            continue
        check_cells("补丁 " + fid, p["target"], p["changes"], base_cache)
        on_disk = os.path.join(PRESETS, fid + ".json")
        if not os.path.isfile(on_disk):
            fail("补丁文件缺失：%s.json（先运行 build-presets.py）" % fid)
        elif load(on_disk)["changes"] != [list(c) for c in p["changes"]]:
            fail("补丁文件与语义提取不一致：%s.json" % fid)

    # 4：每个（字段, 功能）写出的值，应与该功能对应社区 Mod 文件逐格一致
    sources = sem.build_sources()
    base_cache, mod_cache = {}, {}
    for src in sources:
        base_root = None
        for it in src["items"]:
            for fid, value in it["presets"].items():
                rel = FEATURE_MOD.get(fid)
                if rel is None:
                    fail("未登记 Mod 来源的功能：%s" % fid)
                    continue
                if rel not in mod_cache:
                    mod_cache[rel] = load(os.path.join(sem.BASE, rel))
                mod_root = mod_cache[rel]
                if fid not in base_cache:
                    base_cache[fid] = load(os.path.join(sem.GAME, src["file"]))
                rmap = row_map_for(fid, base_cache[fid], mod_root)
                for c in it["cells"]:
                    mod_path = remap_row(c["path"], rmap)
                    if mod_path is None:
                        fail("Mod 行映射缺失 %s/%s/%s：%s" % (src["id"], it["id"], fid, c["path"]))
                        continue
                    want = get_pointer(mod_root, mod_path)
                    got = sem.resolve(c["template"], value)
                    if want != got:
                        fail("Mod 对照不符 %s/%s/%s：Mod=%r 提取=%r"
                             % (src["id"], it["id"], fid, want, got))

    if ERRORS:
        print("校验失败，共 %d 处：" % len(ERRORS))
        for e in ERRORS[:80]:
            print("  - " + e)
        if len(ERRORS) > 80:
            print("  … 其余 %d 处省略" % (len(ERRORS) - 80))
        return 1

    print("校验通过：%d 来源 / %d 单项 / %d 落点；%d 个功能补丁。"
          % (len(items["sources"]), sum(len(s["items"]) for s in items["sources"]),
             cell_total, len(sem.FEATURES)))
    return 0


if __name__ == "__main__":
    sys.exit(main())
