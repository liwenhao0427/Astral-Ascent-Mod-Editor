#pragma once

// 局内控制面板：§6 布局（自绘标题栏 + 左侧竖排导航 + 卡片内容 + 底部缩放条）。
namespace Panel {
    void Draw();

    // 危险操作：页面调用 Request* 弹二次确认；确认后由面板壳调用 Do* 执行。
    void RequestClearScan();
    void RequestClearFavorites();
    void DoClearScan();
    void DoClearFavorites();
}
