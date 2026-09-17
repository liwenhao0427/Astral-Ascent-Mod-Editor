// 数据模块的共享状态。
//
// 全编辑器只有一份「模块条目 + 编辑值」的状态：初始配置、法术调整、植物商人、
// 光环池、其他五个页面都从这里读写，最终统一由这里生成提交载荷。
// 所有编辑都落到具体文件的某个 JSON Pointer；复合字符串（法术书 / 水豚 /
// 各档价格）在提交时按 rebuild 规则重建整串后写回同一格，因此同一个格子
// 永远只有一条写入路径，不会出现两处编辑互相覆盖。
(function () {
  "use strict";

  const E = window.EDITOR;
  if (!E) return;
  const invoke = E.invoke;

  const state = {
    infos: [],   // list_modules 的概要（含 home，决定归哪个页面）
    data: {},    // moduleId -> ModuleData
    edits: {},   // moduleId -> { entryKey: { fieldId: value } }
    sel: {},     // moduleId -> Set(entryKey)，仅界面选择
    options: null, // list_options：法术 / 光环搜索下拉的候选
    loaded: false,
  };

  // ── 基础工具 ──────────────────────────────────────────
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

  function editOf(mid, key) {
    const bag = state.edits[mid];
    return bag ? bag[key] || null : null;
  }

  function selOf(mid) {
    if (!state.sel[mid]) state.sel[mid] = new Set();
    return state.sel[mid];
  }

  function mod(mid) {
    return state.data[mid] || null;
  }

  function entryOf(mid, key) {
    const m = mod(mid);
    return m ? m.entries.find((e) => e.key === key) || null : null;
  }

  /** 该条目是否被改过。 */
  function entryDirty(mid, key) {
    const entry = entryOf(mid, key);
    const edit = editOf(mid, key);
    if (!entry || !edit) return false;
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

  /** 丢弃某条目的全部编辑。 */
  function clearEntry(mid, key) {
    if (!state.edits[mid]) return;
    delete state.edits[mid][key];
    if (!Object.keys(state.edits[mid]).length) delete state.edits[mid];
    E.updateDirty();
  }

  /** 丢弃某模块的全部编辑。 */
  function clearModule(mid) {
    delete state.edits[mid];
    E.updateDirty();
  }

  function dirtyCount(mid) {
    return state.edits[mid] ? Object.keys(state.edits[mid]).length : 0;
  }

  // ── 复合字符串重建 ────────────────────────────────────
  function rebuildValue(m, entry, edit) {
    if (m.rebuild === "spellbook") {
      const parts = String(entry.raw || "").split("|");
      for (const f of entry.fields) {
        if (!f.slot.startsWith("seg:")) continue;
        const idx = Number(f.slot.slice(4));
        if (!Number.isFinite(idx) || idx >= parts.length) continue;
        // 只重写**用户真正改过**的段，其余段一个字节都不动。
        //
        // 这里曾经是「遍历所有 seg 字段、用 eff() 取值写回」，并把每段统一拼成
        // ` v `（前后各一个空格）。后果是没动过的段也被重写、还多出空格：
        // 段 4 `6 ` → ` 6 `、段 7 `4` → ` 4 `、段 9 `fire` → ` fire `、
        // 段 11 `1-9` → ` 1-9 `。段 9 是**元素亲和列表**
        // （如 `electric;ice;fire;poison;neutral`），游戏按 `;` 拆开后是精确
        // 字符串匹配，加了首尾空格就变成 ` electric` / `neutral ` 匹配不上；
        // 段 11 是**可出等级区间**。实测后果是这些法术在游戏里加载不出来。
        // 对照证据：v0.7.7 的老版本只改段 2（` 2 ` → ` 0 `）、其余段原样不动，
        // 把 203 个法术全部设成 0 费在游戏里完全正常。
        if (!isChanged(entry, f, edit)) continue;
        const v = eff(entry, f, edit);
        // 空字符串表示「原版这一段本来就是空的」（如招牌法术的法力段），
        // 不能写回去，否则会把空段变成 `0`。
        if (v === null || v === undefined || v === "") continue;
        // 保留原段自己的前后空白，只替换数值本体：原版段 2 是 ` 2 `，
        // 改成 0 就该写成 ` 0 `，而不是把格式也一起改掉。
        const raw = parts[idx];
        parts[idx] = raw.match(/^\s*/)[0] + v + raw.match(/\s*$/)[0];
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
    if (m.rebuild === "prices") {
      // 各档价格按 `*` 拼回一串，档数与原版一致。
      const tiers = [];
      for (const f of entry.fields) {
        const mm = /^price:(\d+)$/.exec(f.slot || "");
        if (!mm) continue;
        tiers.push([Number(mm[1]), f]);
      }
      tiers.sort((a, b) => a[0] - b[0]);
      return tiers.map(([, f]) => String(eff(entry, f, edit))).join("*");
    }
    if (m.rebuild === "tierChance") {
      // `90;4;0;6` —— 四个稀有度各占一段，按原分隔符（分号，无空格）拼回。
      // 与 spellbook 同理：只重写真正改过的档位，没动的档位原样保留。
      const parts = String(entry.raw || "").split(";");
      for (const f of entry.fields) {
        if (!f.slot.startsWith("seg:")) continue;
        const idx = Number(f.slot.slice(4));
        if (!Number.isFinite(idx) || idx >= parts.length) continue;
        if (!isChanged(entry, f, edit)) continue;
        const v = eff(entry, f, edit);
        if (v === null || v === undefined) continue;
        parts[idx] = String(v);
      }
      return parts.join(";");
    }
    if (m.rebuild === "levelRange") {
      // 原版有的是 `3-7`，有的只是单个数字；保持原格式，别把 `0-0` 写成 `0`。
      const raw = String(entry.raw || "");
      const pick = (id) => {
        const f = entry.fields.find((x) => x.id === id);
        return f ? eff(entry, f, edit) : null;
      };
      const lo = pick("min");
      const hi = pick("max");
      if (lo === null || lo === undefined) return raw;
      return raw.includes("-") ? lo + "-" + (hi === null ? lo : hi) : String(lo);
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

  // ── 生成提交载荷 ──────────────────────────────────────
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

        // 复合字符串模块（法术书 / 水豚 / 各档价格 / 概率表 / 等级区间）：带 slot 的
        // 字段同属一条字符串，合并成一条「整串写入」；不带 slot 的字段（法术关联的
        // 命中行伤害）仍按各自单元格单独写。
        //
        // 注意：虚空催化虽然也有 slot，但每个字段指向**不同的列**，必须逐个写，
        // 否则改动会丢失（只写了 Progression token 而没写价格 / 数值列）。
        const composite =
          m.rebuild === "spellbook" ||
          m.rebuild === "capybara" ||
          m.rebuild === "prices" ||
          m.rebuild === "tierChance" ||
          m.rebuild === "levelRange";
        const compositeFields = composite ? touched.filter((f) => f.slot) : [];
        const plainFields = touched.filter((f) => !compositeFields.includes(f));

        if (compositeFields.length) {
          const value = rebuildValue(m, entry, edit);
          if (value !== null) {
            out.push({
              module: mid,
              label: entry.name,
              file: m.info.file,
              pointer: compositeFields[0].pointer,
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
    return { modules: state.edits };
  }

  function hydrate(saved) {
    if (!saved) return;
    if (saved.modules && typeof saved.modules === "object") state.edits = saved.modules;
    E.updateDirty();
  }

  // ── 数据加载 ──────────────────────────────────────────
  async function loadInfos() {
    if (state.infos.length) return state.infos;
    state.infos = await invoke("list_modules", { gameDir: E.state.gameDir });
    state.loaded = true;
    return state.infos;
  }

  /** 读取单个模块的条目（带缓存）。 */
  async function load(mid) {
    if (state.data[mid]) return state.data[mid];
    const data = await invoke("list_module", { gameDir: E.state.gameDir, moduleId: mid });
    state.data[mid] = data;
    return data;
  }

  async function loadOptions() {
    if (state.options) return state.options;
    try {
      state.options = await invoke("list_options", { gameDir: E.state.gameDir });
    } catch (err) {
      console.error("读取法术 / 光环候选失败", err);
      state.options = { spells: [], relics: [] };
    }
    return state.options;
  }

  /** 重新初始化基准后丢弃缓存，下次访问重新读取。 */
  function invalidate() {
    state.data = {};
    state.infos = [];
    state.options = null;
    state.loaded = false;
  }

  /**
   * 把「有编辑记录」的模块数据全部读进来。
   *
   * `collectEdits()` 要靠模块的字段定义才能把编辑值换算成 JSON Pointer，
   * 某个模块如果这次会话还没被打开过（`state.data` 里没有），它的编辑就会被
   * **静默跳过** —— 表现出来就是「应用修改」提示没有改动可写。
   * 所以每次收集提交载荷、以及校验完游戏目录之后，都要先把它们读齐。
   */
  async function ensureEditedModulesLoaded() {
    for (const mid of Object.keys(state.edits)) {
      if (state.data[mid]) continue;
      try {
        await load(mid);
      } catch (err) {
        console.error("模块读取失败，它的编辑会被跳过：", mid, err);
      }
    }
  }

  /** 丢弃全部模块编辑（磁盘被还原成原版后，界面必须一起清空）。 */
  function resetEdits() {
    state.edits = {};
    state.sel = {};
    E.updateDirty();
  }

  window.MSTATE = {
    state,
    num,
    eff,
    isChanged,
    editOf,
    selOf,
    mod,
    entryOf,
    entryDirty,
    setEdit,
    clearEntry,
    clearModule,
    dirtyCount,
    rebuildValue,
    collectEdits,
    targets,
    dirty,
    exportState,
    hydrate,
    invalidate,
    ensureEditedModulesLoaded,
    resetEdits,
    loadInfos,
    load,
    loadOptions,
    info: (id) => state.infos.find((i) => i.id === id) || null,
  };
})();
