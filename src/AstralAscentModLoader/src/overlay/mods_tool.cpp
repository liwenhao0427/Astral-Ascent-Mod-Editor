#include "mods_tool.h"

#include <windows.h>

#include <cstdio>
#include <cstdlib>
#include <string>

namespace ModsTool {
namespace {

bool ReadAllText(const std::wstring& path, std::string& out) {
    FILE* file = nullptr;
    if (_wfopen_s(&file, path.c_str(), L"rb") != 0 || !file) return false;
    std::string text;
    char buffer[8192];
    size_t read = 0;
    while ((read = fread(buffer, 1, sizeof(buffer), file)) > 0) text.append(buffer, read);
    fclose(file);

    // 去掉 UTF-8 BOM
    if (text.size() >= 3 && static_cast<unsigned char>(text[0]) == 0xEF &&
        static_cast<unsigned char>(text[1]) == 0xBB &&
        static_cast<unsigned char>(text[2]) == 0xBF) {
        text.erase(0, 3);
    }
    out = std::move(text);
    return true;
}

bool WriteAllText(const std::wstring& path, const std::string& text) {
    FILE* file = nullptr;
    if (_wfopen_s(&file, path.c_str(), L"wb") != 0 || !file) return false;
    const size_t written = fwrite(text.data(), 1, text.size(), file);
    fclose(file);
    return written == text.size();
}

void SkipWhitespace(const std::string& text, size_t& pos) {
    while (pos < text.size() && (text[pos] == ' ' || text[pos] == '\t' || text[pos] == '\r' ||
                                 text[pos] == '\n'))
        ++pos;
}

// 从 pos 处解析一个 JSON 值并跳过（用于在结构里推进）。
bool SkipValue(const std::string& text, size_t& pos) {
    SkipWhitespace(text, pos);
    if (pos >= text.size()) return false;
    const char c = text[pos];
    if (c == '"') {
        ++pos;
        while (pos < text.size()) {
            if (text[pos] == '\\') {
                pos += 2;
                continue;
            }
            if (text[pos] == '"') {
                ++pos;
                return true;
            }
            ++pos;
        }
        return false;
    }
    if (c == '{' || c == '[') {
        const char close = c == '{' ? '}' : ']';
        int depth = 0;
        while (pos < text.size()) {
            const char ch = text[pos];
            if (ch == '"') {
                ++pos;
                while (pos < text.size() && text[pos] != '"') {
                    if (text[pos] == '\\') ++pos;
                    ++pos;
                }
            } else if (ch == c) {
                ++depth;
            } else if (ch == close) {
                --depth;
                if (depth == 0) {
                    ++pos;
                    return true;
                }
            }
            ++pos;
        }
        return false;
    }
    // 数字 / true / false / null：读到分隔符为止
    while (pos < text.size() && text[pos] != ',' && text[pos] != '}' && text[pos] != ']')
        ++pos;
    return true;
}

bool ParseNumberToken(const std::string& text, size_t& pos, double& out) {
    SkipWhitespace(text, pos);
    const size_t start = pos;
    char* end = nullptr;
    out = std::strtod(text.c_str() + pos, &end);
    if (end == text.c_str() + pos) return false;
    pos = static_cast<size_t>(end - text.c_str());
    return pos > start;
}

// 在紧凑 JSON 文本里找到 "key" 之后的值（数值）。
bool FindKeyNumber(const std::string& text, const std::string& key, double& out) {
    const std::string needle = "\"" + key + "\"";
    size_t pos = 0;
    while ((pos = text.find(needle, pos)) != std::string::npos) {
        size_t cursor = pos + needle.size();
        SkipWhitespace(text, cursor);
        if (cursor < text.size() && text[cursor] == ':') {
            ++cursor;
            double value = 0;
            if (ParseNumberToken(text, cursor, value)) {
                out = value;
                return true;
            }
        }
        pos += needle.size();
    }
    return false;
}

// 定位 c2array 的 "data" 数组起点（返回 '[' 的位置）。
bool FindDataArray(const std::string& text, size_t& openBracket) {
    const std::string needle = "\"data\"";
    size_t pos = text.find(needle);
    if (pos == std::string::npos) return false;
    pos += needle.size();
    SkipWhitespace(text, pos);
    if (pos >= text.size() || text[pos] != ':') return false;
    ++pos;
    SkipWhitespace(text, pos);
    if (pos >= text.size() || text[pos] != '[') return false;
    openBracket = pos;
    return true;
}

std::string FormatNumber(double value) {
    char buffer[64];
    if (value == static_cast<long long>(value))
        std::snprintf(buffer, sizeof(buffer), "%lld", static_cast<long long>(value));
    else
        std::snprintf(buffer, sizeof(buffer), "%.10g", value);
    return buffer;
}

std::wstring PatchPath(const std::wstring& gameDir, const std::wstring& fileName) {
    return gameDir + L"mods\\patches\\" + fileName;
}

// 从补丁文件的 "cells": [[row, col, value], ...] 里取指定单元格。
bool ReadPatchCell(const std::string& text, int row, int col, double& out) {
    const std::string needle = "\"cells\"";
    size_t pos = text.find(needle);
    if (pos == std::string::npos) return false;
    pos += needle.size();
    SkipWhitespace(text, pos);
    if (pos >= text.size() || text[pos] != ':') return false;
    ++pos;
    SkipWhitespace(text, pos);
    if (pos >= text.size() || text[pos] != '[') return false;
    ++pos;

    for (;;) {
        SkipWhitespace(text, pos);
        if (pos >= text.size() || text[pos] == ']') return false;
        if (text[pos] != '[') return false;
        ++pos;

        double cellRow = 0;
        double cellCol = 0;
        double cellValue = 0;
        if (!ParseNumberToken(text, pos, cellRow)) return false;
        SkipWhitespace(text, pos);
        if (pos < text.size() && text[pos] == ',') ++pos;
        if (!ParseNumberToken(text, pos, cellCol)) return false;
        SkipWhitespace(text, pos);
        if (pos < text.size() && text[pos] == ',') ++pos;
        if (!ParseNumberToken(text, pos, cellValue)) return false;
        SkipWhitespace(text, pos);
        if (pos < text.size() && text[pos] == ']') ++pos;

        if (static_cast<int>(cellRow) == row && static_cast<int>(cellCol) == col) {
            out = cellValue;
            return true;
        }
        SkipWhitespace(text, pos);
        if (pos < text.size() && text[pos] == ',') {
            ++pos;
            continue;
        }
        return false;
    }
}

}  // namespace

bool ReadDictionaryNumber(const std::wstring& gameDir, const std::wstring& fileName,
                          const std::string& key, double& out) {
    std::string text;
    if (!ReadAllText(gameDir + fileName, text)) return false;
    return FindKeyNumber(text, key, out);
}

bool ReadArrayCellNumber(const std::wstring& gameDir, const std::wstring& fileName, int row,
                         int col, double& out) {
    std::string text;
    if (!ReadAllText(gameDir + fileName, text)) return false;

    size_t pos = 0;
    if (!FindDataArray(text, pos)) return false;
    ++pos;  // 跳过 data 的 '['

    // 逐层推进到目标行。
    for (int r = 0; r < row; ++r) {
        if (!SkipValue(text, pos)) return false;
        SkipWhitespace(text, pos);
        if (pos < text.size() && text[pos] == ',') ++pos;
    }
    SkipWhitespace(text, pos);
    if (pos >= text.size() || text[pos] != '[') return false;
    ++pos;  // 行数组的 '['

    for (int c = 0; c < col; ++c) {
        if (!SkipValue(text, pos)) return false;
        SkipWhitespace(text, pos);
        if (pos < text.size() && text[pos] == ',') ++pos;
    }
    SkipWhitespace(text, pos);
    if (pos >= text.size() || text[pos] != '[') return false;
    ++pos;  // 单元格数组的 '['
    return ParseNumberToken(text, pos, out);
}

bool WriteDictionaryPatch(const std::wstring& gameDir, const std::wstring& fileName,
                          const std::vector<std::pair<std::string, std::string>>& values,
                          const std::string& comment) {
    std::string text = "{\n";
    text += "    \"__comment\": \"" + comment + "\"";
    for (const auto& kv : values) {
        text += ",\n    \"" + kv.first + "\": " + kv.second;
    }
    text += "\n}\n";

    const std::wstring path = PatchPath(gameDir, fileName);
    CreateDirectoryW((gameDir + L"mods\\patches").c_str(), nullptr);
    return WriteAllText(path, text);
}

bool WriteArrayPatch(const std::wstring& gameDir, const std::wstring& fileName,
                     const std::vector<std::array<double, 3>>& cells, const std::string& comment) {
    std::string text = "{\n";
    text += "    \"__comment\": \"" + comment + "\",\n";
    text += "    \"cells\": [\n";
    for (size_t i = 0; i < cells.size(); ++i) {
        const auto& cell = cells[i];
        text += "        [" + FormatNumber(cell[0]) + ", " + FormatNumber(cell[1]) + ", " +
                FormatNumber(cell[2]) + "]";
        text += (i + 1 < cells.size()) ? ",\n" : "\n";
    }
    text += "    ]\n}\n";

    const std::wstring path = PatchPath(gameDir, fileName);
    CreateDirectoryW((gameDir + L"mods\\patches").c_str(), nullptr);
    return WriteAllText(path, text);
}

bool ReadEffectiveDictionaryNumber(const std::wstring& gameDir, const std::wstring& fileName,
                                   const std::string& key, double& out) {
    std::string patch;
    if (ReadAllText(PatchPath(gameDir, fileName), patch) && FindKeyNumber(patch, key, out))
        return true;
    return ReadDictionaryNumber(gameDir, fileName, key, out);
}

bool ReadEffectiveArrayCellNumber(const std::wstring& gameDir, const std::wstring& fileName,
                                  int row, int col, double& out) {
    std::string patch;
    if (ReadAllText(PatchPath(gameDir, fileName), patch) && ReadPatchCell(patch, row, col, out))
        return true;
    return ReadArrayCellNumber(gameDir, fileName, row, col, out);
}

bool RunApplyScript(const std::wstring& gameDir, std::string& output, std::string& error) {
    const std::wstring script = gameDir + L"scripts\\apply-mods.py";
    if (GetFileAttributesW(script.c_str()) == INVALID_FILE_ATTRIBUTES) {
        error = "找不到 scripts\\apply-mods.py";
        return false;
    }

    // 通过 cmd 启动，便于把 python 输出重定向到临时文件（CreateProcess 不直接给管道）。
    const std::wstring tempOut = gameDir + L"mods\\.apply_output.txt";
    std::wstring command = L"cmd.exe /c python \"" + script + L"\" > \"" + tempOut + L"\" 2>&1";

    std::vector<wchar_t> buffer(command.begin(), command.end());
    buffer.push_back(L'\0');

    STARTUPINFOW si{};
    si.cb = sizeof(si);
    PROCESS_INFORMATION pi{};
    if (!CreateProcessW(nullptr, buffer.data(), nullptr, nullptr, FALSE, CREATE_NO_WINDOW,
                        nullptr, gameDir.c_str(), &si, &pi)) {
        error = "无法启动 python（请确认已安装并加入 PATH）";
        return false;
    }
    WaitForSingleObject(pi.hProcess, 30000);
    DWORD exitCode = 1;
    GetExitCodeProcess(pi.hProcess, &exitCode);
    CloseHandle(pi.hThread);
    CloseHandle(pi.hProcess);

    std::string text;
    if (ReadAllText(tempOut, text)) output = text;
    DeleteFileW(tempOut.c_str());

    if (exitCode != 0) {
        error = "apply-mods.py 退出码 " + std::to_string(exitCode);
        return false;
    }
    return true;
}

}  // namespace ModsTool
