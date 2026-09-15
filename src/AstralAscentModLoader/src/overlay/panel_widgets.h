#pragma once

#include "imgui.h"

// 面板通用组件（《Mod 开发 AI 执行指南》§6 的卡片/行/按钮语义）。
namespace Panel {

// 卡片：圆角描边容器，纵向自适应高度。Begin/End 必须成对。
void CardBegin(const char* id, bool scrollable = false, const ImVec2& size = ImVec2(0, 0));
void CardEnd();

// 脚注提示（灰色小字，自动换行）。
void Hint(const char* fmt, ...);

// 卡片内小标题。
void SectionTitle(const char* text);

// 一行：左标签 + 右开关。
bool ToggleRow(const char* label, bool* value, const char* hint = nullptr);

// 一行：左标签 + 滑条 + 数值（Float / Int）。
bool SliderRow(const char* label, float* value, float min, float max,
               const char* fmt = "%.2f", const char* hint = nullptr);
bool IntSliderRow(const char* label, int* value, int min, int max, const char* hint = nullptr);

// 一行：左标签 + 输入框（Float / Int）。
bool InputFloatRow(const char* label, float* value, const char* fmt = "%.4g",
                   const char* hint = nullptr);
bool InputIntRow(const char* label, int* value, const char* hint = nullptr);

// 一行：左标签 + 只读数值（用于状态展示）。
void ValueRow(const char* label, const char* fmt, ...);

// 主按钮（金色）与危险按钮（红色）。
bool PrimaryButton(const char* label, const ImVec2& size = ImVec2(0, 0));
bool DangerButton(const char* label, const ImVec2& size = ImVec2(0, 0));

}  // namespace Panel
