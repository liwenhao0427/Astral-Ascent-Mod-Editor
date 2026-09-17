// 初始配置页：开局数值与角色的全部初始设定。
//
// 一张页面上按卡片分区：
//   1. 常用数值      —— params.rs 的 13 项（角色初始属性 / 资源与奖励 / 商店价格）
//   2. 角色起始配置  —— array_playerstartingvalues.json，每角色一张卡
//   3. 等级曲线      —— array_levelcurve.json，三条可拖动调节的折线
//   4. 全局数值      —— dictionary_globalvalues.json（不做批量）
//   5. 太阳碎片奖励  —— array_capybara.json
//
// 卡片 2/4/5 复用 moduleview 的通用视图与控件，页面本身只负责分区与折线图。
(function () {
  "use strict";

  const E = window.EDITOR;
  const M = window.MSTATE;
  const V = window.MVIEW;
  const $ = (id) => document.getElementById(id);

  // ── 折线图常量 ──────────────────────────────────────────
  const VB_W = 680;
  const VB_H = 300;
  const PAD_L = 58;
  const PAD_R = 18;
  const PAD_T = 18;
  const PAD_B = 34;
  const PLOT_W = VB_W - PAD_L - PAD_R;
  const PLOT_H = VB_H - PAD_T - PAD_B;

  const SERIES = [
    { id: "xp", label: "升级所需经验", color: "#4a90d9", int: true },
    { id: "life", label: "生命加成", color: "#4c9a52", int: true },
    { id: "atk", label: "普攻伤害加成", color: "#c8922f", int: false },
  ];

  const state = {
    report: null,
    curveHidden: new Set(),
    ready: false,
    curveCtx: null, // 一次拖拽期间固定的量程
    globalView: null,
    capyView: null,
  };

  const el = (tag, cls, html) => V.el(tag, cls, html);

  // ── 常用数值（params.rs 的 13 项） ──────────────────────
  function paintParams() {
    const host = $("cfgParams");
    const report = state.report;
    host.innerHTML = "";
    const card = el("div", "card");
    const head = el("div", "card-head");
    head.innerHTML =
      '<h2>常用数值 <span class="module-file mono">array_playerstartingvalues.json · dictionary_globalvalues.json</span></h2>';
    card.appendChild(head);
    card.appendChild(
      el(
        "p",
        "card-desc",
        "开局生命 / 法力上限，以及宝箱、结算、商店价格等最常调的经济参数。左侧开关关掉整组即回到原版。"
      )
    );

    if (!report || !report.params.length) {
      card.appendChild(el("div", "empty", "先选择游戏目录并校验"));
      host.appendChild(card);
      return;
    }

    const groups = new Map();
    for (const p of report.params) {
      if (!groups.has(p.group)) groups.set(p.group, []);
      groups.get(p.group).push(p);
    }
    for (const [group, items] of groups) {
      const box = el("div", "cfg-sub");
      const subHead = el("div", "cfg-sub-head");
      const name = el("span", "cfg-sub-name");
      name.textContent = group;
      subHead.appendChild(name);
      const missing = items.filter((p) => !p.present).length;
      subHead.appendChild(
        el("span", "counter", missing ? items.length + " 项 · " + missing + " 项缺失" : items.length + " 项")
      );
      const sw = el("label", "switch");
      const cb = el("input");
      cb.type = "checkbox";
      cb.checked = E.state.groupEnabled[group] !== false;
      const knob = el("i");
      sw.append(cb, knob);
      subHead.appendChild(sw);
      box.appendChild(subHead);
      if (!cb.checked) box.classList.add("off");
      cb.addEventListener("change", () => {
        E.state.groupEnabled[group] = cb.checked;
        box.classList.toggle("off", !cb.checked);
        E.updateDirty();
      });
      for (const p of items) box.appendChild(buildParamField(p));
      card.appendChild(box);
    }
    host.appendChild(card);
  }

  function buildParamField(p) {
    const row = el("div", "field param" + (p.present ? "" : " missing"));
    const label = el("label");
    label.textContent = p.label;
    const input = el("input");
    input.type = "number";
    input.step = p.is_int ? "1" : "0.05";
    input.disabled = !p.present;
    const current = E.state.edits[p.id];
    input.value = p.present
      ? fmt(current !== undefined && current !== null ? current : p.current, p.is_int)
      : "";
    if (!p.present) input.placeholder = "当前版本无此键";

    const origin = el("span", "dim");
    origin.textContent = p.present ? "原版 " + fmt(p.baseline ?? p.current, p.is_int) : "键缺失";

    const mark = el("span", "mark");
    const help = el("span", "param-help");
    help.textContent = p.hint;

    input.addEventListener("input", () => {
      E.state.edits[p.id] = E.num(input.value);
      refreshMark(p, mark);
      E.updateDirty();
    });
    row.append(label, input, origin, mark, help);
    refreshMark(p, mark);
    return row;
  }

  function refreshMark(p, node) {
    const edited = E.state.edits[p.id];
    const base = p.baseline ?? p.current;
    if (!p.present) {
      node.textContent = "";
      node.className = "mark";
    } else if (edited === null || edited === undefined) {
      node.textContent = "无效";
      node.className = "mark bad";
    } else if (!E.same(edited, base)) {
      node.textContent = "已改";
      node.className = "mark warn";
    } else {
      node.textContent = "";
      node.className = "mark";
    }
  }

  function fmt(value, isInt) {
    if (value === null || value === undefined) return "?";
    return isInt
      ? String(Math.round(value))
      : String(Math.round(Number(value) * 10000) / 10000);
  }

  // ── 角色起始配置（每角色一张卡） ────────────────────────
  function charCtx() {
    return V.context("start_values", (key) => refreshCharCard(key));
  }

  function refreshCharCard(key) {
    const host = $("cfgChars");
    const card = host.querySelector('.mod-card[data-key="' + CSS.escape(key) + '"]');
    const entry = M.entryOf("start_values", key);
    if (!card || !entry) return;
    const edit = M.editOf("start_values", key);
    card.classList.toggle("on", M.entryDirty("start_values", key));
    card.querySelectorAll(".mv-f").forEach((box, idx) => {
      const f = entry.fields.filter((x) => x.inline)[idx];
      if (f) box.classList.toggle("on", M.isChanged(entry, f, edit));
    });
  }

  function paintChars() {
    const host = $("cfgChars");
    const m = M.mod("start_values");
    host.innerHTML = "";
    const card = el("div", "card");
    const head = el("div", "card-head");
    head.innerHTML =
      '<h2>角色起始配置 <span class="module-file mono">array_playerstartingvalues.json</span></h2>';
    const actions = el("div", "card-actions");
    const counter = el("span", "counter");
    counter.textContent = m ? "已修改 " + M.dirtyCount("start_values") + " 项" : "";
    actions.appendChild(counter);
    const diff = el("button", "btn sm ghost", "查看差异");
    diff.addEventListener("click", () => E.showFileDiff("array_playerstartingvalues.json"));
    actions.appendChild(diff);
    head.appendChild(actions);
    card.appendChild(head);
    card.appendChild(
      el(
        "p",
        "card-desc",
        "每个角色出门自带的 4 个起始法术、3 个起始光环与招牌法术。法术与光环都用可搜索的下拉框选择；" +
          "「初始法术」与「初始光环」是两张不同的卡，互不影响，也没有批量操作。"
      )
    );
    const grid = el("div", "mod-grid mv-chars");
    card.appendChild(grid);
    if (m) {
      const ctx = charCtx();
      for (const entry of m.entries) grid.appendChild(V.entryCard(ctx, entry, { compact: true }));
    } else {
      grid.appendChild(el("div", "empty", "正在读取…"));
    }
    const foot = el("div", "mv-foot");
    const reset = el("button", "btn sm ghost", "还原全部角色");
    reset.addEventListener("click", () => {
      M.clearModule("start_values");
      paintChars();
      E.updateDirty();
      E.toast("已还原全部角色起始配置");
    });
    foot.appendChild(reset);
    card.appendChild(foot);
    host.appendChild(card);
  }

  // ── 等级曲线（三条可拖动折线） ──────────────────────────
  function niceCeil(max) {
    if (!(max > 0)) return 1;
    const target = max * 1.15;
    const exp = Math.floor(Math.log10(target));
    const base = Math.pow(10, exp);
    for (const step of [1, 1.5, 2, 2.5, 3, 4, 5, 7.5, 10]) {
      if (step * base >= target) return step * base;
    }
    return 10 * base;
  }

  function curveData() {
    const m = M.mod("level_curve");
    if (!m) return null;
    const entries = m.entries.slice().sort(
      (a, b) => Number(a.key.replace(/\D/g, "")) - Number(b.key.replace(/\D/g, ""))
    );
    const out = { entries, series: {} };
    for (const s of SERIES) {
      const values = entries.map((entry) => {
        const f = entry.fields.find((x) => x.id === s.id);
        if (!f) return null;
        const v = M.num(M.eff(entry, f, M.editOf("level_curve", entry.key)));
        return v === null ? null : v;
      });
      const max = values.reduce((acc, v) => (v === null ? acc : Math.max(acc, v)), 0);
      out.series[s.id] = { spec: s, values, ceil: niceCeil(max), max };
    }
    return out;
  }

  function paintCurve() {
    const host = $("cfgCurve");
    host.innerHTML = "";
    const card = el("div", "card");
    const head = el("div", "card-head");
    head.innerHTML =
      '<h2>等级曲线 <span class="module-file mono">array_levelcurve.json</span></h2>';
    const actions = el("div", "card-actions");
    const counter = el("span", "counter");
    counter.textContent = "已修改 " + M.dirtyCount("level_curve") + " 项";
    actions.appendChild(counter);
    const diff = el("button", "btn sm ghost", "查看差异");
    diff.addEventListener("click", () => E.showFileDiff("array_levelcurve.json"));
    actions.appendChild(diff);
    head.appendChild(actions);
    card.appendChild(head);
    card.appendChild(
      el(
        "p",
        "card-desc",
        "角色 1-12 级的升级所需经验、每级生命加成与普攻伤害加成。三条线各自按自身量程归一化，" +
          "拖动圆点即可改值（悬停显示真实数值），点图例可临时隐藏某条线；改动后重开游戏生效。"
      )
    );

    const data = curveData();
    if (!data) {
      card.appendChild(el("div", "empty", "正在读取…"));
      host.appendChild(card);
      return;
    }
    card.appendChild(buildLegend(data));
    card.appendChild(buildChart(data));
    const foot = el("div", "mv-foot");
    const reset = el("button", "btn sm ghost", "还原等级曲线");
    reset.addEventListener("click", () => {
      M.clearModule("level_curve");
      paintCurve();
      E.updateDirty();
      E.toast("已还原等级曲线");
    });
    foot.appendChild(reset);
    card.appendChild(foot);
    host.appendChild(card);
  }

  function buildLegend(data) {
    const box = el("div", "lc-legend");
    for (const s of SERIES) {
      const sdata = data.series[s.id];
      const item = el("div", "lc-legend-item" + (state.curveHidden.has(s.id) ? " off" : ""));
      const dot = el("i", "lc-dot");
      dot.style.background = s.color;
      const name = el("span", "lc-name");
      name.textContent = s.label;
      const scale = el("span", "lc-scale mono");
      scale.textContent = "量程 0 - " + fmt(sdata.ceil, s.int);
      item.append(dot, name, scale);
      item.addEventListener("click", () => {
        if (state.curveHidden.has(s.id)) state.curveHidden.delete(s.id);
        else state.curveHidden.add(s.id);
        paintCurve();
      });
      const back = el("button", "link");
      back.textContent = "恢复原版";
      back.addEventListener("click", (e) => {
        e.stopPropagation();
        const m = M.mod("level_curve");
        for (const entry of m.entries) {
          const f = entry.fields.find((x) => x.id === s.id);
          if (f) M.setEdit("level_curve", entry.key, s.id, null);
        }
        paintCurve();
        E.toast("已还原「" + s.label + "」");
      });
      item.appendChild(back);
      box.appendChild(item);
    }
    const readout = el("div", "lc-readout");
    readout.id = "lcReadout";
    readout.textContent = "拖动圆点改值";
    box.appendChild(readout);
    return box;
  }

  function buildChart(data) {
    const wrap = el("div", "lc-wrap");
    const svg = document.createElementNS("http://www.w3.org/2000/svg", "svg");
    svg.setAttribute("viewBox", "0 0 " + VB_W + " " + VB_H);
    svg.setAttribute("class", "lc-svg");
    svg.dataset.levels = String(data.entries.length);

    const levels = data.entries.length;
    const xOf = (i) => (levels <= 1 ? PAD_L + PLOT_W / 2 : PAD_L + (i / (levels - 1)) * PLOT_W);

    // 网格
    for (let k = 0; k <= 4; k++) {
      const y = PAD_T + (k / 4) * PLOT_H;
      const line = document.createElementNS(svg.namespaceURI, "line");
      line.setAttribute("x1", PAD_L);
      line.setAttribute("x2", VB_W - PAD_R);
      line.setAttribute("y1", y);
      line.setAttribute("y2", y);
      line.setAttribute("class", "lc-grid");
      svg.appendChild(line);
    }
    // 横轴刻度
    for (let i = 0; i < levels; i++) {
      const text = document.createElementNS(svg.namespaceURI, "text");
      text.setAttribute("x", xOf(i));
      text.setAttribute("y", VB_H - 12);
      text.setAttribute("class", "lc-axis");
      text.setAttribute("text-anchor", "middle");
      text.textContent = data.entries[i].name.replace(/[^\d]/g, "") || String(i + 1);
      svg.appendChild(text);
    }

    for (const s of SERIES) {
      const sdata = data.series[s.id];
      const hidden = state.curveHidden.has(s.id);
      const g = document.createElementNS(svg.namespaceURI, "g");
      g.setAttribute("class", "lc-series" + (hidden ? " hidden" : ""));
      g.dataset.series = s.id;

      const yOf = (v) => PAD_T + (1 - v / sdata.ceil) * PLOT_H;
      const pts = [];
      sdata.values.forEach((v, i) => {
        if (v === null) return;
        pts.push(xOf(i) + "," + yOf(v));
      });
      const poly = document.createElementNS(svg.namespaceURI, "polyline");
      poly.setAttribute("points", pts.join(" "));
      poly.setAttribute("fill", "none");
      poly.setAttribute("stroke", s.color);
      poly.setAttribute("stroke-width", "2");
      poly.setAttribute("class", "lc-line");
      g.appendChild(poly);

      sdata.values.forEach((v, i) => {
        if (v === null) return;
        const dot = document.createElementNS(svg.namespaceURI, "circle");
        dot.setAttribute("cx", xOf(i));
        dot.setAttribute("cy", yOf(v));
        dot.setAttribute("r", 4.5);
        dot.setAttribute("fill", s.color);
        dot.setAttribute("class", "lc-pt");
        dot.dataset.series = s.id;
        dot.dataset.idx = String(i);
        dot.dataset.value = String(v);
        if (!hidden) attachDrag(dot, svg, data, s, i);
        g.appendChild(dot);
      });
      svg.appendChild(g);
    }

    wrap.appendChild(svg);
    return wrap;
  }

  /** 拖动某个圆点：纵向移动即改值，横向位置不变。 */
  function attachDrag(dot, svg, data, spec, idx) {
    const sdata = data.series[spec.id];
    const entry = data.entries[idx];
    let dragging = false;
    let baseValue = 0;
    let baseY = 0;

    /** 把「相对按下点的纵向位移」换算成值的变化量。 */
    function valueFrom(clientY) {
      const rect = svg.getBoundingClientRect();
      const scale = VB_W / (rect.width || VB_W);
      const delta = -(clientY - baseY) * scale * (sdata.ceil / PLOT_H);
      const clamped = Math.max(0, Math.min(sdata.ceil, baseValue + delta));
      return spec.int ? Math.round(clamped) : Math.round(clamped * 100) / 100;
    }

    function apply(clientY) {
      const value = valueFrom(clientY);
      const cy = PAD_T + (1 - value / sdata.ceil) * PLOT_H;
      dot.setAttribute("cy", cy);
      dot.dataset.value = String(value);
      // 就地更新本系列折线，避免拖动过程中整图重建导致指针捕获丢失。
      const g = dot.parentNode;
      const poly = g.querySelector(".lc-line");
      const pts = [...g.querySelectorAll(".lc-pt")].map(
        (p) => p.getAttribute("cx") + "," + p.getAttribute("cy")
      );
      poly.setAttribute("points", pts.join(" "));
      M.setEdit("level_curve", entry.key, spec.id, value);
      const readout = $("lcReadout");
      if (readout) {
        readout.textContent = entry.name + " · " + spec.label + " = " + fmt(value, spec.int);
      }
    }

    dot.addEventListener("pointerdown", (e) => {
      dragging = true;
      baseValue = Number(dot.dataset.value);
      baseY = e.clientY;
      dot.setPointerCapture(e.pointerId);
      dot.classList.add("drag");
      e.preventDefault();
    });
    dot.addEventListener("pointermove", (e) => {
      if (dragging) apply(e.clientY);
    });
    dot.addEventListener("pointerup", (e) => {
      if (!dragging) return;
      dragging = false;
      dot.classList.remove("drag");
      try {
        dot.releasePointerCapture(e.pointerId);
      } catch (err) {
        /* 指针已释放，忽略 */
      }
      // 拖到量程顶端后重新按新最大值计算量程，方便继续调大。
      paintCurve();
      E.updateDirty();
    });
    dot.addEventListener("pointercancel", () => {
      dragging = false;
      dot.classList.remove("drag");
    });
    dot.addEventListener("mouseenter", () => {
      const readout = $("lcReadout");
      if (readout) {
        readout.textContent =
          entry.name + " · " + spec.label + " = " + fmt(Number(dot.dataset.value), spec.int);
      }
    });
  }

  // ── 组装 ────────────────────────────────────────────────
  function paint() {
    paintParams();
    paintChars();
    paintCurve();
    if (!state.globalView) {
      state.globalView = V.create("global_values", { host: "cfgGlobal" });
      state.capyView = V.create("capybara", { host: "cfgCapy" });
    }
    state.globalView.mount().catch((err) => console.error("全局数值渲染失败", err));
    state.capyView.mount().catch((err) => console.error("太阳碎片奖励渲染失败", err));
  }

  async function render(report) {
    state.report = report;
    paint();
    try {
      await M.loadOptions();
      await M.load("start_values");
      await M.load("level_curve");
      state.ready = true;
    } catch (err) {
      console.error("初始配置数据读取失败", err);
      E.toast("初始配置数据读取失败：" + err, "bad");
      return;
    }
    paint();
  }

  window.CONFIGPAGE = {
    render,
    mount: () => render(state.report),
    refresh: () => {
      if (state.ready) paint();
    },
  };

  E.pages.renderConfig = render;
})();
