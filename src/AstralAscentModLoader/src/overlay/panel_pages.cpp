#define NOMINMAX
#include <windows.h>

#include "panel_pages.h"

#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <string>
#include <vector>

#include "imgui.h"

#include "../file_redirect.h"
#include "../loader_config.h"
#include "../logger.h"
#include "../scan/scanner.h"
#include "panel.h"
#include "panel_theme.h"
#include "panel_widgets.h"

namespace Panel {
namespace {

std::wstring GameDir() {
    wchar_t buffer[MAX_PATH]{};
    const DWORD count = GetModuleFileNameW(nullptr, buffer, MAX_PATH);
    if (count == 0) return {};
    std::wstring full(buffer, count);
    const size_t slash = full.find_last_of(L"\\/");
    return slash == std::wstring::npos ? std::wstring() : full.substr(0, slash + 1);
}

Scanner::ValueType g_type = Scanner::ValueType::Int32;
char g_scanText[64] = "";
char g_writeText[64] = "";
std::string g_status;

uint64_t g_cachedGen = 0;
std::vector<Scanner::Entry> g_cached;

struct Favorite {
    std::string label;
    uintptr_t address = 0;
    Scanner::ValueType type = Scanner::ValueType::Int32;
    char write[32] = "";
};
std::vector<Favorite> g_favorites;
char g_favLabel[64] = "收藏项";

constexpr size_t kMaxRows = 300;

double ParseOrZero(const char* text) { return text ? std::strtod(text, nullptr) : 0.0; }

std::string AddrId(uintptr_t address) {
    char buffer[32];
    std::snprintf(buffer, sizeof(buffer), "%016llX",
                  static_cast<unsigned long long>(address));
    return buffer;
}

const char* TypeName(Scanner::ValueType type) {
    return type == Scanner::ValueType::Int32 ? "Int32" : "Float";
}

}  // namespace

PageStatus QueryStatus() {
    PageStatus status;
    status.scanResults = Scanner::Count();
    status.favorites = g_favorites.size();
    status.overrideEnabled = FileRedirect::IsEnabled();
    return status;
}

void DoClearScan() {
    Scanner::Clear();
    g_status.clear();
    g_cached.clear();
    g_cachedGen = 0;
}

void DoClearFavorites() { g_favorites.clear(); }

// ---------------------------------------------------------------- 概览

void DrawOverviewPage() {
    CardBegin("##overview_state");
    SectionTitle("本次运行");
    const PageStatus status = QueryStatus();
    ValueRow("内存扫描结果", "%zu 条", status.scanResults);
    ValueRow("收藏数值", "%zu 条", status.favorites);
    ValueRow("数据文件覆盖", "%s", status.overrideEnabled ? "已开启" : "已关闭");
    ValueRow("中文字体", "已加载");
    Hint("数据覆盖来自 mods/overrides，可在「功能开关」页临时关闭。");
    CardEnd();

    ImGui::Dummy(ImVec2(0.0f, Metrics::CardGap));

    CardBegin("##overview_how");
    SectionTitle("怎么用");
    ImGui::BulletText("内存扫描：搜索数值 → 改游戏里的数 → 反复「过滤」收敛到唯一地址。");
    ImGui::BulletText("收藏数值：把定位好的地址存下来，随时读取与写入。");
    ImGui::BulletText("功能开关：数据覆盖总开关，以及待接入的逻辑功能。");
    Hint("扫描会遍历进程可写内存，首次扫描可能耗时数秒，期间界面不阻塞。");
    CardEnd();
}

// ---------------------------------------------------------------- 内存扫描

void DrawScanPage() {
    CardBegin("##scan_search");
    SectionTitle("搜索");
    int type = g_type == Scanner::ValueType::Int32 ? 0 : 1;
    ImGui::RadioButton("整数 Int32", &type, 0);
    ImGui::SameLine();
    ImGui::RadioButton("浮点 Float", &type, 1);
    g_type = type == 0 ? Scanner::ValueType::Int32 : Scanner::ValueType::Float;

    ImGui::SetNextItemWidth(190.0f);
    ImGui::InputTextWithHint("##scanvalue", "要搜索的数值", g_scanText, sizeof(g_scanText));
    ImGui::SameLine();
    if (PrimaryButton("首次扫描")) {
        std::string error;
        if (!Scanner::FirstScan(g_type, g_scanText, error))
            g_status = error;
        else
            g_status = Scanner::IsBusy() ? "扫描中..." : "扫描完成";
    }
    ImGui::SameLine();
    if (ImGui::Button("重置")) DoClearScan();
    ImGui::SameLine();
    ImGui::PushStyleColor(ImGuiCol_Text, Colors::TextHint);
    ImGui::Text("共 %zu 条%s", Scanner::Count(), Scanner::IsBusy() ? "（扫描中）" : "");
    ImGui::PopStyleColor();

    if (!g_status.empty()) {
        ImGui::PushStyleColor(ImGuiCol_Text, Colors::Warn);
        ImGui::TextUnformatted(g_status.c_str());
        ImGui::PopStyleColor();
    }
    Hint("浮点搜索按精确值匹配，游戏里的生命/法力常是整数，先用 Int32 试。");
    CardEnd();

    ImGui::Dummy(ImVec2(0.0f, Metrics::CardGap));

    CardBegin("##scan_filter");
    SectionTitle("过滤（改一下游戏内数值再点）");
    const Scanner::Filter filters[] = {Scanner::Filter::Unchanged, Scanner::Filter::Changed,
                                       Scanner::Filter::Increased, Scanner::Filter::Decreased,
                                       Scanner::Filter::Exact};
    const char* filterLabels[] = {"未变", "变化", "变大", "变小", "等于"};
    for (int i = 0; i < 5; ++i) {
        if (i > 0) ImGui::SameLine();
        if (ImGui::Button(filterLabels[i])) {
            std::string error;
            Scanner::NextScan(g_type, filters[i], g_scanText, error);
        }
    }
    ImGui::SetNextItemWidth(190.0f);
    ImGui::InputTextWithHint("##writevalue", "要写入的数值", g_writeText, sizeof(g_writeText));
    ImGui::SameLine();
    if (PrimaryButton("写入全部结果")) {
        const double value = ParseOrZero(g_writeText);
        for (const auto& entry : Scanner::Snapshot()) Scanner::WriteValue(g_type, entry.address, value);
    }
    ImGui::SameLine();
    if (DangerButton("清空结果")) RequestClearScan();
    CardEnd();

    ImGui::Dummy(ImVec2(0.0f, Metrics::CardGap));

    CardBegin("##scan_results", true, ImVec2(0.0f, 250.0f));
    SectionTitle("结果");
    if (g_cachedGen != Scanner::Generation()) {
        g_cached = Scanner::Snapshot();
        g_cachedGen = Scanner::Generation();
    }
    if (g_cached.empty()) Hint("还没有结果。先做一次「首次扫描」。");

    const size_t limit = g_cached.size() < kMaxRows ? g_cached.size() : kMaxRows;
    for (size_t i = 0; i < limit; ++i) {
        const auto& entry = g_cached[i];
        double value = 0;
        const bool ok = Scanner::ReadValue(g_type, entry.address, value);
        ImGui::PushID(static_cast<int>(i));
        ImGui::Text("%016llX = %s", static_cast<unsigned long long>(entry.address),
                    ok ? Scanner::FormatValue(g_type, value).c_str() : "读取失败");
        ImGui::SameLine();
        if (ImGui::SmallButton("写入"))
            Scanner::WriteValue(g_type, entry.address, ParseOrZero(g_writeText));
        ImGui::SameLine();
        if (ImGui::SmallButton("收藏")) {
            Favorite fav;
            fav.label = g_favLabel;
            fav.address = entry.address;
            fav.type = g_type;
            g_favorites.push_back(fav);
        }
        ImGui::PopID();
    }
    if (g_cached.size() > limit)
        ImGui::TextDisabled("（仅显示前 %zu / %zu 条）", limit, g_cached.size());
    CardEnd();
}

// ---------------------------------------------------------------- 收藏数值

void DrawValuesPage() {
    CardBegin("##fav_new");
    SectionTitle("新增收藏");
    ImGui::SetNextItemWidth(190.0f);
    ImGui::InputTextWithHint("##favlabel", "新收藏名称", g_favLabel, sizeof(g_favLabel));
    Hint("在「内存扫描」页点「收藏」时会使用这里的名称。");
    CardEnd();

    ImGui::Dummy(ImVec2(0.0f, Metrics::CardGap));

    CardBegin("##fav_list", true, ImVec2(0.0f, 300.0f));
    SectionTitle("已收藏");
    if (g_favorites.empty()) Hint("还没有收藏。到「内存扫描」页找到地址后点「收藏」。");

    int removeIndex = -1;
    for (int i = 0; i < static_cast<int>(g_favorites.size()); ++i) {
        auto& fav = g_favorites[i];
        double value = 0;
        const bool ok = Scanner::ReadValue(fav.type, fav.address, value);
        ImGui::PushID(i);
        ImGui::PushStyleColor(ImGuiCol_Text, Colors::TextTitle);
        ImGui::TextUnformatted(fav.label.c_str());
        ImGui::PopStyleColor();
        ImGui::SameLine();
        ImGui::PushStyleColor(ImGuiCol_Text, Colors::Accent);
        ImGui::Text("= %s", ok ? Scanner::FormatValue(fav.type, value).c_str() : "?");
        ImGui::PopStyleColor();
        ImGui::SameLine();
        ImGui::PushStyleColor(ImGuiCol_Text, Colors::TextHint);
        ImGui::Text("[%s] %016llX", TypeName(fav.type),
                    static_cast<unsigned long long>(fav.address));
        ImGui::PopStyleColor();

        ImGui::SetNextItemWidth(150.0f);
        ImGui::InputTextWithHint("##w", "新数值", fav.write, sizeof(fav.write));
        ImGui::SameLine();
        if (PrimaryButton("写入")) Scanner::WriteValue(fav.type, fav.address, ParseOrZero(fav.write));
        ImGui::SameLine();
        if (DangerButton("删除")) removeIndex = i;
        ImGui::Separator();
        ImGui::PopID();
    }
    if (removeIndex >= 0) g_favorites.erase(g_favorites.begin() + removeIndex);
    CardEnd();

    if (!g_favorites.empty()) {
        ImGui::Dummy(ImVec2(0.0f, Metrics::CardGap));
        CardBegin("##fav_danger");
        SectionTitle("危险操作");
        if (DangerButton("清空全部收藏")) RequestClearFavorites();
        CardEnd();
    }
}

// ---------------------------------------------------------------- 功能开关

void DrawFeaturesPage() {
    CardBegin("##feat_override");
    SectionTitle("数据文件覆盖");
    bool enabled = FileRedirect::IsEnabled();
    if (ToggleRow("启用 mods/overrides 覆盖", &enabled,
                  "关闭后游戏读回原始数据（已生效的改动需要重开游戏才完全还原）。"))
        FileRedirect::SetEnabled(enabled);
    CardEnd();

    ImGui::Dummy(ImVec2(0.0f, Metrics::CardGap));

    CardBegin("##feat_console");
    SectionTitle("引擎调试台（B10）");
    const std::wstring dir = GameDir();
    bool debugConsole = LoaderConfig::GetBool(dir, "debug_console", false);
    if (ToggleRow("启动时打开引擎自带调试台", &debugConsole,
                  "打开后写入 mods/loader.ini，加载器会在游戏读取环境变量前设置 "
                  "CHOWDREN_SHOW_DEBUGGER=1，重开游戏生效。"))
        LoaderConfig::SetBool(dir, "debug_console", debugConsole);
    if (ImGui::Button("打开加载器日志控制台")) Log::EnableConsole();
    ImGui::SameLine();
    ImGui::PushStyleColor(ImGuiCol_Text, Log::ConsoleEnabled() ? Colors::Ok : Colors::TextHint);
    ImGui::TextUnformatted(Log::ConsoleEnabled() ? "已打开" : "未打开");
    ImGui::PopStyleColor();
    Hint("日志控制台会实时显示本加载器的日志（与 aa_ModLoader.log 内容一致）。");
    CardEnd();

    ImGui::Dummy(ImVec2(0.0f, Metrics::CardGap));

    CardBegin("##feat_wip");
    SectionTitle("逻辑功能（待定位地址后接线）");
    bool dummy = false;
    ImGui::BeginDisabled();
    ToggleRow("无限冲刺", &dummy);
    ToggleRow("无敌", &dummy);
    ToggleRow("零冷却", &dummy);
    ToggleRow("快速重试", &dummy);
    ImGui::EndDisabled();
    Hint("这些属于编译进 exe 的逻辑，需要用「内存扫描」定位地址后再挂钩。");
    CardEnd();
}

// ---------------------------------------------------------------- 关于

void DrawAboutPage() {
    CardBegin("##about_info");
    SectionTitle("Astral Ascent Mod Loader v0.6.0");
    ImGui::BulletText("F1：显示 / 隐藏面板");
    ImGui::BulletText("引擎：Chowdren v1375（Construct 原生运行时，无脚本层）");
    ImGui::BulletText("数据覆盖：mods/overrides 下同名文件替换游戏只读数据读取");
    ImGui::BulletText("扫描器：内存数值搜索（Int32 / Float），可过滤、写入、收藏");
    ImGui::BulletText("渲染：DXGI Present 挂钩 + Dear ImGui %s", IMGUI_VERSION);
    CardEnd();

    ImGui::Dummy(ImVec2(0.0f, Metrics::CardGap));

    CardBegin("##about_log");
    SectionTitle("日志与配置");
    ImGui::BulletText("日志：aa_ModLoader.log（面板字体、挂钩、断言都在这里）");
    ImGui::BulletText("调试：设 AA_MODLOADER_DEBUG=1 可记录游戏读取的全部 .json");
    ImGui::BulletText("引擎调试台：设 CHOWDREN_SHOW_DEBUGGER=1 启动游戏");
    CardEnd();
}

}  // namespace Panel
