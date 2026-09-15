# Astral Ascent Mod 修改内容说明

## 使用方式（原生 version.dll 加载器）

1. 运行 `scripts\build-AstralAscentModLoader.bat` 生成 `build\AstralAscentModLoader\version.dll`，复制到游戏根目录（与 `Astral Ascent.exe` 同级）。
2. 数据补丁放在 `mods\patches\`，运行 `python scripts\apply-mods.py` 生成 `mods\overrides\`。
3. 启动游戏即生效。删除 `version.dll` 与 `mods\` 即完全还原，游戏原始文件零改动。

说明：`mods/patches` 是补丁源（随 Mod 分发），`mods/overrides` 是生成物。游戏版本更新后，重新运行一次 `apply-mods.py` 即可把补丁合并到新数据上（版本容忍）。

## 当前包含的 Mod

### 1. Astral Ascent Mod Loader v0.6.0（加载器 + 局内面板）

- 代理 `version.dll`，被游戏加载后安装文件挂钩。
- 把游戏对 `mods\overrides\` 下同名文件的只读打开重定向到覆盖文件（类 Hades ModImport）。
- **局内控制面板**：挂钩 DXGI `Present` + ImGui 绘制，`F1` 显示/隐藏，按《Mod 开发 AI 执行指南》§6 布局重做：
  - 自绘标题栏（可拖动、右上角关闭）。
  - **左侧竖排导航**（概览 / 内存扫描 / 收藏数值 / 数值调整 / 功能开关 / 关于）。
  - 顶部**状态条**：扫描结果数、收藏数、数据覆盖开关。
  - 内容一律装进**卡片**，每张卡片带灰色脚注说明边界与副作用。
  - 底部**缩放条**：0.6x ~ 2.5x 与重置（同时缩放字体与间距）。
  - **危险操作二次确认**（清空扫描结果 / 清空全部收藏），并说明不影响游戏本体与存档。
  - **内存扫描**页：Int32/Float 首次扫描 + 未变/变化/变大/变小/等于 过滤、写入全部、逐条写入与收藏。
  - **收藏数值**页：实时读取、写入、删除、清空。
  - **数值调整**页（B1/B2/B6）：直接编辑并落盘关键数值——角色初始生命/法力上限、小宝箱水晶与钥匙、关卡结算水晶上下限、抽奖水晶、羽毛出现概率、商店法术与遗物价格、碎片祭坛价格。点「写入补丁并重新生成覆盖文件」会写 `mods/patches` 并调用 `scripts/apply-mods.py` 重建 `mods/overrides`，**重开游戏后生效**（游戏的数据表只在启动时读一次）。
  - **功能开关**页：数据文件覆盖总开关；引擎调试台开关（写 `mods/loader.ini` → 加载器在游戏读取环境变量前设 `CHOWDREN_SHOW_DEBUGGER=1`）；一键打开加载器日志控制台；无限冲刺/无敌/零冷却/快速重试等待定位地址后接线。
  - **关于**页：版本、热键、日志、环境变量与目录说明。
- **中文字体**：面板启动时依次尝试 游戏目录 `fonts\` 下的 TrueType 中文字体 → 系统思源黑体/黑体/微软雅黑/宋体，找到即用。
- **异常可见化**：ImGui 全部断言改写进 `aa_ModLoader.log`（Release 下 `assert()` 会弹可关闭的 CRT 对话框，且看不到断言内容）。
- **稳定性**：Present/ResizeBuffers 双挂钩；挂钩安装用 `CreateThread` 延后 200ms（避开 DllMain 加载器锁）；设备丢失时重建渲染资源；RTV 释放后自动重建；渲染回调整体 try/catch。
- 日志：`aa_ModLoader.log`；设 `AA_MODLOADER_DEBUG=1` 会记录游戏读取的所有 `.json`（用于盘点可改数据）。

### 2. 初始属性调整（数据补丁）

- 补丁：`mods/patches/array_playerstartingvalues.json`
- 内容：初始生命上限 999、法力上限 10。

### 3. 收益调整（数据补丁）

- 补丁：`mods/patches/dictionary_globalvalues.json`
- 内容：小宝箱水晶 100；关卡结算水晶 500~600；升级奖励羽毛必定出现。

### 4. 主菜单文案示例（数据覆盖）

- 覆盖：`mods/overrides/dictionary_localisation_chinese_simplified.json`（主菜单"开始游戏"改为"模组测试启动"，用于验证覆盖机制）

### 5. 磁石战士 Mod 编辑器 v0.5.0（局外数据 Mod 编辑器）

- 位置：`src/AstralAscentModEditor/`（Tauri 应用，客户侧零安装）。直接改写游戏根目录的 Construct 数据文件，写入前自动备份、可一键还原。
- v0.5.0 起界面按 `docs/编辑器UI原型.html` 重构：原来的「功能模组 + 单项修改」两页合并为七个**数据 Mod 页面**，
  条目全部在打开时从当前游戏数据实时读取（`list_catalog`），改动按「原版值 → 新值」写入，取消即自动还原成原版。
  - **快速开关**：原 Mod 的整体功能（法术排名显示 / 快乐钥匙日食房 / 灵剑增强 / 毒液伤害），
    走语义补丁（`ui/presets/*.json`），不再整表回退。
  - **武器解锁**：66 项武器被动，开关即把解锁门槛压到 1。
  - **法术调整**：按法术名直接改**法力消耗**，改回原版值即自动还原。
  - **房间管理**：仅列常规随机房间，可改权重或一键「不再出现」（权重 0）；流程固定的 Boss / 商店等不列出。
  - **附魔编辑**：每条附魔 = 触发时机 + 触发概率 + 效果 + 效果值，弹窗编辑；卡片名按
    「品质 · 元素 · 效果」显示（如 `普通 · 火 · 附加灼烧`），并支持按**品质 / 元素 / 效果**三维下拉筛选 + 名称搜索 + 只看已修改。
  - **出门催化**：勾选即把该催化的解锁等级全部压到 1（效果数值保持原版）；「灵体伙伴」可另设出门数量。
  - **植物商人**：遗物槽位每级数值、赐福重掷次数、诅咒望远镜重掷次数。
  - **基础数值**：角色与资源的常规数值，来自 `params` 参数表。
  - 底部「应用修改」统一写入，写入前自动备份，可整体还原；界面状态存 `mods/editor_state.json`，下次启动还原。
- 说明：条目由后端 `catalog.rs` 从**原始备份**读取（没有备份才退回当前文件），保证应用修改后页面上的原版值不会漂移；
  取消勾选的编辑会通过「未选中文件回到原版」机制干净还原。详细分析见 `docs/社区Mod逐项分析.md`。

### 待实现

- 无限冲刺、快速重试（属编译进 exe 的逻辑，需用 Cheat Engine 定位后挂钩）。

## 更新记录

### 2026-09-15

- 编辑器 v0.5.0：按 `docs/编辑器UI原型.html` 重构界面，用七个数据 Mod 页面替换原来的「功能模组 + 单项修改」两页。
  - 新增 `src-tauri/src/catalog.rs`：从游戏原始数据实时提取条目（武器 66 / 法术 ~200 / 房间 / 附魔 ~170 /
    催化 24 / 毒液位置 / 植物商人升级项），并提供按文件的编辑应用 `apply_edits_for_file`。
  - 前端 `ui/pages.js` 承载七个页面的渲染与状态，`ui/app.js` 退回纯框架（目录/校验/备份/应用），
    旧的 `ui/items.json` 与整表补丁预设（`ui/presets/*`）删除，仅保留四个语义补丁预设供「快速开关」使用。
  - 附魔卡片名按「品质 · 元素 · 效果」显示，并支持品质 / 元素 / 效果三维下拉筛选、名称搜索与「只看已修改」。
  - `ui/style.css` 按原型补齐紧凑表单网格、附魔卡片、弹窗、下拉框等样式（移除旧「单项修改」样式）。
  - 修复法术编辑键名不匹配：前端传数字 id，spellbook 的键是 `spell_<id>`，原先未补前缀会导致全部法术编辑被跳过；
    新增 `spell_edit_adds_prefix` 与 `real_game_spell_edit_roundtrip` 两个测试覆盖。
  - 版本同步：`Cargo.toml` / `tauri.conf.json` / `ui/index.html` / `version.txt` 统一为 v0.5.0。

- 编辑器 v0.4.0：完成社区 Mod 逐项研究并落档（`docs/社区Mod逐项分析.md`）。
  - 修正「诅咒附魔变成附加毒液」的两处错误：原 Mod 还把触发时机对调（行 231 onHit→onLaunch、
    行 232 onLaunch→onHit），且层数应为行 231 = 1、行 232 = 10（v0.3.0 写反）。
  - 虚空催化把每行「解锁等级 + 效果数值」合并为一个档位单项，等级列与 Progression token
    同步写入，解决两处改动抢写同一 token 的问题。
  - 功能模组补丁不再由整表 diff 生成，改由语义字段汇总：消除命中表 / 房间表 / 附魔表
    「整表回退旧版」的风险（命中表 688 vs 877 行、房间表 22 vs 28 行、附魔表 10 vs 12 列）。
  - 新增 `scripts/mod_semantics.py`（研究结论代码化）、`scripts/verify-mod-semantics.py`
    （校验落点 / 期望原值 / 无整表覆盖 / 与社区 Mod 逐格一致）；`build-items.py`、
    `build-presets.py` 改为调用语义模块。
  - 前端单项页新增档位（tiers）成对输入（档 N 等级 / 数值）。

- 编辑器 v0.3.0：新增「单项修改」页。原先「功能模组」只是整份开关，现按语义研究每份社区 Mod 的
  真实实现后，把改动拆成可单独编辑数值、单独启用的条目（9 个来源），并修正了原整表补丁
  会把命中表等回退到旧版本的问题；应用时未启用条目自动还原为原版。生成脚本 `scripts/build-items.py`。

- 加载器升级 v0.6.0：新增「数值调整」页与引擎调试台接入。
  - 「数值调整」页（B1/B2/B6）直接编辑角色初始生命/法力上限、宝箱与结算水晶、羽毛概率、商店法术与遗物价格，写入 `mods/patches` 后调用 `scripts/apply-mods.py` 重建覆盖文件；面板显示的是「补丁优先、原文件兜底」的实际生效值。新增 `mods_tool`（读原始 c2array 单元格 / c2dictionary 键、写补丁、调脚本）。
  - 新增 `mods/loader.ini`：记录 `debug_console` 等开关，由 DllMain 在游戏读取环境变量之前处理 `CHOWDREN_SHOW_DEBUGGER`。
  - 「功能开关」页新增：引擎调试台开关、一键打开加载器日志控制台（`Log::EnableConsole`，日志同时输出到控制台与文件）。
- 加载器升级 v0.5.0：面板按《Mod 开发 AI 执行指南》§6 规范重做，拆分为 `panel_theme`（配色/尺寸令牌、整体缩放）、`panel_widgets`（卡片/行/按钮组件）、`panel_pages`（各页内容）、`panel`（窗口壳）。新增左侧竖排导航、自绘可拖动标题栏、顶部状态条、底部缩放条、危险操作二次确认。
- 加载器升级 v0.4.3：修复「切全屏后面板消失且再也回不来」。切全屏会触发 `ResizeBuffers`，我们释放 RTV 以保证不掉帧；但 `HookPresent` 里的重建被写在 `g_rtv` 判空条件内部，RTV 一旦释放就永远不会重建。现已把 `EnsureRenderTarget` 提到判空之前，并新增 `TeardownImGui()` 处理设备丢失后的整体重建。
- 加载器升级 v0.4.1：修复 `887A0001` 报错。根因是面板持有了后备缓冲区的 RTV 引用，导致游戏 `ResizeBuffers` 返回 `DXGI_ERROR_INVALID_CALL`（用户实测弹窗为 `D3D failed at ...platform_d3d11.cpp:116 with 887A0001`）。新增 `IDXGISwapChain` 虚表第 13 项 `ResizeBuffers` 的挂钩，在转发前释放 RTV。
- 加载器升级 v0.4.0，修复面板的两个问题：
  - **中文显示为方块**：ImGui 内置字体不含汉字，新增 `LoadPanelFont()` 自动加载中文字体（游戏目录 `fonts\*.ttf` → 系统 `NotoSansSC-VF.ttf` / `simhei.ttf` / `msyh.ttc` / `simsun.ttc`）。只挑 TrueType，因为 ImGui 默认的 stb_truetype 光栅化器不支持 CFF 轮廓，加载 `fonts\notosanssc-*.otf` 拿不到字形。
  - **弹窗报错**：Release 构建未定义 `NDEBUG`，ImGui 的 `IM_ASSERT` 仍调用 `assert()`，失败时弹出可关闭的 CRT 断言对话框。现已在 `third_party/imgui/imconfig.h` 把 `IM_ASSERT` 重定向到 `Log::Assert`，断言内容写入 `aa_ModLoader.log`，不再弹窗且可追踪。
- 稳定性加固：`Overlay::Init` 从 `std::thread` 改为 `CreateThread` 并延后 200ms 安装挂钩（避免 DllMain 持有加载器锁时初始化 D3D 死锁）；`HookPresent` 增加设备丢失检查与整体 try/catch；RTW 为空时不再绘制。
- 面板字号提升到 16px 以适应中文字形，默认窗口尺寸 600×460 → 700×520。

### 2026-09-14

- 加载器升级 v0.3.0：新增局内控制面板（DXGI Present + ImGui，F1 开关），含内存扫描器、收藏数值、数据覆盖开关。
- 加载器 v0.2.0：新增 `AA_MODLOADER_DEBUG` 开关，可记录游戏读取的全部 `.json`，据此确认游戏从磁盘加载约 70 个数据文件。
- 新增数据补丁工具 `scripts/apply-mods.py` 与 `mods/patches/`：以键值/单元格方式合并进游戏数据，生成覆盖文件，原始文件零改动、版本更新后可重跑。
- 新增两个数据 Mod：初始属性调整（生命 999/法力 10）、收益调整（水晶与羽毛）。
- 发现引擎自带调试控制台：`CHOWDREN_SHOW_DEBUGGER=1`。
- 放弃 Reloaded-II 方案（托管钩子在资源加载阶段卡死），回到原生加载器（详见 `docs/引擎与数据分析.md` 第 7 节）。
