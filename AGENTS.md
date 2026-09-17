## 基本规则

- 始终使用中文回答；新增注释、运行日志、配置描述、文档和提交说明默认使用中文。
- PowerShell 读取文件时必须显式使用 UTF-8 编码，例如 `Get-Content -Encoding utf8`，避免脚本末尾中文字符串被按本地编码解成乱码。
- 不直接修改反编译源码或游戏本体程序集；`Decompiled/` 只作为阅读和定位 Hook 点的参考。
- 新增或修改 Mod 代码统一放在 `src/`，辅助脚本放在 `scripts/`，说明文档放在仓库根目录或 `docs/`。
- `.tools/`、`Decompiled/`、游戏本体、BepInEx 安装目录、构建产物、日志和缓存都不得提交。
- 每次修改后检查 `git status --short --ignored`，确认只跟踪本次相关代码、脚本和文档。
- 反编译工具路径在 E:\project\.tools 目录下，如果没有找到有效的反编译相关工具，请让我立刻去下载补充

## 版本与提交

- 每个 Mod 内部的代码按模块拆分到多个 `.cs` 文件（同一工程下的不同文件名），按等语义划分，禁止全部写在一个文件。
- 每个 `.cs` 文件原则上控制在 500 行以内；特殊情况下最多不超过 1000 行，且需要在该文件头部写明拆分原因。
- 每个 Mod 维护自己的版本号，版本文件放在对应 Mod 工程目录内，例如 `src/<ModName>/version.txt`。
- 版本格式使用 `主版本.次版本.补丁版本`，每格最多到 9，补丁超过 9 进位到次版本，次版本超过 9 进位到主版本，例如 `0.1.8 -> 0.1.9 -> 0.2.0`、`0.9.9 -> 1.0.0`。
- 小修小改递增补丁版本；新增功能或兼容性变化递增次版本；大规模重构或存档/配置不兼容变化递增主版本。
- 编辑器版本号散落在 5 个位置（`src/AstralAscentModEditor/version.txt`、`src-tauri/Cargo.toml`、
  `src-tauri/tauri.conf.json`、`ui/index.html` 的导航角标与「关于」段落），外加
  `share/Mod修改内容说明.md` 的标题。**禁止手工改**，统一用 `scripts/editor_version.py` 同步：
  `python scripts/editor_version.py bump [patch|minor|major]` 递增并同步、
  `set 1.5.0` 指定版本、`sync` 以 `version.txt` 为准覆盖其余位置。
- 每次修改运行时插件后，同步更新插件常量、版本文件和必要文档。
- 每次新增、修改或移除 Mod 功能时，必须同步手动维护 `share/Mod修改内容说明.md`：
  - 在“当前包含的 Mod”中更新完整功能说明。
  - 在“更新记录”中追加或补充当日日期条目，说明本次新增、调整、修复或移除的功能。
  - 该文件位于 `share/` 层级并加入 Git 跟踪，不由分享包脚本自动生成。
- 修改完成后提交 Git commit；提交信息使用中文，简短说明本次变化。
- Mod 编译完成后必须同步复制到游戏对应目录下；编辑器的产物名必须带版本号，见下节「构建」。

## 项目概况（Astral Ascent）

- 游戏：Astral Ascent（Steam AppID 1280930），本目录为版本 2.6.4 的 Steam 版运行目录（含 Goldberg Steam 模拟器）。
- 引擎：**Chowdren（MP2 Games）v1375** —— Scirra Construct 2/3 的原生 C++ 运行时。游戏逻辑全部编译进 `Astral Ascent.exe`，没有脚本字节码可反编译；GameMaker / Unity / Unreal / Godot 的工具链均不适用。
- 资源：`Assets.dat`（约 1.6GB）是 Chowdren 的打包资源（偏移+长度索引 + 原始纹理/音频块）。根目录大量 `*.json` 是 Construct 的 `{"c2array":...}` / `{"c2dictionary":...}` 格式。
- 数据加载：exe 仅按字面文件名读取约 20 个根目录 JSON（本地化、按键、对话、`array_botanist.json` 等），其余为调试导出、改磁盘文件无效；数值/逻辑改动需运行时补丁。
- 游戏自带 Mod 系统：`mods.txt` + `overrides` + Steam 创意工坊，目前仅支持贴图替换（官方 Modding Tool）。
- Mod 路线：**只保留局外 Mod 编辑器** `src/AstralAscentModEditor`（Tauri/Rust + 静态前端），直接读写游戏根目录的 Construct 数据文件；写入前自动备份到 `mods/backup/`、可一键还原。
- 已移除的能力：`src/AstralAscentModLoader`（version.dll 代理 + MinHook + DXGI/ImGui 局内面板）连同 `third_party/imgui`、`scripts/build-AstralAscentModLoader.bat`、`scripts/apply-mods.py`、`mods/patches`、`mods/overrides` 一并删除，避免 `mods/overrides` 遮蔽编辑器对根目录文件的修改；游戏内不再有任何自绘面板。
- 本机工具链：VS2022 Community（MSVC x64，`cl.exe`）、Rust/Cargo（`%USERPROFILE%\.cargo\bin`）、Python 3.10、Ghidra、x64dbg、Cheat Engine、Procmon/ProcExp。
- 构建：统一走构建脚本，**不要直接手敲 `cargo build`**（脚本会做前端资源自检、版本同步与产物发布）。
  - `bash scripts/build-editor-retry.sh`（Git Bash，推荐）或 `scripts\build-editor.bat`（cmd）。
    默认沿用当前版本号构建；加 `bump` / `bump-minor` / `bump-major` 参数则先递增版本再构建。
  - 两个脚本都只负责调 cargo，版本同步与产物发布统一由 `scripts/editor_version.py` 实现，
    保证两条入口行为一致（`.bat` 里不出现中文，避免 cmd 代码页乱码）。
  - 产物：`src/AstralAscentModEditor/src-tauri/target/release/astral-ascent-mod-editor.exe`
    → 发布为游戏根目录的 `磁石战士Mod编辑器V<主.次.补丁>.exe`（已含打包进二进制的前端）。
  - 旧版本的 `磁石战士Mod编辑器V*.exe` 与历史遗留的 `AstralAscentModEditor.exe` 由人工清理，
    脚本只提示、不自动删除。
- 社区 Mod 素材：`【星界战士】MOD/` 是社区整理版原始文件（只读参考，不入库），由 `scripts/mod_semantics.py` 按语义键提取，`scripts/build-presets.py` 生成编辑器的「快速开关 / 社区预设」补丁。
- 反编译：优先用 Ghidra 输出可读、可分模块的形式，避免单文件大段线性反汇编。
- 详细分析见 `docs/引擎与数据分析.md`。


## 提交

- 每次修改完代码都进行一次提交，提交 commit 标题自定，内容需要包含详细的信息，至少包含： 对应这次修改的用户提出的需求、支持进行这次提交的反编译源码证据位置、每个文件为什么要进行这样的修改;PowerShell 不支持 heredoc 语法，需要用文件形式提交创建.tmp_commit_msg.txt再提交
- 反编译完成后，必须先对反编译的代码进行一次分析，对项目结构、约束、项目约定等做出说明，写入/docs/反编译代码索引文档.md，包含项目文件索引，并对每个重要文件中包含哪些方法，用于实现什么模块等进行详细的说明，后续读取反编译代码了解更多信息后，及时更新这个文档,对于每个模块的详细说明单独写入同级其他文档，且在索引中做好说明
- 如果目前还没看过历史的提交内容，先阅读一遍提交标题以对项目有一个大体了解，按需了解提交正文内容

