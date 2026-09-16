// 磁石战士 Mod 编辑器 —— 数据 Mod 七个页面（快速开关 / 武器解锁 / 法术调整 /
// 房间管理 / 附魔编辑 / 出门催化 / 植物商人）。
// 依赖 app.js 暴露的 window.EDITOR；条目列表来自后端 list_catalog（实时读取原始数据）。
(function () {
  "use strict";

  const E = window.EDITOR;
  if (!E) return;
  const $ = (id) => document.getElementById(id);
  const invoke = E.invoke;

  // ── 标签映射（展示层） ─────────────────────────────────
  const QUALITY = { 1: "普通", 2: "英雄", 3: "星体", 4: "神话" };
  const ELEM = { neutral: "无", fire: "火", ice: "冰", electric: "电", poison: "毒" };
  const TRIGGER = { modTrigger_onHit: "命中时", modTrigger_onLaunch: "施放时" };
  const COND = {
    modCondition_always: "必定（100%）", modCondition_chanceVeryLow: "很低（~10%）",
    modCondition_chanceLow: "低（~20%）", modCondition_chanceMedium: "中（~30%）",
    modCondition_chanceHigh: "高（~40%）", modCondition_chance10: "10%",
    modCondition_chance30: "30%", modCondition_chance50: "50%",
  };
  const EFFECT = {
    modEffect_addEffect_poison: "附加毒液", modEffect_addEffect_burn: "附加灼烧",
    modEffect_addEffect_freeze: "附加冰冻", modEffect_addEffect_electrify: "附加感电",
    modEffect_addEffect_pacification: "附加安抚", modEffect_addEffect_vulnerability: "附加易伤",
    modEffect_addEffect_targetting: "施加锁定", modEffect_lifesteal: "吸血",
    modEffect_bonusDamage: "额外伤害", modEffect_manaLose: "失去法力", modEffect_manaSteal: "夺取法力",
    modEffect_critical: "触发暴击", modEffect_shield: "护盾", modEffect_barrier: "屏障",
    modEffect_strength: "力量", modEffect_speed: "攻击速度", modEffect_meteor: "流星",
    modEffect_plasma: "等离子", modEffect_thunderStrike: "雷霆打击", modEffect_castMissile: "发射飞弹",
    modEffect_toxicExplosion: "毒气爆炸", modEffect_ember: "余烬", modEffect_thunderOrb: "雷电宝珠",
    modEffect_snowFlake: "雪花", modEffect_iceIdol: "冰像", modEffect_stalactite: "钟乳石",
    modEffect_ignition: "点燃", modEffect_wisp: "鬼火", modEffect_playerBuff_fireShield: "火盾",
    modEffect_storm: "风暴", modEffect_spiritSword: "灵剑", modEffect_yaleeSummon: "召唤亚力",
    modEffect_cats: "亚力的疯狂", modEffect_sapling: "树苗", modEffect_iceSword: "冰剑",
    modEffect_slime: "史莱姆", modEffect_pacificationWave: "安抚波", modEffect_vulnerabilityWave: "易伤波",
  };
  const ROOM_NAMES = {
    fight: "战斗房", yaleeKingdom: "亚力王国", bar: "酒吧", rest: "休息房", exploration: "探索房",
    challenge: "挑战房", spellRoom: "法术房", gambitRoom: "赌局房", featherRoom: "羽毛房",
    sunRoom: "太阳房", moonRoom: "月亮房", npcRoom: "NPC房", cursedTelescope: "诅咒望远镜房",
    neutralRoom: "中立房", ravenRoom: "渡鸦房", forge: "锻造房", eliteFight: "精英战",
  };
  // 只展示常规随机房间；流程固定的（Boss/序章/商店/小Boss/精英Boss/选择界面等）不列出。
  const REGULAR_ROOMS = ["fight", "yaleeKingdom", "bar", "rest", "exploration", "challenge",
    "spellRoom", "gambitRoom", "featherRoom", "sunRoom", "moonRoom", "npcRoom",
    "cursedTelescope", "neutralRoom", "ravenRoom", "forge", "eliteFight"];
  const SUMMON_ABILITY = "startBuff_randomNPCSummon";

  // ── 社区 Mod 预设（【星界战士】MOD 里整理好的整份 Mod，按语义落点收录） ──
  // tab 决定它出现在哪个页面的「社区 Mod 预设」卡片里；conflicts 说明与手动修改项的重叠。
  // 应用顺序是「手动编辑先写、预设补丁后写」，所以同一格冲突时以预设值为准。
  const COMMUNITY_PRESETS = [
    { id: "arsenal_unlock1", tab: "weapons", name: "武器解锁条件全为 1",
      desc: "把全部 66 项武器被动的解锁门槛压到 1（48 处实际改动）。",
       conflicts: "与本页手动勾选的单项作用相同；同时启用时以预设值为准。只想解锁部分武器，请用单项开关。" },
    { id: "spellbook_cheap_flame_rain", tab: "spells", name: "一费火焰雨",
      desc: "火焰雨（spell_57）的法力消耗改为 1。",
       conflicts: "与本页对火焰雨（57）的手动法力值重叠；同时启用时以预设值为准。" },
    { id: "roombalancing_less_resources", tab: "rooms", name: "资源精简（无羽毛 / 无望远镜 / 无限亚力）",
      desc: "共 14 处房间权重与冷却调整：关掉羽毛房与望远镜房、放开亚力王国、取消部分冷却。",
       conflicts: "与本页对同一房间权重的手动改动重叠；同时启用时以预设值为准。" },
    { id: "modificatorsbook_curse_venom", tab: "enchants", name: "诅咒附魔变成附加毒液",
      desc: "把两条诅咒附魔改成「附加毒液」，并调换触发时机（行 231 = 1 层、行 232 = 10 层）。",
       conflicts: "与本页第 231 / 232 行的手动编辑重叠；同时启用时以预设值为准。" },
    { id: "voidcatalyst_echo16", tab: "catalysts", name: "出门 16 回声",
      desc: "灵体伙伴最高档的出门数量改为 15。",
       conflicts: "与本页「灵体伙伴」出门数量输入框冲突；同时启用时以预设值为准。" },
    { id: "voidcatalyst_echo_all", tab: "catalysts", name: "出门全回声（烧电脑）",
      desc: "灵体伙伴最高档的出门数量改为 31。",
       conflicts: "与本页「灵体伙伴」出门数量输入框、以及「出门 16 回声」预设冲突；多个预设冲突时以后应用的预设为准。" },
    { id: "voidcatalyst_cheap", tab: "catalysts", name: "低价紫月（新档快速成型）",
      desc: "把全部催化的各档解锁等级压到 1（109 处）。",
      conflicts: "与本页勾选催化（同样把等级压到 1）作用重叠，重复启用无额外效果。" },
    { id: "botanist_halo8", tab: "botanist", name: "八光环（遗物槽 +1）",
      desc: "植物商人「更多力量！」每级遗物槽位由 1 改 2。",
       conflicts: "与本页遗物槽位滑条、以及「八光环 + 刷新」预设冲突；同时启用时以预设值为准。" },
    { id: "botanist_halo8_refresh", tab: "botanist", name: "八光环 + 赐福 / 诅咒无限刷新",
      desc: "遗物槽位 2 + 赐福重掷 1000 + 诅咒望远镜重掷 100。",
       conflicts: "与遗物槽位滑条、赐福 / 诅咒重掷输入框、以及其它刷新预设都重叠；多个预设冲突时以后应用的预设为准。" },
    { id: "botanist_curse_refresh", tab: "botanist", name: "诅咒房无限刷新",
      desc: "诅咒望远镜每级重掷次数 1 → 1000。",
       conflicts: "与本页「诅咒望远镜重掷次数」输入框冲突；同时启用时以预设值为准。" },
    { id: "botanist_blessing_refresh", tab: "botanist", name: "赐福无限刷新",
      desc: "赐福菜单每级重掷次数 1 → 1000。",
       conflicts: "与本页「赐福重掷次数」输入框冲突；同时启用时以预设值为准。" },
    { id: "localisation_spell_rank", tab: "toggles", name: "法术排名显示",
      desc: "给全部法术名追加品阶标注（T1 / T2 / T3 / NO）。", conflicts: "对应本页「法术排名显示」开关。" },
    { id: "fightroom_happy_key", tab: "toggles", name: "快乐钥匙日食房",
      desc: "重排战斗房波次并抬高连段权重。", conflicts: "对应本页「快乐钥匙日食房」开关。" },
    { id: "hithandler_sword_no_circle", tab: "toggles", name: "灵剑增强（不含灵剑圈）",
      desc: "灵剑命中算作法术命中。", conflicts: "对应本页「灵剑增强」（不含灵剑圈）。" },
    { id: "hithandler_sword_with_circle", tab: "toggles", name: "灵剑增强（含灵剑圈）",
      desc: "灵剑与灵剑圈命中都算作法术命中。", conflicts: "对应本页「灵剑增强」（含灵剑圈）。" },
    { id: "hithandler_venom8x", tab: "toggles", name: "8 倍毒液伤害",
      desc: "毒液每跳伤害 4 → 32。", conflicts: "对应本页「毒液伤害」输入框。" },
  ];
  const BASE_PRESET_IDS = ["localisation_spell_rank", "fightroom_happy_key",
    "hithandler_sword_no_circle", "hithandler_sword_with_circle"];
  const TAB_FILES = {
    weapons: "array_arsenal.json",
    spells: "dictionary_spellbook.json",
    rooms: "array_roombalancing.json",
    enchants: "array_modificatorsbook.json",
    catalysts: "array_voidcatalyst.json",
    botanist: "array_botanist.json",
  };

  // ── 页面状态 ──────────────────────────────────────────
  const page = {
    toggles: { rank: false, happy: false, sword: false, circle: true, venom: null },
    weapons: new Set(),   // "h_w_p"
    spells: new Map(),    // id -> mana
    rooms: new Map(),     // room id -> weight
    enchants: new Map(),  // row -> {trigger, cond, effect, value}
    cats: new Set(),      // ability
    summon: null,         // 灵体伙伴出门数量
    botanist: { blessing: null, telescope: null, relic: null },
    community: new Set(), // 已启用的社区 Mod 预设 id
  };

  let catalog = null;
  const presets = {};   // 预设补丁缓存（快速开关用）

  const keyOf = (w) => `${w.h}_${w.w}_${w.p}`;
  const encTitle = (e) => {
    const q = QUALITY[e.tier] || (e.tier ? "T" + e.tier : "");
    const el = ELEM[e.element] ?? e.element ?? "";
    const eff = EFFECT[e.effect] || e.effect;
    return [q, el, eff].filter(Boolean).join(" · ");
  };
  const encSummary = (e) =>
    `${TRIGGER[e.trigger] || e.trigger || "—"} · ${COND[e.cond] || e.cond || "—"} · 值 ${e.value} · 行 #${e.row}`;

  let presetLoadPromise = null;
  function preloadPresets() {
    if (presetLoadPromise) return presetLoadPromise;
    const names = [...new Set(BASE_PRESET_IDS.concat(COMMUNITY_PRESETS.map((p) => p.id)))];
    presetLoadPromise = Promise.all(names.map(async (n) => {
      try {
        presets[n] = await (await fetch(`presets/${n}.json`)).json();
      } catch (err) {
        console.error("预设加载失败", n, err);
      }
    }));
    return presetLoadPromise;
  }

  // ── 社区 Mod 预设卡片（注入到对应页面顶部） ───────────────
  function buildCommunityCards() {
    const byTab = {};
    for (const p of COMMUNITY_PRESETS) {
      if (p.tab === "toggles") continue;
      (byTab[p.tab] = byTab[p.tab] || []).push(p);
    }
    for (const tab of Object.keys(byTab)) {
      const view = $("view-" + tab);
      if (!view) continue;
      const old = view.querySelector(".community-card");
      if (old) old.remove();
      const card = el("div", "card community-card");
       card.innerHTML =
         `<div class="card-head"><h2>社区 Mod 预设（【星界战士】MOD） <span class="module-file mono">${TAB_FILES[tab] || ""}</span></h2>` +
         `<button class="btn sm ghost module-diff-button community-diff-button" data-file="${TAB_FILES[tab] || ""}">查看差异</button></div>` +
        `<p class="hint">收录社区整理好的整份 Mod，按语义落点写入对应数据文件。勾选即启用；` +
         `若与下面的手动修改项重叠，应用时以<b>Mod 预设</b>为准（手动编辑先写、预设后写），并在每条下标注冲突。</p>`;
      const list = el("div", "community-list");
      for (const p of byTab[tab]) {
        const row = el("div", "community-row" + (page.community.has(p.id) ? " on" : ""));
        const label = el("label", "check-label");
        const cb = document.createElement("input");
        cb.type = "checkbox";
        cb.checked = page.community.has(p.id);
        const name = el("span", "community-name");
        name.textContent = p.name;
        label.append(cb, name);
        const desc = el("div", "community-desc");
        desc.textContent = p.desc;
        const conflict = el("div", "community-conflict");
        conflict.textContent = "冲突：" + p.conflicts;
        cb.addEventListener("change", () => {
          if (cb.checked) page.community.add(p.id);
          else page.community.delete(p.id);
          row.classList.toggle("on", cb.checked);
          E.updateDirty();
        });
        row.append(label, desc, conflict);
        list.append(row);
      }
      card.append(list);
      card.querySelector(".community-diff-button")?.addEventListener("click", () => {
        if (TAB_FILES[tab]) E.showFileDiff(TAB_FILES[tab]);
      });
      view.prepend(card);
    }
    // 快速开关页本身已是一等的社区 Mod 开关，加一句说明即可。
    const tg = $("view-toggles");
    if (tg && !tg.querySelector(".community-note")) {
      const note = el("div", "card community-note");
      note.innerHTML =
        `<p class="hint">说明：本页四个开关对应社区 Mod「法术排名显示 / 快乐钥匙日食房 / 灵剑增强 / 8 倍毒液伤害」。` +
        `其余社区 Mod（武器解锁、一费火焰雨、资源精简、诅咒附魔附加毒液、出门催化系列、八光环与刷新）` +
        `已按语义拆分，分别放在对应页面顶部的「社区 Mod 预设」卡片中。</p>`;
      tg.append(note);
    }
    E.updateDirty();
  }

  // ── 通用小组件 ────────────────────────────────────────
  function el(tag, cls, html) {
    const node = document.createElement(tag);
    if (cls) node.className = cls;
    if (html !== undefined) node.innerHTML = html;
    return node;
  }

  // 紧凑表单项：[开关] 名称（+副文本）；点击开关区域由 label 原生处理，避免二次触发。
  function buildSwitchItem(name, sub, checked, onChange) {
    const item = el("div", "fi" + (checked ? " on" : ""));
    item.innerHTML =
      `<span><label class="switch"><input type="checkbox"><i></i></label></span>` +
      `<div class="fi-main"><div class="fi-name"></div>` +
      (sub ? `<div class="fi-sub"></div>` : "") +
      `</div>`;
    item.querySelector(".fi-name").textContent = name;
    if (sub) item.querySelector(".fi-sub").textContent = sub;
    const cb = item.querySelector("input");
    cb.checked = !!checked;
    cb.addEventListener("change", () => {
      item.classList.toggle("on", cb.checked);
      onChange(cb.checked);
    });
    item.addEventListener("click", (e) => {
      if (e.target.closest("label.switch") || e.target.closest("input")) return;
      cb.click();
    });
    return { item, cb };
  }

  // ── 1. 快速开关 ───────────────────────────────────────
  function initToggles() {
    const bind = (id, key) => {
      const cb = $(id);
      cb.addEventListener("change", () => {
        page.toggles[key] = cb.checked;
        E.updateDirty();
      });
    };
    bind("tgRank", "rank");
    bind("tgHappyKey", "happy");
    bind("tgSword", "sword");
    $("tgSwordCircle").addEventListener("change", (e) => {
      page.toggles.circle = e.target.checked;
      E.updateDirty();
    });
    $("tgVenom").addEventListener("input", (e) => {
      const orig = catalog?.venom ? catalog.venom.min : 4;
      const v = E.num(e.target.value);
      page.toggles.venom = v !== null && !E.same(v, orig) ? v : null;
      E.updateDirty();
    });
    $("venomReset").addEventListener("click", () => {
      const orig = catalog?.venom ? catalog.venom.min : 4;
      $("tgVenom").value = orig;
      page.toggles.venom = null;
      E.updateDirty();
    });
  }

  function syncToggles() {
    if (!catalog) return;
    $("tgVenom").disabled = false;
    $("tgVenom").value = page.toggles.venom ?? (catalog.venom ? catalog.venom.min : 4);
  }

  // ── 2. 武器解锁 ───────────────────────────────────────
  function buildWeapons() {
    const grid = $("weaponGrid");
    grid.innerHTML = "";
    if (!catalog) return;
    for (const w of catalog.weapons) {
      const key = keyOf(w);
      const { item, cb } = buildSwitchItem(w.name, "", page.weapons.has(key), (on) => {
        if (on) page.weapons.add(key);
        else page.weapons.delete(key);
        E.updateDirty();
      });
      item.dataset.key = key;
      grid.appendChild(item);
    }
    $("weaponCounter").textContent = `已解锁 ${page.weapons.size} / ${catalog.weapons.length}`;
  }

  function weaponFilter() {
    const q = $("weaponSearch").value.trim().toLowerCase();
    document.querySelectorAll("#weaponGrid .fi").forEach((it) => {
      it.style.display = !q || it.textContent.toLowerCase().includes(q) ? "" : "none";
    });
  }

  function initWeapons() {
    $("weaponSearch").addEventListener("input", weaponFilter);
    $("weaponUnlockAll").addEventListener("click", () => {
      if (!catalog) return;
      catalog.weapons.forEach((w) => page.weapons.add(keyOf(w)));
      buildWeapons();
      weaponFilter();
      E.updateDirty();
    });
    $("weaponResetAll").addEventListener("click", () => {
      page.weapons.clear();
      buildWeapons();
      weaponFilter();
      E.updateDirty();
    });
  }

  // ── 3. 法术调整 ───────────────────────────────────────
  // 需求 4：支持勾选后批量修改法力消耗（全选 / 反选 / 清空 + 批量设值）。
  const spellSel = new Set(); // 已勾选的法术 id（仅界面选择，不影响 page.spells）

  function buildSpells() {
    const grid = $("spellGrid");
    grid.innerHTML = "";
    if (!catalog) return;
    // 重建后丢弃已不存在于列表里的选择。
    const ids = new Set(catalog.spells.map((s) => s.id));
    for (const id of [...spellSel]) if (!ids.has(id)) spellSel.delete(id);
    for (const s of catalog.spells) {
      const changed = page.spells.has(s.id);
      const item = el("div", "fi" + (changed ? " on" : ""));
      item.dataset.id = s.id;
      item.innerHTML =
        `<input type="checkbox" class="pick">` +
        `<div class="fi-main"><div class="fi-name"></div><div class="fi-sub"></div></div>` +
        `<div class="mana-box"><span class="mana-label">法力</span>` +
        `<input class="mana-input" type="number" data-orig="${s.mana ?? ""}"></div>`;
      item.querySelector(".fi-name").textContent = s.name;
      item.querySelector(".fi-sub").textContent = s.desc || "";
      const pick = item.querySelector(".pick");
      pick.checked = spellSel.has(s.id);
      pick.addEventListener("change", () => {
        if (pick.checked) spellSel.add(s.id);
        else spellSel.delete(s.id);
        updateSpellSel();
      });
      const inp = item.querySelector(".mana-input");
      inp.value = changed ? page.spells.get(s.id) : s.mana;
      inp.classList.toggle("changed", changed);
      inp.addEventListener("input", () => {
        const v = E.num(inp.value);
        if (v !== null && !E.same(v, s.mana)) {
          page.spells.set(s.id, v);
          inp.classList.add("changed");
          item.classList.add("on");
        } else {
          page.spells.delete(s.id);
          inp.classList.remove("changed");
          item.classList.remove("on");
        }
        $("spellCounter").textContent = `已修改 ${page.spells.size} / ${catalog.spells.length}`;
        E.updateDirty();
      });
      grid.appendChild(item);
    }
    $("spellCounter").textContent = `已修改 ${page.spells.size} / ${catalog.spells.length}`;
    updateSpellSel();
  }

  /** 当前可见（未被搜索/过滤藏起来）的法术 id。批量操作只作用于可见项。 */
  function visibleSpellIds() {
    return [...document.querySelectorAll("#spellGrid .fi")]
      .filter((it) => it.style.display !== "none")
      .map((it) => Number(it.dataset.id));
  }

  function updateSpellSel() {
    const n = spellSel.size;
    $("spellSelCount").textContent = `已选 ${n} 项`;
    const all = $("spellCheckAll");
    const vis = visibleSpellIds();
    all.checked = vis.length > 0 && vis.every((id) => spellSel.has(id));
    all.indeterminate = !all.checked && vis.some((id) => spellSel.has(id));
  }

  function setSpellSelection(ids, on) {
    for (const id of ids) {
      if (on) spellSel.add(id);
      else spellSel.delete(id);
    }
    syncSpellCheckboxes();
    updateSpellSel();
  }

  /** 把界面上的勾选框同步成 spellSel 的真实状态。 */
  function syncSpellCheckboxes() {
    document.querySelectorAll("#spellGrid .fi").forEach((it) => {
      const cb = it.querySelector(".pick");
      if (cb) cb.checked = spellSel.has(Number(it.dataset.id));
    });
  }

  /** 把选中项的法力统一设为 value / null（null = 恢复原版）。 */
  function applySpellBulk(value) {
    if (!catalog) return;
    if (!spellSel.size) {
      E.toast("请先勾选要修改的法术", "bad");
      return;
    }
    let n = 0;
    for (const id of spellSel) {
      const s = catalog.spells.find((x) => x.id === id);
      if (!s) continue;
      if (value === null) {
        page.spells.delete(id);
      } else if (!E.same(value, s.mana)) {
        page.spells.set(id, value);
      } else {
        page.spells.delete(id);
      }
      n++;
    }
    // 只刷新受影响的那几项，避免整表重建丢焦点。
    document.querySelectorAll("#spellGrid .fi").forEach((it) => {
      const id = Number(it.dataset.id);
      const s = catalog.spells.find((x) => x.id === id);
      if (!s) return;
      const changed = page.spells.has(id);
      it.classList.toggle("on", changed);
      const inp = it.querySelector(".mana-input");
      inp.value = changed ? page.spells.get(id) : s.mana;
      inp.classList.toggle("changed", changed);
    });
    $("spellCounter").textContent = `已修改 ${page.spells.size} / ${catalog.spells.length}`;
    E.updateDirty();
    E.toast(value === null
      ? `已把 ${n} 项法术的法力恢复原版（应用后生效）`
      : `已把 ${n} 项法术的法力设为 ${value}（应用后生效）`, "ok");
  }

  function spellFilter() {
    const q = $("spellSearch").value.trim().toLowerCase();
    const only = $("spellOnlyMod").checked;
    document.querySelectorAll("#spellGrid .fi").forEach((it) => {
      const okQ = !q || it.textContent.toLowerCase().includes(q);
      const okM = !only || it.classList.contains("on");
      it.style.display = okQ && okM ? "" : "none";
    });
    updateSpellSel();
  }

  function initSpells() {
    $("spellSearch").addEventListener("input", spellFilter);
    $("spellOnlyMod").addEventListener("change", spellFilter);
    $("spellCheckAll").addEventListener("change", (e) => {
      setSpellSelection(visibleSpellIds(), e.target.checked);
    });
    $("spellInvert").addEventListener("click", () => {
      const vis = visibleSpellIds();
      for (const id of vis) {
        if (spellSel.has(id)) spellSel.delete(id);
        else spellSel.add(id);
      }
      syncSpellCheckboxes();
      updateSpellSel();
    });
    $("spellCheckNone").addEventListener("click", () => setSpellSelection(visibleSpellIds(), false));
    $("spellBulkApply").addEventListener("click", () => {
      const v = E.num($("spellBulkValue").value);
      if (v === null) {
        E.toast("请输入要批量设置的法力值", "bad");
        return;
      }
      applySpellBulk(v);
    });
    $("spellBulkReset").addEventListener("click", () => applySpellBulk(null));
    $("spellResetAll").addEventListener("click", () => {
      page.spells.clear();
      buildSpells();
      spellFilter();
      E.updateDirty();
      E.toast("法术法力已全部还原为原版（应用后生效）", "ok");
    });
  }

  // ── 4. 房间管理 ───────────────────────────────────────
  function buildRooms() {
    const grid = $("roomGrid");
    grid.innerHTML = "";
    if (!catalog) return;
    const rooms = catalog.rooms.filter((r) => REGULAR_ROOMS.includes(r.type_name));
    for (const r of rooms) {
      const id = String(r.room);
      const off = page.rooms.has(id);
      const weight = off ? page.rooms.get(id) : r.weight;
      const item = el("div", "fi" + (off ? " on" : ""));
      item.dataset.room = id;
      item.innerHTML =
        `<span><label class="switch"><input type="checkbox"><i></i></label></span>` +
        `<div class="fi-main"><div class="fi-name"></div>` +
        `<div class="fi-sub mono">权重 <span class="rw">${r.weight}</span></div></div>` +
        `<div class="mana-box"><span class="mana-label">权重</span>` +
        `<input class="mana-input" type="number" step="0.05" data-orig="${r.weight}"></div>`;
      item.querySelector(".fi-name").textContent = ROOM_NAMES[r.type_name] || r.type_name;
      const cb = item.querySelector("input");
      const inp = item.querySelector(".mana-input");
      cb.checked = off;
      inp.value = weight;
      inp.disabled = off;
      inp.classList.toggle("changed", off);
      cb.addEventListener("change", () => {
        if (cb.checked) {
          page.rooms.set(id, 0);
          inp.value = 0;
          inp.disabled = true;
          inp.classList.add("changed");
          item.classList.add("on");
        } else {
          page.rooms.delete(id);
          inp.value = r.weight;
          inp.disabled = false;
          inp.classList.remove("changed");
          item.classList.remove("on");
        }
        item.querySelector(".rw").textContent = inp.value;
        $("roomCounter").textContent = `已修改 ${page.rooms.size} / ${rooms.length}`;
        E.updateDirty();
      });
      inp.addEventListener("input", () => {
        const v = E.num(inp.value);
        if (v !== null && !E.same(v, r.weight)) {
          page.rooms.set(id, v);
          inp.classList.add("changed");
          item.classList.add("on");
        } else {
          page.rooms.delete(id);
          inp.classList.remove("changed");
          item.classList.remove("on");
        }
        item.querySelector(".rw").textContent = inp.value;
        $("roomCounter").textContent = `已修改 ${page.rooms.size} / ${rooms.length}`;
        E.updateDirty();
      });
      grid.appendChild(item);
    }
    $("roomCounter").textContent = `已修改 ${page.rooms.size} / ${rooms.length}`;
  }

  function initRooms() {
    $("roomResetAll").addEventListener("click", () => {
      page.rooms.clear();
      buildRooms();
      E.updateDirty();
      E.toast("房间设置已全部还原（应用后生效）", "ok");
    });
  }

  // ── 5. 附魔编辑 ───────────────────────────────────────
  // 需求 4：支持勾选多条后批量编辑（全选 / 反选 / 清空）。
  const encSel = new Set(); // 已勾选的附魔行号（仅界面选择）

  function buildEnchants() {
    const grid = $("encGrid");
    grid.innerHTML = "";
    if (!catalog) return;
    const rows = new Set(catalog.enchants.map((e) => e.row));
    for (const row of [...encSel]) if (!rows.has(row)) encSel.delete(row);
    for (const e0 of catalog.enchants) {
      grid.appendChild(buildEncCard(e0));
    }
    updateEncCount();
    updateEncSel();
  }

  function buildEncCard(orig) {
    const edit = page.enchants.get(orig.row);
    const cur = edit ? Object.assign({}, orig, edit) : orig;
    const card = el("div", "enc-card" + (edit ? " on" : ""));
    card.dataset.enc = orig.row;
    card.innerHTML =
      `<div class="enc-head">` +
      `<label class="enc-pick"><input type="checkbox" class="pick"></label>` +
      `<div class="enc-name"></div>` +
      `<button class="btn sm enc-edit-btn">编辑</button></div>` +
      `<div class="enc-summary">${encSummary(cur)}</div>`;
    card.querySelector(".enc-name").textContent = encTitle(cur);
    const pick = card.querySelector(".pick");
    pick.checked = encSel.has(orig.row);
    pick.addEventListener("change", () => {
      if (pick.checked) encSel.add(orig.row);
      else encSel.delete(orig.row);
      updateEncSel();
    });
    card.querySelector(".enc-edit-btn").addEventListener("click", () => openEncModal(orig.row));
    return card;
  }

  /** 当前可见（未被筛选藏起来）的附魔行号。 */
  function visibleEncRows() {
    return [...document.querySelectorAll("#encGrid .enc-card")]
      .filter((c) => c.style.display !== "none")
      .map((c) => Number(c.dataset.enc));
  }

  function updateEncSel() {
    const el2 = $("encSelCount");
    if (!el2) return;
    el2.textContent = `已选 ${encSel.size} 项`;
    const all = $("encCheckAll");
    const vis = visibleEncRows();
    all.checked = vis.length > 0 && vis.every((r) => encSel.has(r));
    all.indeterminate = !all.checked && vis.some((r) => encSel.has(r));
  }

  function setEncSelection(rows, on) {
    for (const r of rows) {
      if (on) encSel.add(r);
      else encSel.delete(r);
    }
    document.querySelectorAll("#encGrid .enc-card").forEach((c) => {
      const cb = c.querySelector(".pick");
      if (cb) cb.checked = encSel.has(Number(c.dataset.enc));
    });
    updateEncSel();
  }

  function rerenderEnc(row) {
    const orig = catalog.enchants.find((e) => e.row === row);
    if (!orig) return;
    const grid = $("encGrid");
    const old = grid.querySelector(`.enc-card[data-enc="${row}"]`);
    if (old) old.remove();
    grid.appendChild(buildEncCard(orig));
    encFilter();
  }

  function updateEncCount() {
    $("encCounter").textContent = `已修改 ${page.enchants.size} 条`;
  }

  function initEncFilters() {
    if (!catalog) return;
    const fill = (id, values, labelFn, emptyLabel) => {
      const sel = $(id);
      const current = sel.value;
      sel.innerHTML = `<option value="">${emptyLabel}</option>` +
        values.map((v) => `<option value="${v}">${labelFn(v)}</option>`).join("");
      if ([...sel.options].some((o) => o.value === current)) sel.value = current;
    };
    fill("encFilterTier", [...new Set(catalog.enchants.map((e) => String(e.tier)))].sort(),
      (v) => QUALITY[v] || "T" + v, "品质：全部");
    fill("encFilterElem", [...new Set(catalog.enchants.map((e) => e.element))].sort(),
      (v) => ELEM[v] ?? v, "元素：全部");
    fill("encFilterEffect", [...new Set(catalog.enchants.map((e) => e.effect))].sort(),
      (v) => EFFECT[v] || v, "效果：全部");
  }

  function encFilter() {
    if (!catalog) return;
    const q = $("encSearch").value.trim().toLowerCase();
    const tier = $("encFilterTier").value;
    const elem = $("encFilterElem").value;
    const effect = $("encFilterEffect").value;
    const only = $("encOnlyMod").checked;
    document.querySelectorAll("#encGrid .enc-card").forEach((card) => {
      const row = Number(card.dataset.enc);
      const orig = catalog.enchants.find((e) => e.row === row);
      const okQ = !q || (card.textContent.toLowerCase().includes(q) || String(row).includes(q));
      const okT = !tier || String(orig?.tier) === tier;
      const okE = !elem || orig?.element === elem;
      const okF = !effect || orig?.effect === effect;
      const okM = !only || page.enchants.has(row);
      card.style.display = okQ && okT && okE && okF && okM ? "" : "none";
    });
    updateEncSel();
  }

  function initEnchants() {
    ["encSearch", "encFilterTier", "encFilterElem", "encFilterEffect", "encOnlyMod"].forEach((id) => {
      $(id).addEventListener(id === "encSearch" ? "input" : "change", encFilter);
    });
    // 弹窗内下拉只填一次。
    $("mCond").innerHTML = Object.keys(COND).map((k) => `<option value="${k}">${COND[k]}</option>`).join("");
    $("mEffect").innerHTML = Object.keys(EFFECT).map((k) => `<option value="${k}">${EFFECT[k]}</option>`).join("");
    $("mCancel").addEventListener("click", closeEncModal);
    $("encModalMask").addEventListener("click", (e) => {
      if (e.target === $("encModalMask")) closeEncModal();
    });
    $("mSave").addEventListener("click", saveEncModal);
    $("mReset").addEventListener("click", resetEncModal);

    // ── 批量选中（需求 4）──
    $("encCheckAll").addEventListener("change", (e) => setEncSelection(visibleEncRows(), e.target.checked));
    $("encInvert").addEventListener("click", () => {
      for (const r of visibleEncRows()) {
        if (encSel.has(r)) encSel.delete(r);
        else encSel.add(r);
      }
      document.querySelectorAll("#encGrid .enc-card").forEach((c) => {
        const cb = c.querySelector(".pick");
        if (cb) cb.checked = encSel.has(Number(c.dataset.enc));
      });
      updateEncSel();
    });
    $("encCheckNone").addEventListener("click", () => setEncSelection(visibleEncRows(), false));
    $("encBulkEdit").addEventListener("click", openEncBulkModal);

    // ── 批量编辑弹窗 ──
    $("bCond").innerHTML = Object.keys(COND).map((k) => `<option value="${k}">${COND[k]}</option>`).join("");
    $("bEffect").innerHTML = Object.keys(EFFECT).map((k) => `<option value="${k}">${EFFECT[k]}</option>`).join("");
    // 勾选「修改」才启用对应的输入控件，避免误写。
    [["bTriggerOn", "bTrigger"], ["bCondOn", "bCond"], ["bEffectOn", "bEffect"], ["bValueOn", "bValue"]]
      .forEach(([cbId, inputId]) => {
        $(cbId).addEventListener("change", () => {
          $(inputId).disabled = !$(cbId).checked;
        });
      });
    $("bCancel").addEventListener("click", closeEncBulkModal);
    $("encBulkMask").addEventListener("click", (e) => {
      if (e.target === $("encBulkMask")) closeEncBulkModal();
    });
    $("bSave").addEventListener("click", saveEncBulkModal);
  }

  // ── 附魔批量编辑 ──────────────────────────────────────
  function openEncBulkModal() {
    if (!encSel.size) {
      E.toast("请先勾选要修改的附魔", "bad");
      return;
    }
    $("encBulkTitle").textContent = `批量编辑附魔`;
    $("encBulkSub").textContent =
      `将对选中的 ${encSel.size} 条附魔生效；只写入勾选了「修改」的字段，其余字段保持原样。`;
    // 每次打开都重置为「全部不改」，避免上次的选择误伤。
    ["bTriggerOn", "bCondOn", "bEffectOn", "bValueOn"].forEach((id) => { $(id).checked = false; });
    ["bTrigger", "bCond", "bEffect", "bValue"].forEach((id) => { $(id).disabled = true; });
    $("bValue").value = "";
    $("encBulkMask").classList.add("show");
  }

  function closeEncBulkModal() {
    $("encBulkMask").classList.remove("show");
  }

  function saveEncBulkModal() {
    const touched = {
      trigger: $("bTriggerOn").checked,
      cond: $("bCondOn").checked,
      effect: $("bEffectOn").checked,
      value: $("bValueOn").checked,
    };
    if (!touched.trigger && !touched.cond && !touched.effect && !touched.value) {
      E.toast("请至少勾选一个要批量修改的字段", "bad");
      return;
    }
    if (touched.value && E.num($("bValue").value) === null && String($("bValue").value).trim() === "") {
      E.toast("请输入要批量设置的效果值", "bad");
      return;
    }

    const rows = [...encSel];
    for (const row of rows) {
      const orig = catalog.enchants.find((e) => e.row === row);
      if (!orig) continue;
      // 以该行「当前生效值」为基底（原版 + 已有编辑），只覆盖勾选的字段。
      const existing = page.enchants.get(row);
      const base = existing ? Object.assign({}, orig, existing) : orig;
      const next = {
        trigger: touched.trigger ? $("bTrigger").value : base.trigger,
        cond: touched.cond ? $("bCond").value : base.cond,
        effect: touched.effect ? $("bEffect").value : base.effect,
        value: touched.value ? parseValueInput($("bValue").value, base.value) : base.value,
      };
      const changed = next.trigger !== orig.trigger || next.cond !== orig.cond ||
        next.effect !== orig.effect || JSON.stringify(next.value) !== JSON.stringify(orig.value);
      if (changed) page.enchants.set(row, next);
      else page.enchants.delete(row);
    }
    for (const row of rows) rerenderEnc(row);
    updateEncCount();
    E.updateDirty();
    E.toast(`已批量修改 ${rows.length} 条附魔（应用后生效）`, "ok");
    closeEncBulkModal();
  }

  let editingRow = null;
  function openEncModal(row) {
    const orig = catalog.enchants.find((e) => e.row === row);
    if (!orig) return;
    editingRow = row;
    const edit = page.enchants.get(row);
    const cur = edit ? Object.assign({}, orig, edit) : orig;
    $("encModalTitle").textContent = encTitle(orig);
    $("encModalSub").textContent = `行 #${orig.row} · 修改后卡片会高亮，应用修改后生效`;
    $("mTrigger").value = cur.trigger;
    $("mCond").value = cur.cond;
    $("mEffect").value = cur.effect;
    $("mValue").value = cur.value;
    $("mOrig").textContent = `触发 ${TRIGGER[orig.trigger] || orig.trigger} · ${COND[orig.cond] || orig.cond} · ${EFFECT[orig.effect] || orig.effect} · 值 ${orig.value}`;
    $("encModalMask").classList.add("show");
  }

  function closeEncModal() {
    $("encModalMask").classList.remove("show");
    editingRow = null;
  }

  function parseValueInput(text, orig) {
    const t = String(text).trim();
    if (t !== "" && Number.isFinite(Number(t))) {
      // 原值是数字就写数字，否则保持字符串（如 "20%"）。
      return typeof orig === "number" ? Number(t) : (Number.isInteger(Number(t)) ? Number(t) : Number(t));
    }
    return t;
  }

  function saveEncModal() {
    if (editingRow === null) return;
    const row = editingRow;
    const orig = catalog.enchants.find((e) => e.row === row);
    const edit = {
      trigger: $("mTrigger").value,
      cond: $("mCond").value,
      effect: $("mEffect").value,
      value: parseValueInput($("mValue").value, orig.value),
    };
    const changed = edit.trigger !== orig.trigger || edit.cond !== orig.cond ||
      edit.effect !== orig.effect || JSON.stringify(edit.value) !== JSON.stringify(orig.value);
    if (changed) page.enchants.set(row, edit);
    else page.enchants.delete(row);
    rerenderEnc(row);
    updateEncCount();
    E.updateDirty();
    E.toast(`附魔 行#${row} 已保存（应用后生效）`, "ok");
    closeEncModal();
  }

  function resetEncModal() {
    if (editingRow === null) return;
    page.enchants.delete(editingRow);
    rerenderEnc(editingRow);
    updateEncCount();
    E.updateDirty();
    E.toast(`附魔 行#${editingRow} 已恢复原版（应用后生效）`, "ok");
    closeEncModal();
  }

  // ── 6. 出门催化 ───────────────────────────────────────
  function buildCatalysts() {
    const grid = $("catGrid");
    grid.innerHTML = "";
    if (!catalog) return;
    for (const c of catalog.catalysts) {
      const checked = page.cats.has(c.ability);
      const isSummon = c.ability === SUMMON_ABILITY;
      const item = el("div", "fi" + (checked ? " on" : ""));
      item.innerHTML =
        `<input type="checkbox">` +
        `<div class="fi-main"><div class="fi-name"></div><div class="fi-sub mono">${c.ability}</div>` +
        (isSummon
          ? `<div class="tg-sub">出门数量 <input class="mana-input" type="number" min="1" style="width:64px">` +
            `<span class="dim">原版 ${c.pairs.find((p) => p[0] === 20)?.[1] ?? 1}</span></div>`
          : "") +
        `</div>`;
      item.querySelector(".fi-name").textContent = c.name || c.ability;
      const cb = item.querySelector("input[type=checkbox]");
      const extra = item.querySelector(".tg-sub input");
      cb.checked = checked;
      if (extra) {
        extra.disabled = !checked;
        extra.value = page.summon ?? 15;
        extra.addEventListener("input", () => {
          const v = E.num(extra.value);
          page.summon = v !== null && v >= 1 ? v : null;
          E.updateDirty();
        });
        extra.addEventListener("click", (e) => e.stopPropagation());
      }
      cb.addEventListener("change", () => {
        item.classList.toggle("on", cb.checked);
        if (cb.checked) {
          page.cats.add(c.ability);
          // 勾选灵体伙伴时，数量输入框里的默认值（15）即生效值。
          if (isSummon && page.summon === null) {
            page.summon = E.num(extra.value) ?? null;
          }
        } else {
          page.cats.delete(c.ability);
          if (isSummon) page.summon = null;
        }
        if (extra) extra.disabled = !cb.checked;
        $("catCounter").textContent = `已选 ${page.cats.size} / ${catalog.catalysts.length}`;
        E.updateDirty();
      });
      item.addEventListener("click", (e) => {
        if (e.target.closest("input") || e.target.closest(".tg-sub")) return;
        cb.click();
      });
      grid.appendChild(item);
    }
    $("catCounter").textContent = `已选 ${page.cats.size} / ${catalog.catalysts.length}`;
  }

  function initCatalysts() {
    $("catAll").addEventListener("click", () => {
      if (!catalog) return;
      catalog.catalysts.forEach((c) => page.cats.add(c.ability));
      buildCatalysts();
      E.updateDirty();
    });
    $("catNone").addEventListener("click", () => {
      page.cats.clear();
      page.summon = null;
      buildCatalysts();
      E.updateDirty();
    });
  }

  // ── 7. 植物商人 ───────────────────────────────────────
  function initBotanist() {
    const bindNum = (id, key, resetId) => {
      const inp = $(id);
      inp.addEventListener("input", () => {
        const orig = botanistOrig(key);
        const v = E.num(inp.value);
        page.botanist[key] = v !== null && !E.same(v, orig) ? v : null;
        E.updateDirty();
      });
      $(resetId).addEventListener("click", () => {
        inp.value = botanistOrig(key);
        page.botanist[key] = null;
        E.updateDirty();
      });
    };
    bindNum("valReroll", "blessing", "rerollReset");
    bindNum("valTeleReroll", "telescope", "teleRerollReset");

    const slider = $("valRelic");
    slider.addEventListener("input", () => {
      $("valRelicShow").textContent = slider.value;
      const orig = botanistOrig("relic");
      const v = Number(slider.value);
      page.botanist.relic = !E.same(v, orig) ? v : null;
      E.updateDirty();
    });
    $("relicReset").addEventListener("click", () => {
      slider.value = botanistOrig("relic");
      $("valRelicShow").textContent = slider.value;
      page.botanist.relic = null;
      E.updateDirty();
    });
  }

  function botanistOrig(key) {
    const b = catalog?.botanist;
    if (key === "blessing") return b ? b.blessing_reroll : 1;
    if (key === "telescope") return b ? b.telescope_reroll : 1;
    return b ? b.relic_slot : 1;
  }

  function syncBotanist() {
    if (!catalog?.botanist) return;
    $("valReroll").disabled = false;
    $("valTeleReroll").disabled = false;
    $("valRelic").disabled = false;
    $("valReroll").value = page.botanist.blessing ?? catalog.botanist.blessing_reroll;
    $("valTeleReroll").value = page.botanist.telescope ?? catalog.botanist.telescope_reroll;
    $("valRelic").value = page.botanist.relic ?? catalog.botanist.relic_slot;
    $("valRelicShow").textContent = $("valRelic").value;
  }

  // ── 后端接口 ──────────────────────────────────────────
  function patches() {
    const out = [];
    const t = page.toggles;
    if (t.rank && presets.localisation_spell_rank) out.push(presets.localisation_spell_rank);
    if (t.happy && presets.fightroom_happy_key) out.push(presets.fightroom_happy_key);
    if (t.sword) {
      const id = t.circle ? "hithandler_sword_with_circle" : "hithandler_sword_no_circle";
      if (presets[id]) out.push(presets[id]);
    }
    if (t.venom !== null && catalog?.venom) {
      const row = catalog.venom.row;
      out.push({
        id: "venom_custom",
        target: "array_hithandler.json",
        changes: [
          [`/data/7/${row}/0`, t.venom, catalog.venom.min],
          [`/data/8/${row}/0`, t.venom, catalog.venom.max],
        ],
      });
    }
    // 社区 Mod 预设（快速开关那四个由上面的 t.* 处理，这里只加其它页面的）。
    for (const id of page.community) {
      if (presets[id]) out.push(presets[id]);
    }
    return out;
  }

  function edits() {
    return {
      weapons: [...page.weapons],
      spells: Object.fromEntries(page.spells),
      rooms: Object.fromEntries(page.rooms),
      enchants: Object.fromEntries([...page.enchants].map(([row, e]) => [String(row), e])),
      catalysts: [...page.cats],
      summon_count: page.summon,
      venom_damage: page.toggles.venom,
      blessing_reroll: page.botanist.blessing,
      telescope_reroll: page.botanist.telescope,
      relic_slots: page.botanist.relic,
    };
  }

  function editTargets() {
    const files = [];
    const push = (f) => { if (!files.includes(f)) files.push(f); };
    if (page.weapons.size) push("array_arsenal.json");
    if (page.spells.size) push("dictionary_spellbook.json");
    if (page.rooms.size) push("array_roombalancing.json");
    if (page.enchants.size) push("array_modificatorsbook.json");
    if (page.cats.size || page.summon !== null) push("array_voidcatalyst.json");
    if (page.toggles.venom !== null) push("array_hithandler.json");
    if (page.botanist.blessing !== null || page.botanist.telescope !== null || page.botanist.relic !== null) {
      push("array_botanist.json");
    }
    return files;
  }

  function dirtyCount() {
    let n = 0;
    const t = page.toggles;
    if (t.rank) n++;
    if (t.happy) n++;
    if (t.sword) n++;
    if (t.venom !== null) n++;
    n += page.weapons.size + page.spells.size + page.rooms.size + page.enchants.size;
    n += page.cats.size + (page.summon !== null ? 1 : 0);
    n += page.community.size;
    for (const k of ["blessing", "telescope", "relic"]) {
      if (page.botanist[k] !== null) n++;
    }
    return n;
  }

  function exportState() {
    return {
      toggles: { ...page.toggles },
      weapons: [...page.weapons],
      spells: Object.fromEntries(page.spells),
      rooms: Object.fromEntries(page.rooms),
      enchants: Object.fromEntries([...page.enchants].map(([row, e]) => [String(row), e])),
      cats: [...page.cats],
      summon: page.summon,
      botanist: { ...page.botanist },
      community: [...page.community],
    };
  }

  function hydrate(saved) {
    if (!saved || typeof saved !== "object") return;
    try {
      if (saved.toggles) Object.assign(page.toggles, saved.toggles);
      (saved.weapons || []).forEach((k) => page.weapons.add(k));
      Object.entries(saved.spells || {}).forEach(([k, v]) => page.spells.set(Number(k), v));
      Object.entries(saved.rooms || {}).forEach(([k, v]) => page.rooms.set(k, v));
      Object.entries(saved.enchants || {}).forEach(([k, v]) => page.enchants.set(Number(k), v));
      (saved.cats || []).forEach((k) => page.cats.add(k));
      page.summon = saved.summon ?? null;
      (saved.community || []).forEach((id) => page.community.add(id));
      if (saved.botanist) Object.assign(page.botanist, saved.botanist);
      // 界面复选框同步（目录加载后再由 build* 使用 page 状态）。
      $("tgRank").checked = page.toggles.rank;
      $("tgHappyKey").checked = page.toggles.happy;
      $("tgSword").checked = page.toggles.sword;
      $("tgSwordCircle").checked = page.toggles.circle;
    } catch (err) {
      console.error("恢复页面状态失败", err);
    }
  }

  // ── 目录入口 ──────────────────────────────────────────
  E.pages.setCatalog = async (data) => {
    catalog = data;
    await preloadPresets();
    buildWeapons();
    buildSpells();
    buildRooms();
    buildEnchants();
    buildCatalysts();
    initEncFilters();
    syncToggles();
    syncBotanist();
    encFilter();
    buildCommunityCards();
  };
  E.pages.patches = patches;
  E.pages.edits = edits;
  E.pages.editTargets = editTargets;
  E.pages.dirtyCount = dirtyCount;
  E.pages.exportState = exportState;
  E.pages.hydrate = hydrate;

  initToggles();
  initWeapons();
  initSpells();
  initRooms();
  initEnchants();
  initCatalysts();
  initBotanist();
})();
