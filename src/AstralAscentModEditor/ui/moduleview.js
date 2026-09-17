// 通用「数据模块」视图工厂。
//
// 一个模块 = 一个视图对象：卡片头（中文名 / 数据文件 / 说明）+ 工具栏
// （搜索 / 筛选 / 只看已修改）+ 批量条（仅当模块有可批量字段）+ 条目卡片网格
// + 详情弹窗。全部字段都由后端 list_module 描述，前端不含任何按模块硬编码的字段表。
//
// 复用方：
//   - config.js   角色起始配置（start_values）
//   - spells.js   法术调整（spells）
//   - botanist.js 植物商人（botanist）
//   - auras.js    光环池（auras）
//   - other.js    其他 24 个模块（collapsible 折叠卡片）
//
// 复合字符串（法术书 / 水豚 / 各档价格）的整串重建与提交由 state.js 统一处理，
// 这里只负责把编辑写进 MSTATE。
(function () {
  "use strict";

  const E = window.EDITOR;
  const M = window.MSTATE;
  const $ = (id) => document.getElementById(id);
  const PAGE_SIZE = 120;

  function el(tag, cls, html) {
    const node = document.createElement(tag);
    if (cls) node.className = cls;
    if (html !== undefined) node.innerHTML = html;
    return node;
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

  const isNumKind = (k) => k === "int" || k === "float";

  // ── 搜索下拉（法术 / 光环 ID 选择） ──────────────────────
  //
  // 值始终是数字 ID；显示的是本地化名称。支持：
  //   · 点开看全部候选（上限 200 条，其余靠输入收窄）
  //   · 按名称片段或 ID 过滤
  //   · 直接输入纯数字 ID
  //   · 输入的名称完全匹配时按名称落值
  function searchSelect(items, value, onChange) {
    const wrap = el("div", "ss");
    const input = el("input", "ss-input");
    input.spellcheck = false;
    const panel = el("div", "ss-panel");
    panel.hidden = true;
    wrap.append(input, panel);

    let current = value === null || value === undefined ? "" : Number(value);
    let opened = false;
    const byId = new Map(items.map((it) => [Number(it.id), it.name]));

    function label(id) {
      if (id === "" || id === null || id === undefined) return "";
      return byId.has(Number(id)) ? byId.get(Number(id)) : String(id);
    }
    function sync() {
      input.value = label(current);
    }
    function showPanel() {
      if (opened) return;
      opened = true;
      renderPanel();
      panel.hidden = false;
    }
    function hidePanel() {
      opened = false;
      panel.hidden = true;
    }
    function commit(id) {
      current = Number(id);
      sync();
      hidePanel();
      onChange(current);
    }
    function renderPanel() {
      const q = input.value.trim().toLowerCase();
      const list = q
        ? items.filter((it) => it.name.toLowerCase().includes(q) || String(it.id) === q)
        : items;
      panel.innerHTML = "";
      if (!list.length) {
        panel.appendChild(el("div", "ss-empty", "没有匹配项；可直接填数字 ID"));
        return;
      }
      for (const it of list.slice(0, 200)) {
        const row = el("div", "ss-item" + (Number(it.id) === current ? " on" : ""));
        row.innerHTML = '<span class="ss-name"></span><span class="ss-id mono"></span>';
        row.querySelector(".ss-name").textContent = it.name;
        row.querySelector(".ss-id").textContent = it.id;
        // 用 mousedown + preventDefault，避免输入框先失焦导致点击丢失。
        row.addEventListener("mousedown", (e) => {
          e.preventDefault();
          commit(it.id);
        });
        panel.appendChild(row);
      }
      if (list.length > 200) {
        panel.appendChild(
          el("div", "ss-empty", "还有 " + (list.length - 200) + " 项，继续输入以缩小范围")
        );
      }
    }

    input.addEventListener("focus", () => {
      input.select();
      showPanel();
    });
    input.addEventListener("input", showPanel);
    input.addEventListener("blur", () => {
      const text = input.value.trim();
      const hit = items.find((it) => it.name === text);
      if (hit) {
        if (Number(hit.id) !== current) commit(hit.id);
        else sync();
        return;
      }
      if (/^\d+$/.test(text)) {
        const id = Number(text);
        if (id !== current) commit(id);
        else sync();
        return;
      }
      sync();
    });
    input.addEventListener("keydown", (e) => {
      if (e.key === "Enter") {
        e.preventDefault();
        input.blur();
      } else if (e.key === "Escape") {
        hidePanel();
        input.blur();
      }
    });

    sync();
    return wrap;
  }

  // ── 视图上下文 ──────────────────────────────────────────
  //
  // 字段控件与详情弹窗只依赖三样东西：模块 id、下拉候选、卡片刷新回调。
  // 抽成 ctx 后，外部页面（初始配置的角色卡、植物商人的快捷按钮）也能复用，
  // 不必自己再写一套输入控件。
  function context(mid, refresh) {
    return {
      id: mid,
      get options() {
        return M.state.options || { spells: [], relics: [] };
      },
      refreshCard: refresh || function () {},
    };
  }

  // ── 详情弹窗（全局单例） ────────────────────────────────
  let modalView = null;
  let modalKey = null;
  let modalMask = null;

  function ensureModal() {
    if (modalMask) return modalMask;
    modalMask = el("div", "modal-mask");
    modalMask.id = "mvModalMask";
    modalMask.innerHTML =
      '<div class="modal">' +
      '<h3 id="mvModalTitle">详情</h3>' +
      '<div class="m-sub mono" id="mvModalSub"></div>' +
      '<div id="mvModalBody"></div>' +
      '<div class="m-foot">' +
      '<button class="btn ghost" id="mvModalReset">恢复原版</button>' +
      '<span style="flex:1"></span>' +
      '<button class="btn ghost" id="mvModalClose">取消</button>' +
      '<button class="btn primary" id="mvModalDone">完成</button>' +
      "</div></div>";
    document.body.appendChild(modalMask);
    modalMask.querySelector("#mvModalClose").addEventListener("click", closeDetail);
    modalMask.querySelector("#mvModalDone").addEventListener("click", closeDetail);
    modalMask.querySelector("#mvModalReset").addEventListener("click", () => {
      if (!modalView || !modalKey) return;
      M.clearEntry(modalView.id, modalKey);
      modalView.refreshCard(modalKey);
      openDetail(modalView, modalKey);
    });
    modalMask.addEventListener("click", (e) => {
      if (e.target === modalMask) closeDetail();
    });
    document.addEventListener("keydown", (e) => {
      if (e.key === "Escape" && modalMask.classList.contains("show")) closeDetail();
    });
    return modalMask;
  }

  function closeDetail() {
    if (!modalMask) return;
    modalMask.classList.remove("show");
    modalView = null;
    modalKey = null;
  }

  function openDetail(view, key) {
    const m = M.mod(view.id);
    const entry = M.entryOf(view.id, key);
    if (!m || !entry) return;
    modalView = view;
    modalKey = key;
    ensureModal();
    $("mvModalTitle").textContent = entry.name;
    $("mvModalSub").textContent = entry.sub || "";
    const body = $("mvModalBody");
    body.innerHTML = "";

    const groups = groupFields(entry.fields);
    for (const g of groups) {
      if (g.name) body.appendChild(el("div", "mv-modal-group", esc(g.name)));
      for (const f of g.fields) {
        const row = el("div", "m-field");
        const label = el("label");
        label.textContent = f.label;
        if (f.hint) {
          const tip = el("span", "m-hint");
          tip.textContent = f.hint;
          label.appendChild(tip);
        }
        row.appendChild(label);
        row.appendChild(
          buildControl(view, entry, f, () => {
            openDetail(view, key);
            view.refreshCard(key);
          })
        );
        const orig = el("span", "m-orig mono");
        orig.textContent = "原版 " + String(f.original);
        row.appendChild(orig);
        body.appendChild(row);
      }
    }
    if (m.rebuild === "catalyst") {
      body.appendChild(
        el("p", "m-note", "改动价格或数值时，进度标记会自动同步重算。")
      );
    } else if (m.rebuild === "spellbook" || m.rebuild === "capybara" || m.rebuild === "prices") {
      body.appendChild(
        el("p", "m-note", "该模块的多个字段同属一条复合字符串，保存时会整体重建后写回。")
      );
    }
    modalMask.classList.add("show");
  }

  /** 按 f.group 把字段分组，空组名的不显示小标题。 */
  function groupFields(fields) {
    const out = [];
    for (const f of fields) {
      const name = f.group || "";
      let g = out.find((x) => x.name === name);
      if (!g) {
        g = { name, fields: [] };
        out.push(g);
      }
      g.fields.push(f);
    }
    return out;
  }

  /** 单个字段的输入控件。 */
  function buildControl(view, entry, f, onDone) {
    const mid = view.id;
    const edit = M.editOf(mid, entry.key);
    const cur = M.eff(entry, f, edit);

    if (f.option_source === "spell" || f.option_source === "relic") {
      const items = f.option_source === "spell" ? view.options.spells : view.options.relics;
      return searchSelect(items, cur, (id) => {
        M.setEdit(mid, entry.key, f.id, id);
        onDone();
      });
    }

    if (f.kind === "bool") {
      const sel = el("select", "m-select");
      sel.innerHTML = '<option value="TRUE">是</option><option value="FALSE">否</option>';
      sel.value = String(cur).toUpperCase() === "TRUE" ? "TRUE" : "FALSE";
      sel.addEventListener("change", () => {
        M.setEdit(mid, entry.key, f.id, sel.value);
        onDone();
      });
      return sel;
    }

    if (f.options && f.options.length) {
      const sel = el("select", "m-select");
      const text = String(cur);
      sel.innerHTML = f.options
        .map((o) => '<option value="' + esc(o) + '">' + esc(o) + "</option>")
        .join("");
      if (text && !f.options.includes(text)) {
        sel.innerHTML =
          '<option value="' + esc(text) + '">' + esc(text) + "</option>" + sel.innerHTML;
      }
      sel.value = text;
      sel.addEventListener("change", () => {
        M.setEdit(mid, entry.key, f.id, sel.value);
        onDone();
      });
      return sel;
    }

    const input = el("input", "m-input");
    input.spellcheck = false;
    input.value = String(cur);
    input.addEventListener("input", () => {
      const raw = input.value.trim();
      if (isNumKind(f.kind)) {
        const n = M.num(raw);
        if (n === null) return;
        M.setEdit(mid, entry.key, f.id, n);
      } else {
        M.setEdit(mid, entry.key, f.id, raw === "" ? null : raw);
      }
      input.classList.toggle("changed", M.isChanged(entry, f, M.editOf(mid, entry.key)));
      onDone();
    });
    return input;
  }

  /** 卡片上直接渲染的紧凑控件（不重建整卡，避免输入时丢焦点）。 */
  function buildInline(view, entry, f) {
    const mid = view.id;
    const edit = M.editOf(mid, entry.key);
    const cur = M.eff(entry, f, edit);
    const box = el("div", "mv-f" + (M.isChanged(entry, f, edit) ? " on" : ""));
    box.appendChild(el("span", "mv-f-label", esc(f.label)));

    if (f.option_source === "spell" || f.option_source === "relic") {
      const items = f.option_source === "spell" ? view.options.spells : view.options.relics;
      box.appendChild(
        searchSelect(items, cur, (id) => {
          M.setEdit(mid, entry.key, f.id, id);
          view.refreshCard(entry.key);
        })
      );
      return box;
    }

    const input = el("input", "mv-input");
    input.spellcheck = false;
    if (isNumKind(f.kind)) {
      input.type = "number";
      input.step = f.kind === "int" ? "1" : "0.05";
    }
    input.value = String(cur);
    input.title = f.hint || "";
    input.addEventListener("input", () => {
      const raw = input.value.trim();
      if (isNumKind(f.kind)) {
        const n = M.num(raw);
        if (n === null) return;
        M.setEdit(mid, entry.key, f.id, n);
      } else {
        M.setEdit(mid, entry.key, f.id, raw === "" ? null : raw);
      }
      box.classList.toggle("on", M.isChanged(entry, f, M.editOf(mid, entry.key)));
      view.refreshCard(entry.key);
    });
    box.appendChild(input);
    return box;
  }

  // ── 视图 ────────────────────────────────────────────────
  function create(mid, opts) {
    opts = opts || {};
    const view = {
      id: mid,
      host: typeof opts.host === "string" ? $(opts.host) : opts.host,
      collapsible: !!opts.collapsible,
      titleOverride: opts.title || "",
      options: { spells: [], relics: [] },
      mounted: false,
      expanded: !opts.collapsible,
      q: "",
      only: false,
      filters: {},
      shown: PAGE_SIZE,
      root: null,
    };

    function data() {
      return M.mod(mid);
    }

    function summary(entry, edit) {
      const nums = entry.fields.filter((f) => !f.inline && isNumKind(f.kind));
      if (!nums.length) return entry.sub || "";
      return nums
        .slice(0, 4)
        .map((f) => f.label + " " + M.eff(entry, f, edit))
        .join("  ·  ");
    }

    function buildCard(entry) {
      const edit = M.editOf(mid, entry.key);
      const card = el("div", "mod-card" + (M.entryDirty(mid, entry.key) ? " on" : ""));
      card.dataset.key = entry.key;
      const head = el("div", "mod-head");
      if (data().info.batch) {
        const pick = el("label", "mod-pick");
        const cb = el("input");
        cb.type = "checkbox";
        cb.checked = M.selOf(mid).has(entry.key);
        cb.addEventListener("change", () => {
          const set = M.selOf(mid);
          if (cb.checked) set.add(entry.key);
          else set.delete(entry.key);
          updateSel();
        });
        pick.appendChild(cb);
        head.appendChild(pick);
      }
      const title = el("div", "mod-title");
      title.textContent = entry.name;
      head.appendChild(title);
      const editBtn = el("button", "btn sm ghost", "编辑");
      editBtn.addEventListener("click", () => openDetail(view, entry.key));
      head.appendChild(editBtn);
      card.appendChild(head);

      if (entry.sub) {
        const sub = el("div", "mod-sub mono");
        sub.textContent = entry.sub;
        card.appendChild(sub);
      }

      const inlineFields = entry.fields.filter((f) => f.inline);
      if (inlineFields.length) {
        const groups = groupFields(inlineFields);
        for (const g of groups) {
          const box = el("div", "mv-group");
          if (g.name) box.appendChild(el("div", "mv-group-name", esc(g.name)));
          const row = el("div", "mv-fields");
          for (const f of g.fields) row.appendChild(buildInline(view, entry, f));
          box.appendChild(row);
          card.appendChild(box);
        }
      } else {
        const sum = el("div", "mod-summary");
        sum.textContent = summary(entry, edit);
        card.appendChild(sum);
      }
      return card;
    }

    function visibleCards() {
      if (!view.root) return [];
      return [...view.root.querySelectorAll(".mod-card")].filter(
        (c) => c.style.display !== "none"
      );
    }

    function applyFilter() {
      const m = data();
      if (!m || !view.root) return;
      const q = view.q.trim().toLowerCase();
      for (const card of view.root.querySelectorAll(".mod-card")) {
        const entry = m.entries.find((e) => e.key === card.dataset.key);
        if (!entry) continue;
        let ok = !q || (card.textContent || "").toLowerCase().includes(q);
        if (ok) {
          for (const f of m.filters) {
            const want = view.filters[f.id];
            if (!want) continue;
            const idx = m.filters.indexOf(f);
            if ((entry.tags[idx] || "") !== want) {
              ok = false;
              break;
            }
          }
        }
        if (ok && view.only) ok = M.entryDirty(mid, entry.key);
        card.style.display = ok ? "" : "none";
      }
      updateSel();
    }

    function updateSel() {
      const m = data();
      if (!m || !view.root) return;
      const set = M.selOf(mid);
      const vis = visibleCards().map((c) => c.dataset.key);
      const selCount = view.root.querySelector(".mv-selcount");
      if (selCount) selCount.textContent = "已选 " + set.size + " 项";
      const all = view.root.querySelector(".mv-checkall");
      if (all) {
        all.checked = vis.length > 0 && vis.every((k) => set.has(k));
        all.indeterminate = !all.checked && vis.some((k) => set.has(k));
      }
      const counter = view.root.querySelector(".mv-counter");
      if (counter) {
        counter.textContent =
          "共 " + m.entries.length + " 项，已修改 " + M.dirtyCount(mid) + " 项";
      }
      const badge = view.root.querySelector(".mv-count-badge");
      if (badge) badge.textContent = m.entries.length;
    }

    function renderGrid() {
      const m = data();
      const grid = view.root.querySelector(".mv-grid");
      if (!m || !grid) return;
      grid.innerHTML = "";
      const limit = Math.min(view.shown, m.entries.length);
      for (let i = 0; i < limit; i++) grid.appendChild(buildCard(m.entries[i]));
      const more = view.root.querySelector(".mv-more");
      more.innerHTML = "";
      if (m.entries.length > limit) {
        const btn = el(
          "button",
          "btn sm ghost",
          "显示更多（还有 " + (m.entries.length - limit) + " 项）"
        );
        btn.addEventListener("click", () => {
          view.shown += PAGE_SIZE;
          renderGrid();
        });
        more.appendChild(btn);
      }
      applyFilter();
      updateSel();
    }

    function batchFields() {
      const m = data();
      if (!m) return [];
      const seen = [];
      for (const entry of m.entries) {
        for (const f of entry.fields) {
          if (!f.batch) continue;
          if (!seen.some((x) => x.id === f.id)) seen.push({ id: f.id, label: f.label });
        }
        if (seen.length > 12) break;
      }
      return seen;
    }

    function bulkApply(mode) {
      const m = data();
      if (!m) return;
      const fieldId = view.root.querySelector(".mv-bulk-field").value;
      const raw = view.root.querySelector(".mv-bulk-value").value.trim();
      const factor = M.num(raw);
      if (mode !== "reset" && factor === null) {
        E.toast("请先填写批量数值", "bad");
        return;
      }
      let count = 0;
      for (const key of M.selOf(mid)) {
        const entry = M.entryOf(mid, key);
        if (!entry) continue;
        const f = entry.fields.find((x) => x.id === fieldId && x.batch);
        if (!f) continue;
        if (mode === "reset") {
          M.setEdit(mid, key, fieldId, null);
        } else if (mode === "set") {
          M.setEdit(mid, key, fieldId, factor);
        } else {
          const base = M.num(M.eff(entry, f, M.editOf(mid, key)));
          if (base === null) continue;
          M.setEdit(mid, key, fieldId, f.kind === "int" ? Math.round(base * factor) : base * factor);
        }
        count++;
      }
      renderGrid();
      E.updateDirty();
      E.toast((mode === "reset" ? "已恢复原版 " : "已处理 ") + count + " 项");
    }

    function buildBulkBar(m) {
      const bar = el("div", "bulk-bar");
      bar.innerHTML =
        '<label class="check-label"><input type="checkbox" class="mv-checkall">全选</label>' +
        '<button class="btn sm ghost mv-invert">反选</button>' +
        '<button class="btn sm ghost mv-checknone">清空</button>' +
        '<span class="bulk-count mv-selcount">已选 0 项</span>' +
        '<span class="bulk-sep"></span>' +
        '<span class="bulk-label">批量</span>' +
        '<select class="select mv-bulk-field"></select>' +
        '<input class="num-input mv-bulk-value" type="number" placeholder="数值">' +
        '<button class="btn sm mv-bulk-set">设为</button>' +
        '<button class="btn sm ghost mv-bulk-mul">乘</button>' +
        '<button class="btn sm ghost mv-bulk-reset">恢复原版</button>';

      const fields = batchFields();
      const sel = bar.querySelector(".mv-bulk-field");
      sel.innerHTML = fields
        .map((f) => '<option value="' + esc(f.id) + '">' + esc(f.label) + "</option>")
        .join("");
      const usable = fields.length > 0;
      for (const q of [".mv-bulk-field", ".mv-bulk-value", ".mv-bulk-set", ".mv-bulk-mul", ".mv-bulk-reset"]) {
        bar.querySelector(q).disabled = !usable;
      }

      bar.querySelector(".mv-checkall").addEventListener("change", (e) => {
        const set = M.selOf(mid);
        for (const card of visibleCards()) {
          if (e.target.checked) set.add(card.dataset.key);
          else set.delete(card.dataset.key);
          const cb = card.querySelector(".pick");
          if (cb) cb.checked = e.target.checked;
        }
        updateSel();
      });
      bar.querySelector(".mv-invert").addEventListener("click", () => {
        const set = M.selOf(mid);
        for (const card of visibleCards()) {
          const k = card.dataset.key;
          if (set.has(k)) set.delete(k);
          else set.add(k);
          const cb = card.querySelector(".pick");
          if (cb) cb.checked = set.has(k);
        }
        updateSel();
      });
      bar.querySelector(".mv-checknone").addEventListener("click", () => {
        M.selOf(mid).clear();
        if (view.root) {
          view.root.querySelectorAll(".pick").forEach((cb) => (cb.checked = false));
        }
        updateSel();
      });
      bar.querySelector(".mv-bulk-set").addEventListener("click", () => bulkApply("set"));
      bar.querySelector(".mv-bulk-mul").addEventListener("click", () => bulkApply("mul"));
      bar.querySelector(".mv-bulk-reset").addEventListener("click", () => bulkApply("reset"));
      return bar;
    }

    function render() {
      const m = data();
      const info = m ? m.info : M.info(mid);
      if (!view.host) return;
      view.host.innerHTML = "";
      if (!info) {
        view.host.appendChild(el("div", "card", '<div class="empty">正在读取…</div>'));
        return;
      }
      const card = el("div", "card" + (view.collapsible ? " mv-collapsible" : ""));
      card.dataset.module = mid;
      view.root = card;

      const head = el("div", "card-head");
      const h2 = el("h2");
      h2.textContent = view.titleOverride || info.title;
      const file = el("span", "module-file mono");
      file.textContent = info.file;
      h2.appendChild(file);
      if (view.collapsible) {
        const badge = el("span", "chip mv-count-badge");
        badge.textContent = info.count;
        h2.appendChild(badge);
      }
      head.appendChild(h2);
      const actions = el("div", "card-actions");
      if (m && m.info.batch) {
        actions.appendChild(el("span", "counter mv-counter"));
      }
      const diff = el("button", "btn sm ghost", "查看差异");
      diff.addEventListener("click", () => E.showFileDiff(info.file));
      actions.appendChild(diff);
      for (const extra of opts.extraActions || []) {
        const btn = el("button", "btn sm" + (extra.ghost ? " ghost" : ""), extra.label);
        btn.addEventListener("click", () => extra.onClick(view));
        actions.appendChild(btn);
      }
      if (view.collapsible) {
        const toggle = el("button", "btn sm ghost mv-toggle", view.expanded ? "收起" : "展开");
        toggle.addEventListener("click", () => {
          view.expanded = !view.expanded;
          if (view.expanded) {
            view.shown = PAGE_SIZE;
            view.mount();
          } else {
            render();
          }
        });
        actions.appendChild(toggle);
      }
      head.appendChild(actions);
      card.appendChild(head);

      const desc = el("p", "card-desc");
      desc.textContent = info.desc;
      card.appendChild(desc);
      if (opts.hint) card.appendChild(el("p", "hint", opts.hint));

      const body = el("div", "mv-body");
      body.hidden = !view.expanded;
      card.appendChild(body);
      view.host.appendChild(card);

      // 折叠状态下只画头部，展开时再读数据（24 个模块一次性全读会很慢）。
      if (!m) {
        if (view.collapsible && !view.expanded) return;
        body.appendChild(el("div", "empty", "正在读取…"));
        return;
      }

      const bar = el("div", "toolbar");
      const search = el("input", "search-input");
      search.placeholder = "搜索：名称 / 原始键…";
      search.value = view.q;
      search.addEventListener("input", () => {
        view.q = search.value;
        view.shown = PAGE_SIZE;
        renderGrid();
      });
      bar.appendChild(search);
      for (const f of m.filters) {
        const sel = el("select", "select");
        sel.innerHTML =
          '<option value="">' + esc(f.label) + "：全部</option>" +
          f.options.map((o) => '<option value="' + esc(o) + '">' + esc(o) + "</option>").join("");
        sel.value = view.filters[f.id] || "";
        sel.addEventListener("change", () => {
          view.filters[f.id] = sel.value;
          applyFilter();
        });
        bar.appendChild(sel);
      }
      const only = el("label", "check-label");
      only.innerHTML = '<input type="checkbox">只看已修改';
      only.querySelector("input").checked = view.only;
      only.querySelector("input").addEventListener("change", (e) => {
        view.only = e.target.checked;
        applyFilter();
      });
      bar.appendChild(only);
      if (!m.info.batch) bar.appendChild(el("span", "counter mv-counter"));
      if (m.file_changed) bar.appendChild(el("span", "chip warn", "该文件当前已有改动生效"));
      body.appendChild(bar);

      if (m.info.batch) body.appendChild(buildBulkBar(m));

      body.appendChild(el("div", "mod-grid mv-grid"));
      body.appendChild(el("div", "mv-more"));

      const foot = el("div", "mv-foot");
      const reset = el("button", "btn sm ghost", "还原本模块的全部编辑");
      reset.addEventListener("click", () => {
        M.clearModule(mid);
        M.selOf(mid).clear();
        renderGrid();
        E.toast("已还原本模块的全部编辑");
      });
      foot.appendChild(reset);
      body.appendChild(foot);

      renderGrid();
    }

    view.refreshCard = function (key) {
      const m = data();
      if (!m || !view.root) return;
      const card = view.root.querySelector('.mod-card[data-key="' + CSS.escape(key) + '"]');
      if (!card) return;
      const entry = M.entryOf(mid, key);
      if (!entry) return;
      card.classList.toggle("on", M.entryDirty(mid, key));
      const sum = card.querySelector(".mod-summary");
      if (sum) sum.textContent = summary(entry, M.editOf(mid, key));
      card.querySelectorAll(".mv-f").forEach((box, idx) => {
        const f = entry.fields.filter((x) => x.inline)[idx];
        if (f) box.classList.toggle("on", M.isChanged(entry, f, M.editOf(mid, key)));
      });
      updateSel();
    };

    view.mount = async function () {
      if (!view.host) return;
      // 折叠卡片在未展开时只画头部，不读数据。
      if (view.collapsible && !view.expanded) {
        render();
        return;
      }
      if (!view.mounted || !data()) {
        if (!data()) {
          view.host.innerHTML = '<div class="card"><div class="empty">正在读取…</div></div>';
        }
        try {
          await M.load(mid);
          await M.loadOptions();
          view.options = M.state.options || { spells: [], relics: [] };
        } catch (err) {
          view.host.innerHTML = "";
          E.toast("读取模块失败：" + err, "bad");
          return;
        }
        view.mounted = true;
      }
      render();
    };

    view.refresh = function () {
      if (view.mounted) render();
    };

    view.setTitle = function (text) {
      view.titleOverride = text;
    };

    return view;
  }

  // ── 供外部页面复用的小组件 ──────────────────────────────

  /**
   * 单条条目的独立卡片（不含批量勾选框），用于「初始配置」里每角色一张卡。
   * `opts.compact` 为真时不显示原始键，只留中文名与字段。
   */
  function entryCard(ctx, entry, opts) {
    opts = opts || {};
    const edit = M.editOf(ctx.id, entry.key);
    const card = el("div", "mod-card mv-solo" + (M.entryDirty(ctx.id, entry.key) ? " on" : ""));
    card.dataset.key = entry.key;

    const head = el("div", "mod-head");
    const title = el("div", "mod-title");
    title.textContent = entry.name;
    head.appendChild(title);
    if (entry.sub && !opts.compact) {
      const sub = el("span", "mod-sub-inline mono");
      sub.textContent = entry.sub;
      head.appendChild(sub);
    }
    const editBtn = el("button", "btn sm ghost", "编辑");
    editBtn.addEventListener("click", () => openDetail(ctx, entry.key));
    head.appendChild(editBtn);
    card.appendChild(head);

    const groups = groupFields(entry.fields.filter((f) => f.inline));
    for (const g of groups) {
      const box = el("div", "mv-group");
      if (g.name) box.appendChild(el("div", "mv-group-name", esc(g.name)));
      const row = el("div", "mv-fields");
      for (const f of g.fields) row.appendChild(buildInline(ctx, entry, f));
      box.appendChild(row);
      card.appendChild(box);
    }
    return card;
  }

  window.MVIEW = {
    create,
    context,
    entryCard,
    openDetail,
    searchSelect,
    esc,
    el,
  };
})();
