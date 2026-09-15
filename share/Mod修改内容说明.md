# Astral Ascent Mod 修改内容说明

## 使用方式（原生 version.dll 加载器）

1. 运行 `scripts\build-AstralAscentModLoader.bat` 生成 `build\AstralAscentModLoader\version.dll`，复制到游戏根目录（与 `Astral Ascent.exe` 同级）。
2. 数据补丁放在 `mods\patches\`，运行 `python scripts\apply-mods.py` 生成 `mods\overrides\`。
3. 启动游戏即生效。删除 `version.dll` 与 `mods\` 即完全还原，游戏原始文件零改动。

说明：`mods/patches` 是补丁源（随 Mod 分发），`mods/overrides` 是生成物。游戏版本更新后，重新运行一次 `apply-mods.py` 即可把补丁合并到新数据上（版本容忍）。

## 当前包含的 Mod

### 1. Astral Ascent Mod Loader v0.4.3（加载器 + 局内面板）

- 代理 `version.dll`，被游戏加载后安装文件挂钩。
- 把游戏对 `mods\overrides\` 下同名文件的只读打开重定向到覆盖文件（类 Hades ModImport）。
- **局内控制面板**：挂钩 DXGI `Present` + ImGui 绘制，`F1` 显示/隐藏。
  - **扫描**页：内存数值搜索（Int32/Float），首次扫描 + 未变/变化/变大/变小/等于 过滤，可写入、可收藏。用来找玩家属性、冲刺计数等运行时数值。
  - **数值**页：收藏地址的实时显示与修改。
  - **功能**页：数据文件覆盖开关（可运行时关闭）。
  - **关于**页：版本与热键。
- **中文字体**：面板启动时依次尝试 游戏目录 `fonts\` 下的 TrueType 中文字体 → 系统思源黑体/黑体/微软雅黑/宋体，找到即用。之前的中文方块问题源于 ImGui 内置字体不含汉字。
- **异常可见化**：ImGui 全部断言改写进 `aa_ModLoader.log`（Release 下 `assert()` 会弹可关闭的 CRT 对话框，且看不到断言内容）。
- **稳定性加固**：Present 挂钩安装改到 `CreateThread` 并延后 200ms（避开 DllMain 加载器锁）；设备丢失（切分辨率/独占全屏）时跳过绘制；渲染回调整体 try/catch。
- **修复 `887A0001`（DXGI_ERROR_INVALID_CALL）**：新增 `IDXGISwapChain::ResizeBuffers` 挂钩，在游戏调整缓冲区前释放面板持有的后备缓冲区 RTV。此前只要面板持有该引用，游戏切换分辨率/全屏调用 `ResizeBuffers` 就会失败并弹出 Chowdren 自己的错误框
  `D3D failed at ...Chowdren\extra\desktop\src\platform_d3d11.cpp:116 with 887A0001`。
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

### 2026-09-15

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
