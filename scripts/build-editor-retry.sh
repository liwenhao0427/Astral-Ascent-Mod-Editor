#!/usr/bin/env bash
# Astral Ascent Mod Editor 稳健构建脚本（Git Bash）
#
# 用途：一键完成「release 构建 + 复制到游戏根目录」，并在遇到本机常见的
#       文件占用类报错时自动清理被锁住的 cargo 指纹目录 / 半成品产物后重试。
#
# 为什么要重试：本机（Windows 11 + Defender 实时防护）在 cargo 高频新建文件时
#       会瞬时锁定目标文件，表现为下面两类报错，且往往是随机 crate：
#         - failed to write `target\release\.fingerprint\<crate>-<hash>\invoked.timestamp`
#           Caused by: 拒绝访问。 (os error 5)
#         - LINK : fatal error LNK1104: 无法打开文件 "...\deps\<crate>-<hash>.dll"
#       这类报错不是代码问题，删掉对应的指纹目录 / 半成品产物后重试即可通过。
#       若连续多次仍然失败，通常是真有别的进程占用（编辑器正在运行、杀软全盘扫描），
#       此时重启电脑最干脆。
#
# 为什么不用 vcvars64.bat：它会 shell out 到 reg.exe，可能被安全策略拦截；
#       这里直接显式设置 MSVC / Windows SDK 的 bin + INCLUDE + LIB。
# 注意：Git Bash 的 PATH 里 /usr/bin/link.exe（coreutils）会遮蔽 MSVC 的 link.exe，
#       所以必须把 MSVC 的 bin 目录放在 PATH 最前面（本脚本已处理）。
#
# 用法：
#   bash scripts/build-editor-retry.sh            # 构建并复制到游戏根目录
#   bash scripts/build-editor-retry.sh check      # 只做 cargo check --release
#   bash scripts/build-editor-retry.sh test       # 只跑 cargo test --release

set -u

MODE="${1:-build}"

# ── 工具链路径（版本升级后需要同步这里）─────────────────────────
VCROOT_WIN='C:\Program Files\Microsoft Visual Studio\2022\Community\VC\Tools\MSVC\14.44.35207'
SDKROOT_WIN='C:\Program Files (x86)\Windows Kits\10'
SDKVER='10.0.26100.0'
VCROOT="/c/Program Files/Microsoft Visual Studio/2022/Community/VC/Tools/MSVC/14.44.35207"
SDKROOT="/c/Program Files (x86)/Windows Kits/10"

CARGO="C:/Users/temp/.cargo/bin/cargo.exe"
PROJDIR="E:/project/Astral.Ascent.Build.25134351/src/AstralAscentModEditor/src-tauri"
GAMEDIR="E:/project/Astral.Ascent.Build.25134351"
TARGET="$PROJDIR/target/release"
MAX_ATTEMPTS=12

export PATH="$VCROOT/bin/HostX64/x64:$SDKROOT/bin/$SDKVER/x64:$PATH"
export INCLUDE="${VCROOT_WIN}\\include;${SDKROOT_WIN}\\Include\\${SDKVER}\\ucrt;${SDKROOT_WIN}\\Include\\${SDKVER}\\um;${SDKROOT_WIN}\\Include\\${SDKVER}\\shared;${SDKROOT_WIN}\\Include\\${SDKVER}\\winrt;${SDKROOT_WIN}\\Include\\${SDKVER}\\cppwinrt"
export LIB="${VCROOT_WIN}\\lib\\x64;${SDKROOT_WIN}\\Lib\\${SDKVER}\\ucrt\\x64;${SDKROOT_WIN}\\Lib\\${SDKVER}\\um\\x64"

cd "$PROJDIR" || exit 1

# ── 前端资源自检 ────────────────────────────────────────────────
# ui/ 是压缩后嵌进二进制的，少一个 <script> 标签不会报错，只会让对应页面
# 静默空白（曾经因为漏写 chance.js 的标签白跑一轮），所以构建前先对一遍。
UI_DIR="$PROJDIR/../ui"
check_ui_refs() {
  local html="$UI_DIR/index.html" js base bad=0

  if [ ! -f "$html" ]; then
    echo "[build-editor] ✗ 找不到 $html"
    return 1
  fi

  for js in "$UI_DIR"/*.js; do
    base=$(basename "$js")
    if ! grep -q "src=\"$base\"" "$html"; then
      echo "[build-editor] ✗ index.html 没有引用 $base（该页会静默空白）"
      bad=1
    fi
  done

  while read -r base; do
    [ -z "$base" ] && continue
    if [ ! -f "$UI_DIR/$base" ]; then
      echo "[build-editor] ✗ index.html 引用了不存在的 $base"
      bad=1
    fi
  done < <(grep -oE 'src="[^"]+\.js"' "$html" | sed 's/src="//; s/"$//')

  return $bad
}

if ! check_ui_refs; then
  echo "[build-editor] 前端资源自检失败，已中止构建（修好 ui/index.html 的 <script> 引用后重试）"
  exit 1
fi
echo "[build-editor] 前端资源自检通过"

# check / test 模式不需要重试，直接跑
if [ "$MODE" = "check" ] || [ "$MODE" = "test" ]; then
  echo "[build-editor] cargo $MODE --release"
  "$CARGO" "$MODE" --release
  exit $?
fi

build_once() {
  "$CARGO" build --release -j 4 2>&1
}

# 从报错文本里定位被占用的路径并清理，返回 0 表示清理成功
cleanup_from_error() {
  local out="$1" rel

  # 情况一：cargo 指纹目录被占用
  rel=$(printf '%s\n' "$out" \
    | grep -oE 'target\\release\\\.fingerprint\\[^\\]+' | head -1 \
    | sed 's#target\\release\\\.fingerprint\\##')
  if [ -n "$rel" ]; then
    echo "[build-editor] 清理被占用的指纹目录: $rel"
    rm -rf "$TARGET/.fingerprint/$rel"
    return 0
  fi

  # 情况二：link.exe 写不出产物（dll / exe / rlib）
  rel=$(printf '%s\n' "$out" \
    | grep -oE 'target\\release\\deps\\[^\\]+\.(dll|exe|rlib)' | head -1 \
    | sed 's#target\\release\\deps\\##')
  if [ -n "$rel" ]; then
    echo "[build-editor] 清理被占用的产物: $rel"
    rm -f "$TARGET/deps/$rel" "$TARGET/deps/$rel.exp" \
          "$TARGET/deps/$rel.lib" "$TARGET/deps/$rel.pdb"
    return 0
  fi

  # 情况三：其它被占用的输出文件（绝对路径形式）
  rel=$(printf '%s\n' "$out" \
    | grep -oE '无法打开文件“[^”]+”' | head -1 \
    | sed 's/无法打开文件“//; s/”$//')
  if [ -n "$rel" ]; then
    echo "[build-editor] 清理被占用的文件: $rel"
    rm -f "$rel"
    return 0
  fi

  return 1
}

for attempt in $(seq 1 "$MAX_ATTEMPTS"); do
  echo "[build-editor] 第 $attempt 次尝试：cargo build --release"
  out=$(build_once)
  code=$?

  if [ $code -eq 0 ]; then
    echo "$out" | tail -5
    echo "[build-editor] 构建成功"
    break
  fi

  echo "$out" | tail -15

  if [ "$attempt" -eq "$MAX_ATTEMPTS" ]; then
    echo "[build-editor] 已重试 $MAX_ATTEMPTS 次仍失败，请检查是否有进程占用或重启电脑"
    exit 1
  fi

  if ! cleanup_from_error "$out"; then
    echo "[build-editor] 未能从报错定位到被占用文件，等待 3 秒后重试"
    sleep 3
  fi
done

# 复制到游戏根目录（AGENTS.md 要求编译完成后必须同步）
cp -f "$TARGET/astral-ascent-mod-editor.exe" "$GAMEDIR/AstralAscentModEditor.exe" \
  && echo "[build-editor] 已复制到 $GAMEDIR/AstralAscentModEditor.exe"
