// 光环池页：array_relicsbook.json 的 416 个光环。
//
// 出现权重填 0 即从池中移除；档位 1-4 对应普通 / 英雄 / 神话 / 星体。
// 每张卡片显示游戏内的中文效果描述（后端按 `auraEffect_<语义标签>` 本地化模板拼出），
// 所以搜索框可以直接搜效果词，比如「点燃」「余烬」「护盾」。
// 单独一个 tab，复用 moduleview 的通用视图。
(function () {
  "use strict";

  const E = window.EDITOR;
  const V = window.MVIEW;

  const view = V.create("auras", {
    host: "auraHost",
    hint:
      "用法：搜索框可以按名称、行号，或描述里的效果词（如「点燃」「余烬」「护盾」）找光环；" +
      "「出现权重」调 0 就不再出现在光环祭坛的候选里，「档位」决定它算普通 / 英雄 / 神话 / 星体。" +
      "勾选多条后可批量统一权重或按倍率缩放。",
  });

  window.AURAPAGE = {
    mount: () => view.mount(),
    // 数据缓存可能在「还原 / 重新初始化」后被清掉，refresh 直接重新挂载更稳。
    refresh: () => view.mount(),
  };

  E.pages.registerPage("auras", window.AURAPAGE);
})();
