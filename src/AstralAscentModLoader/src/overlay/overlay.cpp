#include "overlay.h"

#include <windows.h>

#include <d3d11.h>
#include <dxgi.h>
#include <MinHook.h>

#include <atomic>
#include <thread>

#include "imgui.h"
#include "imgui_impl_dx11.h"
#include "imgui_impl_win32.h"
#include "panel.h"

#include "../logger.h"

// imgui_impl_win32.h 出于避免引入 <windows.h> 的考虑注释掉了该声明，这里自行声明。
extern IMGUI_IMPL_API LRESULT ImGui_ImplWin32_WndProcHandler(HWND hWnd, UINT msg,
                                                             WPARAM wParam, LPARAM lParam);

namespace {

using PresentFn = HRESULT(WINAPI*)(IDXGISwapChain*, UINT, UINT);

PresentFn g_realPresent = nullptr;
ID3D11Device* g_device = nullptr;
ID3D11DeviceContext* g_context = nullptr;
ID3D11RenderTargetView* g_rtv = nullptr;
HWND g_hwnd = nullptr;
WNDPROC g_origWndProc = nullptr;
bool g_initialized = false;
UINT g_width = 0;
UINT g_height = 0;
std::atomic<bool> g_visible{true};

bool FindPresentAddress(void** out) {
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
        void** vtable = *reinterpret_cast<void***>(swap);
        *out = vtable[8];  // IDXGISwapChain::Present
        ok = true;
    }
    if (swap) swap->Release();
    if (device) device->Release();
    if (context) context->Release();
    if (hwnd) DestroyWindow(hwnd);
    UnregisterClassW(wc.lpszClassName, wc.hInstance);
    return ok;
}

void EnsureRenderTarget(IDXGISwapChain* swap) {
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
    if (g_rtv) {
        g_rtv->Release();
        g_rtv = nullptr;
    }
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

void InitImGui(IDXGISwapChain* swap) {
    if (FAILED(swap->GetDevice(__uuidof(ID3D11Device),
                               reinterpret_cast<void**>(&g_device))) || !g_device) {
        return;
    }
    g_device->GetImmediateContext(&g_context);

    DXGI_SWAP_CHAIN_DESC desc{};
    if (FAILED(swap->GetDesc(&desc))) return;
    g_hwnd = desc.OutputWindow;

    EnsureRenderTarget(swap);
    if (!g_rtv) return;

    IMGUI_CHECKVERSION();
    ImGui::CreateContext();
    ImGuiIO& io = ImGui::GetIO();
    io.IniFilename = nullptr;
    ImGui::StyleColorsDark();
    ImGui_ImplWin32_Init(g_hwnd);
    ImGui_ImplDX11_Init(g_device, g_context);

    g_origWndProc = reinterpret_cast<WNDPROC>(
        SetWindowLongPtrW(g_hwnd, GWLP_WNDPROC, reinterpret_cast<LONG_PTR>(HookWndProc)));

    g_initialized = true;
    Log::Info(L"覆盖层已初始化，按 F1 开关控制面板");
}

HRESULT WINAPI HookPresent(IDXGISwapChain* swap, UINT sync, UINT flags) {
    if (!g_initialized) InitImGui(swap);

    if (g_initialized) {
        EnsureRenderTarget(swap);
        ImGui::GetIO().MouseDrawCursor = g_visible.load();

        ImGui_ImplDX11_NewFrame();
        ImGui_ImplWin32_NewFrame();
        ImGui::NewFrame();
        if (g_visible.load()) Panel::Draw();
        ImGui::Render();

        g_context->OMSetRenderTargets(1, &g_rtv, nullptr);
        ImGui_ImplDX11_RenderDrawData(ImGui::GetDrawData());
    }
    return g_realPresent(swap, sync, flags);
}

}  // namespace

namespace Overlay {

void Init() {
    std::thread([] {
        void* present = nullptr;
        if (!FindPresentAddress(&present)) {
            Log::Info(L"覆盖层：创建临时 D3D 设备失败，未安装 Present 挂钩");
            return;
        }
        if (MH_CreateHook(present, reinterpret_cast<LPVOID>(&HookPresent),
                          reinterpret_cast<LPVOID*>(&g_realPresent)) != MH_OK) {
            Log::Info(L"覆盖层：挂钩 Present 失败");
            return;
        }
        MH_EnableHook(present);
        Log::Info(L"覆盖层：Present 挂钩安装完成");
    }).detach();
}

bool IsVisible() { return g_visible.load(); }
void SetVisible(bool visible) { g_visible = visible; }
void Toggle() { g_visible = !g_visible.load(); }

}  // namespace Overlay
