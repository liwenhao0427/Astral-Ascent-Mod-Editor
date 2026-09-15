#include <windows.h>

#include <string>

#include "file_redirect.h"
#include "logger.h"
#include "overlay/overlay.h"

namespace {

std::wstring GameDir() {
    wchar_t buf[MAX_PATH]{};
    const DWORD n = GetModuleFileNameW(nullptr, buf, MAX_PATH);
    std::wstring s(buf, n);
    const auto p = s.find_last_of(L"\\/");
    return p == std::wstring::npos ? std::wstring() : s.substr(0, p + 1);
}

}  // namespace

BOOL APIENTRY DllMain(HMODULE module, DWORD reason, LPVOID) {
    if (reason == DLL_PROCESS_ATTACH) {
        DisableThreadLibraryCalls(module);

        const std::wstring dir = GameDir();
        Log::Init(dir);
        Log::Info(L"==== Astral Ascent Mod Loader v0.4.0 加载 ====");

        // 在 exe 入口点之前完成挂钩，确保能拦截启动阶段的数据读取。
        FileRedirect::Init(dir);

        // 覆盖层在后台线程安装 Present 挂钩，不影响加载。
        Overlay::Init();

        Log::Info(L"初始化完成");
    }
    return TRUE;
}
