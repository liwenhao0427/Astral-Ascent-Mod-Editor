// 星界战士 Mod 编辑器 —— 前端逻辑（纯静态，通过 Tauri 命令访问后端）。
(function () {
  "use strict";

  const invoke = window.__TAURI__.core.invoke;
  const dialog = window.__TAURI__.dialog;

  const state = {
    gameDir: "",
    report: null,
    edits: {},          // id -> 数值
    groupEnabled: {},   // 分组标题 -> 是否启用
    backups: [],
  };

  // ── 小工具 ─────────────────────────────────────────────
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
    toastTimer = setTimeout(() => (el.className = "toast"), 3200);
  }

  function fmtTime(secs) {
    if (!secs) return "-";
    return new Date(secs * 1000).toLocaleString();
  }

  function fmtNumber(v, isInt) {
    if (v === null || v === undefined) return "?";
    if (isInt) return String(Math.round(v));
    return String(Math.round(v * 10000) / 10000);
  }

  function num(text) {
    const value = Number(text);
    return Number.isFinite(value) ? value : null;
  }

  const same = (a, b) => {
    if (a === null || a === undefined || b === null || b === undefined) return false;
    return Math.abs(a - b) < 1e-6;
  };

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

  // ── 游戏目录 ───────────────────────────────────────────
  async function pickDirectory() {
    const picked = await dialog.open({ directory: true, multiple: false, title: "选择 Astral Ascent 游戏根目录" });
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
  }

  // ── 校验 ───────────────────────────────────────────────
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
      // 保留用户已输入但未应用的编辑
      for (const p of report.params) {
        if (!(p.id in state.edits)) state.edits[p.id] = p.current;
        if (!(p.group in state.groupEnabled)) state.groupEnabled[p.group] = true;
      }
      renderParams();
      renderFiles();
      renderBadge(report);
      renderBaselineInfo(report);
      setStatus(report.message, report.ok ? "ok" : "");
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
    if (!report.has_baseline) {
      setBadge("未初始化基准", "warn");
    } else if (!report.ok) {
      setBadge(`部分键缺失（${report.missing.length}）`, "warn");
    } else {
      setBadge("数据文件匹配", "ok");
    }
  }

  function renderBaselineInfo(report) {
    $("baselineInfo").textContent = report.has_baseline
      ? "已初始化；重新初始化会以当前数据重建基准"
      : "尚未初始化，点右侧按钮建立基准并备份";
  }

  // ── 参数渲染 ───────────────────────────────────────────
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
    for (const [group, items] of groups) {
      container.appendChild(buildGroupCard(group, items));
    }
  }

  function buildGroupCard(group, items) {
    const card = document.createElement("div");
    card.className = "card";

    const head = document.createElement("div");
    head.className = "card-head";
    const title = document.createElement("h2");
    title.textContent = group;
    const actions = document.createElement("div");
    actions.className = "card-actions";

    const count = document.createElement("span");
    count.className = "dim";
    const missingCount = items.filter((p) => !p.present).length;
    count.textContent = missingCount ? `${items.length} 项 · ${missingCount} 项缺失` : `${items.length} 项`;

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
    head.append(title, actions);
    card.append(head);

    for (const p of items) {
      card.appendChild(buildField(p));
    }
    if (!cb.checked) card.classList.add("disabled-card");
    return card;
  }

  function buildField(p) {
    const row = document.createElement("div");
    row.className = "field" + (p.present ? "" : " missing");

    const label = document.createElement("label");
    label.textContent = p.label;
    row.appendChild(label);

    const input = document.createElement("input");
    input.type = "number";
    input.step = p.is_int ? "1" : "0.05";
    input.dataset.id = p.id;
    input.disabled = !p.present;
    const current = state.edits[p.id];
    input.value = p.present ? fmtNumber(current !== undefined ? current : p.current, p.is_int) : "";
    if (!p.present) input.placeholder = "当前版本无此键";

    const origin = document.createElement("span");
    origin.className = "dim";
    origin.textContent = p.present ? `原始 ${fmtNumber(p.baseline ?? p.current, p.is_int)}` : "键缺失";

    const mark = document.createElement("span");
    mark.className = "mark";

    input.addEventListener("input", () => {
      const value = num(input.value);
      state.edits[p.id] = value;
      refreshMark(p, mark);
      updateDirty();
    });

    row.append(input, origin, mark);
    refreshMark(p, mark);
    return row;
  }

  function refreshMark(p, markEl) {
    const edited = state.edits[p.id];
    const base = p.baseline ?? p.current;
    if (!p.present) {
      markEl.textContent = "";
      markEl.className = "mark";
    } else if (edited === null || edited === undefined) {
      markEl.textContent = "无效";
      markEl.className = "mark bad";
    } else if (!same(edited, base)) {
      markEl.textContent = "已改";
      markEl.className = "mark warn";
    } else {
      markEl.textContent = "";
      markEl.className = "mark";
    }
  }

  function collectValues() {
    const values = {};
    const report = state.report;
    if (!report) return values;
    for (const p of report.params) {
      if (!p.present) continue;
      const enabled = state.groupEnabled[p.group] !== false;
      const base = p.baseline ?? p.current;
      if (!enabled) {
        // 分组停用 = 还原为基准原值
        if (base !== null && base !== undefined) values[p.id] = base;
        continue;
      }
      const edited = state.edits[p.id];
      const value = edited === null || edited === undefined ? base : edited;
      if (value !== null && value !== undefined) values[p.id] = value;
    }
    return values;
  }

  function updateDirty() {
    const report = state.report;
    if (!report) return;
    let dirty = 0;
    for (const p of report.params) {
      if (!p.present) continue;
      const enabled = state.groupEnabled[p.group] !== false;
      const base = p.baseline ?? p.current;
      const edited = state.edits[p.id];
      const value = edited === null || edited === undefined ? base : edited;
      if (!enabled ? !same(value, base) : !same(value, base)) dirty++;
    }
    setStatus(dirty ? `有 ${dirty} 项改动待应用` : "没有待应用的改动", dirty ? "warn" : "");
  }

  // ── 文件状态 ───────────────────────────────────────────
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
        : f.structure_changed
        ? '<span class="warn">结构已变</span>'
        : '<span class="ok-text">正常</span>';
      row.innerHTML = `<span>${f.file}</span><span class="dim">${f.signature || "-"}</span>${stateText}`;
      table.appendChild(row);
    }
  }

  // ── 备份 ───────────────────────────────────────────────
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
      row.innerHTML =
        `<span>${fmtTime(b.created)}</span><span class="dim">${b.note}</span><span>${b.files.length}</span>`;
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

  async function doApply() {
    if (!state.gameDir) {
      toast("请先选择游戏目录", "bad");
      return;
    }
    if (!state.report?.has_baseline) {
      if (!confirm("尚未初始化基准，将立即以当前数据建立基准并备份。继续？")) return;
      await invoke("init_baseline", { gameDir: state.gameDir });
    }
    const values = collectValues();
    setStatus("正在写入…");
    try {
      const result = await invoke("apply", { gameDir: state.gameDir, values });
      toast(result.message, "ok");
      setStatus(result.message, "ok");
      await verify();
    } catch (err) {
      toast(String(err), "bad");
      setStatus(String(err), "bad");
    }
  }

  async function doInitBaseline() {
    if (!state.gameDir) {
      toast("请先选择游戏目录", "bad");
      return;
    }
    if (!confirm("以当前游戏数据重建基准？已备份的原始文件不会被覆盖。")) return;
    try {
      await invoke("init_baseline", { gameDir: state.gameDir });
      toast("基准已重建", "ok");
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

  // ── 事件绑定 ───────────────────────────────────────────
  $("btnBrowse").addEventListener("click", pickDirectory);
  $("btnVerify").addEventListener("click", verify);
  $("btnApply").addEventListener("click", doApply);
  $("btnRestoreAll").addEventListener("click", doRestoreAll);
  $("btnInitBaseline").addEventListener("click", doInitBaseline);
  $("btnCreateBackup").addEventListener("click", doCreateBackup);
  $("btnReveal").addEventListener("click", doReveal);
  $("gamePath").addEventListener("change", verify);

  detect();
})();
