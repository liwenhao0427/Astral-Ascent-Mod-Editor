#include "panel_theme.h"

namespace Panel {

namespace Colors {
const ImVec4 WindowBg(0.0824f, 0.0902f, 0.1098f, 0.97f);    // #15171C
const ImVec4 TitleBar(0.1059f, 0.1216f, 0.1529f, 1.00f);    // #1B1F27
const ImVec4 Card(0.1176f, 0.1333f, 0.1647f, 0.92f);        // #1E222A
const ImVec4 CardBorder(0.1804f, 0.2000f, 0.2471f, 1.00f);  // #2E333F
const ImVec4 NavActive(0.1647f, 0.1882f, 0.2510f, 1.00f);   // #2A3040
const ImVec4 TextTitle(0.9098f, 0.9176f, 0.9373f, 1.00f);   // #E8EAEF
const ImVec4 TextBody(0.6549f, 0.6824f, 0.7333f, 1.00f);    // #A7AEBB
const ImVec4 TextHint(0.4745f, 0.5020f, 0.5569f, 1.00f);    // #79808E
const ImVec4 Accent(1.0000f, 0.7882f, 0.3020f, 1.00f);      // #FFC94D
const ImVec4 Ok(0.4549f, 0.8392f, 0.6039f, 1.00f);          // #74D69A
const ImVec4 Warn(0.9490f, 0.6510f, 0.3529f, 1.00f);        // #F2A65A
const ImVec4 Danger(0.9216f, 0.4196f, 0.4196f, 1.00f);      // #EB6B6B
const ImVec4 ButtonMain(0.7216f, 0.5255f, 0.1686f, 1.00f);  // #B8862B
const ImVec4 ButtonMainHi(0.8510f, 0.6353f, 0.2000f, 1.00f);// #D9A233
}  // namespace Colors

namespace {

ImGuiStyle g_baseStyle;
bool g_baseCaptured = false;
float g_scale = 1.0f;

// 尺寸令牌：先于 ScaleAllSizes 设置，会被一并缩放。
void ApplyMetrics(ImGuiStyle& style) {
    style.WindowRounding = Metrics::WindowRounding;
    style.ChildRounding = Metrics::CardRounding;
    style.FrameRounding = Metrics::ButtonRounding;
    style.GrabRounding = Metrics::ButtonRounding;
    style.PopupRounding = Metrics::CardRounding;
    style.ScrollbarRounding = Metrics::ButtonRounding;
    style.WindowBorderSize = 0.0f;
    style.ChildBorderSize = 1.0f;
    style.FrameBorderSize = 0.0f;
    style.WindowPadding = ImVec2(0.0f, 0.0f);  // 标题栏自绘，窗口不留内边距
    style.ItemSpacing = ImVec2(6.0f, 5.0f);
}

void ApplyColors(ImGuiStyle& style) {
    ImVec4* c = style.Colors;
    c[ImGuiCol_WindowBg] = Colors::WindowBg;
    c[ImGuiCol_ChildBg] = Colors::Card;
    c[ImGuiCol_Border] = Colors::CardBorder;
    c[ImGuiCol_Text] = Colors::TextBody;
    c[ImGuiCol_TextDisabled] = Colors::TextHint;
    c[ImGuiCol_Separator] = Colors::CardBorder;
    c[ImGuiCol_FrameBg] = ImVec4(0.09f, 0.10f, 0.13f, 1.0f);
    c[ImGuiCol_FrameBgHovered] = ImVec4(0.13f, 0.15f, 0.19f, 1.0f);
    c[ImGuiCol_FrameBgActive] = ImVec4(0.16f, 0.18f, 0.23f, 1.0f);
    c[ImGuiCol_Button] = Colors::ButtonMain;
    c[ImGuiCol_ButtonHovered] = Colors::ButtonMainHi;
    c[ImGuiCol_ButtonActive] = Colors::ButtonMain;
    c[ImGuiCol_Header] = Colors::NavActive;
    c[ImGuiCol_HeaderHovered] = ImVec4(0.21f, 0.24f, 0.31f, 1.0f);
    c[ImGuiCol_HeaderActive] = Colors::NavActive;
    c[ImGuiCol_CheckMark] = Colors::Accent;
    c[ImGuiCol_SliderGrab] = Colors::Accent;
    c[ImGuiCol_SliderGrabActive] = Colors::ButtonMainHi;
    c[ImGuiCol_Tab] = Colors::Card;
    c[ImGuiCol_TabHovered] = Colors::NavActive;
    c[ImGuiCol_PopupBg] = Colors::TitleBar;
    c[ImGuiCol_ModalWindowDimBg] = ImVec4(0.0f, 0.0f, 0.0f, 0.55f);
    c[ImGuiCol_ScrollbarBg] = ImVec4(0.0f, 0.0f, 0.0f, 0.0f);
    c[ImGuiCol_ScrollbarGrab] = ImVec4(0.24f, 0.27f, 0.33f, 0.85f);
}

}  // namespace

void ApplyGlobalTheme() {
    if (!g_baseCaptured) {
        g_baseStyle = ImGui::GetStyle();
        g_baseCaptured = true;
    }
    ApplyScale(g_scale);
}

void ApplyScale(float scale) {
    if (scale < Metrics::MinScale) scale = Metrics::MinScale;
    if (scale > Metrics::MaxScale) scale = Metrics::MaxScale;
    g_scale = scale;
    if (!g_baseCaptured) return;

    // ScaleAllSizes 会累乘（内部 _MainScale *= factor），因此每次都从基准样式重算。
    ImGuiStyle& style = ImGui::GetStyle();
    style = g_baseStyle;
    ApplyMetrics(style);
    ApplyColors(style);
    style.ScaleAllSizes(scale);
    style.FontScaleMain = scale;
}

float CurrentScale() { return g_scale; }

}  // namespace Panel
