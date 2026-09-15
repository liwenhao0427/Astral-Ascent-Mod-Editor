#pragma once

#include <cstddef>

#include "imgui.h"

// 各页内容。页面之间通过 PageStatus 汇总状态条数据。
namespace Panel {

struct PageStatus {
    std::size_t scanResults = 0;
    std::size_t favorites = 0;
    bool overrideEnabled = true;  // 数据覆盖开关是否打开
};

PageStatus QueryStatus();

void DrawOverviewPage();
void DrawScanPage();
void DrawValuesPage();
void DrawValuesEditPage();
void DrawFeaturesPage();
void DrawAboutPage();

}  // namespace Panel
