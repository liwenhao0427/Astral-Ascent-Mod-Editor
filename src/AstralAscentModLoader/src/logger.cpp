#include "logger.h"

#include <windows.h>

#include <cstdio>
#include <fstream>
#include <mutex>
#include <string>

namespace {

std::mutex g_mutex;
std::wstring g_path;
bool g_consoleEnabled = false;

std::string ToUtf8(const std::wstring& w) {
    if (w.empty()) return {};
    const int n = WideCharToMultiByte(CP_UTF8, 0, w.c_str(), static_cast<int>(w.size()),
                                      nullptr, 0, nullptr, nullptr);
    if (n <= 0) return {};
    std::string s(static_cast<size_t>(n), '\0');
    WideCharToMultiByte(CP_UTF8, 0, w.c_str(), static_cast<int>(w.size()),
                        s.data(), n, nullptr, nullptr);
    return s;
}

// 调用者需持有 g_mutex。
void WriteRaw(const std::string& utf8) {
    if (g_consoleEnabled) {
        fputs(utf8.c_str(), stdout);
        fputc('\n', stdout);
        fflush(stdout);
    }
    if (g_path.empty()) return;

    SYSTEMTIME st{};
    GetLocalTime(&st);
    char ts[40];
    sprintf_s(ts, "[%04d-%02d-%02d %02d:%02d:%02d] ",
              st.wYear, st.wMonth, st.wDay, st.wHour, st.wMinute, st.wSecond);

    std::ofstream f(g_path, std::ios::app | std::ios::binary);
    if (!f) return;
    f << ts << utf8 << "\r\n";
}

}  // namespace

namespace Log {

void Init(const std::wstring& gameDir) {
    g_path = gameDir + L"aa_ModLoader.log";
}

void Info(const std::wstring& msg) {
    std::lock_guard<std::mutex> lock(g_mutex);
    WriteRaw(ToUtf8(msg));
}

void Assert(const char* expr, const char* file, int line) {
    char buf[1024];
    sprintf_s(buf, "[ImGui 断言失败] %s  @ %s:%d",
              expr ? expr : "(null)", file ? file : "?", line);
    std::lock_guard<std::mutex> lock(g_mutex);
    WriteRaw(buf);
}

void EnableConsole() {
    if (g_consoleEnabled) return;
    if (!AllocConsole()) {
        // 已经存在控制台（例如引擎自己的调试台）时直接复用。
        if (!AttachConsole(ATTACH_PARENT_PROCESS) && !GetConsoleWindow()) return;
    }
    SetConsoleOutputCP(CP_UTF8);
    SetConsoleTitleW(L"Astral Ascent Mod Loader 日志");
    FILE* file = nullptr;
    freopen_s(&file, "CONOUT$", "w", stdout);
    g_consoleEnabled = true;
    Info(L"日志控制台已打开，后续日志同时输出到这里");
}

bool ConsoleEnabled() { return g_consoleEnabled; }

}  // namespace Log
