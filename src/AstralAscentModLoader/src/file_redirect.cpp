#include "file_redirect.h"

#include <windows.h>
#include <MinHook.h>

#include <cwctype>
#include <map>
#include <string>

#include "logger.h"

namespace {

std::wstring g_overridesDir;
std::map<std::wstring, std::wstring> g_map;  // 小写文件名 -> 覆盖文件完整路径
bool g_debugLog = false;                     // AA_MODLOADER_DEBUG=1 时记录所有 .json 读取
bool g_enabled = true;                       // 运行时开关（面板可切换）

using CreateFileW_t = HANDLE(WINAPI*)(LPCWSTR, DWORD, DWORD, LPSECURITY_ATTRIBUTES,
                                      DWORD, DWORD, HANDLE);
using CreateFileA_t = HANDLE(WINAPI*)(LPCSTR, DWORD, DWORD, LPSECURITY_ATTRIBUTES,
                                      DWORD, DWORD, HANDLE);

CreateFileW_t g_realW = nullptr;
CreateFileA_t g_realA = nullptr;

std::wstring ToLower(std::wstring s) {
    for (auto& c : s) c = static_cast<wchar_t>(towlower(c));
    return s;
}

std::wstring BaseName(const std::wstring& p) {
    const auto i = p.find_last_of(L"\\/");
    return i == std::wstring::npos ? p : p.substr(i + 1);
}

bool EndsWithNoCase(const std::wstring& s, const std::wstring& suffix) {
    if (s.size() < suffix.size()) return false;
    const size_t off = s.size() - suffix.size();
    for (size_t i = 0; i < suffix.size(); ++i) {
        if (towlower(s[off + i]) != towlower(suffix[i])) return false;
    }
    return true;
}

void ScanDir(const std::wstring& dir) {
    WIN32_FIND_DATAW fd{};
    const std::wstring pattern = dir + L"\\*";
    HANDLE h = FindFirstFileW(pattern.c_str(), &fd);
    if (h == INVALID_HANDLE_VALUE) return;
    do {
        const std::wstring name = fd.cFileName;
        if (name == L"." || name == L"..") continue;
        const std::wstring full = dir + L"\\" + name;
        if (fd.dwFileAttributes & FILE_ATTRIBUTE_DIRECTORY) {
            ScanDir(full);
        } else {
            g_map[ToLower(name)] = full;
        }
    } while (FindNextFileW(h, &fd));
    FindClose(h);
}

// 只拦截“只读打开”，避免干扰游戏写存档。
bool TryRedirect(const std::wstring& in, DWORD access, DWORD disposition,
                 std::wstring& out) {
    if (!g_enabled) return false;
    if (in.empty()) return false;
    if (access & GENERIC_WRITE) return false;
    if (disposition != OPEN_EXISTING && disposition != OPEN_ALWAYS) return false;

    const std::wstring base = BaseName(in);
    if (base.empty()) return false;

    if (g_debugLog && EndsWithNoCase(base, L".json")) {
        Log::Info(L"[json] " + in);
    }

    const auto it = g_map.find(ToLower(base));
    if (it == g_map.end()) return false;

    out = it->second;
    return true;
}

HANDLE WINAPI HookCreateFileW(LPCWSTR name, DWORD access, DWORD share,
                              LPSECURITY_ATTRIBUTES sa, DWORD disposition,
                              DWORD flags, HANDLE tmpl) {
    std::wstring out;
    if (name && TryRedirect(name, access, disposition, out)) {
        Log::Info(L"[覆盖] " + std::wstring(name) + L" -> " + out);
        return g_realW(out.c_str(), access, share, sa, disposition, flags, tmpl);
    }
    return g_realW(name, access, share, sa, disposition, flags, tmpl);
}

HANDLE WINAPI HookCreateFileA(LPCSTR name, DWORD access, DWORD share,
                              LPSECURITY_ATTRIBUTES sa, DWORD disposition,
                              DWORD flags, HANDLE tmpl) {
    if (name) {
        const int n = MultiByteToWideChar(CP_ACP, 0, name, -1, nullptr, 0);
        if (n > 0) {
            std::wstring w(static_cast<size_t>(n - 1), L'\0');
            MultiByteToWideChar(CP_ACP, 0, name, -1, w.data(), n);
            std::wstring out;
            if (TryRedirect(w, access, disposition, out)) {
                Log::Info(L"[覆盖] " + w + L" -> " + out);
                return g_realW(out.c_str(), access, share, sa, disposition, flags, tmpl);
            }
        }
    }
    return g_realA(name, access, share, sa, disposition, flags, tmpl);
}

}  // namespace

namespace FileRedirect {

void Init(const std::wstring& gameDir) {
    g_debugLog = GetEnvironmentVariableW(L"AA_MODLOADER_DEBUG", nullptr, 0) > 0;
    g_overridesDir = gameDir + L"mods\\overrides";
    ScanDir(g_overridesDir);
    Log::Info(L"覆盖目录: " + g_overridesDir +
              L" ，条目数: " + std::to_wstring(g_map.size()));

    if (MH_Initialize() != MH_OK) {
        Log::Info(L"MinHook 初始化失败，跳过文件挂钩");
        return;
    }
    const MH_STATUS s1 = MH_CreateHookApi(L"kernel32.dll", "CreateFileW",
                                          reinterpret_cast<LPVOID>(&HookCreateFileW),
                                          reinterpret_cast<LPVOID*>(&g_realW));
    const MH_STATUS s2 = MH_CreateHookApi(L"kernel32.dll", "CreateFileA",
                                          reinterpret_cast<LPVOID>(&HookCreateFileA),
                                          reinterpret_cast<LPVOID*>(&g_realA));
    MH_EnableHook(MH_ALL_HOOKS);
    Log::Info(L"文件挂钩结果 CreateFileW=" + std::to_wstring(static_cast<int>(s1)) +
              L" CreateFileA=" + std::to_wstring(static_cast<int>(s2)));
}

void SetEnabled(bool enabled) { g_enabled = enabled; }
bool IsEnabled() { return g_enabled; }

}  // namespace FileRedirect
