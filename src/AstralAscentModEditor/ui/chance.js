// 概率页：按稀有度调整光环 / 附魔 / 法术的出现概率。
//
// 数据全部落在 dictionary_globalvalues.json：
//   · aura_tierLootChance_wN / gambit_tierLootChance_wN = `90;4;0;6`
//     —— 游戏官方的「按稀有度抽取百分比」表，四个值依次是 普通 / 英雄 / 神话 / 星体；
//   · 法术没有稀有度权重表，只有等级区间（`3-7`）和几个出现概率。
//
// 页面本身只负责拼一张说明卡 + 把 4 个模块挂上去，条目渲染、搜索、批量
// 全部复用 moduleview 的通用视图。
(function () {
  "use strict";

  const E = window.EDITOR;
  const M = window.MSTATE;
  const V = window.MVIEW;

  const host = document.getElementById("chanceHost");
  let built = false;
  let views = [];

  function introCard() {
    const card = V.el("div", "card");
    const head = V.el("div", "card-head");
    head.appendChild(
      V.el(
        "h2",
        "",
        '概率调整方式 <span class="module-file mono">dictionary_globalvalues.json</span>'
      )
    );
    card.appendChild(head);
    card.appendChild(
      V.el(
        "p",
        "card-desc",
        "想「更容易出高稀有度」有两种做法，推荐第一种：" +
          "① <b>直接改稀有度权重</b>（本页前两张卡）：游戏为光环和附魔各留了一张按稀有度的抽取百分比表，" +
          "一行四个数，改一次就覆盖全部同稀有度物品，数值就是百分数，直观且可预测；" +
          "② <b>植物商人的「光环稀有度提升！/ 附魔稀有度提升！」</b>：对应 botanist 表的 luckAura / luckGambit，" +
          "它是「把普通概率按每级 +X% 转换成稀有概率」的运行时加成，需要玩家在局内花太阳碎片逐级购买，" +
          "最终概率还要叠加已购等级，没法直接指定；而且它和「植物商人」页的每档效果值走同一条写入路径，" +
          "两处同时改容易互相覆盖。所以本页以①为主，②仍然只在植物商人页调整。"
      )
    );
    card.appendChild(
      V.el(
        "p",
        "hint",
        "<b>法术是例外：</b>数据表里<b>没有</b>按稀有度的法术权重。一个法术能不能出现由它的" +
          "<b>等级区间</b>决定（法术书第 12 段，配合下面「法术等级区间」里的各世界设置），" +
          "所以法术那一组给的是「等级区间 + 出现概率」，不是稀有度权重。"
      )
    );
    card.appendChild(
      V.el(
        "p",
        "hint",
        "改动后点底部「应用修改」写入，重开游戏生效。四格之和按 100 理解即可，不必强行凑满。"
      )
    );
    return card;
  }

  function build() {
    host.innerHTML = "";
    views = [];
    const infos = M.state.infos.filter((info) => info.home === "chance");
    host.appendChild(introCard());
    if (!infos.length) {
      host.appendChild(
        V.el(
          "div",
          "card",
          '<div class="empty">还没有读到模块清单：请先在顶部选择游戏目录并点「校验」，' +
            "再回到本页（本页的 4 个数据表靠模块清单里的归属信息定位）。</div>"
        )
      );
      return;
    }
    for (const info of infos) {
      const holder = V.el("div", "mv-holder");
      host.appendChild(holder);
      const view = V.create(info.id, { host: holder, title: info.title });
      views.push(view);
    }
  }

  async function mount() {
    // 模块归属靠 list_modules 的 home 字段：用户若在校验完成前就点进来，
    // 清单还是空的，这里主动补读一次，避免整页空白。
    try {
      await M.loadInfos();
    } catch (err) {
      console.error("读取模块清单失败", err);
    }
    const ready = M.state.infos.some((info) => info.home === "chance");
    // 首次进入，或上次构建时清单还没就绪（会渲染成空页）时重建。
    if (!built || (!views.length && ready)) {
      build();
      built = true;
    }
    for (const view of views) await view.mount();
  }

  window.CHANCEPAGE = {
    mount,
    refresh: () => {
      if (built) build();
    },
  };

  E.pages.registerPage("chance", window.CHANCEPAGE);
})();
