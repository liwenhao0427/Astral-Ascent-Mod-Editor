@echo off
setlocal

rem Build Astral Ascent Mod Loader (version.dll proxy).
rem Usage: scripts\build-AstralAscentModLoader.bat
rem Override MinHook path with env var MINHOOK_DIR.

set "ROOT=%~dp0.."
set "SRC=%ROOT%\src\AstralAscentModLoader"
set "OUT=%ROOT%\build\AstralAscentModLoader"
if "%MINHOOK_DIR%"=="" set "MINHOOK_DIR=E:\project\.tools\MinHook"

set "VCVARS=C:\Program Files\Microsoft Visual Studio\2022\Community\VC\Auxiliary\Build\vcvars64.bat"
if not exist "%VCVARS%" goto :novc
if not exist "%MINHOOK_DIR%\lib\libMinHook.x64.lib" goto :nominhook

if not exist "%OUT%" mkdir "%OUT%"

call "%VCVARS%" >nul 2>&1
if errorlevel 1 goto :novc

pushd "%OUT%"
cl /nologo /std:c++17 /utf-8 /EHsc /LD /O2 /MT /DUNICODE /D_UNICODE /bigobj ^
   /DIMGUI_IMPL_WIN32_DISABLE_GAMEPAD ^
   /I"%MINHOOK_DIR%\include" /I"%ROOT%\third_party\imgui" /I"%ROOT%\third_party\imgui\backends" ^
   "%SRC%\src\dllmain.cpp" ^
   "%SRC%\src\logger.cpp" ^
   "%SRC%\src\loader_config.cpp" ^
   "%SRC%\src\file_redirect.cpp" ^
   "%SRC%\src\version_proxy.cpp" ^
   "%SRC%\src\scan\scanner.cpp" ^
   "%SRC%\src\overlay\overlay.cpp" ^
   "%SRC%\src\overlay\panel.cpp" ^
   "%SRC%\src\overlay\panel_theme.cpp" ^
   "%SRC%\src\overlay\panel_widgets.cpp" ^
   "%SRC%\src\overlay\panel_pages.cpp" ^
   "%SRC%\src\overlay\panel_values.cpp" ^
   "%SRC%\src\overlay\mods_tool.cpp" ^
   "%ROOT%\third_party\imgui\imgui.cpp" ^
   "%ROOT%\third_party\imgui\imgui_draw.cpp" ^
   "%ROOT%\third_party\imgui\imgui_tables.cpp" ^
   "%ROOT%\third_party\imgui\imgui_widgets.cpp" ^
   "%ROOT%\third_party\imgui\backends\imgui_impl_dx11.cpp" ^
   "%ROOT%\third_party\imgui\backends\imgui_impl_win32.cpp" ^
   /Fe:version.dll ^
   /link /DEF:"%SRC%\exports.def" /LIBPATH:"%MINHOOK_DIR%\lib" libMinHook.x64.lib d3d11.lib dxgi.lib
set "RC=%errorlevel%"
popd

if not "%RC%"=="0" goto :buildfail
echo [OK] %OUT%\version.dll
exit /b 0

:novc
echo [ERROR] vcvars64.bat not found or failed: %VCVARS%
exit /b 1

:nominhook
echo [ERROR] MinHook not found: %MINHOOK_DIR%\lib\libMinHook.x64.lib
exit /b 1

:buildfail
echo [ERROR] build failed, code %RC%
exit /b %RC%
