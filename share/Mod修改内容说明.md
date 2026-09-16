# Astral Ascent Mod 修改内容说明

## 使用方式（局外 Mod 编辑器）

1. 运行游戏根目录的 `AstralAscentModEditor.exe`（Tauri 应用，客户侧零安装）。
2. 游戏根目录**优先自动识别编辑器自身所在目录**，识别结果写入配置文件持久化，下次启动无需重选；
   底部另有「启动游戏」「打开存档目录」两个快捷按钮。
3. 在左侧各页调整要改的内容；切到「设置」页可看到类似 `git diff` 的改动预览（条目、来源、原值 → 新值）。
4. 点底部「应用修改」写入游戏根目录的数据文件；「应用修改并启动」会在写入后直接启动游戏。
   若本次改动与磁盘现状完全一致，会跳过保存与备份，只提示「无需保存」。
5. 每次应用前自动备份到 `mods/backup/`，可用「还原全部」一键回到原始版本。改动重开游戏后生效。

说明：本工具是唯一的修改途径，直接改写游戏根目录的 Construct 数据文件，不再需要游戏内注入。原先的 `version.dll` 加载器、`mods/patches`、`mods/overrides` 已全部移除（`mods/overrides` 会遮蔽对根目录文件的修改）。

## 当前包含的 Mod

### 1. 已移除：Astral Ascent Mod Loader（version.dll 加载器 + 局内 ImGui 面板）

- 原实现：`version.dll` 代理 + MinHook + DXGI `Present` 挂钩 + ImGui 局内面板（`F1`），并把 `mods/overrides/` 同名文件重定向给游戏读取。
- 移除原因：编辑器改为直接写游戏根目录后，`mods/overrides` 会遮蔽编辑器的修改；游戏内面板也不再需要。
- 已删除：`src/AstralAscentModLoader`、`third_party/imgui`、`scripts/build-AstralAscentModLoader.bat`、`scripts/apply-mods.py`、`mods/patches`、`mods/overrides`、游戏根目录的 `version.dll`。
- 保留的日志开关能力：若日后仍需引擎调试台，可在启动游戏前设置环境变量 `CHOWDREN_SHOW_DEBUGGER=1`（编辑器不再代设）。

### 2. 磁石战士 Mod 编辑器 v0.7.3（局外数据 Mod 编辑器）

- 位置：`src/AstralAscentModEditor/`（Tauri 应用，客户侧零安装）。直接改写游戏根目录的 Construct 数据文件，写入前自动备份、可一键还原。
- v0.5.0 起界面按 `docs/编辑器UI原型.html` 重构：原来的「功能模组 + 单项修改」两页合并为七个**数据 Mod 页面**，
  条目全部在打开时从当前游戏数据实时读取（`list_catalog`），改动按「原版值 → 新值」写入，取消即自动还原成原版。
  - **快速开关**：社区 Mod 的整体功能（法术排名显示 / 快乐钥匙日食房 / 灵剑增强 / 8 倍毒液伤害），
    走语义补丁（`ui/presets/*.json`），不再整表回退。
  - **武器解锁**：66 项武器被动，开关即把解锁门槛压到 1。
  - **法术调整**：按法术名直接改**法力消耗**，改回原版值即自动还原；支持**勾选后批量改价**（全选 / 反选 / 清空 / 一键恢复原版）。
  - **房间管理**：仅列常规随机房间，可改权重或一键「不再出现」（权重 0）；流程固定的 Boss / 商店等不列出。
  - **附魔编辑**：每条附魔 = 触发时机 + 触发概率 + 效果 + 效果值，弹窗编辑；卡片名按
    「品质 · 元素 · 效果」显示（如 `普通 · 火 · 附加灼烧`），并支持按**品质 / 元素 / 效果**三维下拉筛选 + 名称搜索 + 只看已修改；
    支持**勾选后批量编辑**（全选 / 反选 / 清空），批量弹窗里只写入勾选的字段（触发时机 / 条件 / 效果 / 数值），未勾选的字段保持原样。
  - **出门催化**：勾选即把该催化的解锁等级全部压到 1（效果数值保持原版）；「灵体伙伴」可另设出门数量。
  - **植物商人**：遗物槽位每级数值、赐福重掷次数、诅咒望远镜重掷次数。
  - **社区 Mod 预设**：各页顶部收录 `【星界战士】MOD/` 里整理好的整份社区 Mod（武器解锁全 1、一费火焰雨、
    资源精简、诅咒附魔变附加毒液、出门 16 / 全回声、低价紫月、八光环与赐福 / 诅咒无限刷新），勾选即套用；
     每条标注与手动修改项的冲突，**重叠时以预设值为准**；多个预设继续按应用顺序以后应用者为准。
  - **基础数值**：角色与资源的常规数值，来自 `params` 参数表。
  - 底部「应用修改」写入并弹出结果说明；「应用修改并启动」写入后直接启动游戏。写入前自动备份，可整体还原；
    界面状态存 `mods/editor_state.json`，下次启动还原。
  - **文件差异查看**：设置页的「数据文件状态」每行提供「查看差异」按钮，点击后在弹窗中以统一文本 diff 显示该文件从初始化原版到最终当前版本的具体 JSON 文本差别，
    使用 `similar` 库生成 `@@`、`+`、`-` 行，不再把当前磁盘状态当作差异左侧，也不再在设置页显示汇总差异块。
  - **跳过无变化的保存**：应用前先比对计划内容与磁盘现状，完全一致时不备份、不写盘，直接提示「无需保存」。
  - **游戏目录持久化**：`%APPDATA%\AstralAscentModEditor\config.json` 记录游戏目录与上次浏览路径，
    启动时按「编辑器自身目录 → 上一级 → 上两级 → 当前工作目录 → 配置记录 → Steam → Epic → 常见盘符」顺序探测。
- 说明：条目由后端 `catalog.rs` 从**原始备份**读取（没有备份才退回当前文件），保证应用修改后页面上的原版值不会漂移；
  取消勾选的编辑会通过「未选中文件回到原版」机制干净还原。详细分析见 `docs/社区Mod逐项分析.md`。


### 待实现

- 无限冲刺、快速重试（属编译进 exe 的逻辑，需用 Cheat Engine 定位后挂钩）。

## 更新记录

### 2026-09-16

- 编辑器 v0.7.3：修正差异语义并改为具体文本级 diff。
  - 差异左侧固定使用 `mods/backup/initial/<文件>` 的初始化原版，右侧使用当前界面选项合成的最终 JSON。
  - 引入 Rust `similar` 通用库生成统一文本 diff，弹窗显示具体 JSON 行级增删及 `@@` 区块，不再比较“当前磁盘值 → 本次写入值”。

- 编辑器 v0.7.2：按界面反馈调整差异查看入口。
  - 移除设置页顶部独立的「改动预览（diff）」汇总卡片。
  - 在「数据文件状态」每个文件行增加「查看差异」按钮，点击后弹窗展示该文件的具体差异、来源和预设覆盖信息。

- 编辑器 v0.7.1：修正上一版实现细节并补齐数据安全边界。
  - **目录优先级**：启动时始终先探测编辑器可执行文件所在目录，再使用上级目录、工作目录和持久化配置目录，避免旧配置遮蔽当前编辑器所在的游戏目录。
  - **预览只读**：设置页刷新 diff 不再创建 `mods/backup/initial/` 文件；只有真正应用时才补齐原始副本。
  - **完整备份**：参数页与七个数据 Mod 页涉及的文件统一纳入基准、初始备份和应用前备份，保证新增页面也能完整还原。
  - **diff 语义**：差异左侧改为当前磁盘值，右侧为本次最终目标值；目标与磁盘完全一致的条目不再显示为待写入。
  - **预设加载**：等待所有预设加载完成后才构建页面，避免首次打开时预览或应用遗漏社区 Mod 补丁。
  - **文案同步**：界面所有冲突提示统一说明为 Mod 预设优先。

- 编辑器 v0.7.0：按需求补齐目录/配置持久化、批量操作、改动预览与快捷按钮，并修正预设与手动修改的优先级。
  - **识别顺序与配置持久化**：新增 `src-tauri/src/config.rs`，`detect_game_dir()` 优先取**编辑器可执行文件所在目录**
    （及上一级 / 上两级），再依次回退当前工作目录、配置记录目录、Steam 候选、Epic 候选、常见盘符；
    找到的目录写入 `%APPDATA%\AstralAscentModEditor\config.json`，下次启动直接复用，无需重选。
  - **冲突以 Mod 预设优先**：新增 `src-tauri/src/plan.rs` 统一计算本次改动。同一指针上先写手动编辑、再写预设补丁，
    后写覆盖先写，因此预设值最终生效，与旧行为（手动值优先）相反；结果里统计被预设覆盖的条目数并在弹窗中说明。
  - **法术 / 附魔批量操作**：法术页与附魔页每行/每卡片新增勾选框，配「全选 / 反选 / 清空」与批量栏；
    法术支持批量设定法力消耗与批量恢复原版，附魔批量弹窗按字段勾选后统一写入（未勾选的字段不动）。
  - **改动预览（类 git diff）**：新增后端命令 `preview_changes`，由 `plan.rs::to_report` 生成逐文件、逐条目的
    差异报告；设置页新增预览卡片，标注条目名、来源（手动编辑 / 社区预设 / 基础数值）、原值 → 新值，
    以及文件是否被预设覆盖、是否真的有变化。
  - **无变化时跳过保存**：`apply_all` 改为先建计划再比对磁盘现状，所有文件都无变化时直接返回
    `no_change: true`，不建备份、不轮转、不写盘，前端提示「无需保存」。
  - **快捷按钮**：底部新增「启动游戏」与「打开存档目录」（后端 `open_save_dir` / `save_dir_path`，
    存档目录按 Unity 默认路径 `%USERPROFILE%\AppData\LocalLow\Hibernian Workshop\Astral Ascent` 及 Steam `userdata` 探测）。
  - **代码拆分**：`catalog.rs` 因超出 1000 行上限（1115 行），把编辑应用部分拆到新的 `catalog_edit.rs`（545 行，
    含对应的测试），共享辅助函数改为 `pub(crate)`；两个文件均加头部说明（`collect_edit_pointers` 与 `apply_*` 必须成对维护）。
  - **构建脚本**：新增 `scripts/build-editor.bat`（纯 ASCII，避免 Git Bash 写 UTF-8 导致 cmd 解析乱码），
    先载入 `vcvars64.bat` 并把 MSVC 的 `bin\HostX64\x64`、SDK 的 `x64` 目录前置到 `PATH`，
    避免 Git 自带的 Unix `link.exe` 抢先导致链接失败。
  - 版本同步：`version.txt` / `ui/index.html` 统一为 v0.7.0。

### 2026-09-15

- 编辑器 v0.6.0：修复「应用修改」点了没反应，并补上启动与预设能力。
  - **修复应用无反应**：`ui/app.js` 里 `const resetFiles = resetFiles();` 的局部变量遮蔽了同名函数，
    触发 `ReferenceError`（TDZ）且发生在 `try` 之外，异常被静默吞掉；已改名并加全局 `error`/`unhandledrejection` 兜底。
  - **结果弹窗**：应用修改 / 建立基准 / 启动游戏的结果改为弹窗明确提示（成功、跳过项、警告、失败原因）。
  - **应用修改并启动**：新增按钮与后端命令 `launch_game`，写入后直接启动 `Astral Ascent.exe`。
  - **自动定位游戏目录**：`detect_game_dir` 支持当前目录、上一级 / 上两级、`HKCU\Software\Valve\Steam` 的 SteamPath 与
    `libraryfolders.vdf` 的其它库、Epic 启动器清单的 `InstallLocation`、以及常见盘符的默认安装路径。
  - **移除游戏内面板**：按用户决定彻底移除 `version.dll` 加载器（`src/AstralAscentModLoader`、`third_party/imgui`、
    构建脚本 `build-AstralAscentModLoader.bat`、`apply-mods.py`、`mods/patches`、`mods/overrides` 与游戏根目录 `version.dll`），
    避免 `mods/overrides` 遮蔽编辑器对根目录文件的修改；编辑器成为唯一修改途径。
  - **社区 Mod 预设**：把 `【星界战士】MOD/` 的整份社区 Mod 按语义落点重新收录（`scripts/build-presets.py` 重新生成 16 个补丁），
    放在对应页面顶部的「社区 Mod 预设」卡片里，勾选即套用，并逐条标注与手动修改项的冲突（重叠时手动值优先）。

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
