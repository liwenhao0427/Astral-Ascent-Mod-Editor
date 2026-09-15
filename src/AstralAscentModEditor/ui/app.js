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
  };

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
  function toast(text, kind) {
    const el = $("toast");
    el.textContent = text;
    el.className = "toast show" + (kind ? " " + kind : "");
    clearTimeout(toastTimer);
    toastTimer = setTimeout(() => (el.className = "toast"), 3600);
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
  const fmtNumber = (v, isInt) =>
    v === null || v === undefined ? "?" : isInt ? String(Math.round(v)) : String(Math.round(v * 10000) / 10000);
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
    });
  });

  // ── 游戏目录与校验 ─────────────────────────────────────
  async function pickDirectory() {
    const picked = await dialog.open({ directory: true, multiple: false, title: "选择游戏根目录" });
    if (typeof picked === "string") {
      $("gamePath").value = picked;
      await verify();
    }
  }

  async function detect() {
    try {
      const found = await invoke("detect_game_dir");
      if (found) {
        $("gamePath").value = found;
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
      renderParams();
      renderFiles();
      renderBadge(report);
      $("baselineInfo").textContent = report.has_baseline
        ? "已初始化；重新初始化会以当前数据重建基准"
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
      }

      // 数据 Mod 页面的实时条目。
      try {
        const catalog = await invoke("list_catalog", { gameDir: dir });
        pages.setCatalog(catalog);
      } catch (err) {
        console.error(err);
        toast("数据条目加载失败：" + err, "bad");
      }

      setStatus(report.message, report.ok ? "ok" : "");
      updateDirty();
      loadBackups();
    } catch (err) {
      state.report = null;
      renderParams();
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
  function renderParams() {
    const container = $("paramsContainer");
    const report = state.report;
    if (!report || !report.params.length) {
      container.innerHTML = '<div class="card"><div class="empty">先选择游戏目录并校验</div></div>';
      return;
    }
    const groups = new Map();
    for (const p of report.params) {
      if (!groups.has(p.group)) groups.set(p.group, []);
      groups.get(p.group).push(p);
    }
    container.innerHTML = "";
    for (const [group, items] of groups) container.appendChild(buildParamCard(group, items));
  }

  function buildParamCard(group, items) {
    const card = document.createElement("div");
    card.className = "card";
    const head = document.createElement("div");
    head.className = "card-head";
    const missing = items.filter((p) => !p.present).length;
    head.innerHTML = `<h2>${group}</h2>`;
    const actions = document.createElement("div");
    actions.className = "card-actions";
    const count = document.createElement("span");
    count.className = "dim";
    count.textContent = missing ? `${items.length} 项 · ${missing} 项缺失` : `${items.length} 项`;
    const sw = document.createElement("label");
    sw.className = "switch";
    const cb = document.createElement("input");
    cb.type = "checkbox";
    cb.checked = state.groupEnabled[group] !== false;
    cb.addEventListener("change", () => {
      state.groupEnabled[group] = cb.checked;
      card.classList.toggle("disabled-card", !cb.checked);
      updateDirty();
    });
    const knob = document.createElement("i");
    sw.append(cb, knob);
    actions.append(count, sw);
    head.append(actions);
    card.appendChild(head);

    for (const p of items) card.appendChild(buildParamField(p));
    if (!cb.checked) card.classList.add("disabled-card");
    return card;
  }

  function buildParamField(p) {
    const row = document.createElement("div");
    row.className = "field param" + (p.present ? "" : " missing");
    const label = document.createElement("label");
    label.textContent = p.label;
    const input = document.createElement("input");
    input.type = "number";
    input.step = p.is_int ? "1" : "0.05";
    input.disabled = !p.present;
    const current = state.edits[p.id];
    input.value = p.present ? fmtNumber(current !== undefined ? current : p.current, p.is_int) : "";
    if (!p.present) input.placeholder = "当前版本无此键";

    const origin = document.createElement("span");
    origin.className = "dim";
    origin.textContent = p.present ? `原版 ${fmtNumber(p.baseline ?? p.current, p.is_int)}` : "键缺失";

    const mark = document.createElement("span");
    mark.className = "mark";
    const help = document.createElement("span");
    help.className = "param-help";
    help.textContent = p.hint;

    input.addEventListener("input", () => {
      state.edits[p.id] = num(input.value);
      refreshMark(p, mark);
      updateDirty();
    });
    row.append(label, input, origin, mark, help);
    refreshMark(p, mark);
    return row;
  }

  function refreshMark(p, el) {
    const edited = state.edits[p.id];
    const base = p.baseline ?? p.current;
    if (!p.present) {
      el.textContent = "";
      el.className = "mark";
    } else if (edited === null || edited === undefined) {
      el.textContent = "无效";
      el.className = "mark bad";
    } else if (!same(edited, base)) {
      el.textContent = "已改";
      el.className = "mark warn";
    } else {
      el.textContent = "";
      el.className = "mark";
    }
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
    const pageCount = pages.dirtyCount();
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
      row.innerHTML = `<span>${f.file}</span><span class="dim">${f.signature || "-"}</span>${stateText}`;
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
    let values;
    let patches;
    let edits;
    let reset;
    try {
      values = collectValues();
      patches = pages.patches();
      edits = pages.edits();
      reset = resetFiles();
    } catch (err) {
      console.error(err);
      showResult("准备数据出错", [String(err)], "bad");
      return;
    }
    setStatus("正在写入…");
    try {
      const result = await invoke("apply_all", {
        gameDir: state.gameDir,
        values,
        patches,
        resetFiles: reset,
        edits,
      });
      // 落盘页面状态，下次启动按界面还原。
      try {
        await invoke("save_editor_state", { gameDir: state.gameDir, state: pages.exportState() });
      } catch (err) {
        console.error(err);
      }
      await verify();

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
    } catch (err) {
      console.error(err);
      showResult("启动游戏失败", [String(err)], "bad");
    }
  }

  // 未被任何选中补丁 / 编辑覆盖的数据文件要回到原版。
  function resetFiles() {
    const selected = new Set();
    for (const p of pages.patches()) selected.add(p.target);
    for (const f of pages.editTargets()) selected.add(f);
    const known = new Set(CATALOG_FILES);
    if (state.report) for (const f of state.report.files) known.add(f.file);
    return [...known].filter((t) => !selected.has(t));
  }

  async function doInitBaseline() {
    if (!state.gameDir) {
      toast("请先选择游戏目录", "bad");
      return;
    }
    if (!confirm("以当前游戏数据重建基准？已备份的原始文件不会被覆盖。")) return;
    await doVerifyBaseline();
  }

  async function doRestore(id) {
    if (!confirm("确定要还原这个备份吗？当前数据文件会被覆盖。")) return;
    try {
      const msg = await invoke("restore_backup", { gameDir: state.gameDir, id });
      toast(msg, "ok");
      await verify();
    } catch (err) {
      toast(String(err), "bad");
    }
  }

  async function doRestoreAll() {
    if (!confirm("确定要把全部数据文件还原成最初的原始版本吗？")) return;
    try {
      const msg = await invoke("restore_all", { gameDir: state.gameDir });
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

  // ── 对外接口与绑定 ────────────────────────────────────
  window.EDITOR = {
    state,
    invoke,
    toast,
    setStatus,
    num,
    same,
    pages,
    updateDirty: () => {
      updateDirty();
      updateApplyButton();
    },
  };

  $("btnBrowse").addEventListener("click", pickDirectory);
  $("btnVerify").addEventListener("click", verify);
  $("btnApply").addEventListener("click", () => doApply(false));
  $("btnApplyLaunch").addEventListener("click", () => doApply(true));
  $("btnRestoreAll").addEventListener("click", doRestoreAll);
  $("btnInitBaseline").addEventListener("click", doInitBaseline);
  $("btnCreateBackup").addEventListener("click", doCreateBackup);
  $("btnReveal").addEventListener("click", doReveal);
  $("gamePath").addEventListener("change", verify);
  $("resultOk").addEventListener("click", () => $("resultMask").classList.remove("show"));
  $("resultMask").addEventListener("click", (e) => {
    if (e.target === $("resultMask")) $("resultMask").classList.remove("show");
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
