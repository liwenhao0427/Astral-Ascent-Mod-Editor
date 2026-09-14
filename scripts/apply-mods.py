#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""把 mods/patches 下的补丁合并到游戏数据文件，输出到 mods/overrides。

配合 AstralAscentModLoader（version.dll）：加载器会把游戏对 mods/overrides
下同名文件的读取重定向过去，从而在不修改游戏原始文件的前提下生效。

补丁格式（放在 mods/patches/<原文件名>）：
  - 含 "cells": [[row, col, value], ...]  -> 修改 Construct c2array 的 data[row][col]。
  - 否则把其余键当作键值覆盖，写入 c2dictionary 的 data 下同名键。
  - 以 "__" 开头的键（如 __comment）忽略。

游戏更新后重新运行本脚本即可把补丁重新合并到新数据上。
"""

import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
GAME_DIR = os.path.dirname(HERE)
PATCH_DIR = os.path.join(GAME_DIR, "mods", "patches")
OUT_DIR = os.path.join(GAME_DIR, "mods", "overrides")


def load_json(path):
    with open(path, "r", encoding="utf-8-sig") as f:
        return json.load(f)


def dump_json(path, obj):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w", encoding="utf-8") as f:
        json.dump(obj, f, ensure_ascii=False, indent=4)
        f.write("\n")


def apply_patch(name):
    src = os.path.join(GAME_DIR, name)
    patch_path = os.path.join(PATCH_DIR, name)
    if not os.path.isfile(src):
        print(f"  [跳过] 游戏数据不存在: {name}")
        return False

    patch = load_json(patch_path)
    data = load_json(src)

    if "cells" in patch:
        cells = patch["cells"]
        for cell in cells:
            row, col, value = cell[0], cell[1], cell[2]
            data["data"][row][col] = [value]
        print(f"  [应用] {name}  {len(cells)} 个单元格")
    else:
        applied = 0
        for key, value in patch.items():
            if key.startswith("__"):
                continue
            data["data"][key] = value
            applied += 1
        print(f"  [应用] {name}  {applied} 个键")

    dump_json(os.path.join(OUT_DIR, name), data)
    return True


def main():
    if not os.path.isdir(PATCH_DIR):
        print(f"没有补丁目录: {PATCH_DIR}")
        return 0

    patches = sorted(f for f in os.listdir(PATCH_DIR) if f.lower().endswith(".json"))
    if not patches:
        print("没有补丁文件。")
        return 0

    print(f"游戏目录: {GAME_DIR}")
    print(f"输出目录: {OUT_DIR}")
    ok = 0
    for name in patches:
        try:
            if apply_patch(name):
                ok += 1
        except Exception as exc:  # noqa: BLE001
            print(f"  [失败] {name}: {exc}")
    print(f"完成，成功 {ok} / {len(patches)}。")
    return 0


if __name__ == "__main__":
    sys.exit(main())
