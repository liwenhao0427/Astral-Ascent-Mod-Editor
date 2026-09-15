#include "overlay.h"

#include <windows.h>

#include <d3d11.h>
#include <dxgi.h>
#include <MinHook.h>

#include <atomic>
#include <cstdio>
#include <string>
#include <vector>

#include "imgui.h"
#include "imgui_impl_dx11.h"
#include "imgui_impl_win32.h"
#include "panel.h"
#include "panel_theme.h"

#include "../logger.h"

// imgui_impl_win32.h 出于避免引入 <windows.h> 的考虑注释掉了该声明，这里自行声明。
extern IMGUI_IMPL_API LRESULT ImGui_ImplWin32_WndProcHandler(HWND hWnd, UINT msg,
                                                             WPARAM wParam, LPARAM lParam);

namespace {

using PresentFn = HRESULT(WINAPI*)(IDXGISwapChain*, UINT, UINT);
using ResizeBuffersFn = HRESULT(WINAPI*)(IDXGISwapChain*, UINT, UINT, UINT, DXGI_FORMAT, UINT);

// IDXGISwapChain 的虚表布局：8=Present、13=ResizeBuffers（继承自 IDXGIObject/IDXGIDeviceSubObject）。
constexpr size_t kVtablePresent = 8;
constexpr size_t kVtableResizeBuffers = 13;

PresentFn g_realPresent = nullptr;
ResizeBuffersFn g_realResizeBuffers = nullptr;
ID3D11Device* g_device = nullptr;
ID3D11DeviceContext* g_context = nullptr;
ID3D11RenderTargetView* g_rtv = nullptr;
IDXGISwapChain* g_swap = nullptr;  // 当前渲染目标所属的交换链
HWND g_hwnd = nullptr;
WNDPROC g_origWndProc = nullptr;
bool g_initialized = false;
UINT g_width = 0;
UINT g_height = 0;
LONG g_presentCount = 0;
int g_switchLogCount = 0;
std::atomic<bool> g_visible{true};

std::wstring GameDir() {
    wchar_t buf[MAX_PATH]{};
    const DWORD n = GetModuleFileNameW(nullptr, buf, MAX_PATH);
    if (n == 0) return {};
    std::wstring s(buf, n);
    const auto p = s.find_last_of(L"\\/");
    return p == std::wstring::npos ? std::wstring() : s.substr(0, p + 1);
}

bool FileExists(const std::wstring& path) {
    const DWORD attr = GetFileAttributesW(path.c_str());
    return attr != INVALID_FILE_ATTRIBUTES && (attr & FILE_ATTRIBUTE_DIRECTORY) == 0;
}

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

// 面板字体：ImGui 内置字体不含汉字，必须外部加载一份中日韩字体，否则界面中文全是空白方块。
// 注意只挑 TrueType（*.ttf / *.ttc）：ImGui 默认的 stb_truetype 光栅化器不支持 CFF 轮廓，
// 直接加载 fonts\notosanssc-*.otf（OTTO 头）拿不到任何字形，表现为中文不显示。
ImFont* LoadPanelFont(float size) {
    std::vector<std::wstring> candidates;
    const std::wstring game = GameDir();
    if (!game.empty()) {
        candidates.push_back(game + L"fonts\\NotoSansSC-Regular.ttf");
        candidates.push_back(game + L"fonts\\notosanssc-regular.ttf");
        candidates.push_back(game + L"fonts\\simhei.ttf");
        candidates.push_back(game + L"fonts\\msyh.ttc");
    }
    wchar_t winBuf[MAX_PATH]{};
    if (GetWindowsDirectoryW(winBuf, MAX_PATH) > 0) {
        const std::wstring win(winBuf);
        candidates.push_back(win + L"\\Fonts\\NotoSansSC-VF.ttf");
        candidates.push_back(win + L"\\Fonts\\simhei.ttf");
        candidates.push_back(win + L"\\Fonts\\msyh.ttc");
        candidates.push_back(win + L"\\Fonts\\simsun.ttc");
    }

    ImFontAtlas* atlas = ImGui::GetIO().Fonts;
    for (const auto& path : candidates) {
        if (!FileExists(path)) continue;
        ImFontConfig cfg;
        cfg.FontNo = 0;  // .ttc 字体集合取第 0 号；单字体文件忽略该值
        const std::string utf8 = ToUtf8(path);
        if (ImFont* font = atlas->AddFontFromFileTTF(utf8.c_str(), size, &cfg)) {
            Log::Info(L"面板字体已加载: " + path);
            return font;
        }
        Log::Info(L"面板字体不可用（光栅化器不支持该格式）: " + path);
    }
    Log::Info(L"面板字体：未找到可用中文字体，回退内置字体（中文会显示为方块）");
    return nullptr;
}

// 取 IDXGISwapChain 的虚表：临时建一个 D3D11 设备+交换链，虚表属于 dxgi 模块本身，
// 销毁临时对象后依然有效，可直接用于 MinHook 内联挂钩。
bool GetSwapChainVTable(void*** out) {
    WNDCLASSEXW wc{};
    wc.cbSize = sizeof(wc);
    wc.lpfnWndProc = DefWindowProcW;
    wc.hInstance = GetModuleHandleW(nullptr);
    wc.lpszClassName = L"AAOverlayTemp";
    RegisterClassExW(&wc);

    HWND hwnd = CreateWindowExW(0, wc.lpszClassName, L"", WS_OVERLAPPEDWINDOW,
                                0, 0, 8, 8, nullptr, nullptr, wc.hInstance, nullptr);

    DXGI_SWAP_CHAIN_DESC sd{};
    sd.BufferCount = 1;
    sd.BufferDesc.Format = DXGI_FORMAT_R8G8B8A8_UNORM;
    sd.BufferUsage = DXGI_USAGE_RENDER_TARGET_OUTPUT;
    sd.OutputWindow = hwnd;
    sd.SampleDesc.Count = 1;
    sd.Windowed = TRUE;
    sd.SwapEffect = DXGI_SWAP_EFFECT_DISCARD;

    const D3D_FEATURE_LEVEL levels[] = {D3D_FEATURE_LEVEL_11_0, D3D_FEATURE_LEVEL_10_0};
    IDXGISwapChain* swap = nullptr;
    ID3D11Device* device = nullptr;
    ID3D11DeviceContext* context = nullptr;
    D3D_FEATURE_LEVEL got{};

    const HRESULT hr = D3D11CreateDeviceAndSwapChain(
        nullptr, D3D_DRIVER_TYPE_HARDWARE, nullptr, 0, levels, 2, D3D11_SDK_VERSION,
        &sd, &swap, &device, &got, &context);

    bool ok = false;
    if (SUCCEEDED(hr) && swap) {
        *out = *reinterpret_cast<void***>(swap);
        ok = true;
    }
    if (swap) swap->Release();
    if (device) device->Release();
    if (context) context->Release();
    if (hwnd) DestroyWindow(hwnd);
    UnregisterClassW(wc.lpszClassName, wc.hInstance);
    return ok;
}

void ReleaseRenderTarget() {
    if (g_rtv) {
        g_rtv->Release();
        g_rtv = nullptr;
    }
    g_width = 0;
    g_height = 0;
}

void EnsureRenderTarget(IDXGISwapChain* swap) {
    // 游戏可能在创建真正的渲染交换链之前先用一个临时交换链提交过画面（Chowdren 启动阶段如此），
    // 那样 ImGui 会在错误的交换链上初始化，面板永远画不到游戏窗口上。这里跟随当前交换链。
    if (swap != g_swap) {
        ReleaseRenderTarget();
        g_swap = swap;
        if (g_switchLogCount++ < 5) Log::Info(L"覆盖层：切换渲染目标到当前交换链");
    }

    ID3D11Texture2D* back = nullptr;
    if (FAILED(swap->GetBuffer(0, __uuidof(ID3D11Texture2D),
                               reinterpret_cast<void**>(&back))) || !back) {
        return;
    }
    D3D11_TEXTURE2D_DESC desc{};
    back->GetDesc(&desc);
    if (g_rtv && desc.Width == g_width && desc.Height == g_height) {
        back->Release();
        return;
    }
    ReleaseRenderTarget();
    g_device->CreateRenderTargetView(back, nullptr, &g_rtv);
    g_width = desc.Width;
    g_height = desc.Height;
    back->Release();
}

LRESULT CALLBACK HookWndProc(HWND hwnd, UINT msg, WPARAM wparam, LPARAM lparam) {
    if (msg == WM_KEYDOWN && wparam == VK_F1) {
        Overlay::Toggle();
        return 0;
    }
    if (g_visible.load()) {
        if (ImGui_ImplWin32_WndProcHandler(hwnd, msg, wparam, lparam)) return 1;
        switch (msg) {
            case WM_LBUTTONDOWN: case WM_LBUTTONUP: case WM_RBUTTONDOWN: case WM_RBUTTONUP:
            case WM_MBUTTONDOWN: case WM_MBUTTONUP: case WM_MOUSEWHEEL: case WM_MOUSEMOVE:
            case WM_KEYDOWN: case WM_KEYUP: case WM_CHAR:
            case WM_SYSKEYDOWN: case WM_SYSKEYUP:
                return 0;  // 面板打开时屏蔽游戏输入
            default: break;
        }
    }
    return CallWindowProcW(g_origWndProc, hwnd, msg, wparam, lparam);
}

// 丢弃 ImGui 与 D3D 相关资源。设备丢失（例如切独占全屏导致设备重建）后必须整体重建，
// 否则持有的是已失效的 device/context，绘制必然失败。
void TeardownImGui() {
    if (g_initialized) {
        ImGui_ImplDX11_Shutdown();
        ImGui_ImplWin32_Shutdown();
        ImGui::DestroyContext();
        g_initialized = false;
    }
    if (g_origWndProc && g_hwnd) {
        SetWindowLongPtrW(g_hwnd, GWLP_WNDPROC, reinterpret_cast<LONG_PTR>(g_origWndProc));
    }
    g_origWndProc = nullptr;
    ReleaseRenderTarget();
    if (g_context) {
        g_context->Release();
        g_context = nullptr;
    }
    if (g_device) {
        g_device->Release();
        g_device = nullptr;
    }
    g_hwnd = nullptr;
    g_swap = nullptr;
    Log::Info(L"覆盖层：已释放 ImGui 与渲染资源");
}

void InitImGui(IDXGISwapChain* swap) {
    DXGI_SWAP_CHAIN_DESC desc{};
    if (FAILED(swap->GetDesc(&desc))) return;

    // Chowdren 启动阶段会先在一个隐藏/极小的窗口上初始化 D3D 并 Present 一次。
    // 若此刻就初始化 ImGui，窗口句柄与画布尺寸都会锁到那个不可见的窗口上
    // （DisplaySize≈0 → ImGui 不产出任何顶点），游戏里永远看不到面板。
    // 因此等真正的游戏窗口（尺寸正常且可见）出现后再初始化。
    if (desc.BufferDesc.Width < 320 || desc.BufferDesc.Height < 200 ||
        !IsWindowVisible(desc.OutputWindow)) {
        static bool logged = false;
        if (!logged) {
            logged = true;
            wchar_t buf[192];
            swprintf_s(buf, L"覆盖层：当前交换链 %ux%u 尚不可见，等待真正的游戏窗口",
                       desc.BufferDesc.Width, desc.BufferDesc.Height);
            Log::Info(buf);
        }
        return;
    }

    if (FAILED(swap->GetDevice(__uuidof(ID3D11Device),
                               reinterpret_cast<void**>(&g_device))) || !g_device) {
        return;
    }
    g_device->GetImmediateContext(&g_context);

    g_hwnd = desc.OutputWindow;

    EnsureRenderTarget(swap);
    if (!g_rtv) return;

    IMGUI_CHECKVERSION();
    ImGui::CreateContext();
    ImGuiIO& io = ImGui::GetIO();
    io.IniFilename = nullptr;
    LoadPanelFont(16.0f);
    ImGui::StyleColorsDark();
    Panel::ApplyGlobalTheme();
    ImGui_ImplWin32_Init(g_hwnd);
    ImGui_ImplDX11_Init(g_device, g_context);

    g_origWndProc = reinterpret_cast<WNDPROC>(
        SetWindowLongPtrW(g_hwnd, GWLP_WNDPROC, reinterpret_cast<LONG_PTR>(HookWndProc)));

    g_initialized = true;
    Log::Info(L"覆盖层已初始化，按 F1 开关控制面板");
}

HRESULT WINAPI HookPresent(IDXGISwapChain* swap, UINT sync, UINT flags) {
    const LONG frame = InterlockedIncrement(&g_presentCount);
    try {
        // 设备丢失（独占全屏切换/驱动重置）时丢弃全部渲染资源，下一帧重建。
        if (g_initialized && g_device && g_device->GetDeviceRemovedReason() != S_OK) {
            Log::Info(L"覆盖层：设备丢失，重建渲染资源");
            TeardownImGui();
        }
        if (!g_initialized) InitImGui(swap);

        if (g_initialized && g_device && g_context && g_device->GetDeviceRemovedReason() == S_OK) {
            // 注意：EnsureRenderTarget 必须在 g_rtv 判空之前调用。
            // ResizeBuffers（切窗口/全屏、改分辨率）会释放 RTV，若重建被 g_rtv 判空挡住，
            // 面板会永久黑掉——这正是「切全屏后面板消失且再也回不来」的原因。
            EnsureRenderTarget(swap);

            if (g_rtv) {
                ImGui::GetIO().MouseDrawCursor = g_visible.load();

                ImGui_ImplDX11_NewFrame();
                ImGui_ImplWin32_NewFrame();
                ImGui::NewFrame();
                if (g_visible.load()) Panel::Draw();
                ImGui::Render();

                g_context->OMSetRenderTargets(1, &g_rtv, nullptr);
                ImGui_ImplDX11_RenderDrawData(ImGui::GetDrawData());
            }
        }

        // 诊断：启动阶段逐帧记录，之后按低频采样（避免刷屏）。
        if (frame <= 30 || (frame % 1800) == 0) {
            const ImDrawData* dd = ImGui::GetDrawData();
            const ImGuiIO& io = ImGui::GetIO();
            wchar_t buf[320];
            swprintf_s(buf,
                       L"[Present] #%ld swap=%p hwnd=%p init=%d rtv=%d size=%ux%u disp=%.0fx%.0f "
                       L"visible=%d vtx=%d",
                       frame, static_cast<void*>(swap), static_cast<void*>(g_hwnd),
                       g_initialized ? 1 : 0, g_rtv ? 1 : 0, g_width, g_height,
                       io.DisplaySize.x, io.DisplaySize.y, g_visible.load() ? 1 : 0,
                       dd ? dd->TotalVtxCount : -1);
            Log::Info(buf);
        }
    } catch (...) {
        // 面板异常绝不逃回游戏渲染线程，否则会直接崩掉游戏进程。
    }
    return g_realPresent(swap, sync, flags);
}

// 挂钩 ResizeBuffers 是必需的，不是为了做事，而是为了「先放手」：
// 只要本进程持有后备缓冲区的 RTV 引用，DXGI 就会拒绝 ResizeBuffers 并返回
// DXGI_ERROR_INVALID_CALL(887A0001)，表现为游戏切分辨率/全屏时弹出
// "D3D failed at ...platform_d3d11.cpp with 887A0001"。
HRESULT WINAPI HookResizeBuffers(IDXGISwapChain* swap, UINT buffer_count, UINT width,
                                 UINT height, DXGI_FORMAT format, UINT flags) {
    ReleaseRenderTarget();
    return g_realResizeBuffers(swap, buffer_count, width, height, format, flags);
}

}  // namespace

namespace Overlay {

namespace {

// 挂钩安装线程：DllMain 期间仍在加载器锁内，直接 CreateDevice 可能死锁，故延后执行。
DWORD WINAPI InstallThread(LPVOID) {
    Sleep(200);

    void** vtable = nullptr;
    if (!GetSwapChainVTable(&vtable)) {
        Log::Info(L"覆盖层：创建临时 D3D 设备失败，未安装 Present 挂钩");
        return 0;
    }

    const MH_STATUS rs = MH_CreateHook(vtable[kVtableResizeBuffers],
                                       reinterpret_cast<LPVOID>(&HookResizeBuffers),
                                       reinterpret_cast<LPVOID*>(&g_realResizeBuffers));
    if (rs == MH_OK) {
        MH_EnableHook(vtable[kVtableResizeBuffers]);
        Log::Info(L"覆盖层：ResizeBuffers 挂钩安装完成");
    } else {
        Log::Info(L"覆盖层：ResizeBuffers 挂钩返回 " + std::to_wstring(static_cast<int>(rs)));
    }

    const MH_STATUS ps = MH_CreateHook(vtable[kVtablePresent],
                                       reinterpret_cast<LPVOID>(&HookPresent),
                                       reinterpret_cast<LPVOID*>(&g_realPresent));
    if (ps == MH_OK) {
        MH_EnableHook(vtable[kVtablePresent]);
        Log::Info(L"覆盖层：Present 挂钩安装完成");
    } else {
        Log::Info(L"覆盖层：Present 挂钩返回 " + std::to_wstring(static_cast<int>(ps)));
    }
    return 0;
}

}  // namespace

void Init() {
    // 注意：不用 std::thread —— 在 DllMain 里启动 CRT 线程会触碰加载器锁。
    HANDLE thread = CreateThread(nullptr, 0, InstallThread, nullptr, 0, nullptr);
    if (thread) CloseHandle(thread);
}

bool IsVisible() { return g_visible.load(); }
void SetVisible(bool visible) { g_visible = visible; }
void Toggle() { g_visible = !g_visible.load(); }

}  // namespace Overlay
