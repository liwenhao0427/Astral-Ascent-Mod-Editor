#pragma once

// 局内覆盖层：挂钩 IDXGISwapChain::Present，用 ImGui 绘制 F1 控制面板。
namespace Overlay {
    void Init();          // 后台线程安装挂钩并初始化
    bool IsVisible();
    void SetVisible(bool visible);
    void Toggle();
}
