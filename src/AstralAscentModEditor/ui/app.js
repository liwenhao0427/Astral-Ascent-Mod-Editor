// 磁石战士 Mod 编辑器 —— 前端逻辑（纯静态，通过 Tauri 命令访问后端）。
(function () {
  "use strict";

  const invoke = window.__TAURI__.core.invoke;
  const dialog = window.__TAURI__.dialog;

  const state = {
    gameDir: "",
    report: null,
    edits: {},           // 参数 id -> 数值
    groupEnabled: {},    // 参数分组 -> 是否启用
    backups: [],
    manifest: null,      // 功能清单
    patches: {},         // 功能 id -> 补丁内容
    activeFeatures: [],  // 当前已生效的功能
    choice: {},          // 独占组名 -> 选中的功能 id（空串表示原版）
    toggles: {},         // 独立功能 id -> 是否勾选
    items: null,         // 单项修改清单
    itemEnabled: {},     // 单项 id -> 是否启用
    itemValues: {},      // 单项 id -> 当前编辑值
    itemActive: {},      // 单项 id -> 是否已在数据文件中生效
    itemFilter: "",      // 单项搜索关键字
    itemCollapsed: {},   // 来源 id -> 是否折叠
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
      if (item.dataset.view === "items") renderItems();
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
    renderFeatures();
    renderItems();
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
      setStatus(report.message, report.ok ? "ok" : "");
      updateApplyButton();
      loadBackups();
      await loadManifest();
      await syncFeatureState();
      await loadItems();
      await syncItemState();
    } catch (err) {
      state.report = null;
      renderParams();
      renderFiles();
      renderFeatures();
      renderItems();
      setBadge("校验失败", "bad");
      setStatus(String(err), "bad");
    }
  }

  function renderBadge(report) {
    if (!report.has_baseline) setBadge("未初始化基准", "warn");
    else if (!report.ok) setBadge(`部分键缺失（${report.missing.length}）`, "warn");
    else setBadge("数据文件匹配", "ok");
  }

  // ── 功能模组 ───────────────────────────────────────────
  async function loadManifest() {
    if (state.manifest) return;
    const manifest = await (await fetch("presets/manifest.json")).json();
    state.manifest = manifest;
    await Promise.all(
      manifest.features.map(async (f) => {
        state.patches[f.id] = await (await fetch(`presets/${f.id}.json`)).json();
        if (!(f.id in state.toggles)) state.toggles[f.id] = false;
      })
    );
  }

  async function syncFeatureState() {
    if (!state.gameDir || !state.manifest) return;
    const payloads = Object.values(state.patches);
    try {
      const active = await invoke("check_patches", { gameDir: state.gameDir, patches: payloads });
      state.activeFeatures = active;
    } catch (err) {
      console.error(err);
      state.activeFeatures = [];
    }
    for (const f of state.manifest.features) {
      const on = state.activeFeatures.includes(f.id);
      if (f.group) {
        if (on) state.choice[f.group] = f.id;
      } else {
        state.toggles[f.id] = on;
      }
    }
    renderFeatures();
    updateDirty();
  }

  function renderFeatures() {
    const container = $("featuresContainer");
    container.innerHTML = "";
    if (!state.manifest) {
      container.innerHTML = '<div class="card"><div class="empty">正在加载功能清单…</div></div>';
      return;
    }

    // 独占组：单选（含「保持原版」）
    for (const group of state.manifest.groups) {
      const items = state.manifest.features.filter((f) => f.group === group.name);
      container.appendChild(buildFeatureCard(group, items));
    }

    // 独立功能
    const independent = state.manifest.features.filter((f) => !f.group);
    if (independent.length) {
      const card = document.createElement("div");
      card.className = "card";
      const head = document.createElement("div");
      head.className = "card-head";
      head.innerHTML = `<h2>独立功能</h2><span class="dim">可自由组合，共用同一文件的两个功能会自动互斥</span>`;
      card.appendChild(head);
      for (const f of independent) card.appendChild(buildFeatureRow(f));
      container.appendChild(card);
    }
  }

  function buildFeatureCard(group, items) {
    const card = document.createElement("div");
    card.className = "card";
    const head = document.createElement("div");
    head.className = "card-head";
    head.innerHTML = `<h2>${group.name}</h2><span class="dim">单选 · ${group.file}</span>`;
    card.appendChild(head);

    const desc = document.createElement("p");
    desc.className = "hint";
    desc.textContent = group.description;
    card.appendChild(desc);

    const list = document.createElement("div");
    list.className = "feature-list";
    const none = buildRadioRow("（保持原版）", group.name, "", group.mode);
    list.appendChild(none);
    for (const f of items) list.appendChild(buildRadioRow(f.name, group.name, f.id, group.mode, f));
    card.appendChild(list);
    return card;
  }

  function buildRadioRow(label, groupName, featureId, mode, feature) {
    const row = document.createElement("label");
    row.className = "feature-row";
    const radio = document.createElement("input");
    radio.type = "radio";
    radio.name = "grp_" + groupName;
    radio.checked = (state.choice[groupName] || "") === featureId;
    radio.disabled = mode === "exclusive" && featureId !== "" && !state.patches[featureId];
    radio.addEventListener("change", () => {
      state.choice[groupName] = featureId;
      updateDirty();
    });
    const text = document.createElement("div");
    text.className = "feature-text";
    text.innerHTML = `<div class="feature-name">${label}</div>` +
      (feature?.description ? `<div class="feature-desc">${feature.description}</div>` : "") +
      (feature?.warning ? `<div class="feature-warn">⚠ ${feature.warning}</div>` : "");
    row.append(radio, text);
    return row;
  }

  function buildFeatureRow(f) {
    const row = document.createElement("div");
    row.className = "field";
    const label = document.createElement("label");
    label.textContent = f.name;
    const sw = document.createElement("label");
    sw.className = "switch";
    const cb = document.createElement("input");
    cb.type = "checkbox";
    cb.checked = !!state.toggles[f.id];
    cb.addEventListener("change", () => {
      state.toggles[f.id] = cb.checked;
      updateDirty();
    });
    const knob = document.createElement("i");
    sw.append(cb, knob);
    const text = document.createElement("div");
    text.className = "feature-text";
    text.innerHTML = `<div class="feature-desc">${f.description}</div>` +
      (f.warning ? `<div class="feature-warn">⚠ ${f.warning}</div>` : "");
    row.append(label, sw, text);
    return row;
  }

  function selectedPatches() {
    const result = [];
    if (!state.manifest) return result;
    for (const f of state.manifest.features) {
      const selected = f.group ? (state.choice[f.group] || "") === f.id : !!state.toggles[f.id];
      if (selected && state.patches[f.id]) result.push(state.patches[f.id]);
    }
    return result;
  }

  function resetFiles() {
    // 未被选中的功能，其数据文件要从原版恢复；单项修改写过的文件不是「未选中」。
    if (!state.manifest) return [];
    const selected = new Set(selectedPatches().map((p) => p.target));
    const targets = new Set(state.manifest.features.map((f) => f.file));
    for (const it of enabledItems()) selected.add(it.__file);
    if (state.items) for (const src of state.items) targets.add(src.file);
    return [...targets].filter((t) => !selected.has(t));
  }

  // ── 单项修改 ───────────────────────────────────────────
  const cloneValue = (v) => (Array.isArray(v) ? v.slice() : v);

  async function loadItems() {
    if (state.items) return;
    const data = await (await fetch("items.json")).json();
    state.items = data.sources;
    for (const src of state.items) {
      for (const it of src.items) {
        it.__file = src.file;
        if (!(it.id in state.itemEnabled)) state.itemEnabled[it.id] = false;
        if (!(it.id in state.itemValues)) state.itemValues[it.id] = cloneValue(it.suggested);
      }
    }
  }

  // 模板占位符：{v}=标量值，{0}/{1}…=数组第 n 项。
  function resolveCell(template, value) {
    if (Array.isArray(value)) {
      const m = /^\{(\d+)\}$/.exec(template);
      if (m) return value[Number(m[1])];
      return template.replace(/\{(\d+)\}/g, (_, i) => String(value[Number(i)]));
    }
    if (template === "{v}") return value;
    return template.replace(/\{v\}/g, String(value));
  }

  function itemPayload(item, value) {
    const v = value === undefined ? item.suggested : value;
    return {
      id: item.id,
      target: item.__file,
      changes: item.cells.map((c) => [c.path, resolveCell(c.template, v), c.expected]),
    };
  }

  function allItems() {
    const out = [];
    if (state.items) for (const src of state.items) out.push(...src.items);
    return out;
  }

  function enabledItems() {
    return allItems().filter((it) => state.itemEnabled[it.id]);
  }

  function selectedItemPatches() {
    return enabledItems().map((it) => itemPayload(it, state.itemValues[it.id]));
  }

  async function syncItemState() {
    if (!state.gameDir || !state.items) return;
    const payloads = allItems().map((it) => itemPayload(it, state.itemValues[it.id]));
    try {
      const active = await invoke("check_patches", { gameDir: state.gameDir, patches: payloads });
      const set = new Set(active);
      for (const it of allItems()) {
        state.itemActive[it.id] = set.has(it.id);
        if (set.has(it.id)) state.itemEnabled[it.id] = true;
      }
    } catch (err) {
      console.error(err);
    }
    renderItems();
    updateDirty();
  }

  const fmtSimple = (v, type) => {
    if (Array.isArray(v)) return v.join(" / ");
    return type === "int" || type === "float" ? String(v) : String(v);
  };

  function renderItems() {
    const container = $("itemsContainer");
    container.innerHTML = "";
    if (!state.items) {
      container.innerHTML = '<div class="card"><div class="empty">正在加载单项清单…</div></div>';
      return;
    }
    if (!state.gameDir) {
      container.innerHTML = '<div class="card"><div class="empty">先选择游戏目录并校验</div></div>';
      return;
    }
    const kw = state.itemFilter.trim().toLowerCase();
    let shown = 0;
    for (const src of state.items) {
      const matched = src.items.filter(
        (it) => !kw || (it.label + " " + (it.desc || "")).toLowerCase().includes(kw)
      );
      if (!matched.length) continue;
      shown += matched.length;
      container.appendChild(buildItemCard(src, matched, !!kw));
    }
    if (!shown) container.innerHTML = '<div class="card"><div class="empty">没有匹配的单项</div></div>';
  }

  function buildItemCard(src, items, forceOpen) {
    const card = document.createElement("div");
    card.className = "card";

    const head = document.createElement("div");
    head.className = "card-head";
    const title = document.createElement("h2");
    title.textContent = src.name;
    const actions = document.createElement("div");
    actions.className = "card-actions";

    const count = document.createElement("span");
    count.className = "dim";
    const on = items.filter((it) => state.itemEnabled[it.id]).length;
    count.textContent = `${on} / ${items.length} 项启用`;

    const all = document.createElement("button");
    all.className = "link";
    all.textContent = "全选";
    all.addEventListener("click", () => {
      items.forEach((it) => (state.itemEnabled[it.id] = true));
      renderItems();
      updateDirty();
    });
    const none = document.createElement("button");
    none.className = "link";
    none.textContent = "全不选";
    none.addEventListener("click", () => {
      items.forEach((it) => (state.itemEnabled[it.id] = false));
      renderItems();
      updateDirty();
    });
    actions.append(count, all, none);
    head.append(title, actions);
    card.appendChild(head);

    const meta = document.createElement("div");
    meta.className = "dim item-source";
    meta.textContent = src.file + (src.note ? " · " + src.note : "");
    card.appendChild(meta);

    const collapsed = !forceOpen && state.itemCollapsed[src.id];
    const body = document.createElement("div");
    body.className = "item-body";
    if (collapsed) body.style.display = "none";

    let lastGroup = null;
    for (const it of items) {
      if (it.group && it.group !== lastGroup) {
        const gh = document.createElement("div");
        gh.className = "item-group";
        gh.textContent = it.group;
        body.appendChild(gh);
        lastGroup = it.group;
      }
      body.appendChild(buildItemRow(it));
    }
    card.appendChild(body);

    const toggle = document.createElement("button");
    toggle.className = "link item-toggle";
    toggle.textContent = collapsed ? "展开" : "收起";
    toggle.addEventListener("click", () => {
      state.itemCollapsed[src.id] = !state.itemCollapsed[src.id];
      renderItems();
    });
    head.insertBefore(toggle, actions);
    return card;
  }

  function buildItemRow(item) {
    const row = document.createElement("div");
    row.className = "item-row";
    const cb = document.createElement("input");
    cb.type = "checkbox";
    cb.className = "item-check";
    cb.checked = !!state.itemEnabled[item.id];

    const main = document.createElement("div");
    main.className = "item-main";

    const name = document.createElement("div");
    name.className = "item-name";
    name.textContent = item.label;

    const meta = document.createElement("div");
    meta.className = "item-meta";
    const orig = document.createElement("span");
    orig.className = "dim";
    orig.textContent = "原版 " + fmtSimple(item.original, item.type);
    const mark = document.createElement("span");
    mark.className = "mark";
    meta.append(orig, mark);

    const ctrl = document.createElement("div");
    ctrl.className = "item-control";
    const inputs = buildItemInputs(item, mark);
    ctrl.appendChild(inputs);

    const reset = document.createElement("button");
    reset.className = "link";
    reset.textContent = "用建议值";
    reset.addEventListener("click", () => {
      state.itemValues[item.id] = cloneValue(item.suggested);
      renderItems();
      updateDirty();
    });
    const origBtn = document.createElement("button");
    origBtn.className = "link";
    origBtn.textContent = "用原版";
    origBtn.addEventListener("click", () => {
      state.itemValues[item.id] = cloneValue(item.original);
      renderItems();
      updateDirty();
    });
    ctrl.append(reset, origBtn);

    main.append(name, meta, ctrl);
    if (item.desc) {
      const d = document.createElement("div");
      d.className = "item-desc";
      d.textContent = item.desc;
      main.appendChild(d);
    }

    cb.addEventListener("change", () => {
      state.itemEnabled[item.id] = cb.checked;
      row.classList.toggle("on", cb.checked);
      updateDirty();
    });
    row.classList.toggle("on", cb.checked);
    row.append(cb, main);
    refreshItemMark(item, mark);
    return row;
  }

  function buildItemInputs(item, mark) {
    const wrap = document.createElement("span");
    wrap.className = "item-inputs";
    const value = state.itemValues[item.id];

    if (item.type === "tiers") {
      // 扁平数组 [等级0, 数值0, 等级1, 数值1, …]，成对渲染。
      const arr = Array.isArray(value) ? value : [];
      for (let i = 0; i + 1 < arr.length; i += 2) {
        const block = document.createElement("span");
        block.className = "tier-block";
        const tag = document.createElement("span");
        tag.className = "tier-label";
        tag.textContent = "档" + (i / 2 + 1);
        const mk = (idx, title) => {
          const input = document.createElement("input");
          input.type = "number";
          input.step = "1";
          input.className = "tier-input";
          input.value = arr[idx];
          input.title = title;
          input.placeholder = title;
          input.addEventListener("input", () => {
            const next = state.itemValues[item.id].slice();
            next[idx] = num(input.value);
            state.itemValues[item.id] = next;
            refreshItemMark(item, mark);
            updateDirty();
          });
          input.addEventListener("blur", () => renderItems());
          return input;
        };
        block.append(tag, mk(i, "等级"), mk(i + 1, "数值"));
        wrap.appendChild(block);
      }
      return wrap;
    }

    if (item.type === "levels") {
      (Array.isArray(value) ? value : []).forEach((v, i) => {
        const tag = document.createElement("span");
        tag.className = "tier";
        tag.textContent = "档" + (i + 1);
        const input = document.createElement("input");
        input.type = "number";
        input.step = "1";
        input.className = "tier-input";
        input.value = v;
        input.addEventListener("input", () => {
          const arr = state.itemValues[item.id].slice();
          arr[i] = num(input.value);
          state.itemValues[item.id] = arr;
          refreshItemMark(item, mark);
          updateDirty();
        });
        input.addEventListener("blur", () => renderItems());
        wrap.append(tag, input);
      });
      return wrap;
    }

    const input = document.createElement("input");
    input.type = item.type === "text" ? "text" : "number";
    if (item.type === "float") input.step = "0.01";
    if (item.type === "int") input.step = "1";
    input.className = "item-input";
    input.value = value;
    input.addEventListener("input", () => {
      state.itemValues[item.id] = item.type === "text" ? input.value : num(input.value);
      refreshItemMark(item, mark);
      updateDirty();
    });
    wrap.appendChild(input);
    return wrap;
  }

  function refreshItemMark(item, mark) {
    const value = state.itemValues[item.id];
    const edited = JSON.stringify(value) !== JSON.stringify(item.suggested);
    const active = !!state.itemActive[item.id];
    if (edited) {
      mark.textContent = "已改";
      mark.className = "mark warn";
    } else if (active) {
      mark.textContent = "生效中";
      mark.className = "mark ok";
    } else {
      mark.textContent = "";
      mark.className = "mark";
    }
  }

  // ── 参数 ───────────────────────────────────────────────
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

  // ── 待应用统计 / 按钮文案 ──────────────────────────────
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

    const selected = new Set(selectedPatches().map((p) => p.id));
    const active = new Set(state.activeFeatures);
    let featureDiff = 0;
    for (const id of selected) if (!active.has(id)) featureDiff++;
    for (const id of active) if (!selected.has(id)) featureDiff++;

    let itemDiff = 0;
    for (const it of allItems()) {
      const on = !!state.itemEnabled[it.id];
      const isActive = !!state.itemActive[it.id];
      if (on !== isActive) itemDiff++;
      else if (on && JSON.stringify(state.itemValues[it.id]) !== JSON.stringify(it.suggested)) itemDiff++;
    }

    const total = count + featureDiff + itemDiff;
    if (total) {
      setStatus(`有 ${total} 处改动待应用（数值 ${count} · 功能 ${featureDiff} · 单项 ${itemDiff}）`, "warn");
    } else {
      setStatus("没有待应用的改动", "");
    }
    updateApplyButton();
  }

  function updateApplyButton() {
    const btn = $("btnApply");
    const ready = state.report && state.report.has_baseline;
    btn.textContent = ready ? "应用修改" : "初始化";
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
        : f.modified
        ? '<span class="warn">已修改</span>'
        : '<span class="ok-text">原版</span>';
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

  // ── 动作 ───────────────────────────────────────────────
  async function doVerifyBaseline() {
    try {
      await invoke("init_baseline", { gameDir: state.gameDir });
      toast("基准已建立，原始文件已备份", "ok");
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
      await doVerifyBaseline();
      return;
    }
    const values = collectValues();
    const patches = selectedPatches().concat(selectedItemPatches());
    const resetFiles_ = resetFiles();
    setStatus("正在写入…");
    try {
      const result = await invoke("apply_all", {
        gameDir: state.gameDir,
        values,
        patches,
        resetFiles: resetFiles_,
      });
      const extra = result.warnings?.length ? `（${result.warnings.length} 条提示）` : "";
      toast(result.message + extra, result.warnings?.length ? "warn" : "ok");
      setStatus(result.message, "ok");
      if (result.warnings?.length) console.warn(result.warnings);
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

  // ── 绑定 ───────────────────────────────────────────────
  $("btnBrowse").addEventListener("click", pickDirectory);
  $("btnVerify").addEventListener("click", verify);
  $("btnApply").addEventListener("click", doApply);
  $("btnRestoreAll").addEventListener("click", doRestoreAll);
  $("btnInitBaseline").addEventListener("click", doInitBaseline);
  $("btnCreateBackup").addEventListener("click", doCreateBackup);
  $("btnReveal").addEventListener("click", doReveal);
  $("gamePath").addEventListener("change", verify);
  $("itemSearch").addEventListener("input", (e) => {
    state.itemFilter = e.target.value;
    renderItems();
  });

  detect();
})();
