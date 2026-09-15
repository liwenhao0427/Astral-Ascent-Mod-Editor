#include "panel_widgets.h"

#include <cstdarg>
#include <cstdio>
#include <string>

#include "panel_theme.h"

namespace Panel {

namespace {

std::string UniqueId(const char* label) { return std::string("##") + (label ? label : ""); }

}  // namespace

void CardBegin(const char* id, bool scrollable, const ImVec2& size) {
    ImGui::PushStyleColor(ImGuiCol_ChildBg, Colors::Card);
    ImGui::PushStyleColor(ImGuiCol_Border, Colors::CardBorder);
    ImGui::PushStyleVar(ImGuiStyleVar_ChildRounding, Metrics::CardRounding);
    ImGui::PushStyleVar(ImGuiStyleVar_ChildBorderSize, 1.0f);
    ImGui::PushStyleVar(ImGuiStyleVar_WindowPadding, ImVec2(10.0f, 8.0f));
    ImGuiChildFlags flags = ImGuiChildFlags_Borders;
    if (!scrollable) flags |= ImGuiChildFlags_AutoResizeY;
    ImGui::BeginChild(id, size, flags,
                      scrollable ? ImGuiWindowFlags_None : ImGuiWindowFlags_NoScrollbar);
}

void CardEnd() {
    ImGui::EndChild();
    ImGui::PopStyleVar(3);
    ImGui::PopStyleColor(2);
}

void Hint(const char* fmt, ...) {
    va_list args;
    va_start(args, fmt);
    ImGui::PushStyleColor(ImGuiCol_Text, Colors::TextHint);
    ImGui::PushTextWrapPos(0.0f);
    ImGui::TextV(fmt, args);
    ImGui::PopTextWrapPos();
    ImGui::PopStyleColor();
    va_end(args);
}

void SectionTitle(const char* text) {
    ImGui::PushStyleColor(ImGuiCol_Text, Colors::TextTitle);
    ImGui::SeparatorText(text);
    ImGui::PopStyleColor();
}

bool ToggleRow(const char* label, bool* value, const char* hint) {
    ImGui::AlignTextToFramePadding();
    ImGui::TextUnformatted(label);
    ImGui::SameLine();
    // 开关推到右侧，保持一列对齐。
    const float right = ImGui::GetContentRegionAvail().x - 24.0f;
    if (right > 0.0f) ImGui::SetCursorPosX(ImGui::GetCursorPosX() + right);
    const bool changed = ImGui::Checkbox(UniqueId(label).c_str(), value);
    if (hint) Hint(hint);
    return changed;
}

bool SliderRow(const char* label, float* value, float min, float max, const char* fmt,
               const char* hint) {
    ImGui::TextUnformatted(label);
    ImGui::SameLine();
    const float reserved = 62.0f;
    const float width = ImGui::GetContentRegionAvail().x - reserved;
    ImGui::SetNextItemWidth(width > 60.0f ? width : 60.0f);
    const bool changed = ImGui::SliderFloat(UniqueId(label).c_str(), value, min, max, fmt);
    if (hint) Hint(hint);
    return changed;
}

bool IntSliderRow(const char* label, int* value, int min, int max, const char* hint) {
    ImGui::TextUnformatted(label);
    ImGui::SameLine();
    const float reserved = 62.0f;
    const float width = ImGui::GetContentRegionAvail().x - reserved;
    ImGui::SetNextItemWidth(width > 60.0f ? width : 60.0f);
    const bool changed = ImGui::SliderInt(UniqueId(label).c_str(), value, min, max);
    if (hint) Hint(hint);
    return changed;
}

bool InputFloatRow(const char* label, float* value, const char* fmt, const char* hint) {
    ImGui::AlignTextToFramePadding();
    ImGui::TextUnformatted(label);
    ImGui::SameLine();
    const float width = ImGui::GetContentRegionAvail().x - 60.0f;
    ImGui::SetNextItemWidth(width > 80.0f ? width : 80.0f);
    const bool changed = ImGui::InputFloat(UniqueId(label).c_str(), value, 0.0f, 0.0f, fmt);
    if (hint) Hint(hint);
    return changed;
}

bool InputIntRow(const char* label, int* value, const char* hint) {
    ImGui::AlignTextToFramePadding();
    ImGui::TextUnformatted(label);
    ImGui::SameLine();
    const float width = ImGui::GetContentRegionAvail().x - 60.0f;
    ImGui::SetNextItemWidth(width > 80.0f ? width : 80.0f);
    const bool changed = ImGui::InputInt(UniqueId(label).c_str(), value);
    if (hint) Hint(hint);
    return changed;
}

void ValueRow(const char* label, const char* fmt, ...) {
    char buffer[256];
    va_list args;
    va_start(args, fmt);
    vsnprintf(buffer, sizeof(buffer), fmt, args);
    va_end(args);

    ImGui::AlignTextToFramePadding();
    ImGui::PushStyleColor(ImGuiCol_Text, Colors::TextHint);
    ImGui::TextUnformatted(label);
    ImGui::PopStyleColor();
    ImGui::SameLine();
    const float textWidth = ImGui::CalcTextSize(buffer).x;
    const float right = ImGui::GetContentRegionAvail().x - textWidth;
    if (right > 0.0f) ImGui::SetCursorPosX(ImGui::GetCursorPosX() + right);
    ImGui::PushStyleColor(ImGuiCol_Text, Colors::Accent);
    ImGui::TextUnformatted(buffer);
    ImGui::PopStyleColor();
}

bool PrimaryButton(const char* label, const ImVec2& size) {
    ImGui::PushStyleColor(ImGuiCol_Button, Colors::ButtonMain);
    ImGui::PushStyleColor(ImGuiCol_ButtonHovered, Colors::ButtonMainHi);
    ImGui::PushStyleColor(ImGuiCol_ButtonActive, Colors::ButtonMain);
    const bool clicked = ImGui::Button(label, size);
    ImGui::PopStyleColor(3);
    return clicked;
}

bool DangerButton(const char* label, const ImVec2& size) {
    ImVec4 dim = Colors::Danger;
    dim.w = 0.75f;
    ImGui::PushStyleColor(ImGuiCol_Button, dim);
    ImGui::PushStyleColor(ImGuiCol_ButtonHovered, Colors::Danger);
    ImGui::PushStyleColor(ImGuiCol_ButtonActive, Colors::Danger);
    const bool clicked = ImGui::Button(label, size);
    ImGui::PopStyleColor(3);
    return clicked;
}

}  // namespace Panel
