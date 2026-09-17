#!/usr/bin/env python
# -*- coding: utf-8 -*-
"""编辑器版本号唯一真相源与同步器。

为什么单独做成脚本：编辑器版本号散落在 5 个位置（version.txt / Cargo.toml /
tauri.conf.json / ui/index.html 两处）外加分享说明文档的标题，手工同步极易漏改；
而构建脚本又同时有 .sh 和 .bat 两个入口，把逻辑写进任一入口都会造成两边行为不一致。
因此这里用 Python 实现一份，两个构建脚本都只调用它。

用法：
    python scripts/editor_version.py show
        打印当前版本号（从 version.txt 读取）。

    python scripts/editor_version.py bump [patch|minor|major]
        按项目约定递增版本号并同步到全部位置，默认 patch。
        进位规则（AGENTS.md）：每格最多到 9，超过则进位
        0.1.9 -> 0.2.0、0.9.9 -> 1.0.0。

    python scripts/editor_version.py set 1.5.0
        直接把版本号设为指定值并同步。

    python scripts/editor_version.py sync
        以 version.txt 为准，把其余位置覆盖成同一个版本号。

    python scripts/editor_version.py publish [--src <exe>] [--dest <dir>]
        把构建产物复制为「磁石战士Mod编辑器V<版本>.exe」。
        默认 src = src-tauri/target/release/astral-ascent-mod-editor.exe，
        默认 dest = 仓库根目录（即游戏根目录）。
        由脚本负责复制是为了避免 .bat 里出现中文文件名（cmd 代码页会乱码）。

退出码：0 成功；非 0 表示校验失败或目标位置没匹配到（此时不会留下半改状态）。
"""

from __future__ import annotations

import argparse
import re
import shutil
import sys
from pathlib import Path

# Windows 控制台默认可能是 GBK，强制 UTF-8 输出，否则中文提示会乱码。
try:
    sys.stdout.reconfigure(encoding="utf-8")
    sys.stderr.reconfigure(encoding="utf-8")
except Exception:  # 极老的解释器或已被重定向包装过，忽略即可
    pass

REPO = Path(__file__).resolve().parent.parent
EDITOR = REPO / "src" / "AstralAscentModEditor"
VERSION_FILE = EDITOR / "version.txt"
CARGO_TOML = EDITOR / "src-tauri" / "Cargo.toml"
TAURI_CONF = EDITOR / "src-tauri" / "tauri.conf.json"
INDEX_HTML = EDITOR / "ui" / "index.html"
SHARE_DOC = REPO / "share" / "Mod修改内容说明.md"

BUILD_EXE = EDITOR / "src-tauri" / "target" / "release" / "astral-ascent-mod-editor.exe"

# 产物文件名前缀：与 tauri.conf.json 的窗口标题、index.html 的品牌名保持一致。
ARTIFACT_PREFIX = "磁石战士Mod编辑器V"

SEMVER_RE = re.compile(r"^\d+\.\d+\.\d+$")


# ── 读取 ────────────────────────────────────────────────────────────────


def read_version() -> str:
    """从 version.txt 读取版本号，并校验格式。"""
    if not VERSION_FILE.is_file():
        die(f"找不到版本文件：{VERSION_FILE}")
    raw = VERSION_FILE.read_text(encoding="utf-8").strip()
    if not SEMVER_RE.match(raw):
        die(f"version.txt 内容不是「主.次.补丁」格式：{raw!r}")
    return raw


def die(msg: str) -> None:
    print(f"[editor-version] ✗ {msg}", file=sys.stderr)
    raise SystemExit(1)


# ── 版本号运算 ──────────────────────────────────────────────────────────


def parse(v: str) -> tuple[int, int, int]:
    if not SEMVER_RE.match(v):
        die(f"版本号格式非法：{v!r}（应为 主.次.补丁，例如 1.2.1）")
    major, minor, patch = (int(x) for x in v.split("."))
    return major, minor, patch


def bump(v: str, part: str) -> str:
    """按项目约定递增：每格最多到 9，满 9 进位。"""
    major, minor, patch = parse(v)

    if part == "patch":
        if patch < 9:
            patch += 1
        else:  # 补丁满 9 -> 进位到次版本
            patch = 0
            if minor < 9:
                minor += 1
            else:  # 次版本也满 9 -> 进位到主版本
                minor = 0
                major += 1
    elif part == "minor":
        patch = 0
        if minor < 9:
            minor += 1
        else:
            minor = 0
            major += 1
    elif part == "major":
        major, minor, patch = major + 1, 0, 0
    else:
        die(f"未知的递增部位：{part}")

    return f"{major}.{minor}.{patch}"


# ── 同步 ────────────────────────────────────────────────────────────────


def read_text(path: Path) -> str:
    """按 UTF-8 读取。"""
    return path.read_bytes().decode("utf-8")


def write_text(path: Path, text: str, changed: list[str]) -> None:
    """按 UTF-8 写回。

    刻意用 bytes 写入而不是 write_text：write_text 会把换行统一成平台默认值，
    一旦哪个文件被外部编辑器改成了 CRLF，就会产生整文件级的伪 diff。
    """
    data = text.encode("utf-8")
    rel = path.relative_to(REPO)
    if path.read_bytes() == data:
        changed.append(f"{rel}（已是最新）")
        return
    path.write_bytes(data)
    changed.append(str(rel))


def patch_text(text: str, pattern: str, repl: str, label: str, count: int = 1) -> str:
    """按正则替换，替换不到就报错。

    宁可报错也不要静默跳过：漏改一处就会出现「界面显示旧版本、exe 是新版本」的
    错位，排查起来很费劲。
    """
    new, n = re.subn(pattern, repl, text, count=count)
    if n != count:
        die(f"{label} 未匹配到版本号（期望 {count} 处，实际 {n} 处），请检查该文件格式")
    return new


def sync(version: str) -> list[str]:
    """把 version 写到全部位置，返回已更新的文件清单。"""
    parse(version)  # 先校验格式，避免把非法值写进文件
    changed: list[str] = []

    # ① 真相源
    write_text(VERSION_FILE, version + "\n", changed)

    # ② Cargo.toml：只改 [package] 段下的 version（文件里第一条 version =）
    write_text(
        CARGO_TOML,
        patch_text(
            read_text(CARGO_TOML),
            r'(?m)^version\s*=\s*"[^"]*"',
            f'version = "{version}"',
            "Cargo.toml",
        ),
        changed,
    )

    # ③ tauri.conf.json
    write_text(
        TAURI_CONF,
        patch_text(
            read_text(TAURI_CONF),
            r'"version"\s*:\s*"[^"]*"',
            f'"version": "{version}"',
            "tauri.conf.json",
        ),
        changed,
    )

    # ④ ui/index.html：导航角标 + 「关于」段落各一处
    html = read_text(INDEX_HTML)
    html = patch_text(
        html, r'(class="nav-note">)v[^<]*(<)', rf"\g<1>v{version}\g<2>", "index.html 导航角标"
    )
    html = patch_text(
        html, r"(编辑器版本\s*)v\d+\.\d+\.\d+", rf"\g<1>v{version}", "index.html 关于段落"
    )
    write_text(INDEX_HTML, html, changed)

    # ⑤ 分享说明文档的标题版本号（更新记录里的历史条目不动）
    #    正则要求真的是三段数字，避免误伤正文里「磁石战士Mod编辑器V<版本>.exe」这类占位写法。
    write_text(
        SHARE_DOC,
        patch_text(
            read_text(SHARE_DOC),
            r"(磁石战士\s*Mod\s*编辑器\s*)v\d+\.\d+\.\d+",
            rf"\g<1>v{version}",
            "share/Mod修改内容说明.md 标题",
        ),
        changed,
    )

    return changed


# ── 发布产物 ────────────────────────────────────────────────────────────


def artifact_name(version: str) -> str:
    return f"{ARTIFACT_PREFIX}{version}.exe"


def publish(src: Path, dest_dir: Path, version: str) -> Path:
    if not src.is_file():
        die(f"找不到构建产物：{src}（请先执行 cargo build --release）")
    dest_dir.mkdir(parents=True, exist_ok=True)
    out = dest_dir / artifact_name(version)
    shutil.copyfile(src, out)
    return out


def warn_stale(dest_dir: Path) -> None:
    """提示根目录里遗留的旧产物（只提示，不自动删除）。"""
    stale = [dest_dir / "AstralAscentModEditor.exe"]
    stale += [
        p
        for p in dest_dir.glob(f"{ARTIFACT_PREFIX}*.exe")
        if p.name != artifact_name(read_version())
    ]
    for p in stale:
        if p.is_file():
            print(f"[editor-version] 提示：{p.name} 是历史产物，可手动删除以避免混淆")


# ── 入口 ────────────────────────────────────────────────────────────────


def main() -> int:
    ap = argparse.ArgumentParser(description="编辑器版本号同步与产物发布")
    sub = ap.add_subparsers(dest="cmd", required=True)

    sub.add_parser("show", help="打印当前版本号")
    sub.add_parser("sync", help="以 version.txt 为准同步其余位置")

    p_bump = sub.add_parser("bump", help="递增版本号并同步")
    p_bump.add_argument("part", nargs="?", default="patch", choices=["patch", "minor", "major"])

    p_set = sub.add_parser("set", help="指定版本号并同步")
    p_set.add_argument("version")

    p_pub = sub.add_parser("publish", help="把构建产物复制为版本化文件名")
    p_pub.add_argument("--src", default=str(BUILD_EXE))
    p_pub.add_argument("--dest", default=str(REPO))

    args = ap.parse_args()

    if args.cmd == "show":
        print(read_version())
        return 0

    if args.cmd == "sync":
        version = read_version()
        for line in sync(version):
            print(f"[editor-version] 同步 {line}")
        print(f"[editor-version] 当前版本 {version}")
        return 0

    if args.cmd == "bump":
        old = read_version()
        version = bump(old, args.part)
        for line in sync(version):
            print(f"[editor-version] 同步 {line}")
        print(f"[editor-version] 版本递增（{args.part}）：{old} -> {version}")
        return 0

    if args.cmd == "set":
        version = args.version
        old = read_version()
        for line in sync(version):
            print(f"[editor-version] 同步 {line}")
        print(f"[editor-version] 版本设为 {version}（原 {old}）")
        return 0

    if args.cmd == "publish":
        version = read_version()
        out = publish(Path(args.src), Path(args.dest), version)
        print(f"[editor-version] 已发布 {out}")
        warn_stale(Path(args.dest))
        return 0

    die(f"未知子命令：{args.cmd}")
    return 1


if __name__ == "__main__":
    raise SystemExit(main())
