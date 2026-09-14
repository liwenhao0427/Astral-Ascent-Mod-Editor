# Astral Ascent Mod 修改内容说明

## 使用方式（Reloaded-II）

1. 下载并解压 Reloaded-II（本项目放于 `E:\project\.tools\Reloaded-II`），运行 `Reloaded-II.exe`。
2. 添加应用：指向游戏的 `Astral Ascent.exe`。
3. 运行 `pwsh -File scripts\build-AstralAscentQoL.ps1` 构建 Mod（输出到 Reloaded-II 的 `Mods\AstralAscentQoL`）。
4. 在 Reloaded-II 中启用 `Astral Ascent QoL`，然后用 Reloaded-II 启动游戏。

## 当前包含的 Mod

### 1. Astral Ascent QoL（v0.1.0，Reloaded-II Mod）

类型：游戏功能增强框架。各功能以独立模块实现，可在 Reloaded-II 设置界面开关。

已实现功能：

- **数据文件覆盖**：挂钩 `kernel32!CreateFileW`，把游戏对 `mods\overrides\` 下同名文件的只读打开重定向到覆盖文件（类 Hades ModImport）。原始游戏文件零改动。
  - 覆盖文件位置：`<游戏目录>\mods\overrides\<原文件名>`（支持子目录，按文件名匹配）。
  - 可覆盖范围：游戏**从磁盘读取**的数据文件（本地化、按键、对话、`array_botanist.json`、`data_levelmanager.json` 等）。
  - 配置项：`启用数据文件覆盖`、`记录文件覆盖日志`。

待实现功能（需先定位游戏逻辑）：

- 无限冲刺
- 快速重试
- 属性/赐福数值调整

### 2. Astral Ascent Mod Loader（v0.1.0，原生，已保留作参考）

- 最早用于验证引擎与挂钩思路的 `version.dll` 代理加载器，功能已被上面的 Reloaded-II Mod 取代，源码保留在 `src/AstralAscentModLoader` 供参考。

## 更新记录

### 2026-09-14

- 新增 Astral Ascent QoL（Reloaded-II Mod）v0.1.0：搭建标准 Mod 工程，实现数据文件覆盖功能（挂钩 CreateFileW + 配置界面）。
- 采用 Reloaded-II 1.30.3 作为 Mod 框架，替代自研 version.dll 加载器。
- 修正引擎结论：游戏引擎为 Chowdren（Construct 原生运行时），非 GameMaker。
- 首个验证：`mods/overrides/dictionary_localisation_chinese_simplified.json`（主菜单文案）。
