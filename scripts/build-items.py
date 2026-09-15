# -*- coding: utf-8 -*-
"""生成「单项修改」清单 ui/items.json。

改动语义全部来自 mod_semantics.py（研究结论的代码化），本脚本只做序列化：
去掉仅构建期使用的 presets，并核对每个来源都至少有一个可编辑单项。

产出结构：
  { "sources": [ { id, name, file, note,
                   items: [ { id, group, label, desc, type,
                              original, suggested,
                              cells: [ { path, template, expected } ] } ] } ] }

type: int / float / text / levels（数字数组）/ tiers（扁平数组：等级0,数值0,等级1,…）
"""
import os
import sys
import json

import mod_semantics as sem

sys.stdout.reconfigure(encoding="utf-8")

OUT = r"E:\project\Astral.Ascent.Build.25134351\src\AstralAscentModEditor\ui\items.json"


def strip(item):
    return {
        "id": item["id"],
        "group": item["group"],
        "label": item["label"],
        "desc": item["desc"],
        "type": item["type"],
        "original": item["original"],
        "suggested": item["suggested"],
        "cells": item["cells"],
    }


def main():
    sources = sem.build_sources()
    payload = {"sources": [
        {
            "id": s["id"],
            "name": s["name"],
            "file": s["file"],
            "note": s["note"],
            "items": [strip(it) for it in s["items"]],
        }
        for s in sources
    ]}

    total = 0
    for s in sources:
        n = len(s["items"])
        total += n
        if n == 0:
            print("  [空来源] " + s["id"])
        print("%-24s %-46s 单项 %3d" % (s["name"], s["file"], n))

    with open(OUT, "w", encoding="utf-8") as fh:
        json.dump(payload, fh, ensure_ascii=False, indent=1)
    print("共 %d 个来源，%d 个单项，%.1f KB"
          % (len(sources), total, os.path.getsize(OUT) / 1024.0))
    return 0


if __name__ == "__main__":
    sys.exit(main())
