// 其他页：没有被专门页面接管的模块，一张卡片一个数据表。
//
// 卡片默认折叠（24 个模块一次性全读太慢），点「展开」才读取该表并渲染条目列表。
// 排序沿用后端 MODULES 的声明顺序，并按 group 插入分组小标题，方便定位。
(function () {
  "use strict";

  const E = window.EDITOR;
  const M = window.MSTATE;
  const V = window.MVIEW;

  const host = document.getElementById("otherHost");
  let built = false;
  let views = [];

  function build() {
    host.innerHTML = "";
    views = [];
    const infos = M.state.infos.filter((info) => info.home === "other");
    if (!infos.length) {
      host.appendChild(
        V.el("div", "card", '<div class="empty">没有归入「其他」的数据表</div>')
      );
      return;
    }

    const intro = V.el("div", "card");
    intro.appendChild(
      V.el(
        "p",
        "hint",
        "这里收纳的是没有被专门页面接管的数据表，共 " +
          infos.length +
          " 个。这些表没有官方说明，字段含义由脚本按语义键推断，改动前建议先在「备份与还原」里创建一次备份；" +
          "每张卡片点「展开」即可就地编辑，字段旁的提示说明该值的用途。"
      )
    );
    host.appendChild(intro);

    let lastGroup = null;
    for (const info of infos) {
      if (info.group !== lastGroup) {
        lastGroup = info.group;
        host.appendChild(V.el("div", "mv-grouphead", V.esc(info.group)));
      }
      const holder = V.el("div", "mv-holder");
      host.appendChild(holder);
      const view = V.create(info.id, {
        host: holder,
        collapsible: true,
        title: info.title,
      });
      views.push(view);
    }
  }

  async function mount() {
    if (!built) {
      build();
      built = true;
    }
    // 只画头部；展开时由 moduleview 自己按需读取数据。
    for (const view of views) await view.mount();
  }

  window.OTHERPAGE = {
    mount,
    refresh: () => {
      if (built) build();
    },
  };

  E.pages.registerPage("other", window.OTHERPAGE);
})();
