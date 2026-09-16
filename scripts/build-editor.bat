@echo off
REM Astral Ascent Mod Editor build wrapper (ASCII only, no vcvars64).
REM vcvars64.bat shells out to reg.exe, which may be blocked by security policy.
REM We therefore set the MSVC / Windows SDK include+lib+bin paths explicitly.

setlocal

set "VCROOT=C:\Program Files\Microsoft Visual Studio\2022\Community\VC\Tools\MSVC\14.44.35207"
set "SDKROOT=C:\Program Files (x86)\Windows Kits\10"
set "SDKVER=10.0.26100.0"

set "PATH=%VCROOT%\bin\HostX64\x64;%SDKROOT%\bin\%SDKVER%\x64;%PATH%"

set "INCLUDE=%VCROOT%\include;%SDKROOT%\Include\%SDKVER%\ucrt;%SDKROOT%\Include\%SDKVER%\um;%SDKROOT%\Include\%SDKVER%\shared;%SDKROOT%\Include\%SDKVER%\winrt;%SDKROOT%\Include\%SDKVER%\cppwinrt"

set "LIB=%VCROOT%\lib\x64;%SDKROOT%\Lib\%SDKVER%\ucrt\x64;%SDKROOT%\Lib\%SDKVER%\um\x64"

set "CARGO=C:\Users\temp\.cargo\bin\cargo.exe"
set "PROJDIR=E:\project\Astral.Ascent.Build.25134351\src\AstralAscentModEditor\src-tauri"
set "GAMEDIR=E:\project\Astral.Ascent.Build.25134351"

cd /d "%PROJDIR%"

if /i "%~1"=="check" (
    echo [build-editor] cargo check --release
    "%CARGO%" check --release
    goto :eof
)

if /i "%~1"=="test" (
    echo [build-editor] cargo test --release
    "%CARGO%" test --release
    goto :eof
)

echo [build-editor] cargo build --release
"%CARGO%" build --release
if errorlevel 1 (
    echo [build-editor] build FAILED
    exit /b 1
)

copy /y "%PROJDIR%\target\release\astral-ascent-mod-editor.exe" "%GAMEDIR%\AstralAscentModEditor.exe" >nul
echo [build-editor] copied to %GAMEDIR%\AstralAscentModEditor.exe
