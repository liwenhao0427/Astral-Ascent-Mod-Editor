// 法术调整页：把原「法术属性」模块 + 原「法术调整」tab 合并成一个页面。
//
// 每个法术一条卡片：卡片上直接给「法力消耗」输入框（唯一可批量的字段），
// 点「编辑」在详情弹窗里能看到全部自定义属性 —— 参数 A/B、元素亲和、
// 可出等级区间，以及关联命中行的基础伤害。
//
// 复用 moduleview 的通用视图，页面本身只加一段用法说明。
(function () {
  "use strict";

  const E = window.EDITOR;
  const V = window.MVIEW;

  const view = V.create("spells", {
    host: "spellHost",
    hint:
      "用法：卡片上的「法力消耗」可以直接改，勾选多条后可用批量条统一设为某个值或按倍率缩放；" +
      "其余属性（参数 A/B、元素亲和、可出等级区间、关联命中行伤害）点「编辑」在弹窗里逐条调整，不支持批量。" +
      "法术与命中行分属 dictionary_spellbook.json 与 array_hithandler.json，保存时会分别写入。",
  });

  window.SPELLPAGE = {
    mount: () => view.mount(),
    // 数据缓存可能在「还原 / 重新初始化」后被清掉，refresh 直接重新挂载更稳。
    refresh: () => view.mount(),
  };

  E.pages.registerPage("spells", window.SPELLPAGE);
})();
