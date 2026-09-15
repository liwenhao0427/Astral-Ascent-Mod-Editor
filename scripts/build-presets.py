# -*- coding: utf-8 -*-
"""生成「功能模组」补丁 ui/presets/<id>.json。

补丁不再由整表 diff 生成（社区 Mod 多基于旧版，整表 diff 会把命中表/房间表等
整体回退到旧版本），而是从 mod_semantics.py 的语义字段汇总：每个功能 id 只包含
它在语义上真正要改的格子，每条改动带「期望原值」用于应用前校验。

产出格式：{ "id", "target", "changes": [[JSON Pointer, 新值, 期望原值], ...] }
"""
import os
import sys
import json

import mod_semantics as sem

sys.stdout.reconfigure(encoding="utf-8")

OUT = r"E:\project\Astral.Ascent.Build.25134351\src\AstralAscentModEditor\ui\presets"


def main():
    os.makedirs(OUT, exist_ok=True)
    presets = sem.build_presets()

    summary = []
    for fid in sem.FEATURES:
        payload = presets.get(fid)
        if payload is None or not payload["changes"]:
            print("  [缺失] " + fid)
            continue
        path = os.path.join(OUT, fid + ".json")
        with open(path, "w", encoding="utf-8") as fh:
            json.dump(payload, fh, ensure_ascii=False, indent=1)
        size = os.path.getsize(path)
        print("%-32s %-46s %3d 处 %6.1f KB"
              % (fid, payload["target"], len(payload["changes"]), size / 1024.0))
        summary.append({"id": fid, "target": payload["target"],
                        "changes": len(payload["changes"])})

    with open(os.path.join(OUT, "_summary.json"), "w", encoding="utf-8") as fh:
        json.dump(summary, fh, ensure_ascii=False, indent=1)
    print("共 %d 个补丁" % len(summary))
    return 0


if __name__ == "__main__":
    sys.exit(main())
