#define NOMINMAX
#include <windows.h>

#include <array>
#include <cstdio>
#include <string>
#include <vector>

#include "imgui.h"

#include "mods_tool.h"
#include "panel_pages.h"
#include "panel_theme.h"
#include "panel_widgets.h"

// 「数值调整」页（B1 角色属性 / B2 资源货币 / B6 商店价格）。
//
// 游戏的数据表只在启动时从磁盘读取一次，所以这里的改动会写入 mods/patches 并立即
// 重新生成 mods/overrides，但必须重开游戏才生效。面板会在卡片上直接说明这一点。
namespace Panel {
namespace {

struct Param {
    const char* label;
    const wchar_t* file;
    const char* key;  // c2dictionary 键；数组参数留空
    int row;
    int col;
    bool isArray;
    bool isInt;
    int group;         // 0=角色 1=资源 2=商店
    float value;
    float step;        // 输入框步进
    bool loaded;
};

const Param kParamTemplate[] = {
    // B1 角色初始属性（array_playerstartingvalues.json，行 2 = 数值行）
    {"生命上限", L"array_playerstartingvalues.json", nullptr, 2, 4, true, true, 0, 0.0f, 1.0f, false},
    {"法力上限", L"array_playerstartingvalues.json", nullptr, 2, 5, true, true, 0, 0.0f, 1.0f, false},
    // B2 资源与奖励
    {"小宝箱水晶", L"dictionary_globalvalues.json", "littleChest_crystalAmount", 0, 0, false, true, 1, 0.0f, 1.0f, false},
    {"小宝箱钥匙", L"dictionary_globalvalues.json", "littleChest_keyAmount", 0, 0, false, true, 1, 0.0f, 1.0f, false},
    {"结算水晶下限", L"dictionary_globalvalues.json", "finishReward_crystalMin", 0, 0, false, true, 1, 0.0f, 10.0f, false},
    {"结算水晶上限", L"dictionary_globalvalues.json", "finishReward_crystalMax", 0, 0, false, true, 1, 0.0f, 10.0f, false},
    {"抽奖水晶奖励", L"dictionary_globalvalues.json", "ldi_lottery_rewardAmount_crystal", 0, 0, false, true, 1, 0.0f, 10.0f, false},
    {"羽毛出现概率", L"dictionary_globalvalues.json", "endOfLevelReward_feather", 0, 0, false, false, 1, 0.0f, 0.05f, false},
    // B6 商店价格
    {"法术基础价", L"dictionary_globalvalues.json", "merchant_spellCost_base", 0, 0, false, true, 2, 0.0f, 5.0f, false},
    {"法术每级加价", L"dictionary_globalvalues.json", "merchant_spellCost_level", 0, 0, false, true, 2, 0.0f, 5.0f, false},
    {"遗物 1 级价", L"dictionary_globalvalues.json", "merchant_modificatorCost_tier1", 0, 0, false, true, 2, 0.0f, 10.0f, false},
    {"遗物 2 级价", L"dictionary_globalvalues.json", "merchant_modificatorCost_tier2", 0, 0, false, true, 2, 0.0f, 10.0f, false},
    {"遗物 3 级价", L"dictionary_globalvalues.json", "merchant_modificatorCost_tier3", 0, 0, false, true, 2, 0.0f, 10.0f, false},
    {"遗物 4 级价", L"dictionary_globalvalues.json", "merchant_modificatorCost_tier4", 0, 0, false, true, 2, 0.0f, 10.0f, false},
    {"碎片祭坛基础价", L"dictionary_globalvalues.json", "shardAltar_basePrice", 0, 0, false, true, 2, 0.0f, 1.0f, false},
};

std::vector<Param> g_params;
bool g_loaded = false;
std::string g_status;
bool g_statusOk = false;
bool g_dirty = false;

std::wstring GameDir() {
    wchar_t buffer[MAX_PATH]{};
    const DWORD count = GetModuleFileNameW(nullptr, buffer, MAX_PATH);
    if (count == 0) return {};
    std::wstring full(buffer, count);
    const size_t slash = full.find_last_of(L"\\/");
    return slash == std::wstring::npos ? std::wstring() : full.substr(0, slash + 1);
}

std::string FormatValue(float value) {
    char buffer[64];
    if (value == static_cast<long long>(value))
        std::snprintf(buffer, sizeof(buffer), "%lld", static_cast<long long>(value));
    else
        std::snprintf(buffer, sizeof(buffer), "%.10g", static_cast<double>(value));
    return buffer;
}

void EnsureLoaded() {
    if (g_loaded) return;
    g_loaded = true;

    g_params.assign(std::begin(kParamTemplate), std::end(kParamTemplate));
    const std::wstring dir = GameDir();
    size_t failed = 0;
    for (Param& param : g_params) {
        double value = 0;
        const bool ok = param.isArray
                            ? ModsTool::ReadEffectiveArrayCellNumber(dir, param.file, param.row,
                                                                     param.col, value)
                            : ModsTool::ReadEffectiveDictionaryNumber(dir, param.file, param.key,
                                                                      value);
        if (ok) {
            param.value = static_cast<float>(value);
            param.loaded = true;
        } else {
            ++failed;
        }
    }
    if (failed > 0)
        g_status = "有 " + std::to_string(failed) + " 项没能从原始数据读到，已跳过（不会写入补丁）";
}

void ApplyAll() {
    const std::wstring dir = GameDir();

    std::vector<std::array<double, 3>> cells;
    std::vector<std::pair<std::string, std::string>> dictionary;
    for (const Param& param : g_params) {
        if (!param.loaded) continue;
        if (param.isArray)
            cells.push_back({static_cast<double>(param.row), static_cast<double>(param.col),
                             static_cast<double>(param.value)});
        else
            dictionary.push_back({param.key, FormatValue(param.value)});
    }

    bool ok = true;
    if (!cells.empty())
        ok = ModsTool::WriteArrayPatch(dir, L"array_playerstartingvalues.json", cells,
                                       "由面板「数值调整」写入：角色初始属性") && ok;
    if (!dictionary.empty())
        ok = ModsTool::WriteDictionaryPatch(dir, L"dictionary_globalvalues.json", dictionary,
                                            "由面板「数值调整」写入：资源与商店价格") && ok;

    std::string output;
    std::string error;
    if (ok) ok = ModsTool::RunApplyScript(dir, output, error);

    g_statusOk = ok;
    g_dirty = false;
    g_status = ok ? "已写入补丁并重新生成覆盖文件，重开游戏后生效" : ("失败：" + error);
    if (!output.empty()) g_status += "\n" + output;
}

void DrawGroup(int group, const char* title, const char* hint) {
    bool any = false;
    for (const Param& param : g_params)
        if (param.group == group && param.loaded) any = true;
    if (!any) return;

    CardBegin(title);
    SectionTitle(title);
    int index = 0;
    for (Param& param : g_params) {
        if (param.group != group) continue;
        ++index;
        if (!param.loaded) {
            ValueRow(param.label, "未读取到");
            continue;
        }
        ImGui::PushID(index);
        if (param.isInt && param.step >= 1.0f) {
            int value = static_cast<int>(param.value);
            if (InputIntRow(param.label, &value)) {
                param.value = static_cast<float>(value);
                g_dirty = true;
            }
        } else {
            if (InputFloatRow(param.label, &param.value, "%.4g")) g_dirty = true;
        }
        ImGui::PopID();
    }
    Hint("%s", hint);
    CardEnd();
    ImGui::Dummy(ImVec2(0.0f, Metrics::CardGap));
}

}  // namespace

void DrawValuesEditPage() {
    EnsureLoaded();

    DrawGroup(0, "角色初始属性", "写入 array_playerstartingvalues.json；生命上限过大会让数值条溢出，建议 <= 9999。");
    DrawGroup(1, "资源与奖励", "写入 dictionary_globalvalues.json；羽毛为 0~1 的概率。");
    DrawGroup(2, "商店价格", "写入 dictionary_globalvalues.json；填 0 即商店免费。");

    CardBegin("##values_apply");
    SectionTitle("应用");
    if (ImGui::Button("写入补丁并重新生成覆盖文件")) ApplyAll();
    ImGui::SameLine();
    if (g_dirty) {
        ImGui::PushStyleColor(ImGuiCol_Text, Colors::Warn);
        ImGui::TextUnformatted("有未应用的修改");
        ImGui::PopStyleColor();
    } else {
        ImGui::PushStyleColor(ImGuiCol_Text, Colors::Ok);
        ImGui::TextUnformatted("已同步");
        ImGui::PopStyleColor();
    }

    if (!g_status.empty()) {
        ImGui::PushStyleColor(ImGuiCol_Text, g_statusOk ? Colors::Ok : Colors::Danger);
        ImGui::PushTextWrapPos(0.0f);
        ImGui::TextUnformatted(g_status.c_str());
        ImGui::PopTextWrapPos();
        ImGui::PopStyleColor();
    }
    Hint("数据表只在游戏启动时读取一次，因此改完必须重开游戏；覆盖文件由 scripts/apply-mods.py 生成。");
    CardEnd();
}

}  // namespace Panel
