// version.dll 代理层：把游戏对 version.dll 的调用原样转发给系统实现。
// 我们的 DLL 优先被加载（应用目录优先于 System32），DllMain 中安装 Hook 后，
// 再由此处把版本查询转发到 C:\Windows\System32\version.dll。
#include <windows.h>

namespace {

FARPROC Proc(const char* name) {
    static HMODULE real = LoadLibraryExW(L"C:\\Windows\\System32\\version.dll",
                                         nullptr, 0);
    return real ? GetProcAddress(real, name) : nullptr;
}

}  // namespace

extern "C" {

DWORD WINAPI GetFileVersionInfoSizeA(LPCSTR file, LPDWORD handle) {
    using Fn = DWORD(WINAPI*)(LPCSTR, LPDWORD);
    static auto f = reinterpret_cast<Fn>(Proc("GetFileVersionInfoSizeA"));
    return f ? f(file, handle) : 0;
}

DWORD WINAPI GetFileVersionInfoSizeW(LPCWSTR file, LPDWORD handle) {
    using Fn = DWORD(WINAPI*)(LPCWSTR, LPDWORD);
    static auto f = reinterpret_cast<Fn>(Proc("GetFileVersionInfoSizeW"));
    return f ? f(file, handle) : 0;
}

DWORD WINAPI GetFileVersionInfoSizeExA(DWORD flags, LPCSTR file, LPDWORD handle) {
    using Fn = DWORD(WINAPI*)(DWORD, LPCSTR, LPDWORD);
    static auto f = reinterpret_cast<Fn>(Proc("GetFileVersionInfoSizeExA"));
    return f ? f(flags, file, handle) : 0;
}

DWORD WINAPI GetFileVersionInfoSizeExW(DWORD flags, LPCWSTR file, LPDWORD handle) {
    using Fn = DWORD(WINAPI*)(DWORD, LPCWSTR, LPDWORD);
    static auto f = reinterpret_cast<Fn>(Proc("GetFileVersionInfoSizeExW"));
    return f ? f(flags, file, handle) : 0;
}

BOOL WINAPI GetFileVersionInfoA(LPCSTR file, DWORD handle, DWORD len, LPVOID data) {
    using Fn = BOOL(WINAPI*)(LPCSTR, DWORD, DWORD, LPVOID);
    static auto f = reinterpret_cast<Fn>(Proc("GetFileVersionInfoA"));
    return f ? f(file, handle, len, data) : FALSE;
}

BOOL WINAPI GetFileVersionInfoW(LPCWSTR file, DWORD handle, DWORD len, LPVOID data) {
    using Fn = BOOL(WINAPI*)(LPCWSTR, DWORD, DWORD, LPVOID);
    static auto f = reinterpret_cast<Fn>(Proc("GetFileVersionInfoW"));
    return f ? f(file, handle, len, data) : FALSE;
}

BOOL WINAPI GetFileVersionInfoExA(DWORD flags, LPCSTR file, DWORD handle, DWORD len,
                                  LPVOID data) {
    using Fn = BOOL(WINAPI*)(DWORD, LPCSTR, DWORD, DWORD, LPVOID);
    static auto f = reinterpret_cast<Fn>(Proc("GetFileVersionInfoExA"));
    return f ? f(flags, file, handle, len, data) : FALSE;
}

BOOL WINAPI GetFileVersionInfoExW(DWORD flags, LPCWSTR file, DWORD handle, DWORD len,
                                  LPVOID data) {
    using Fn = BOOL(WINAPI*)(DWORD, LPCWSTR, DWORD, DWORD, LPVOID);
    static auto f = reinterpret_cast<Fn>(Proc("GetFileVersionInfoExW"));
    return f ? f(flags, file, handle, len, data) : FALSE;
}

BOOL WINAPI GetFileVersionInfoByHandle(DWORD flags, HANDLE handle, DWORD len,
                                       LPVOID data) {
    using Fn = BOOL(WINAPI*)(DWORD, HANDLE, DWORD, LPVOID);
    static auto f = reinterpret_cast<Fn>(Proc("GetFileVersionInfoByHandle"));
    return f ? f(flags, handle, len, data) : FALSE;
}

DWORD WINAPI VerFindFileA(DWORD flags, LPCSTR file, LPCSTR winDir, LPCSTR appDir,
                          LPSTR curDir, PUINT curLen, LPSTR destDir, PUINT destLen) {
    using Fn = DWORD(WINAPI*)(DWORD, LPCSTR, LPCSTR, LPCSTR, LPSTR, PUINT, LPSTR, PUINT);
    static auto f = reinterpret_cast<Fn>(Proc("VerFindFileA"));
    return f ? f(flags, file, winDir, appDir, curDir, curLen, destDir, destLen) : 0;
}

DWORD WINAPI VerFindFileW(DWORD flags, LPCWSTR file, LPCWSTR winDir, LPCWSTR appDir,
                          LPWSTR curDir, PUINT curLen, LPWSTR destDir, PUINT destLen) {
    using Fn = DWORD(WINAPI*)(DWORD, LPCWSTR, LPCWSTR, LPCWSTR, LPWSTR, PUINT, LPWSTR, PUINT);
    static auto f = reinterpret_cast<Fn>(Proc("VerFindFileW"));
    return f ? f(flags, file, winDir, appDir, curDir, curLen, destDir, destLen) : 0;
}

DWORD WINAPI VerInstallFileA(DWORD flags, LPCSTR src, LPCSTR dest, LPCSTR srcDir,
                             LPCSTR destDir, LPCSTR curDir, LPSTR tmp, PUINT tmpLen) {
    using Fn = DWORD(WINAPI*)(DWORD, LPCSTR, LPCSTR, LPCSTR, LPCSTR, LPCSTR, LPSTR, PUINT);
    static auto f = reinterpret_cast<Fn>(Proc("VerInstallFileA"));
    return f ? f(flags, src, dest, srcDir, destDir, curDir, tmp, tmpLen) : 0;
}

DWORD WINAPI VerInstallFileW(DWORD flags, LPCWSTR src, LPCWSTR dest, LPCWSTR srcDir,
                             LPCWSTR destDir, LPCWSTR curDir, LPWSTR tmp, PUINT tmpLen) {
    using Fn = DWORD(WINAPI*)(DWORD, LPCWSTR, LPCWSTR, LPCWSTR, LPCWSTR, LPCWSTR, LPWSTR, PUINT);
    static auto f = reinterpret_cast<Fn>(Proc("VerInstallFileW"));
    return f ? f(flags, src, dest, srcDir, destDir, curDir, tmp, tmpLen) : 0;
}

BOOL WINAPI VerQueryValueA(LPCVOID block, LPCSTR sub, LPVOID* buf, PUINT len) {
    using Fn = BOOL(WINAPI*)(LPCVOID, LPCSTR, LPVOID*, PUINT);
    static auto f = reinterpret_cast<Fn>(Proc("VerQueryValueA"));
    return f ? f(block, sub, buf, len) : FALSE;
}

BOOL WINAPI VerQueryValueW(LPCVOID block, LPCWSTR sub, LPVOID* buf, PUINT len) {
    using Fn = BOOL(WINAPI*)(LPCVOID, LPCWSTR, LPVOID*, PUINT);
    static auto f = reinterpret_cast<Fn>(Proc("VerQueryValueW"));
    return f ? f(block, sub, buf, len) : FALSE;
}

}  // extern "C"
