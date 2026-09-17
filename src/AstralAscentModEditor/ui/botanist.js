// 植物商人页：花园里 Zim-Zim 的 15 项永久升级。
//
// 每项的各档价格是一条用 `*` 连接的字符串（如 `20*40*60*80*100*200*300*400*500*1000`），
// 后端已按档拆成独立字段，卡片上每档一个输入框；提交时由 state.js 用 `*` 拼回整串，
// 写回同一格，档数与原版保持一致。
//
// 不支持批量（各档档数不同，批量没有意义），但提供一个快捷按钮把**所有**选项的
// 各档价格统一设成同一个固定值。
(function () {
  "use strict";

  const E = window.EDITOR;
  const M = window.MSTATE;
  const V = window.MVIEW;

  const view = V.create("botanist", {
    host: "botanistHost",
    hint:
      "用法：每一档价格都是独立输入框，改哪档填哪档；「每档效果值」与「原版备注」在「编辑」弹窗里。" +
      "这里没有批量操作，但可以用右上角的快捷按钮把所有选项的价格一次性设成同一个值。",
    extraActions: [
      {
        label: "统一设置所有价格",
        onClick: () => {
          const m = M.mod("botanist");
          if (!m) return;
          const raw = prompt(
            "把所有选项的每一档价格都设成这个值（太阳碎片）：\n留空或取消则不修改。",
            ""
          );
          if (raw === null) return;
          const value = M.num(raw.trim());
          if (value === null) {
            E.toast("请输入一个数字", "bad");
            return;
          }
          let count = 0;
          for (const entry of m.entries) {
            for (const f of entry.fields) {
              if (!/^price:\d+$/.test(f.slot || "")) continue;
              M.setEdit("botanist", entry.key, f.id, value);
              count++;
            }
          }
          view.refresh();
          E.updateDirty();
          E.toast("已把 " + count + " 档价格统一设为 " + value);
        },
      },
    ],
  });

  window.BOTPAGE = {
    mount: () => view.mount(),
    refresh: () => view.refresh(),
  };

  E.pages.registerPage("botanist", window.BOTPAGE);
})();
