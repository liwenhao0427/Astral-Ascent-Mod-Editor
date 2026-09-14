#include "logger.h"

#include <windows.h>

#include <cstdio>
#include <fstream>
#include <mutex>
#include <string>

namespace {

std::mutex g_mutex;
std::wstring g_path;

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

}  // namespace

namespace Log {

void Init(const std::wstring& gameDir) {
    g_path = gameDir + L"aa_ModLoader.log";
}

void Info(const std::wstring& msg) {
    std::lock_guard<std::mutex> lock(g_mutex);
    if (g_path.empty()) return;

    SYSTEMTIME st{};
    GetLocalTime(&st);
    char ts[40];
    sprintf_s(ts, "[%04d-%02d-%02d %02d:%02d:%02d] ",
              st.wYear, st.wMonth, st.wDay, st.wHour, st.wMinute, st.wSecond);

    std::ofstream f(g_path, std::ios::app | std::ios::binary);
    if (!f) return;
    f << ts << ToUtf8(msg) << "\r\n";
}

}  // namespace Log
