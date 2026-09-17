@echo off
REM Astral Ascent Mod Editor build wrapper (ASCII only, no vcvars64).
REM vcvars64.bat shells out to reg.exe, which may be blocked by security policy.
REM We therefore set the MSVC / Windows SDK include+lib+bin paths explicitly.
REM
REM Usage:
REM   scripts\build-editor.bat              build with the current version
REM   scripts\build-editor.bat bump         patch+1, then build
REM   scripts\build-editor.bat bump-minor   minor+1, then build
REM   scripts\build-editor.bat bump-major   major+1, then build
REM   scripts\build-editor.bat check        cargo check --release
REM   scripts\build-editor.bat test         cargo test --release
REM
REM Version sync and artifact publishing live in scripts\editor_version.py so that
REM this .bat and build-editor-retry.sh behave identically. Python also performs
REM the copy step because the artifact name is Chinese; keeping it out of the
REM .bat avoids cmd code-page corruption.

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
set "VERSION_TOOL=%~dp0editor_version.py"

REM --- locate python (python -> py -> known local install) ---
set "PY="
where python >nul 2>nul
if not errorlevel 1 set "PY=python"
if not defined PY (
    where py >nul 2>nul
    if not errorlevel 1 set "PY=py"
)
if not defined PY (
    if exist "C:\Users\temp\AppData\Local\Programs\Python\Python310\python.exe" set "PY=C:\Users\temp\AppData\Local\Programs\Python\Python310\python.exe"
)
if not defined PY (
    echo [build-editor] python not found; cannot sync the version number
    exit /b 1
)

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

REM --- optional version bump (only when explicitly requested) ---
set "BUMP="
if /i "%~1"=="bump" set "BUMP=patch"
if /i "%~1"=="bump-minor" set "BUMP=minor"
if /i "%~1"=="bump-major" set "BUMP=major"

if defined BUMP (
    "%PY%" "%VERSION_TOOL%" bump %BUMP%
    if errorlevel 1 (
        echo [build-editor] version bump FAILED
        exit /b 1
    )
)

for /f "delims=" %%v in ('"%PY%" "%VERSION_TOOL%" show') do set "VERSION=%%v"
if not defined VERSION (
    echo [build-editor] cannot read the version number
    exit /b 1
)
echo [build-editor] target version v%VERSION%

echo [build-editor] cargo build --release
"%CARGO%" build --release
if errorlevel 1 (
    echo [build-editor] build FAILED
    exit /b 1
)

"%PY%" "%VERSION_TOOL%" publish --src "%PROJDIR%\target\release\astral-ascent-mod-editor.exe" --dest "%GAMEDIR%"
if errorlevel 1 (
    echo [build-editor] publish FAILED
    exit /b 1
)
