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

### 5. 磁石战士 Mod 编辑器 v0.4.0（局外数据 Mod 编辑器）

- 位置：`src/AstralAscentModEditor/`（Tauri 应用，客户侧零安装）。直接改写游戏根目录的 Construct 数据文件，写入前自动备份、可一键还原。
- **功能模组**页：把社区分享的整份改动提取成**精准补丁**（按语义键定位，不再整表 diff），
  按独占组单选 / 独立开关勾选。v0.4.0 起不再有「整表回退旧版」的风险。
- **单项修改**页：把每份 Mod 的改动拆成「一个可单独编辑、单独启用的条目」，
  每条带原版值、作用说明与来源文件；未启用的条目会在应用时还原成原版。
  共 9 个来源、360 个单项（如 202 个法术名、48 个武器被动、62 个波次项）。
  已研究的真实改动：
  - 出门催化：24 个催化的每一档「解锁等级 + 效果数值」逐档可编辑（含灵体伙伴最高档数量 1→15/31、
    低价紫月把全部档位等级压到 1）；等级列与 Progression token 同步写入，保证一致。
  - 赐福与诅咒房：遗物槽位每级数值（八光环实为遗物槽 +1）、赐福重掷次数、诅咒望远镜重掷次数。
  - 命中与伤害增强：灵剑 / 灵剑圈标记为法术命中（Tag 加 `spell`）；毒液每次伤害 4→32。
  - 资源精简：亚力王国出现次数与世界冷却、羽毛房 / 望远镜房权重、若干房间的解锁条件与奖励（14 处）。
  - 一费火焰雨：火焰雨（spell_57）法力消耗字段。
  - 快乐钥匙日食房：战斗房波次字母序列与连段权重（62 处）。
  - 武器解锁条件全为 1：48 个武器被动的解锁门槛。
  - 法术排名显示：202 个法术名的品阶颜色标注。
  - 诅咒附魔变成附加毒液：两条诅咒附魔的触发时机 + 效果 + 层数（行 231 为 1 层、行 232 为 10 层）。
- 说明：原 Mod 大多基于较早游戏版本，直接整表比对除会混入版本漂移外，还会在数组长度
  不一致时退化成「用旧表覆盖整张表」（命中表 688 vs 877 行、房间表 22 vs 28 行、附魔表
  10 vs 12 列）。单项清单与功能补丁统一改由 `scripts/mod_semantics.py` 按语义键
  （Handler ID / ROOM ID / 催化名 / 法术 key / 复合键）生成，并由
  `scripts/verify-mod-semantics.py` 自动校验；详细分析见 `docs/社区Mod逐项分析.md`。

### 待实现

- 无限冲刺、快速重试（属编译进 exe 的逻辑，需用 Cheat Engine 定位后挂钩）。

## 更新记录

### 2026-09-15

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
