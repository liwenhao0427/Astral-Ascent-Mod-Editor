#pragma once

#include "imgui.h"

// 面板视觉令牌（《Mod 开发 AI 执行指南》§6.6）。
// 所有尺寸为「未缩放」原始值，整体缩放由 Panel::ApplyScale 统一处理。
namespace Panel {

namespace Metrics {
constexpr float TitleBarHeight = 32.0f;
constexpr float StatusBarHeight = 26.0f;
constexpr float FooterBarHeight = 26.0f;
constexpr float NavWidth = 130.0f;
constexpr float NavItemHeight = 26.0f;
constexpr float WindowRounding = 10.0f;
constexpr float CardRounding = 8.0f;
constexpr float ButtonRounding = 6.0f;
constexpr float CardGap = 6.0f;
constexpr float MinScale = 0.6f;
constexpr float MaxScale = 2.5f;
constexpr float ScaleStep = 0.1f;
}  // namespace Metrics

namespace Colors {
extern const ImVec4 WindowBg;     // #15171C a=.97
extern const ImVec4 TitleBar;     // #1B1F27
extern const ImVec4 Card;         // #1E222A a=.92
extern const ImVec4 CardBorder;   // #2E333F
extern const ImVec4 NavActive;    // #2A3040
extern const ImVec4 TextTitle;    // #E8EAEF
extern const ImVec4 TextBody;     // #A7AEBB
extern const ImVec4 TextHint;     // #79808E
extern const ImVec4 Accent;       // #FFC94D
extern const ImVec4 Ok;           // #74D69A
extern const ImVec4 Warn;         // #F2A65A
extern const ImVec4 Danger;       // #EB6B6B
extern const ImVec4 ButtonMain;   // #B8862B
extern const ImVec4 ButtonMainHi; // #D9A233
}  // namespace Colors

// 建好 ImGui 上下文后调用一次：记住原始样式并套用面板配色。
void ApplyGlobalTheme();

// 整体缩放（0.6x ~ 2.5x），同时作用于字体与间距。
void ApplyScale(float scale);
float CurrentScale();

}  // namespace Panel
