#pragma once

#include <string>

// 极简日志模块：把日志追加写入游戏目录下的 aa_ModLoader.log（UTF-8）。
namespace Log {
    void Init(const std::wstring& gameDir);
    void Info(const std::wstring& msg);

    // 打开一个附加控制台并把后续日志同时输出到控制台（面板「功能开关」页的按钮调用）。
    void EnableConsole();
    bool ConsoleEnabled();

    // ImGui 断言回调（见 third_party/imgui/imconfig.h）：
    // 把断言内容写进日志，而不是调用 assert() 弹出 CRT 对话框。
    void Assert(const char* expr, const char* file, int line);
}
