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
  //   · 点开看候选（一次最多列 SS_LIMIT 条，其余靠输入收窄）
  //   · **输入时立刻按已输入文本刷新候选**（清空则回到全部候选）
  //   · 按名称片段或 ID 过滤
  //   · 直接输入纯数字 ID
  //   · 输入的名称完全匹配时按名称落值
  const SS_LIMIT = 20;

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
      opened = true;
      panel.hidden = false;
      renderPanel();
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
      for (const it of list.slice(0, SS_LIMIT)) {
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
      if (list.length > SS_LIMIT) {
        panel.appendChild(
          el(
            "div",
            "ss-empty",
            "共 " + list.length + " 项，仅显示前 " + SS_LIMIT + " 项；继续输入以缩小范围"
          )
        );
      }
    }

    input.addEventListener("focus", () => {
      input.select();
      showPanel();
    });
    // 关键：输入即重画候选。原实现走 showPanel()，而它在面板已展开时会提前返回，
    // 于是「打了字但候选列表不动」——必须每次输入都重新渲染。
    input.addEventListener("input", () => {
      if (!opened) showPanel();
      else renderPanel();
    });
    input.addEventListener("blur", () => {
      const text = input.value.trim();
      const hit = items.find((it) => it.name === text);
      if (hit) {
        if (Number(hit.id) !== current) commit(hit.id);
        else sync();
      } else if (/^\d+$/.test(text)) {
        const id = Number(text);
        if (id !== current) commit(id);
        else sync();
      } else {
        sync();
      }
      // 失焦就收起面板，否则点到别处时候选列表会一直浮在界面上。
      hidePanel();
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
      '<div class="modal mv-modal">' +
      '<div class="modal-head">' +
      '<div class="modal-head-text">' +
      '<h3 id="mvModalTitle">详情</h3>' +
      '<div class="m-sub mono" id="mvModalSub"></div>' +
      "</div>" +
      "</div>" +
      '<div class="modal-body" id="mvModalBody"></div>' +
      '<div class="modal-foot">' +
      '<button class="btn ghost foot-lead" id="mvModalReset">恢复原版</button>' +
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
        // 已改动的行整行高亮，避免在几十个字段里靠肉眼找哪个被改过
        const changed = M.isChanged(entry, f, M.editOf(view.id, entry.key));
        const row = el("div", "m-field" + (changed ? " on" : ""));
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
        // 「原版 X」做成带标签的胶囊：标签与数值分色，扫一眼就能和输入框区分开
        const orig = el("span", "m-orig");
        const origKey = el("i");
        origKey.textContent = "原版";
        const origVal = el("b");
        origVal.textContent = f.original === null || f.original === undefined || f.original === ""
          ? "（空）"
          : String(f.original);
        orig.appendChild(origKey);
        orig.appendChild(origVal);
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
      // 只有「模块支持批量」且「该条目本身有可批量字段」的卡片才能勾选。
      // 例如法术调整里的 6 个特性法术（招牌法术）没有法力消耗，不该被批量改到。
      const selectable = data().info.batch && entry.fields.some((f) => f.batch);
      card.dataset.selectable = selectable ? "1" : "0";
      const head = el("div", "mod-head");
      if (data().info.batch) {
        const pick = el("label", "mod-pick");
        const cb = el("input");
        cb.type = "checkbox";
        // 必须有 pick 类：全选 / 反选 / 清空要靠 `.pick` 找回卡片上的勾选框
        // 才能同步视觉状态（旧附魔页同样用 .pick）。
        cb.className = "pick";
        cb.checked = selectable && M.selOf(mid).has(entry.key);
        if (!selectable) {
          cb.disabled = true;
          cb.title = "该条目没有可批量修改的字段，不参与批量选择";
        }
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

      // 后端给出的人话说明（目前只有光环池：把语义标签拼成游戏内的效果描述），
      // 搜索框按 card.textContent 过滤，所以这段描述也能被搜到。
      if (entry.desc) {
        const desc = el("div", "mod-desc");
        desc.textContent = entry.desc;
        card.appendChild(desc);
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

    /**
     * 条目的搜索文本（小写，首次访问时算好挂在 entry 上）。
     *
     * 只含**静态内容**：名称 / 副标题 / 说明 / 字段标签与分组 / 原版值。
     * 特意不含「当前编辑值」—— 一是编辑值每敲一下都变，缓存就失效了；二是
     * 「按刚输入的数字搜到这条」本来就不是用户想要的搜索语义。
     */
    function entryText(entry) {
      if (entry._searchText !== undefined) return entry._searchText;
      const parts = [entry.name, entry.sub || "", entry.desc || ""];
      for (const f of entry.fields) {
        parts.push(f.label);
        if (f.group) parts.push(f.group);
        if (f.original !== null && f.original !== undefined && f.original !== "") {
          parts.push(String(f.original));
        }
      }
      entry._searchText = parts.join(" ").toLowerCase();
      return entry._searchText;
    }

    /**
     * 条目是否通过当前的搜索 / 筛选 / 只看已修改。
     *
     * **纯数据判断**，不看卡片有没有渲染出来 —— 网格默认只渲染一页，靠
     * `card.textContent` 判断的话，没渲染的条目就永远算「不可见」，
     * 「全选」也就选不到它们。
     */
    function entryVisible(entry) {
      const m = data();
      if (!m) return false;
      const q = view.q.trim().toLowerCase();
      if (q && !entryText(entry).includes(q)) return false;
      for (let i = 0; i < m.filters.length; i++) {
        const want = view.filters[m.filters[i].id];
        if (!want) continue;
        if ((entry.tags[i] || "") !== want) return false;
      }
      if (view.only && !M.entryDirty(mid, entry.key)) return false;
      return true;
    }

    /**
     * 当前可见、且确实有可批量字段的条目（全选 / 反选 / 全选态只作用于这些）。
     *
     * 遍历的是**模块的全部条目**而不是 DOM 里的卡片：网格默认只渲染
     * PAGE_SIZE 条，其余要点「显示更多」才出现。若按已渲染卡片来选，
     * 「全选」就只选中当前这一页，未加载的部分永远漏掉。
     */
    function selectableEntries() {
      const m = data();
      if (!m || !m.info.batch) return [];
      return m.entries.filter((e) => e.fields.some((f) => f.batch) && entryVisible(e));
    }

    /** 当前可见条目的数量（含尚未渲染的），用于判断要不要继续放宽渲染上限。 */
    function visibleEntryCount() {
      const m = data();
      if (!m) return 0;
      let n = 0;
      for (const e of m.entries) if (entryVisible(e)) n++;
      return n;
    }

    /** 把可见性同步到已渲染卡片的 display 上（判定本身在 entryVisible）。 */
    function applyFilter() {
      const m = data();
      if (!m || !view.root) return;
      // 卡片与条目按 key 配对：条目上千时逐个 find 是 O(n²)，这里先建一次索引。
      const byKey = new Map(m.entries.map((e) => [e.key, e]));
      for (const card of view.root.querySelectorAll(".mod-card")) {
        const entry = byKey.get(card.dataset.key);
        if (!entry) continue;
        card.style.display = entryVisible(entry) ? "" : "none";
      }
      updateSel();
    }

    function updateSel() {
      const m = data();
      if (!m || !view.root) return;
      const set = M.selOf(mid);
      // 选择集里可能残留不可批量条目的 key（例如恢复上次会话保存的界面状态），先清掉。
      for (const key of [...set]) {
        const entry = M.entryOf(mid, key);
        if (!entry || !entry.fields.some((f) => f.batch)) set.delete(key);
      }
      // 再把卡片上的勾选框同步成选择集的真实状态：全选 / 反选 / 清空 / 筛选
      // 都会改集合而不直接动 DOM，只更新计数会让用户以为没生效。
      view.root.querySelectorAll(".mod-card").forEach((card) => {
        const cb = card.querySelector(".pick");
        if (cb && !cb.disabled) cb.checked = set.has(card.dataset.key);
      });
      const vis = selectableEntries().map((e) => e.key);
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

    /**
     * 渲染网格。
     *
     * 默认只渲染 PAGE_SIZE 条，其余靠「显示更多」。但搜索 / 筛选之后如果匹配到的
     * 条目还没凑满一页，就继续放宽上限，直到所有匹配项都渲染出来 —— 否则用户
     * 明明筛到了结果，却还得再点一次「显示更多」才能看全。
     */
    function renderGrid() {
      const m = data();
      const grid = view.root.querySelector(".mv-grid");
      if (!m || !grid) return;
      grid.innerHTML = "";
      const build = (from, to) => {
        for (let i = from; i < to; i++) grid.appendChild(buildCard(m.entries[i]));
      };
      let limit = Math.min(view.shown, m.entries.length);
      build(0, limit);
      // 匹配总数在循环外只算一次：判定是纯数据遍历，放进循环会白跑几十遍。
      const matched = visibleEntryCount();
      // 每轮加一页，最多 40 轮（≈4800 条），防止病态数据把界面拖死。
      for (let guard = 0; guard < 40; guard++) {
        if (matched >= PAGE_SIZE || limit >= m.entries.length) break;
        const next = Math.min(m.entries.length, limit + PAGE_SIZE);
        build(limit, next);
        limit = next;
      }
      applyFilter();
      const more = view.root.querySelector(".mv-more");
      more.innerHTML = "";
      if (m.entries.length > limit) {
        const btn = el(
          "button",
          "btn sm ghost",
          "显示更多（还有 " + (m.entries.length - limit) + " 项）"
        );
        btn.addEventListener("click", () => {
          view.shown = limit + PAGE_SIZE;
          renderGrid();
        });
        more.appendChild(btn);
      }
      updateSel();
    }

    /**
     * 批量字段下拉的候选项。
     *
     * 普通字段直接取 id / label。像「太阳碎片奖励」「出门催化」这种
     * 「第 N 档 xxx」的多档字段，额外合成一个 `all:<后缀>` 选项
     * （显示成「全部档位 · xxx」），放在最前面作为默认值，
     * 这样一次就能把该条目的所有档位设成同一个值。
     */
    function batchFields() {
      const m = data();
      if (!m) return [];
      const seen = [];
      const tiers = new Map(); // 档位后缀 -> { label, count }
      for (const entry of m.entries) {
        for (const f of entry.fields) {
          if (!f.batch) continue;
          if (seen.length < 24 && !seen.some((x) => x.id === f.id)) {
            seen.push({ id: f.id, label: f.label });
          }
          const mm = /^t\d+_(.+)$/.exec(f.id);
          if (!mm) continue;
          const suffix = mm[1];
          const item = tiers.get(suffix) || {
            label: f.label.replace(/^第\s*\d+\s*档\s*/, ""),
            count: 0,
          };
          item.count++;
          tiers.set(suffix, item);
        }
      }
      const all = [...tiers.entries()]
        .filter(([, t]) => t.count > 1)
        .map(([suffix, t]) => ({ id: "all:" + suffix, label: "全部档位 · " + t.label }));
      // 概率表（chance_aura / chance_gambit）的四个档位字段叫 tier1..tier4，没有
      // `tN_` 前缀，走不到上面的合成规则 —— 于是批量下拉里只有「普通」一项，
      // 点「恢复原版」看起来只恢复了第一个值。这里补一个「全部档位」选项并放在
      // 最前（即默认选中），让设为 / 乘 / 恢复原版一次作用到整条 `普通;英雄;神话;星体`。
      if (m.rebuild === "tierChance" && seen.some((x) => /^tier\d+$/.test(x.id))) {
        all.unshift({ id: "all:tier", label: "全部档位 · 四档概率" });
      }
      return all.concat(seen);
    }

    /** `t3_reward` / `tier2` 这类档位字段是否命中 `all:<后缀>` 合成选项。 */
    function tierMatches(fieldId, suffix) {
      const mm = /^t\d+_(.+)$/.exec(fieldId);
      if (mm) return mm[1] === suffix;
      // 概率表的档位字段（tier1..tier4）没有 `tN_` 前缀，单独认一个 `all:tier`。
      return suffix === "tier" && /^tier\d+$/.test(fieldId);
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
      // `all:<后缀>` 是合成的「全部档位」选项，展开成该条目所有同后缀档位字段。
      const allSuffix = fieldId.startsWith("all:") ? fieldId.slice(4) : "";
      let count = 0;
      // 法力消耗的下限是 1（引擎按离散键查表），填 0 的法术在游戏里会加载不出来。
      // 用户要求**不拦截**，所以照常写入，只把风险在写入后说清楚。
      let manaZero = 0;
      for (const key of M.selOf(mid)) {
        const entry = M.entryOf(mid, key);
        if (!entry) continue;
        const targets = entry.fields.filter((x) =>
          x.batch && (allSuffix ? tierMatches(x.id, allSuffix) : x.id === fieldId)
        );
        if (!targets.length) continue;
        for (const f of targets) {
          if (mode === "reset") {
            M.setEdit(mid, key, f.id, null);
          } else if (mode === "set") {
            M.setEdit(mid, key, f.id, factor);
            if (factor === 0 && m.rebuild === "spellbook" && f.id === "mana") manaZero++;
          } else {
            const base = M.num(M.eff(entry, f, M.editOf(mid, key)));
            if (base === null) continue;
            M.setEdit(
              mid,
              key,
              f.id,
              f.kind === "int" ? Math.round(base * factor) : base * factor
            );
          }
        }
        count++;
      }
      renderGrid();
      E.updateDirty();
      if (manaZero) {
        // 写进去了，但把后果说清楚：这比默默拦住更有用 —— 用户可能就是想拿 0 试试。
        E.toast(
          "已把 " + manaZero + " 个法术的法力消耗设为 0。注意：法力下限是 1，" +
            "填 0 的法术在游戏里会加载不出来（表现为该法术消失），建议改成 1。",
          "bad",
          8000
        );
        return;
      }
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
        // 作用于**全部**符合当前搜索 / 筛选的条目，包括还没渲染出来的那些。
        for (const entry of selectableEntries()) {
          if (e.target.checked) set.add(entry.key);
          else set.delete(entry.key);
        }
        updateSel();
      });
      bar.querySelector(".mv-invert").addEventListener("click", () => {
        const set = M.selOf(mid);
        for (const entry of selectableEntries()) {
          if (set.has(entry.key)) set.delete(entry.key);
          else set.add(entry.key);
        }
        updateSel();
      });
      bar.querySelector(".mv-checknone").addEventListener("click", () => {
        M.selOf(mid).clear();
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
          // 走 renderGrid 而不是 applyFilter：筛选后如果匹配项不足一页，
          // 它会自动把上限放宽，省掉一次「显示更多」。
          renderGrid();
        });
        bar.appendChild(sel);
      }
      const only = el("label", "check-label");
      only.innerHTML = '<input type="checkbox">只看已修改';
      only.querySelector("input").checked = view.only;
      only.querySelector("input").addEventListener("change", (e) => {
        view.only = e.target.checked;
        renderGrid();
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
