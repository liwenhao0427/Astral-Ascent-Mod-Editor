// 磁石战士 Mod 编辑器 —— 核心逻辑（纯静态，通过 Tauri 命令访问后端）。
// 数据 Mod 的七个页面在 pages.js 中实现，通过 window.EDITOR 交互。
(function () {
  "use strict";

  const invoke = window.__TAURI__.core.invoke;
  const dialog = window.__TAURI__.dialog;

  const state = {
    gameDir: "",
    report: null,        // 基础数值 + 文件状态
    edits: {},           // 参数 id -> 数值
    groupEnabled: {},    // 参数分组 -> 是否启用
    backups: [],
    savedPageState: null, // mods/editor_state.json 里的页面状态
    hydrated: false,      // 是否已经把页面状态恢复过一次
    config: null,         // 编辑器配置（%APPDATA%\AstralAscentModEditor\config.json）
    diff: null,           // 最近一次改动预览（git diff 风格）
    saveDir: "",          // 游戏存档目录
  };
  let activeFileDiff = null;
  const DIFF_CONTEXT = 3;

  // 数据 Mod 页面能触碰的文件（与后端 catalog::MANAGED_FILES 一致）。
  const CATALOG_FILES = [
    "array_arsenal.json",
    "array_botanist.json",
    "array_fightroomwaves.json",
    "array_hithandler.json",
    "array_modificatorsbook.json",
    "array_roombalancing.json",
    "array_voidcatalyst.json",
    "dictionary_localisation_chinese_simplified.json",
    "dictionary_spellbook.json",
  ];

  // 页面钩子，pages.js 会覆写。
  const pages = {
    patches: () => [],
    edits: () => ({}),
    editTargets: () => [],
    dirtyCount: () => 0,
    hydrate: () => {},
    persist: () => {},
    setCatalog: () => {},
    exportState: () => ({}),
    /** 初始配置页由 config.js 接管渲染。 */
    renderConfig: () => {},
  };

  // 需要在切换导航时单独挂载的页面（初始配置 / 法术调整 / 植物商人 / 光环池 / 其他）。
  const PAGES = {};
  pages.registerPage = (name, page) => {
    PAGES[name] = page;
  };

  const $ = (id) => document.getElementById(id);

  function setStatus(text, kind) {
    const el = $("status");
    el.textContent = text;
    el.className = "status" + (kind ? " " + kind : "");
  }

  function setBadge(text, kind) {
    const el = $("verifyBadge");
    el.textContent = text;
    el.className = "badge" + (kind ? " " + kind : "");
  }

  let toastTimer = null;
  /** 浮层提示。`ms` 可加长显示时间 —— 较长的风险说明（如「法力填 0 会加载不出来」）需要更多阅读时间。 */
  function toast(text, kind, ms) {
    const el = $("toast");
    el.textContent = text;
    el.className = "toast show" + (kind ? " " + kind : "");
    clearTimeout(toastTimer);
    toastTimer = setTimeout(() => (el.className = "toast"), ms || 3600);
  }

  // 结果弹窗：应用/启动这类关键操作必须给出明确反馈（成功或失败都可见）。
  function showResult(title, lines, kind) {
    const mask = $("resultMask");
    if (!mask) {
      toast([title].concat(lines || []).join(" "), kind);
      return;
    }
    $("resultTitle").textContent = title;
    $("resultTitle").className = "result-title" + (kind ? " " + kind : "");
    $("resultBody").innerHTML = (lines || []).map((t) => `<p>${escapeHtml(String(t))}</p>`).join("");
    mask.classList.add("show");
  }

  function escapeHtml(text) {
    return text
      .replace(/&/g, "&amp;")
      .replace(/</g, "&lt;")
      .replace(/>/g, "&gt;")
      .replace(/\n/g, "<br />");
  }

  const fmtTime = (s) => (s ? new Date(s * 1000).toLocaleString() : "-");
  const num = (t) => (Number.isFinite(Number(t)) ? Number(t) : null);
  const same = (a, b) =>
    a !== null && a !== undefined && b !== null && b !== undefined && Math.abs(a - b) < 1e-6;

  // ── 导航 ───────────────────────────────────────────────
  document.querySelectorAll(".nav-item").forEach((item) => {
    item.addEventListener("click", () => {
      document.querySelectorAll(".nav-item").forEach((n) => n.classList.remove("active"));
      document.querySelectorAll(".view").forEach((v) => v.classList.remove("active"));
      item.classList.add("active");
      $("view-" + item.dataset.view).classList.add("active");
      if (item.dataset.view === "backup") loadBackups();
      // 模块页面按需挂载（首次进入才读数据）。
      const page = PAGES[item.dataset.view];
      if (page && page.mount) {
        Promise.resolve(page.mount()).catch((err) => {
          console.error(err);
          toast("页面加载失败：" + err, "bad");
        });
      }
    });
  });

  // ── 游戏目录与校验 ─────────────────────────────────────
  // 需求 2：选过的目录写进配置，下次启动直接复用，不用再选。
  async function pickDirectory() {
    const opts = { directory: true, multiple: false, title: "选择游戏根目录" };
    if (state.config?.last_dir_hint) opts.defaultPath = state.config.last_dir_hint;
    const picked = await dialog.open(opts);
    if (typeof picked === "string") {
      $("gamePath").value = picked;
      await saveConfig(picked);
      await verify();
    }
  }

  /** 把游戏目录写进编辑器配置（%APPDATA%\AstralAscentModEditor\config.json）。 */
  async function saveConfig(gameDir) {
    try {
      state.config = await invoke("save_config", { gameDir, lastDirHint: gameDir });
      renderConfigInfo();
    } catch (err) {
      console.error("写入配置失败", err);
    }
  }

  function renderConfigInfo() {
    const el = $("configInfo");
    if (!el) return;
    if (!state.config) {
      el.textContent = "配置读取中…";
      return;
    }
    el.textContent = state.config.game_dir
      ? `已记住游戏目录：${state.config.game_dir}`
      : "尚未记住游戏目录（选择一次后会自动记住）";
  }

  /**
   * 需求 1：优先尝试编辑器自身所在目录。
   * 顺序由后端 `detect_game_dir` 决定：编辑器目录 → 上级目录 → 工作目录
   * → 配置记录的目录 → Steam / Epic / 常见路径。
   */
  async function detect() {
    // 注意：boot() 期间模块清单还没加载完，这里只在已经就绪时刷新。
    try {
      const found = await invoke("detect_game_dir");
      if (found) {
        $("gamePath").value = found;
        // 自动探测到的目录也记下来，下次启动省一次扫描。
        if (state.config?.game_dir !== found) await saveConfig(found);
        await verify();
        return;
      }
    } catch (err) {
      console.error(err);
    }
    setBadge("请选择游戏目录", "warn");
    setStatus("请选择游戏根目录后校验");
  }

  async function verify() {
    const dir = $("gamePath").value.trim();
    if (!dir) {
      setBadge("请选择游戏目录", "warn");
      return;
    }
    state.gameDir = dir;
    setStatus("正在校验数据文件…");
    try {
      const report = await invoke("verify", { gameDir: dir });
      state.report = report;
      for (const p of report.params) {
        if (!(p.id in state.edits)) state.edits[p.id] = p.current;
        if (!(p.group in state.groupEnabled)) state.groupEnabled[p.group] = true;
      }
      renderFiles();
      renderBadge(report);
      $("baselineInfo").textContent = report.has_baseline
        ? "已初始化；重新计算会以当前数据重建基准"
        : "尚未初始化，点右侧按钮建立基准并备份";

      // 页面状态只恢复一次（之后以界面为准，应用修改时再落盘）。
      if (!state.hydrated) {
        try {
          state.savedPageState = await invoke("load_editor_state", { gameDir: dir });
        } catch (err) {
          console.error(err);
        }
        state.hydrated = true;
        pages.hydrate(state.savedPageState);
        if (window.MSTATE) window.MSTATE.hydrate(state.savedPageState);
      }

      // 数据 Mod 页面的实时条目。
      try {
        const catalog = await invoke("list_catalog", { gameDir: dir });
        await pages.setCatalog(catalog);
      } catch (err) {
        console.error(err);
        toast("数据条目加载失败：" + err, "bad");
      }

      // 模块清单（初始配置 / 法术调整 / 植物商人 / 光环池 / 概率 / 其他都要用）。
      try {
        if (window.MSTATE) await window.MSTATE.loadInfos();
        // 恢复出来的模块编辑要立刻读齐数据：否则「待应用改动」计数、
        // 「未选中文件回原版」的判断、以及应用时的载荷都会漏掉它们。
        if (window.MSTATE) await window.MSTATE.ensureEditedModulesLoaded();
      } catch (err) {
        console.error(err);
        toast("模块清单加载失败：" + err, "bad");
      }

      // 初始配置页现在才渲染：它要同时用基础数值与模块清单。
      try {
        await pages.renderConfig(state.report);
      } catch (err) {
        console.error(err);
        toast("初始配置渲染失败：" + err, "bad");
      }
      for (const name of Object.keys(PAGES)) {
        const page = PAGES[name];
        if (name === "config" || !page.refresh) continue;
        try {
          page.refresh();
        } catch (err) {
          console.error(err);
        }
      }

      setStatus(report.message, report.ok ? "ok" : "");
      updateDirty();
      loadBackups();
    } catch (err) {
      state.report = null;
      Promise.resolve(pages.renderConfig(null)).catch(() => {});
      renderFiles();
      setBadge("校验失败", "bad");
      setStatus(String(err), "bad");
    }
  }

  function renderBadge(report) {
    if (!report.has_baseline) setBadge("未初始化基准", "warn");
    else if (!report.ok) setBadge(`部分键缺失（${report.missing.length}）`, "warn");
    else setBadge("数据文件匹配", "ok");
  }

  // ── 参数（基础数值） ──────────────────────────────────
  // 具体渲染在 config.js 的「常用数值」卡片里；这里只负责触发。
  function renderParams() {
    return pages.renderConfig(state.report);
  }

  function collectValues() {
    const values = {};
    if (!state.report) return values;
    for (const p of state.report.params) {
      if (!p.present) continue;
      const base = p.baseline ?? p.current;
      if (state.groupEnabled[p.group] === false) {
        if (base !== null && base !== undefined) values[p.id] = base;
        continue;
      }
      const edited = state.edits[p.id];
      const value = edited === null || edited === undefined ? base : edited;
      if (value !== null && value !== undefined) values[p.id] = value;
    }
    return values;
  }

  // ── 单文件改动查看（设置页：数据文件状态） ────────────────
  /**
   * 收集当前界面的完整改动载荷，供预览与应用两处共用。
   *
   * **必须两处共用同一份实现**：早先「应用修改」是自己拼载荷的，漏掉了
   * `edits.module_edits`，于是模块化页面（初始配置 / 法术调整 / 植物商人 /
   * 光环池 / 概率 / 其他）的改动从来没被写进游戏数据，
   * 后端只看到「编辑与磁盘一致」而提示「无需重复保存」。
   */
  async function collectPayload() {
    // 有编辑记录的模块可能这次会话还没打开过（数据没读），
    // collectEdits 会静默跳过它们，所以先读齐再收集。
    if (window.MSTATE) await window.MSTATE.ensureEditedModulesLoaded();
    const edits = pages.edits() || {};
    edits.module_edits = window.MSTATE ? window.MSTATE.collectEdits() : [];
    return {
      values: collectValues(),
      patches: pages.patches(),
      edits,
      reset: resetFiles(),
    };
  }

  /** 调后端算出「会写什么」，不落盘。 */
  async function previewChanges() {
    if (!state.gameDir || !state.report?.has_baseline) {
      state.diff = null;
      return null;
    }
    let payload;
    try {
      payload = await collectPayload();
    } catch (err) {
      console.error(err);
      toast("准备预览数据出错：" + err, "bad");
      return null;
    }
    try {
      const report = await invoke("preview_changes", {
        gameDir: state.gameDir,
        values: payload.values,
        patches: payload.patches,
        resetFiles: payload.reset,
        edits: payload.edits,
      });
      state.diff = report;
      return { report, payload };
    } catch (err) {
      console.error(err);
      state.diff = null;
      toast("预览失败：" + err, "bad");
      return null;
    }
  }

  function buildDiffFile(f) {
    const card = document.createElement("div");
    card.className = "diff-file";

    const head = document.createElement("div");
    head.className = "diff-file-head";
    const name = document.createElement("span");
    name.className = "diff-file-name mono";
    name.textContent = f.file;
    const meta = document.createElement("span");
    meta.className = "diff-file-meta";
    const tags = [];
    tags.push(`<span class="diff-count">${f.changes.length} 处</span>`);
    if (f.modified) tags.push('<span class="diff-tag warn">已有改动生效中</span>');
    if (!f.will_write) tags.push('<span class="diff-tag ok-text">无需写入</span>');
    if (f.preset_overridden) {
      tags.push(`<span class="diff-tag warn">${f.preset_overridden} 处被预设覆盖</span>`);
    }
    meta.innerHTML = tags.join(" ");
    head.append(name, meta);
    card.appendChild(head);

    card.appendChild(buildSideDiff(f));
    return card;
  }

  function buildSideRows(lines) {
    const rows = [];
    for (let i = 0; i < lines.length;) {
      if (lines[i].tag === "equal") {
        rows.push({ kind: "equal", old: lines[i], next: lines[i] });
        i++;
        continue;
      }
      const deletes = [];
      const inserts = [];
      while (i < lines.length && lines[i].tag !== "equal") {
        if (lines[i].tag === "delete") deletes.push(lines[i]);
        if (lines[i].tag === "insert") inserts.push(lines[i]);
        i++;
      }
      for (let n = 0; n < Math.max(deletes.length, inserts.length); n++) {
        rows.push({ kind: "change", old: deletes[n] || null, next: inserts[n] || null });
      }
    }
    return rows;
  }

  /**
   * 把差异行切成若干「改动块」。
   *
   * 两块改动之间只要相隔超过 2×上下文行就拆成两块，中间那段相同的行折叠起来。
   * 原实现只按「第一处改动」和「最后一处改动」画范围，结果一前一后两处改动之间
   * 几百行相同的 JSON 全都会一直显示出来（用户反馈过）。
   */
  function diffHunks(rows, context) {
    const changed = [];
    rows.forEach((row, index) => {
      if (row.kind === "change") changed.push(index);
    });
    if (!changed.length) return [];
    const ranges = [];
    let start = changed[0];
    let end = changed[0];
    for (let i = 1; i < changed.length; i++) {
      // 相邻改动之间只隔着不超过 2×上下文行时合成一块。
      if (changed[i] - end <= context * 2 + 1) {
        end = changed[i];
      } else {
        ranges.push([start, end]);
        start = changed[i];
        end = changed[i];
      }
    }
    ranges.push([start, end]);
    return ranges.map(([a, b]) => [
      Math.max(0, a - context),
      Math.min(rows.length - 1, b + context),
    ]);
  }

  function buildSideDiff(f) {
    const wrapper = document.createElement("div");
    wrapper.className = "side-diff";
    const rows = buildSideRows(f.text_lines || []);
    const hunks = diffHunks(rows, DIFF_CONTEXT);
    const expanded = activeFileDiff?.expanded || { all: false };
    if (!expanded.gaps) expanded.gaps = new Set();
    const firstStart = hunks.length ? hunks[0][0] : 0;
    const lastEnd = hunks.length ? hunks[hunks.length - 1][1] : rows.length - 1;
    const visible = (index) => {
      if (expanded.all) return true;
      if (expanded.gaps.has(index)) return true;
      if (expanded.above && index < firstStart) return true;
      if (expanded.below && index > lastEnd) return true;
      return hunks.some(([a, b]) => index >= a && index <= b);
    };

    const table = document.createElement("div");
    table.className = "side-diff-table";
    const header = document.createElement("div");
    header.className = "side-diff-header";
    header.innerHTML = "<span>初始化原版</span><span>最终当前版本</span>";
    table.appendChild(header);

    let hiddenFrom = -1;
    rows.forEach((row, index) => {
      if (!visible(index)) {
        if (hiddenFrom < 0) hiddenFrom = index;
        return;
      }
      if (hiddenFrom >= 0) {
        table.appendChild(buildContextButton(hiddenFrom, index - hiddenFrom));
        hiddenFrom = -1;
      }
      table.appendChild(buildSideRow(row));
    });
    if (hiddenFrom >= 0) {
      table.appendChild(buildContextButton(hiddenFrom, rows.length - hiddenFrom));
    }
    wrapper.appendChild(table);
    return wrapper;
  }

  function buildContextButton(from, count) {
    const button = document.createElement("button");
    button.className = "diff-context-button";
    button.textContent = `… 展开 ${count} 行未修改内容 …`;
    button.addEventListener("click", () => {
      if (!activeFileDiff) return;
      if (!activeFileDiff.expanded.gaps) activeFileDiff.expanded.gaps = new Set();
      // 只展开这一段：把该段每一行都标记成可见，其它折叠段保持折叠。
      for (let i = from; i < from + count; i++) activeFileDiff.expanded.gaps.add(i);
      renderActiveFileDiff();
    });
    return button;
  }

  function buildSideRow(row) {
    const element = document.createElement("div");
    element.className = `side-diff-row ${row.kind}`;
    element.appendChild(buildSideCell(row.old, "old"));
    element.appendChild(buildSideCell(row.next, "new"));
    return element;
  }

  function buildSideCell(line, side) {
    const cell = document.createElement("div");
    cell.className = `side-diff-cell ${side} ${line ? "" : "empty-cell"}`;
    if (line) {
      const number = document.createElement("span");
      number.className = "side-diff-number mono";
      number.textContent = line[side === "old" ? "old_line" : "new_line"] ?? "";
      const text = document.createElement("code");
      text.textContent = line.text || " ";
      cell.append(number, text);
    }
    return cell;
  }

  async function openDataFile(file, initial) {
    try {
      const path = await invoke("open_data_file", { gameDir: state.gameDir, file, initial });
      toast(`已打开：${path}`, "ok");
    } catch (err) {
      toast(String(err), "bad");
    }
  }

  function renderActiveFileDiff() {
    if (!activeFileDiff) return;
    const container = $("fileDiffContainer");
    container.innerHTML = "";
    container.appendChild(buildDiffFile(activeFileDiff.diff));
  }

  async function showFileDiff(file) {
    const mask = $("fileDiffMask");
    const title = $("fileDiffTitle");
    const summary = $("fileDiffSummary");
    const container = $("fileDiffContainer");
    title.textContent = file;
    summary.textContent = "正在计算当前文件差异…";
    container.innerHTML = '<div class="empty">正在计算差异…</div>';
    mask.classList.add("show");

    const result = await previewChanges();
    if (!result) {
      summary.textContent = "无法计算差异";
      container.innerHTML = '<div class="empty">请先校验游戏目录并初始化基准</div>';
      return;
    }
    const diff = result.report.files.find((item) => item.file === file);
    if (!diff || !diff.text_lines?.some((line) => line.tag !== "equal")) {
      summary.textContent = result.report.no_change
        ? "当前界面状态与磁盘内容一致，无需写入"
        : "这个文件没有待应用的改动";
      container.innerHTML = '<div class="empty">没有具体差异</div>';
      return;
    }
    activeFileDiff = { file, diff, expanded: { above: false, below: false, all: false, gaps: new Set() } };
    summary.textContent = `${diff.changes.length} 处差异` +
      (diff.will_write ? "，应用时会写入" : "，无需写入");
    renderActiveFileDiff();
  }

  // ── 待应用统计 ────────────────────────────────────────
  function updateDirty() {
    const report = state.report;
    if (!report) return;
    let count = 0;
    for (const p of report.params) {
      if (!p.present) continue;
      const base = p.baseline ?? p.current;
      const edited = state.edits[p.id];
      const value = edited === null || edited === undefined ? base : edited;
      if (!same(value, base)) count++;
    }
    const pageCount = pages.dirtyCount() + (window.MSTATE ? window.MSTATE.dirty() : 0);
    const total = count + pageCount;
    if (total) {
      setStatus(`共 ${total} 处改动（基础数值 ${count} · 数据 Mod ${pageCount}），点「应用修改」写入`, "warn");
    } else {
      setStatus("没有待应用的改动", "");
    }
  }

  function updateApplyButton() {
    const btn = $("btnApply");
    const ready = state.report && state.report.has_baseline;
    btn.textContent = ready ? "应用修改" : "初始化";
  }

  // ── 文件状态 ──────────────────────────────────────────
  function renderFiles() {
    const table = $("fileTable");
    const report = state.report;
    if (!report || !report.files.length) {
      table.innerHTML = '<div class="empty">校验后显示</div>';
      return;
    }
    table.innerHTML = "";
    for (const f of report.files) {
      const row = document.createElement("div");
      row.className = "tr files";
      const stateText = f.error
        ? `<span class="warn">${f.error}</span>`
        : f.modified
        ? '<span class="warn">已修改</span>'
        : '<span class="ok-text">原版</span>';
      const fileName = document.createElement("span");
      fileName.textContent = f.file;
      const signature = document.createElement("span");
      signature.className = "dim mono";
      signature.textContent = f.signature || "-";
      const fileState = document.createElement("span");
      fileState.innerHTML = stateText;
      const action = document.createElement("button");
      action.className = "btn sm ghost";
      action.textContent = "查看差异";
      action.addEventListener("click", () => showFileDiff(f.file));
      row.append(fileName, signature, fileState, action);
      table.appendChild(row);
    }
  }

  // ── 备份 ──────────────────────────────────────────────
  async function loadBackups() {
    if (!state.gameDir) return;
    try {
      state.backups = await invoke("list_backups", { gameDir: state.gameDir });
      renderBackups();
    } catch (err) {
      console.error(err);
    }
  }

  function renderBackups() {
    const table = $("backupTable");
    if (!state.backups.length) {
      table.innerHTML = '<div class="empty">还没有备份</div>';
      return;
    }
    table.innerHTML = "";
    const head = document.createElement("div");
    head.className = "tr th backup";
    head.innerHTML = "<span>时间</span><span>说明</span><span>文件数</span><span></span>";
    table.appendChild(head);
    for (const b of state.backups) {
      const row = document.createElement("div");
      row.className = "tr backup";
      row.innerHTML = `<span>${fmtTime(b.created)}</span><span class="dim">${b.note}</span><span>${b.files.length}</span>`;
      const actions = document.createElement("span");
      actions.className = "row-actions";
      const restore = document.createElement("button");
      restore.className = "link";
      restore.textContent = "还原";
      restore.addEventListener("click", () => doRestore(b.id));
      actions.appendChild(restore);
      row.appendChild(actions);
      table.appendChild(row);
    }
  }

  // ── 动作 ──────────────────────────────────────────────
  async function doVerifyBaseline() {
    try {
      await invoke("init_baseline", { gameDir: state.gameDir });
      // 基准换了，模块缓存与候选表都要重新读。
      if (window.MSTATE) window.MSTATE.invalidate();
      await verify();
      showResult("基准已建立", ["已记录当前游戏数据的原值，并备份了原始文件。"], "ok");
    } catch (err) {
      console.error(err);
      showResult("建立基准失败", [String(err)], "bad");
    }
  }

  async function doApply(launch = false) {
    if (!state.gameDir) {
      showResult("无法应用", ["请先选择游戏根目录。"], "bad");
      return;
    }
    if (!state.report?.has_baseline) {
      await doVerifyBaseline();
      return;
    }
    // 注意：这里先收集数据。任何一处抛错都要能看见，不能再让异常静默吞掉。
    let payload;
    try {
      // 与「查看差异」走同一份收集逻辑（含 module_edits），避免两边不一致。
      payload = await collectPayload();
    } catch (err) {
      console.error(err);
      showResult("准备数据出错", [String(err)], "bad");
      return;
    }
    setStatus("正在写入…");
    try {
      const result = await invoke("apply_all", {
        gameDir: state.gameDir,
        values: payload.values,
        patches: payload.patches,
        resetFiles: payload.reset,
        edits: payload.edits,
      });
      // 落盘页面状态，下次启动按界面还原。
      try {
        const pageState = pages.exportState() || {};
        if (window.MSTATE) Object.assign(pageState, window.MSTATE.exportState());
        await invoke("save_editor_state", { gameDir: state.gameDir, state: pageState });
      } catch (err) {
        console.error(err);
      }
      await verify();
      await previewChanges();

      // 需求 6：和游戏数据完全一致时后端会跳过备份与写盘，这里如实说明。
      if (result.no_change) {
        showResult("无需保存", [result.message], "warn");
        setStatus(result.message, "");
        return;
      }

      const lines = [`已写入 ${result.written} 处改动，重开游戏后生效。`];
      if (result.backup_id) lines.push(`改动前已自动备份：${result.backup_id}`);
      if (result.skipped?.length) {
        const shown = result.skipped.slice(0, 8).join("、");
        lines.push(`跳过 ${result.skipped.length} 项（当前版本无此键）：${shown}${result.skipped.length > 8 ? " …" : ""}`);
      }
      if (result.warnings?.length) lines.push("提示：" + result.warnings.join("；"));
      showResult(launch ? "应用成功，正在启动游戏" : "应用成功", lines, result.warnings?.length ? "warn" : "ok");
      setStatus(result.message, "ok");
      if (result.warnings?.length) console.warn(result.warnings);
      if (launch) await launchGame();
    } catch (err) {
      console.error(err);
      showResult("应用失败", [String(err)], "bad");
      setStatus(String(err), "bad");
    }
  }

  async function launchGame() {
    try {
      const msg = await invoke("launch_game", { gameDir: state.gameDir });
      setStatus(msg, "ok");
      toast(msg, "ok");
    } catch (err) {
      console.error(err);
      showResult("启动游戏失败", [String(err)], "bad");
    }
  }

  /** 需求 7：单独一个启动按钮（不改数据，只启动）。 */
  async function doLaunchOnly() {
    if (!state.gameDir) {
      toast("请先选择游戏目录", "bad");
      return;
    }
    await launchGame();
  }

  /** 需求 7：打开游戏存档目录。 */
  async function doOpenSaveDir() {
    try {
      const msg = await invoke("open_save_dir");
      setStatus(msg, "ok");
      toast(msg, "ok");
    } catch (err) {
      console.error(err);
      toast(String(err), "bad");
    }
  }

  // 未被任何选中补丁 / 编辑覆盖的数据文件要回到原版。
  function resetFiles() {
    const selected = new Set();
    for (const p of pages.patches()) selected.add(p.target);
    for (const f of pages.editTargets()) selected.add(f);
    if (window.MSTATE) for (const f of window.MSTATE.targets()) selected.add(f);
    const known = new Set(CATALOG_FILES);
    if (state.report) for (const f of state.report.files) known.add(f.file);
    return [...known].filter((t) => !selected.has(t));
  }

  /**
   * 危险操作前的二次确认。
   *
   * 注意：**不能用全局 `confirm()`**。dialog 插件的 init 脚本会把 `window.confirm`
   * 改写成调用 `plugin:dialog|confirm`（见 tauri-plugin-dialog 的 `init-iife.js`），
   * 而 2.x 的权限表里 `dialog:default` 只放开 message / save / open，
   * `allow-confirm` 已废弃并改成 `message` 的别名 —— 于是全局 confirm 会直接抛
   * 「Command plugin:dialog|confirm not allowed by ACL」，而且它还被改成 async，
   * 写成 `if (!confirm(...))` 也永远拦不住。统一走插件自己的 `dialog.confirm`，
   * 它内部用的是已授权的 `plugin:dialog|message`。
   */
  async function askConfirm(message) {
    try {
      return await dialog.confirm(message);
    } catch (err) {
      // 弹窗不可用时按「取消」处理，绝不默默执行破坏性操作。
      console.error("确认弹窗调用失败", err);
      toast("确认弹窗不可用，已取消操作：" + err, "bad");
      return false;
    }
  }

  async function doInitBaseline() {
    if (!state.gameDir) {
      toast("请先选择游戏目录", "bad");
      return;
    }
    if (!(await askConfirm("以当前游戏数据重建基准？已备份的原始文件不会被覆盖。"))) return;
    await doVerifyBaseline();
  }

  /**
   * 还原之后清空界面上的一切编辑。
   *
   * 磁盘已经被覆盖成备份内容，界面若还留着旧的编辑值，会出现两个问题：
   * ① 用户以为「还原没生效」（显示的仍是改过的值）；
   * ② 下次点「应用修改」又会把那些编辑原样写回去。
   * 顺手把清空后的状态落盘，避免下次启动从 editor_state.json 里读回旧编辑。
   */
  async function clearAllEdits() {
    state.edits = {};
    state.groupEnabled = {};
    pages.clearEdits();
    if (window.MSTATE) window.MSTATE.resetEdits();
    try {
      const pageState = pages.exportState() || {};
      if (window.MSTATE) Object.assign(pageState, window.MSTATE.exportState());
      await invoke("save_editor_state", { gameDir: state.gameDir, state: pageState });
    } catch (err) {
      console.error("写入清空后的界面状态失败", err);
    }
  }

  async function doRestore(id) {
    if (!(await askConfirm("确定要还原这个备份吗？当前数据文件会被覆盖。"))) return;
    try {
      const msg = await invoke("restore_backup", { gameDir: state.gameDir, id });
      // 磁盘被覆盖了，界面上的编辑必须一起丢掉（否则还显示旧值、下次又写回去）。
      await clearAllEdits();
      if (window.MSTATE) window.MSTATE.invalidate();
      toast(msg, "ok");
      await verify();
    } catch (err) {
      toast(String(err), "bad");
    }
  }

  async function doRestoreAll() {
    if (!(await askConfirm("确定要把全部数据文件还原成最初的原始版本吗？"))) return;
    try {
      const msg = await invoke("restore_all", { gameDir: state.gameDir });
      await clearAllEdits();
      if (window.MSTATE) window.MSTATE.invalidate();
      toast(msg, "ok");
      await verify();
    } catch (err) {
      toast(String(err), "bad");
    }
  }

  async function doCreateBackup() {
    if (!state.gameDir) {
      toast("请先选择游戏目录", "bad");
      return;
    }
    try {
      const meta = await invoke("create_backup", { gameDir: state.gameDir, note: "手动备份" });
      toast(`已创建备份 ${meta.id}`, "ok");
      loadBackups();
    } catch (err) {
      toast(String(err), "bad");
    }
  }

  async function doReveal() {
    if (!state.gameDir) {
      toast("请先选择游戏目录", "bad");
      return;
    }
    try {
      await invoke("reveal_in_explorer", { path: state.gameDir + "\\mods" });
    } catch (err) {
      toast(String(err), "bad");
    }
  }

  /** 在资源管理器里打开游戏根目录（顶栏「浏览…」后面的按钮）。 */
  async function doOpenGameDir() {
    const dir = (state.gameDir || $("gamePath").value || "").trim();
    if (!dir) {
      toast("请先选择游戏目录", "bad");
      return;
    }
    try {
      await invoke("reveal_in_explorer", { path: dir });
    } catch (err) {
      toast(String(err), "bad");
    }
  }

  // ── 对外接口与绑定 ────────────────────────────────────
  window.EDITOR = {
    state,
    invoke,
    toast,
    setStatus,
    num,
    same,
    pages,
    showFileDiff,
    updateDirty: () => {
      updateDirty();
      updateApplyButton();
    },
  };

  $("btnBrowse").addEventListener("click", pickDirectory);
  $("btnOpenGameDir").addEventListener("click", doOpenGameDir);
  $("btnVerify").addEventListener("click", verify);
  $("btnApply").addEventListener("click", () => doApply(false));
  $("btnApplyLaunch").addEventListener("click", () => doApply(true));
  $("btnLaunch").addEventListener("click", doLaunchOnly);
  $("btnSaveDir").addEventListener("click", doOpenSaveDir);
  $("btnRestoreAll").addEventListener("click", doRestoreAll);
  $("btnInitBaseline").addEventListener("click", doInitBaseline);
  $("btnCreateBackup").addEventListener("click", doCreateBackup);
  $("btnReveal").addEventListener("click", doReveal);
  $("gamePath").addEventListener("change", () => {
    // 手动改路径也算一次选择，同样记住。
    saveConfig($("gamePath").value.trim());
    verify();
  });
  $("resultOk").addEventListener("click", () => $("resultMask").classList.remove("show"));
  $("resultMask").addEventListener("click", (e) => {
    if (e.target === $("resultMask")) $("resultMask").classList.remove("show");
  });
  $("fileDiffClose").addEventListener("click", () => $("fileDiffMask").classList.remove("show"));
  $("fileDiffMask").addEventListener("click", (e) => {
    if (e.target === $("fileDiffMask")) $("fileDiffMask").classList.remove("show");
  });
  $("fileDiffOpenInitial").addEventListener("click", () => {
    if (activeFileDiff) openDataFile(activeFileDiff.file, true);
  });
  $("fileDiffOpenCurrent").addEventListener("click", () => {
    if (activeFileDiff) openDataFile(activeFileDiff.file, false);
  });
  $("fileDiffExpandAbove").addEventListener("click", () => {
    if (activeFileDiff) { activeFileDiff.expanded.above = true; renderActiveFileDiff(); }
  });
  $("fileDiffExpandBelow").addEventListener("click", () => {
    if (activeFileDiff) { activeFileDiff.expanded.below = true; renderActiveFileDiff(); }
  });
  $("fileDiffExpandAll").addEventListener("click", () => {
    if (activeFileDiff) { activeFileDiff.expanded.all = true; renderActiveFileDiff(); }
  });
  $("fileDiffCollapse").addEventListener("click", () => {
    if (activeFileDiff) { activeFileDiff.expanded = { above: false, below: false, all: false, gaps: new Set() }; renderActiveFileDiff(); }
  });
  document.querySelectorAll(".module-diff-button").forEach((button) => {
    button.addEventListener("click", () => showFileDiff(button.dataset.file));
  });

  // 启动流程（需求 1 + 需求 2）：先读取配置，再由后端按优先级探测目录；
  // 配置用于持久化和后备，不会遮蔽编辑器所在目录。
  async function boot() {
    try {
      state.config = await invoke("load_config");
    } catch (err) {
      console.error("读取配置失败", err);
    }
    renderConfigInfo();

    // 配置目录由后端作为后备候选使用，不能遮蔽编辑器自身所在目录。
    await detect();
    refreshSaveDir();
  }

  async function refreshSaveDir() {
    try {
      state.saveDir = await invoke("save_dir_path");
      const btn = $("btnSaveDir");
      if (btn && !state.saveDir) btn.title = "没有找到存档目录（可能还没进过游戏）";
    } catch (err) {
      console.error(err);
    }
  }

  boot().catch((err) => {
    console.error("启动失败", err);
    setStatus(String(err), "bad");
  });

  // 兜底：任何未捕获的异常/拒绝都要让用户看见，不能再出现「点了没反应」。
  window.addEventListener("error", (e) => {
    console.error(e.error || e.message);
    showResult("界面出错", [String(e.message || e.error)], "bad");
  });
  window.addEventListener("unhandledrejection", (e) => {
    console.error(e.reason);
    showResult("界面出错", [String(e.reason)], "bad");
  });
})();
