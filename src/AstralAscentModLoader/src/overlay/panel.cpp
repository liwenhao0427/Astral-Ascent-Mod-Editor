#include "panel.h"

#include <cstdio>
#include <string>

#include "imgui.h"

#include "overlay.h"
#include "panel_pages.h"
#include "panel_theme.h"
#include "panel_widgets.h"

namespace Panel {
namespace {

enum class Page {
    Overview = 0,
    Scan,
    Values,
    ValuesEdit,
    Features,
    About,
};

enum class ConfirmAction {
    None = 0,
    ClearScan,
    ClearFavorites,
};

struct NavItem {
    Page page;
    const char* label;
};

const NavItem kNavItems[] = {
    {Page::Overview, "概览"},
    {Page::Scan, "内存扫描"},
    {Page::Values, "收藏数值"},
    {Page::ValuesEdit, "数值调整"},
    {Page::Features, "功能开关"},
    {Page::About, "关于"},
};

constexpr const char* kTitle = "Astral Ascent 控制面板";
constexpr const char* kPanelId = "##AAModPanel";
constexpr const char* kConfirmId = "##AAConfirm";

Page g_page = Page::Overview;
float g_scale = 1.0f;
ConfirmAction g_confirm = ConfirmAction::None;
bool g_confirmRequested = false;

// 危险操作的实际执行体（二次确认后才调用）。
void RunConfirmedAction() {
    if (g_confirm == ConfirmAction::ClearScan) DoClearScan();
    if (g_confirm == ConfirmAction::ClearFavorites) DoClearFavorites();
    g_confirm = ConfirmAction::None;
}

void DrawStatusBar() {
    const ImVec2 origin = ImGui::GetCursorScreenPos();
    const float width = ImGui::GetContentRegionAvail().x;
    const float height = Metrics::StatusBarHeight;
    ImDrawList* draw = ImGui::GetWindowDrawList();
    draw->AddRectFilled(origin, ImVec2(origin.x + width, origin.y + height),
                        ImGui::GetColorU32(Colors::TitleBar));

    const PageStatus status = QueryStatus();

    char buffer[256];
    snprintf(buffer, sizeof(buffer), "扫描结果 %zu    收藏 %zu    数据覆盖 %s",
             status.scanResults, status.favorites,
             status.overrideEnabled ? "开启" : "关闭");

    ImGui::SetCursorScreenPos(ImVec2(origin.x + 10.0f, origin.y + 5.0f));
    ImGui::PushStyleColor(ImGuiCol_Text, Colors::TextBody);
    ImGui::TextUnformatted(buffer);
    ImGui::PopStyleColor();

    ImGui::SetCursorScreenPos(ImVec2(origin.x, origin.y + height));
}

void DrawFooterBar(const ImVec2& origin) {
    const float width = ImGui::GetWindowWidth();
    const float height = Metrics::FooterBarHeight;
    ImDrawList* draw = ImGui::GetWindowDrawList();
    draw->AddRectFilled(origin, ImVec2(origin.x + width, origin.y + height),
                        ImGui::GetColorU32(Colors::TitleBar));

    ImGui::SetCursorScreenPos(ImVec2(origin.x + 10.0f, origin.y + 5.0f));
    ImGui::PushStyleColor(ImGuiCol_Text, Colors::TextHint);
    ImGui::TextUnformatted("缩放");
    ImGui::PopStyleColor();

    ImGui::SetCursorScreenPos(ImVec2(origin.x + 44.0f, origin.y + 3.0f));
    if (ImGui::SmallButton("-##scale")) {
        g_scale -= Metrics::ScaleStep;
        ApplyScale(g_scale);
    }
    ImGui::SameLine(0.0f, 4.0f);
    ImGui::SetCursorPosY(ImGui::GetCursorPosY() + 2.0f);
    ImGui::PushStyleColor(ImGuiCol_Text, Colors::Accent);
    ImGui::Text("%.2fx", g_scale);
    ImGui::PopStyleColor();
    ImGui::SameLine(0.0f, 6.0f);
    ImGui::SetCursorPosY(ImGui::GetCursorPosY() - 2.0f);
    if (ImGui::SmallButton("+##scale")) {
        g_scale += Metrics::ScaleStep;
        ApplyScale(g_scale);
    }
    ImGui::SameLine(0.0f, 8.0f);
    if (ImGui::SmallButton("重置##scale")) {
        g_scale = 1.0f;
        ApplyScale(g_scale);
    }

    ImGui::SetCursorScreenPos(ImVec2(origin.x + width - 110.0f, origin.y + 5.0f));
    ImGui::PushStyleColor(ImGuiCol_Text, Colors::TextHint);
    ImGui::TextUnformatted("F1 显示/隐藏");
    ImGui::PopStyleColor();
}

void DrawTitleBar() {
    const ImVec2 winPos = ImGui::GetWindowPos();
    const float width = ImGui::GetWindowWidth();
    const float height = Metrics::TitleBarHeight;

    ImDrawList* draw = ImGui::GetWindowDrawList();
    draw->AddRectFilled(winPos, ImVec2(winPos.x + width, winPos.y + height),
                        ImGui::GetColorU32(Colors::TitleBar), Metrics::WindowRounding,
                        ImDrawFlags_RoundCornersTop);
    draw->AddLine(ImVec2(winPos.x, winPos.y + height),
                  ImVec2(winPos.x + width, winPos.y + height),
                  ImGui::GetColorU32(Colors::CardBorder));

    ImGui::SetCursorScreenPos(ImVec2(winPos.x + 10.0f, winPos.y + 8.0f));
    ImGui::PushStyleColor(ImGuiCol_Text, Colors::TextTitle);
    ImGui::Text("%s  v0.6.0", kTitle);
    ImGui::PopStyleColor();

    ImGui::SetCursorScreenPos(ImVec2(winPos.x + width - 26.0f, winPos.y + 4.0f));
    if (ImGui::SmallButton("x##close")) Overlay::SetVisible(false);

    // 拖动区：覆盖标题栏左侧空白；最后绘制，避免挡住关闭按钮。
    ImGui::SetCursorScreenPos(winPos);
    ImGui::InvisibleButton("##drag", ImVec2(width - 34.0f, height));
    if (ImGui::IsItemActive()) {
        const ImVec2 delta = ImGui::GetIO().MouseDelta;
        ImGui::SetWindowPos(ImVec2(winPos.x + delta.x, winPos.y + delta.y));
    }
}

void DrawNavBar() {
    ImGui::BeginChild("##nav", ImVec2(Metrics::NavWidth, 0.0f), ImGuiChildFlags_None,
                      ImGuiWindowFlags_NoScrollbar);
    ImGui::PushStyleVar(ImGuiStyleVar_ItemSpacing, ImVec2(0.0f, 2.0f));
    for (const NavItem& item : kNavItems) {
        const bool active = g_page == item.page;
        ImGui::PushStyleColor(ImGuiCol_Text, active ? Colors::Accent : Colors::TextBody);
        ImGui::PushID(static_cast<int>(item.page));
        if (ImGui::Selectable(item.label, active, 0, ImVec2(0.0f, Metrics::NavItemHeight))) {
            g_page = item.page;
        }
        ImGui::PopID();
        ImGui::PopStyleColor();
    }
    ImGui::PopStyleVar();
    ImGui::EndChild();
}

void DrawActivePage() {
    ImGui::PushStyleVar(ImGuiStyleVar_WindowPadding, ImVec2(10.0f, 8.0f));
    ImGui::BeginChild("##page", ImVec2(0.0f, 0.0f), ImGuiChildFlags_None);
    switch (g_page) {
        case Page::Overview: DrawOverviewPage(); break;
        case Page::Scan: DrawScanPage(); break;
        case Page::Values: DrawValuesPage(); break;
        case Page::ValuesEdit: DrawValuesEditPage(); break;
        case Page::Features: DrawFeaturesPage(); break;
        case Page::About: DrawAboutPage(); break;
    }
    ImGui::EndChild();
    ImGui::PopStyleVar();
}

void DrawConfirmPopup() {
    if (g_confirmRequested) {
        ImGui::OpenPopup(kConfirmId);
        g_confirmRequested = false;
    }

    ImGui::SetNextWindowSize(ImVec2(360.0f, 0.0f), ImGuiCond_Always);
    if (!ImGui::BeginPopupModal(kConfirmId, nullptr,
                                ImGuiWindowFlags_NoResize | ImGuiWindowFlags_NoMove |
                                    ImGuiWindowFlags_NoTitleBar)) {
        return;
    }

    const char* text = g_confirm == ConfirmAction::ClearScan ? "确定要清空当前扫描结果吗？"
                                                             : "确定要清空全部收藏数值吗？";
    ImGui::PushStyleColor(ImGuiCol_Text, Colors::Warn);
    ImGui::TextUnformatted("确认执行");
    ImGui::PopStyleColor();
    ImGui::Separator();
    ImGui::TextWrapped("%s", text);
    ImGui::Spacing();
    ImGui::TextWrapped("仅影响本 Mod 的运行时数据，不会改动游戏本体或存档。");

    ImGui::Spacing();
    const float buttonWidth = 110.0f;
    if (ImGui::Button("取消", ImVec2(buttonWidth, 0.0f))) {
        g_confirm = ConfirmAction::None;
        ImGui::CloseCurrentPopup();
    }
    ImGui::SameLine();
    ImGui::SetCursorPosX(ImGui::GetWindowWidth() - buttonWidth - 12.0f);
    if (DangerButton("确认执行", ImVec2(buttonWidth, 0.0f))) {
        RunConfirmedAction();
        ImGui::CloseCurrentPopup();
    }
    ImGui::EndPopup();
}

}  // namespace

void RequestClearScan() {
    g_confirm = ConfirmAction::ClearScan;
    g_confirmRequested = true;
}

void RequestClearFavorites() {
    g_confirm = ConfirmAction::ClearFavorites;
    g_confirmRequested = true;
}

void Draw() {
    ImGui::SetNextWindowSize(ImVec2(760.0f, 560.0f), ImGuiCond_FirstUseEver);
    ImGui::SetNextWindowPos(ImVec2(80.0f, 60.0f), ImGuiCond_FirstUseEver);
    ImGui::Begin(kPanelId, nullptr, ImGuiWindowFlags_NoTitleBar | ImGuiWindowFlags_NoCollapse);

    DrawTitleBar();

    const float bodyHeight =
        ImGui::GetWindowHeight() - Metrics::TitleBarHeight - Metrics::FooterBarHeight;
    ImGui::SetCursorPos(ImVec2(0.0f, Metrics::TitleBarHeight));
    ImGui::BeginChild("##body", ImVec2(0.0f, bodyHeight > 0.0f ? bodyHeight : 0.0f),
                      ImGuiChildFlags_None, ImGuiWindowFlags_NoScrollbar);
    DrawNavBar();
    ImGui::SameLine(0.0f, 0.0f);

    ImGui::BeginChild("##content", ImVec2(0.0f, 0.0f), ImGuiChildFlags_None,
                      ImGuiWindowFlags_NoScrollbar);
    DrawStatusBar();
    DrawActivePage();
    ImGui::EndChild();

    ImGui::EndChild();

    const ImVec2 winPos = ImGui::GetWindowPos();
    const ImVec2 footerOrigin(
        winPos.x, winPos.y + ImGui::GetWindowHeight() - Metrics::FooterBarHeight);
    DrawFooterBar(footerOrigin);

    ImGui::End();

    DrawConfirmPopup();
}

}  // namespace Panel
