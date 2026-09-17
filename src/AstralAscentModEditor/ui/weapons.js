// 武器被动页：array_arsenal.json 的 66 行（每角色 4 把武器 × 3 个被动）。
//
// 原先这一页是手写的「一个被动一个开关」：只能把解锁门槛改成 1，看不到也改不了
// 价格，也没法批量设成别的值（想全改 2 只能一条条点）。现在换成通用模块视图，
// 搜索 / 角色筛选 / 批量设值 / 批量恢复原版 / 改价格全部复用 moduleview。
// 后端 module_list.rs 的 HOMES 把 arsenal 归到本页（home = "weapons"），
// 因此「其他」页不会再重复出现同一张表。
(function () {
  "use strict";

  const E = window.EDITOR;
  const V = window.MVIEW;

  const view = V.create("arsenal", {
    host: "weaponHost",
    hint:
      "用法：解锁阈值改成 1 即开局可解锁，解锁价格是太阳碎片价格。" +
      "勾选多条后可批量「设为 / 乘 / 恢复原版」，也可以逐条点「编辑」在弹窗里改。" +
      "改动需点底部「应用修改」后重开游戏生效。",
  });

  window.WEAPONSPAGE = {
    mount: () => view.mount(),
    // 数据缓存可能在「还原 / 重新初始化」后被清掉，refresh 直接重新挂载更稳。
    refresh: () => view.mount(),
  };

  E.pages.registerPage("weapons", window.WEAPONSPAGE);
})();
