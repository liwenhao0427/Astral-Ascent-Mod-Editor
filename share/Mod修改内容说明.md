# Astral Ascent Mod 修改内容说明

## 使用方式（原生 version.dll 加载器）

1. 运行 `scripts\build-AstralAscentModLoader.bat` 生成 `build\AstralAscentModLoader\version.dll`，复制到游戏根目录（与 `Astral Ascent.exe` 同级）。
2. 数据补丁放在 `mods\patches\`，运行 `python scripts\apply-mods.py` 生成 `mods\overrides\`。
3. 启动游戏即生效。删除 `version.dll` 与 `mods\` 即完全还原，游戏原始文件零改动。

说明：`mods/patches` 是补丁源（随 Mod 分发），`mods/overrides` 是生成物。游戏版本更新后，重新运行一次 `apply-mods.py` 即可把补丁合并到新数据上（版本容忍）。

## 当前包含的 Mod

### 1. Astral Ascent Mod Loader v0.3.0（加载器 + 局内面板）

- 代理 `version.dll`，被游戏加载后安装文件挂钩。
- 把游戏对 `mods\overrides\` 下同名文件的只读打开重定向到覆盖文件（类 Hades ModImport）。
- **局内控制面板**：挂钩 DXGI `Present` + ImGui 绘制，`F1` 显示/隐藏。
  - **扫描**页：内存数值搜索（Int32/Float），首次扫描 + 未变/变化/变大/变小/等于 过滤，可写入、可收藏。用来找玩家属性、冲刺计数等运行时数值。
  - **数值**页：收藏地址的实时显示与修改。
  - **功能**页：数据文件覆盖开关（可运行时关闭）。
  - **关于**页：版本与热键。
- 日志：`aa_ModLoader.log`；设 `AA_MODLOADER_DEBUG=1` 会记录游戏读取的所有 `.json`（用于盘点可改数据）。

### 2. 初始属性调整（数据补丁）

- 补丁：`mods/patches/array_playerstartingvalues.json`
- 内容：初始生命上限 999、法力上限 10。

### 3. 收益调整（数据补丁）

- 补丁：`mods/patches/dictionary_globalvalues.json`
- 内容：小宝箱水晶 100；关卡结算水晶 500~600；升级奖励羽毛必定出现。

### 4. 主菜单文案示例（数据覆盖）

- 覆盖：`mods/overrides/dictionary_localisation_chinese_simplified.json`（主菜单"开始游戏"改为"模组测试启动"，用于验证覆盖机制）

### 待实现

- 无限冲刺、快速重试（属编译进 exe 的逻辑，需用 Cheat Engine 定位后挂钩）。

## 更新记录

### 2026-09-14

- 加载器升级 v0.3.0：新增局内控制面板（DXGI Present + ImGui，F1 开关），含内存扫描器、收藏数值、数据覆盖开关。
- 加载器 v0.2.0：新增 `AA_MODLOADER_DEBUG` 开关，可记录游戏读取的全部 `.json`，据此确认游戏从磁盘加载约 70 个数据文件。
- 新增数据补丁工具 `scripts/apply-mods.py` 与 `mods/patches/`：以键值/单元格方式合并进游戏数据，生成覆盖文件，原始文件零改动、版本更新后可重跑。
- 新增两个数据 Mod：初始属性调整（生命 999/法力 10）、收益调整（水晶与羽毛）。
- 发现引擎自带调试控制台：`CHOWDREN_SHOW_DEBUGGER=1`。
- 放弃 Reloaded-II 方案（托管钩子在资源加载阶段卡死），回到原生加载器（详见 `docs/引擎与数据分析.md` 第 7 节）。
