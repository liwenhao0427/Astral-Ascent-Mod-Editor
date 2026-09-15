#include "panel.h"

#include <cstdio>
#include <cstdlib>
#include <string>
#include <vector>

#include "imgui.h"

#include "../file_redirect.h"
#include "../scan/scanner.h"

namespace Panel {
namespace {

Scanner::ValueType g_type = Scanner::ValueType::Int32;
char g_scanText[64] = "";
char g_writeText[64] = "";
std::string g_status;

uint64_t g_cachedGen = 0;
std::vector<Scanner::Entry> g_cached;

struct Favorite {
    std::string label;
    uintptr_t address;
    Scanner::ValueType type;
    char write[32];
};
std::vector<Favorite> g_favorites;
char g_favLabel[64] = "收藏项";

double ParseOrZero(const char* text) { return text ? std::strtod(text, nullptr) : 0.0; }

std::string AddrId(uintptr_t address) {
    char buffer[32];
    std::snprintf(buffer, sizeof(buffer), "%016llX",
                  static_cast<unsigned long long>(address));
    return buffer;
}

void DrawScanTab() {
    int type = g_type == Scanner::ValueType::Int32 ? 0 : 1;
    ImGui::TextUnformatted("数值类型:");
    ImGui::SameLine();
    ImGui::RadioButton("整数 Int32", &type, 0);
    ImGui::SameLine();
    ImGui::RadioButton("浮点 Float", &type, 1);
    g_type = type == 0 ? Scanner::ValueType::Int32 : Scanner::ValueType::Float;

    ImGui::SetNextItemWidth(160);
    ImGui::InputText("要搜索/写入的数值", g_scanText, sizeof(g_scanText));

    if (ImGui::Button("首次扫描")) {
        std::string error;
        if (!Scanner::FirstScan(g_type, g_scanText, error)) g_status = error;
        else g_status = "扫描中...";
    }
    ImGui::SameLine();
    if (ImGui::Button("重置")) {
        Scanner::Clear();
        g_status.clear();
    }
    ImGui::SameLine();
    ImGui::Text("结果: %zu%s", Scanner::Count(), Scanner::IsBusy() ? "（扫描中）" : "");

    ImGui::SeparatorText("过滤（改一下游戏内数值再点）");
    if (ImGui::Button("未变")) { std::string e; Scanner::NextScan(g_type, Scanner::Filter::Unchanged, g_scanText, e); }
    ImGui::SameLine();
    if (ImGui::Button("变化")) { std::string e; Scanner::NextScan(g_type, Scanner::Filter::Changed, g_scanText, e); }
    ImGui::SameLine();
    if (ImGui::Button("变大")) { std::string e; Scanner::NextScan(g_type, Scanner::Filter::Increased, g_scanText, e); }
    ImGui::SameLine();
    if (ImGui::Button("变小")) { std::string e; Scanner::NextScan(g_type, Scanner::Filter::Decreased, g_scanText, e); }
    ImGui::SameLine();
    if (ImGui::Button("等于")) { std::string e; Scanner::NextScan(g_type, Scanner::Filter::Exact, g_scanText, e); }

    ImGui::SetNextItemWidth(120);
    ImGui::InputText("写入值", g_writeText, sizeof(g_writeText));
    ImGui::SameLine();
    if (ImGui::Button("写入全部结果")) {
        const double value = ParseOrZero(g_writeText);
        for (const auto& entry : Scanner::Snapshot())
            Scanner::WriteValue(g_type, entry.address, value);
    }

    if (!g_status.empty()) ImGui::TextColored(ImVec4(1, 0.8f, 0.3f, 1), "%s", g_status.c_str());

    if (g_cachedGen != Scanner::Generation()) {
        g_cached = Scanner::Snapshot();
        g_cachedGen = Scanner::Generation();
    }

    ImGui::BeginChild("results", ImVec2(0, 0), ImGuiChildFlags_Borders);
    const size_t limit = g_cached.size() < 300 ? g_cached.size() : 300;
    for (size_t i = 0; i < limit; ++i) {
        const auto& entry = g_cached[i];
        double value = 0;
        const bool ok = Scanner::ReadValue(g_type, entry.address, value);
        ImGui::Text("%016llX = %s", static_cast<unsigned long long>(entry.address),
                    ok ? Scanner::FormatValue(g_type, value).c_str() : "读取失败");
        ImGui::SameLine();
        const std::string id = AddrId(entry.address);
        if (ImGui::SmallButton(("写入##" + id).c_str()))
            Scanner::WriteValue(g_type, entry.address, ParseOrZero(g_writeText));
        ImGui::SameLine();
        if (ImGui::SmallButton(("收藏##" + id).c_str())) {
            Favorite fav;
            fav.label = g_favLabel;
            fav.address = entry.address;
            fav.type = g_type;
            fav.write[0] = '\0';
            g_favorites.push_back(fav);
        }
    }
    if (g_cached.size() > limit)
        ImGui::TextDisabled("（仅显示前 %zu / %zu 条）", limit, g_cached.size());
    ImGui::EndChild();
}

void DrawFavoritesTab() {
    ImGui::SetNextItemWidth(160);
    ImGui::InputText("新收藏名称", g_favLabel, sizeof(g_favLabel));

    if (g_favorites.empty()) ImGui::TextDisabled("在\"扫描\"页找到地址后点\"收藏\"。");

    int removeIndex = -1;
    for (int i = 0; i < static_cast<int>(g_favorites.size()); ++i) {
        auto& fav = g_favorites[i];
        double value = 0;
        const bool ok = Scanner::ReadValue(fav.type, fav.address, value);
        ImGui::PushID(i);
        ImGui::Text("%s  [%s]  %016llX = %s", fav.label.c_str(),
                    fav.type == Scanner::ValueType::Int32 ? "Int32" : "Float",
                    static_cast<unsigned long long>(fav.address),
                    ok ? Scanner::FormatValue(fav.type, value).c_str() : "?");
        ImGui::SetNextItemWidth(120);
        ImGui::InputText("##w", fav.write, sizeof(fav.write));
        ImGui::SameLine();
        if (ImGui::Button("写入")) Scanner::WriteValue(fav.type, fav.address, ParseOrZero(fav.write));
        ImGui::SameLine();
        if (ImGui::Button("删除")) removeIndex = i;
        ImGui::Separator();
        ImGui::PopID();
    }
    if (removeIndex >= 0) g_favorites.erase(g_favorites.begin() + removeIndex);
}

void DrawFeaturesTab() {
    bool enabled = FileRedirect::IsEnabled();
    if (ImGui::Checkbox("数据文件覆盖", &enabled)) FileRedirect::SetEnabled(enabled);
    ImGui::SameLine();
    ImGui::TextDisabled("(mods/overrides 覆盖开关)");

    ImGui::SeparatorText("逻辑功能（待定位地址后接线）");
    bool dummy = false;
    ImGui::BeginDisabled();
    ImGui::Checkbox("无限冲刺", &dummy);
    ImGui::Checkbox("快速重试", &dummy);
    ImGui::Checkbox("无敌", &dummy);
    ImGui::EndDisabled();
    ImGui::TextDisabled("用\"扫描\"页找到内存地址后，把它们接到这里即可开关。");
}

void DrawAboutTab() {
    ImGui::TextUnformatted("Astral Ascent Mod Loader v0.4.1");
    ImGui::Separator();
    ImGui::BulletText("F1：显示/隐藏本面板");
    ImGui::BulletText("数据覆盖：mods/overrides 下的同名文件替换游戏只读数据读取");
    ImGui::BulletText("扫描器：内存数值搜索（Int32/Float），可过滤、写入、收藏");
    ImGui::BulletText("字体：自动加载系统思源黑体/微软雅黑/黑体，中文不再显示为方块");
    ImGui::BulletText("引擎：Chowdren（Construct 原生运行时）");
}

}  // namespace

void Draw() {
    ImGui::SetNextWindowSize(ImVec2(700, 520), ImGuiCond_FirstUseEver);
    ImGui::Begin("Astral Ascent Mod 面板（F1 隐藏）");

    if (ImGui::BeginTabBar("tabs")) {
        if (ImGui::BeginTabItem("扫描")) { DrawScanTab(); ImGui::EndTabItem(); }
        if (ImGui::BeginTabItem("数值")) { DrawFavoritesTab(); ImGui::EndTabItem(); }
        if (ImGui::BeginTabItem("功能")) { DrawFeaturesTab(); ImGui::EndTabItem(); }
        if (ImGui::BeginTabItem("关于")) { DrawAboutTab(); ImGui::EndTabItem(); }
        ImGui::EndTabBar();
    }
    ImGui::End();
}

}  // namespace Panel
