# Astral Ascent Mod 修改内容说明

## 当前包含的 Mod

### 1. Astral Ascent Mod Loader（v0.1.0）

- 类型：运行框架（非功能 mod），作为后续所有 Mod 的宿主。
- 原理：代理游戏目录下的 `version.dll`，被游戏加载后安装文件挂钩。
- 功能：
  - 记录运行日志到游戏目录 `aa_ModLoader.log`。
  - 扫描 `mods\overrides\`，把游戏对同名数据文件的只读打开重定向到覆盖文件（ModImport 思路）。
  - 原始游戏文件零改动，删除 `version.dll` 与 `mods\` 即完全卸载。
- 覆盖文件位置：`<游戏目录>\mods\overrides\<原文件名>`（按文件名匹配，可放子目录）。

### 安装方法

1. 运行 `scripts\build-AstralAscentModLoader.bat` 生成 `build\AstralAscentModLoader\version.dll`。
2. 把 `version.dll` 复制到游戏根目录（与 `Astral Ascent.exe` 同级）。
3. 需要覆盖的数据文件放入 `mods\overrides\`。

## 更新记录

### 2026-09-14

- 新增 Astral Ascent Mod Loader v0.1.0：version.dll 代理 + MinHook 文件挂钩 + `mods\overrides\` 数据覆盖。
- 确认引擎为 Chowdren（Construct 原生运行时），排除 GameMaker 工具链。
- 首个验证覆盖：`mods/overrides/dictionary_localisation_chinese_simplified.json`（主菜单文案）。
