// 通用「数据 Mod」模块页面。
//
// 每个模块一个 tab：卡片列表展示中文名 + 原始键 + 关键数值，
// 点击卡片在详情弹窗里逐项编辑；支持条件筛选、搜索、多选与批量设置。
// 模块定义全部来自后端 list_modules / list_module，前端不含任何按模块硬编码的字段表。
//
// 复合字符串模块（法术书 / 水豚挑战）在提交时按 rebuild 规则重建整串写回同一格；
// 虚空催化额外重建必须同步的 Progression token。
(function () {
  "use strict";

  const E = window.EDITOR;
  const invoke = E.invoke;
  const $ = (id) => document.getElementById(id);

  const PAGE_SIZE = 150;

  const state = {
    infos: [],
    data: {}, // moduleId -> ModuleData
    edits: {}, // moduleId -> { entryKey: { fieldId: value } }
    sel: {}, // moduleId -> Set(entryKey)
    active: null,
    shown: PAGE_SIZE,
    modalKey: null,
  };

  // ── 基础工具 ────────────────────────────────────────────
  function el(tag, cls, html) {
    const node = document.createElement(tag);
    if (cls) node.className = cls;
    if (html !== undefined) node.innerHTML = html;
    return node;
  }

  function mod() {
    return state.data[state.active] || null;
  }

  function entryByKey(key) {
    const m = mod();
    return m ? m.entries.find((e) => e.key === key) || null : null;
  }

  function editOf(mid, key) {
    const bag = state.edits[mid];
    return bag ? bag[key] || null : null;
  }

  function selOf(mid) {
    if (!state.sel[mid]) state.sel[mid] = new Set();
    return state.sel[mid];
  }

  function num(v) {
    if (v === "" || v === null || v === undefined) return null;
    const n = Number(v);
    return Number.isFinite(n) ? n : null;
  }

  /** 字段的当前生效值：优先用户编辑，其次原版值。 */
  function eff(entry, field, edit) {
    if (edit && Object.prototype.hasOwnProperty.call(edit, field.id)) {
      return edit[field.id];
    }
    return field.original;
  }

  function isChanged(entry, field, edit) {
    if (!edit || !Object.prototype.hasOwnProperty.call(edit, field.id)) return false;
    return String(edit[field.id]) !== String(field.original);
  }

  /** 该条目是否被改过。 */
  function entryDirty(mid, key) {
    const m = state.data[mid];
    const edit = editOf(mid, key);
    if (!m || !edit) return false;
    const entry = m.entries.find((e) => e.key === key);
    if (!entry) return false;
    return entry.fields.some((f) => isChanged(entry, f, edit));
  }

  function setEdit(mid, key, fieldId, value) {
    if (!state.edits[mid]) state.edits[mid] = {};
    if (!state.edits[mid][key]) state.edits[mid][key] = {};
    if (value === null) delete state.edits[mid][key][fieldId];
    else state.edits[mid][key][fieldId] = value;
    if (!Object.keys(state.edits[mid][key]).length) delete state.edits[mid][key];
    if (!Object.keys(state.edits[mid]).length) delete state.edits[mid];
    E.updateDirty();
  }

  // ── 复合字符串重建 ──────────────────────────────────────
  function rebuildValue(m, entry, edit) {
    if (m.rebuild === "spellbook") {
      const parts = String(entry.raw || "").split("|");
      for (const f of entry.fields) {
        if (!f.slot.startsWith("seg:")) continue;
        const idx = Number(f.slot.slice(4));
        if (!Number.isFinite(idx) || idx >= parts.length) continue;
        const v = eff(entry, f, edit);
        if (v === null || v === undefined) continue;
        parts[idx] = " " + v + " ";
      }
      return parts.join("|");
    }
    if (m.rebuild === "capybara") {
      const raw = String(entry.raw || "");
      const bar = raw.indexOf("|");
      if (bar < 0) return raw;
      const statKey = raw.slice(0, bar);
      const tiers = raw
        .slice(bar + 1)
        .split("*")
        .map((pair) => {
          const i = pair.indexOf("_");
          if (i < 0) return { thr: pair.trim(), reward: "" };
          return { thr: pair.slice(0, i).trim(), reward: pair.slice(i + 1).trim() };
        });
      for (const f of entry.fields) {
        const mm = /^tier:(\d+)\.(thr|reward)$/.exec(f.slot);
        if (!mm) continue;
        const i = Number(mm[1]);
        if (!tiers[i]) continue;
        const v = eff(entry, f, edit);
        if (v === null || v === undefined) continue;
        tiers[i][mm[2]] = v;
      }
      return statKey + "|" + tiers.map((t) => t.thr + "_" + t.reward).join("*");
    }
    return null;
  }

  /** 虚空催化的 Progression token：由各档「价格_数值」拼成，必须与列值同步。 */
  function catalystToken(entry, edit) {
    const parts = [];
    for (let i = 0; i < 5; i++) {
      const p = entry.fields.find((f) => f.id === "t" + i + "_price");
      const v = entry.fields.find((f) => f.id === "t" + i + "_value");
      if (!p || !v) continue;
      parts.push(eff(entry, p, edit) + "_" + eff(entry, v, edit));
    }
    return parts.join(";");
  }

  // ── 生成提交载荷 ────────────────────────────────────────
  function collectEdits() {
    const out = [];
    for (const mid of Object.keys(state.edits)) {
      const m = state.data[mid];
      if (!m) continue;
      for (const key of Object.keys(state.edits[mid])) {
        const entry = m.entries.find((e) => e.key === key);
        if (!entry) continue;
        const edit = state.edits[mid][key];
        const touched = entry.fields.filter((f) => isChanged(entry, f, edit));
        if (!touched.length) continue;

        // 复合字符串模块：带 slot 的字段合并成一条「整串写入」，
        // 不带 slot 的字段（法术关联的命中行伤害）仍按各自单元格单独写。
        const isStringComposite = m.rebuild === "spellbook" || m.rebuild === "capybara";
        const slotFields = touched.filter((f) => f.slot);
        const plainFields = touched.filter((f) => !f.slot);

        if (isStringComposite && slotFields.length) {
          const ptr = slotFields[0].pointer;
          const value = rebuildValue(m, entry, edit);
          if (value !== null) {
            out.push({
              module: mid,
              label: entry.name,
              file: m.info.file,
              pointer: ptr,
              value,
            });
          }
        }

        for (const f of plainFields) {
          out.push({
            module: mid,
            label: entry.name + " · " + f.label,
            file: f.file,
            pointer: f.pointer,
            value: edit[f.id],
          });
        }

        if (m.rebuild === "catalyst") {
          out.push({
            module: mid,
            label: entry.name + " · 进度标记",
            file: m.info.file,
            pointer: "/data/14/" + entry.key.replace(/^r/, "") + "/0",
            value: catalystToken(entry, edit),
          });
        }
      }
    }
    return out;
  }

  function targets() {
    const files = new Set();
    for (const item of collectEdits()) files.add(item.file);
    return [...files];
  }

  function dirty() {
    return collectEdits().length;
  }

  function exportState() {
    return { modules: state.edits, moduleSel: {}, activeModule: state.active };
  }

  function hydrate(saved) {
    if (!saved) return;
    if (saved.modules && typeof saved.modules === "object") state.edits = saved.modules;
    if (typeof saved.activeModule === "string") state.active = saved.activeModule;
    E.updateDirty();
  }

  // ── 导航 ────────────────────────────────────────────────
  async function buildNav() {
    if (!state.infos.length) return;
    const nav = $("moduleNav");
    nav.innerHTML = "";
    const groups = [];
    for (const info of state.infos) {
      let g = groups.find((x) => x.name === info.group);
      if (!g) {
        g = { name: info.group, items: [] };
        groups.push(g);
      }
      g.items.push(info);
    }
    for (const g of groups) {
      const wrap = el("div", "nav-group");
      const head = el(
        "button",
        "nav-group-head",
        '<span class="nav-caret">▸</span><span class="nav-group-name"></span><span class="nav-group-count"></span>'
      );
      head.querySelector(".nav-group-name").textContent = g.name;
      head.querySelector(".nav-group-count").textContent = g.items.length;
      const body = el("div", "nav-group-body");
      body.hidden = true;
      for (const info of g.items) {
        const btn = el("button", "nav-item module-nav-item");
        btn.dataset.module = info.id;
        btn.innerHTML = '<span class="mn-name"></span><span class="mn-count"></span>';
        btn.querySelector(".mn-name").textContent = info.title;
        btn.querySelector(".mn-count").textContent = info.count;
        btn.addEventListener("click", () => openModule(info.id));
        body.appendChild(btn);
      }
      head.addEventListener("click", () => {
        body.hidden = !body.hidden;
        head.classList.toggle("open", !body.hidden);
      });
      wrap.appendChild(head);
      wrap.appendChild(body);
      nav.appendChild(wrap);
    }
  }

  function highlightNav() {
    document.querySelectorAll(".module-nav-item").forEach((b) => {
      b.classList.toggle("active", b.dataset.module === state.active);
    });
  }

  // ── 模块加载与渲染 ──────────────────────────────────────
  async function openModule(id) {
    state.active = id;
    state.shown = PAGE_SIZE;
    // 先清掉其它页面的高亮，再点亮本模块，顺序不能反。
    document.querySelectorAll(".nav-item:not(.module-nav-item)").forEach((n) =>
      n.classList.remove("active")
    );
    document.querySelectorAll(".view").forEach((v) => v.classList.remove("active"));
    $("view-module").classList.add("active");
    highlightNav();
    if (!state.data[id]) {
      $("moduleGrid").innerHTML = '<p class="hint">正在读取…</p>';
      try {
        state.data[id] = await invoke("list_module", {
          gameDir: E.state.gameDir,
          moduleId: id,
        });
      } catch (err) {
        $("moduleGrid").innerHTML = "";
        E.toast("读取模块失败：" + err, "bad");
        return;
      }
    }
    renderModule();
  }

  function renderModule() {
    const m = mod();
    if (!m) return;
    $("moduleTitle").textContent = m.info.title;
    $("moduleFile").textContent = m.info.file;
    $("moduleDesc").textContent = m.info.desc;
    $("moduleSearch").value = "";
    $("moduleOnlyMod").checked = false;

    // 筛选下拉
    const bar = $("moduleFilters");
    bar.innerHTML = "";
    for (const f of m.filters) {
      const sel = el("select", "num-input module-filter");
      sel.dataset.filter = f.id;
      sel.innerHTML =
        '<option value="">' + f.label + "：全部</option>" +
        f.options.map((o) => '<option value="' + esc(o) + '">' + esc(o) + "</option>").join("");
      sel.addEventListener("change", applyFilter);
      bar.appendChild(sel);
    }
    if (m.file_changed) {
      bar.appendChild(el("span", "chip warn", "该文件当前已有改动生效"));
    }

    buildBulkFieldOptions();
    renderGrid();
  }

  function esc(text) {
    return String(text).replace(/[&<>"']/g, (c) => ({
      "&": "&amp;",
      "<": "&lt;",
      ">": "&gt;",
      '"': "&quot;",
      "'": "&#39;",
    }[c]));
  }

  function renderGrid() {
    const m = mod();
    const grid = $("moduleGrid");
    grid.innerHTML = "";
    if (!m) return;
    const limit = Math.min(state.shown, m.entries.length);
    for (let i = 0; i < limit; i++) grid.appendChild(buildCard(m, m.entries[i]));
    const more = $("moduleMore");
    if (m.entries.length > limit) {
      more.innerHTML = "";
      const btn = el("button", "btn sm ghost", "显示更多（还有 " + (m.entries.length - limit) + " 项）");
      btn.addEventListener("click", () => {
        state.shown += PAGE_SIZE;
        renderGrid();
        applyFilter();
      });
      more.appendChild(btn);
    } else {
      more.innerHTML = "";
    }
    updateCount();
    updateSel();
    applyFilter();
  }

  function summary(m, entry, edit) {
    const nums = entry.fields.filter((f) => f.kind === "int" || f.kind === "float");
    if (!nums.length) return entry.sub || "";
    return nums
      .slice(0, 4)
      .map((f) => f.label + " " + eff(entry, f, edit))
      .join("  ·  ");
  }

  function buildCard(m, entry) {
    const mid = m.info.id;
    const edit = editOf(mid, entry.key);
    const card = el("div", "mod-card" + (entryDirty(mid, entry.key) ? " on" : ""));
    card.dataset.key = entry.key;
    card.innerHTML =
      '<div class="mod-head">' +
      '<label class="mod-pick"><input type="checkbox" class="pick"></label>' +
      '<div class="mod-title"></div>' +
      '<button class="btn sm mod-edit-btn">编辑</button></div>' +
      '<div class="mod-sub mono"></div>' +
      '<div class="mod-summary"></div>';
    card.querySelector(".mod-title").textContent = entry.name;
    card.querySelector(".mod-sub").textContent = entry.sub || "";
    card.querySelector(".mod-summary").textContent = summary(m, entry, edit);
    const pick = card.querySelector(".pick");
    pick.checked = selOf(mid).has(entry.key);
    pick.addEventListener("change", () => {
      const set = selOf(mid);
      if (pick.checked) set.add(entry.key);
      else set.delete(entry.key);
      updateSel();
    });
    card.querySelector(".mod-edit-btn").addEventListener("click", () => openDetail(entry.key));
    return card;
  }

  function visibleCards() {
    return [...document.querySelectorAll("#moduleGrid .mod-card")].filter(
      (c) => c.style.display !== "none"
    );
  }

  function applyFilter() {
    const m = mod();
    if (!m) return;
    const q = $("moduleSearch").value.trim().toLowerCase();
    const only = $("moduleOnlyMod").checked;
    const active = {};
    document.querySelectorAll("#moduleFilters .module-filter").forEach((s) => {
      if (s.value) active[s.dataset.filter] = s.value;
    });
    document.querySelectorAll("#moduleGrid .mod-card").forEach((card) => {
      const entry = m.entries.find((e) => e.key === card.dataset.key);
      if (!entry) return;
      const text = (card.textContent || "").toLowerCase();
      let ok = !q || text.includes(q) || (entry.sub || "").toLowerCase().includes(q);
      if (ok) {
        for (const f of m.filters) {
          if (!active[f.id]) continue;
          const idx = m.filters.indexOf(f);
          if ((entry.tags[idx] || "") !== active[f.id]) {
            ok = false;
            break;
          }
        }
      }
      if (ok && only) ok = entryDirty(m.info.id, entry.key);
      card.style.display = ok ? "" : "none";
    });
    updateSel();
  }

  function updateCount() {
    const m = mod();
    if (!m) return;
    $("moduleCounter").textContent =
      "共 " + m.entries.length + " 项，已修改 " + (state.edits[m.info.id] ? Object.keys(state.edits[m.info.id]).length : 0) + " 项";
  }

  function updateSel() {
    const m = mod();
    if (!m) return;
    const set = selOf(m.info.id);
    const vis = visibleCards().map((c) => c.dataset.key);
    $("moduleSelCount").textContent = "已选 " + set.size + " 项";
    const all = $("moduleCheckAll");
    all.checked = vis.length > 0 && vis.every((k) => set.has(k));
    all.indeterminate = !all.checked && vis.some((k) => set.has(k));
    updateCount();
  }

  // ── 详情弹窗 ────────────────────────────────────────────
  function openDetail(key) {
    const m = mod();
    const entry = entryByKey(key);
    if (!m || !entry) return;
    state.modalKey = key;
    $("modModalTitle").textContent = entry.name;
    $("modModalSub").textContent = entry.sub || "";
    const body = $("modModalBody");
    body.innerHTML = "";
    const edit = editOf(m.info.id, key) || {};
    for (const f of entry.fields) {
      const row = el("div", "m-field");
      const label = el("label");
      label.textContent = f.label;
      if (f.hint) {
        const tip = el("span", "m-hint");
        tip.textContent = f.hint;
        label.appendChild(tip);
      }
      row.appendChild(label);
      let input;
      if (f.kind === "bool") {
        input = el("select", "m-select");
        input.innerHTML =
          '<option value="TRUE">是</option><option value="FALSE">否</option>';
        input.value = String(eff(entry, f, edit)).toUpperCase() === "TRUE" ? "TRUE" : "FALSE";
        input.addEventListener("change", () => {
          setEdit(m.info.id, key, f.id, input.value);
          refreshModalOriginals();
          refreshCard(key);
        });
      } else if (f.options && f.options.length) {
        input = el("select", "m-select");
        const cur = String(eff(entry, f, edit));
        input.innerHTML = f.options
          .map((o) => '<option value="' + esc(o) + '">' + esc(o) + "</option>")
          .join("");
        if (!f.options.includes(cur) && cur) {
          input.innerHTML = '<option value="' + esc(cur) + '">' + esc(cur) + "</option>" + input.innerHTML;
        }
        input.value = cur;
        input.addEventListener("change", () => {
          setEdit(m.info.id, key, f.id, input.value);
          refreshModalOriginals();
          refreshCard(key);
        });
      } else {
        input = el("input", "m-input");
        input.spellcheck = false;
        input.dataset.field = f.id;
        input.value = String(eff(entry, f, edit));
        input.addEventListener("input", () => {
          const raw = input.value.trim();
          if (f.kind === "text") setEdit(m.info.id, key, f.id, raw === "" ? null : raw);
          else {
            const n = num(raw);
            if (n === null) return;
            setEdit(m.info.id, key, f.id, n);
          }
          refreshModalOriginals();
          refreshCard(key);
        });
      }
      input.dataset.origField = f.id;
      row.appendChild(input);
      const orig = el("span", "m-orig mono");
      orig.dataset.origFor = f.id;
      orig.textContent = "原版 " + String(f.original);
      row.appendChild(orig);
      body.appendChild(row);
    }
    if (m.rebuild === "catalyst") {
      const note = el("p", "m-note");
      note.textContent = "改动价格或数值时，进度标记会自动同步重算。";
      body.appendChild(note);
    }
    $("modModalMask").classList.add("show");
  }

  function refreshModalOriginals() {
    // 弹窗里的「原版」标签始终显示原版值，不需要跟随编辑变化；
    // 这里只同步「是否已改」的高亮。
    const m = mod();
    const key = state.modalKey;
    if (!m || !key) return;
    const entry = entryByKey(key);
    const edit = editOf(m.info.id, key) || {};
    $("modModalBody")
      .querySelectorAll("[data-orig-field]")
      .forEach((input) => {
        const f = entry.fields.find((x) => x.id === input.dataset.origField);
        input.classList.toggle("changed", !!f && isChanged(entry, f, edit));
      });
  }

  function closeDetail() {
    $("modModalMask").classList.remove("show");
    state.modalKey = null;
  }

  function resetDetail() {
    const m = mod();
    const key = state.modalKey;
    if (!m || !key) return;
    if (state.edits[m.info.id]) {
      delete state.edits[m.info.id][key];
      if (!Object.keys(state.edits[m.info.id]).length) delete state.edits[m.info.id];
    }
    openDetail(key);
    refreshCard(key);
    E.updateDirty();
  }

  function refreshCard(key) {
    const m = mod();
    if (!m) return;
    const card = document.querySelector('#moduleGrid .mod-card[data-key="' + CSS.escape(key) + '"]');
    if (!card) return;
    const entry = entryByKey(key);
    const edit = editOf(m.info.id, key);
    card.classList.toggle("on", entryDirty(m.info.id, key));
    card.querySelector(".mod-summary").textContent = summary(m, entry, edit);
  }

  // ── 批量 ────────────────────────────────────────────────
  function batchFields() {
    const m = mod();
    if (!m) return [];
    const seen = [];
    for (const entry of m.entries) {
      for (const f of entry.fields) {
        if (!f.batch) continue;
        if (!seen.some((x) => x.id === f.id)) seen.push({ id: f.id, label: f.label });
      }
      if (seen.length > 8) break;
    }
    return seen;
  }

  function buildBulkFieldOptions() {
    const fields = batchFields();
    const sel = $("moduleBulkField");
    sel.innerHTML = fields
      .map((f) => '<option value="' + esc(f.id) + '">' + esc(f.label) + "</option>")
      .join("");
    const usable = fields.length > 0;
    sel.disabled = !usable;
    $("moduleBulkValue").disabled = !usable;
    $("moduleBulkSet").disabled = !usable;
    $("moduleBulkMul").disabled = !usable;
    $("moduleBulkReset").disabled = !usable;
  }

  function bulkApply(mode) {
    const m = mod();
    if (!m) return;
    const fieldId = $("moduleBulkField").value;
    const raw = $("moduleBulkValue").value.trim();
    const factor = num(raw);
    if (mode !== "reset" && factor === null) {
      E.toast("请先填写批量数值", "bad");
      return;
    }
    let count = 0;
    for (const key of selOf(m.info.id)) {
      const entry = entryByKey(key);
      if (!entry) continue;
      const f = entry.fields.find((x) => x.id === fieldId && x.batch);
      if (!f) continue;
      if (mode === "reset") {
        setEdit(m.info.id, key, fieldId, null);
      } else if (mode === "set") {
        setEdit(m.info.id, key, fieldId, factor);
      } else {
        const base = num(eff(entry, f, editOf(m.info.id, key)));
        if (base === null) continue;
        const target = f.kind === "int" ? Math.round(base * factor) : base * factor;
        setEdit(m.info.id, key, fieldId, target);
      }
      refreshCard(key);
      count++;
    }
    if (state.modalKey) openDetail(state.modalKey);
    updateCount();
    E.updateDirty();
    E.toast((mode === "reset" ? "已恢复原版 " : "已处理 ") + count + " 项");
  }

  // ── 事件绑定 ────────────────────────────────────────────
  function bind() {
    $("moduleSearch").addEventListener("input", () => {
      state.shown = PAGE_SIZE;
      renderGrid();
    });
    $("moduleOnlyMod").addEventListener("change", applyFilter);
    $("moduleCheckAll").addEventListener("change", () => {
      const m = mod();
      if (!m) return;
      const set = selOf(m.info.id);
      const on = $("moduleCheckAll").checked;
      for (const card of visibleCards()) {
        if (on) set.add(card.dataset.key);
        else set.delete(card.dataset.key);
        const cb = card.querySelector(".pick");
        if (cb) cb.checked = on;
      }
      updateSel();
    });
    $("moduleInvert").addEventListener("click", () => {
      const m = mod();
      if (!m) return;
      const set = selOf(m.info.id);
      for (const card of visibleCards()) {
        const k = card.dataset.key;
        if (set.has(k)) set.delete(k);
        else set.add(k);
        const cb = card.querySelector(".pick");
        if (cb) cb.checked = set.has(k);
      }
      updateSel();
    });
    $("moduleCheckNone").addEventListener("click", () => {
      const m = mod();
      if (!m) return;
      selOf(m.info.id).clear();
      document.querySelectorAll("#moduleGrid .pick").forEach((cb) => (cb.checked = false));
      updateSel();
    });
    $("moduleBulkSet").addEventListener("click", () => bulkApply("set"));
    $("moduleBulkMul").addEventListener("click", () => bulkApply("mul"));
    $("moduleBulkReset").addEventListener("click", () => bulkApply("reset"));
    $("moduleResetAll").addEventListener("click", () => {
      const m = mod();
      if (!m) return;
      delete state.edits[m.info.id];
      renderGrid();
      E.updateDirty();
      E.toast("已还原本模块的全部编辑");
    });
    $("moduleDiff").addEventListener("click", () => E.showFileDiff(mod()?.info.file));

    $("modModalClose").addEventListener("click", closeDetail);
    $("modModalDone").addEventListener("click", closeDetail);
    $("modModalReset").addEventListener("click", resetDetail);
    $("modModalMask").addEventListener("click", (e) => {
      if (e.target === $("modModalMask")) closeDetail();
    });
    document.addEventListener("keydown", (e) => {
      if (e.key === "Escape" && $("modModalMask").classList.contains("show")) closeDetail();
    });
  }

  async function init() {
    bind();
    try {
      state.infos = await invoke("list_modules", { gameDir: E.state.gameDir });
    } catch (err) {
      console.error(err);
      return;
    }
    await buildNav();
    if (state.active && state.infos.some((i) => i.id === state.active)) {
      openModule(state.active);
    }
  }

  window.MODULES = {
    init,
    collectEdits,
    targets,
    dirty,
    exportState,
    hydrate,
    openModule,
    refresh: init,
  };
})();
