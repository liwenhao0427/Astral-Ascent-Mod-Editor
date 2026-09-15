#include <windows.h>

#include <string>

#include "file_redirect.h"
#include "loader_config.h"
#include "logger.h"
#include "overlay/overlay.h"

namespace {

int g_attachCount = 0;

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
        ++g_attachCount;

        const std::wstring dir = GameDir();
        Log::Init(dir);

        wchar_t head[192];
        swprintf_s(head,
                   L"==== Astral Ascent Mod Loader v0.6.0 加载（第 %d 次 attach，模块 %p）====",
                   g_attachCount, static_cast<void*>(module));
        Log::Info(head);

        // 此刻早于游戏读取环境变量，因此在 DllMain 里设置即可让 Chowdren 自己开调试台。
        if (LoaderConfig::GetBool(dir, "debug_console", false)) {
            SetEnvironmentVariableW(L"CHOWDREN_SHOW_DEBUGGER", L"1");
            Log::Info(L"已按 mods/loader.ini 开启引擎调试台（CHOWDREN_SHOW_DEBUGGER=1）");
        }

        // 在 exe 入口点之前完成挂钩，确保能拦截启动阶段的数据读取。
        FileRedirect::Init(dir);

        // 覆盖层在后台线程安装 Present 挂钩，不影响加载。
        Overlay::Init();

        Log::Info(L"初始化完成");
    }
    return TRUE;
}
