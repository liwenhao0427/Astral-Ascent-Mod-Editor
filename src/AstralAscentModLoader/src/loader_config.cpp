#include "loader_config.h"

#include <windows.h>

#include <cstdio>
#include <map>
#include <vector>

namespace LoaderConfig {
namespace {

std::wstring ConfigPath(const std::wstring& gameDir) {
    CreateDirectoryW((gameDir + L"mods").c_str(), nullptr);
    return gameDir + L"mods\\loader.ini";
}

bool ReadAllText(const std::wstring& path, std::string& out) {
    FILE* file = nullptr;
    if (_wfopen_s(&file, path.c_str(), L"rb") != 0 || !file) return false;
    std::string text;
    char buffer[4096];
    size_t read = 0;
    while ((read = fread(buffer, 1, sizeof(buffer), file)) > 0) text.append(buffer, read);
    fclose(file);
    if (text.size() >= 3 && static_cast<unsigned char>(text[0]) == 0xEF &&
        static_cast<unsigned char>(text[1]) == 0xBB &&
        static_cast<unsigned char>(text[2]) == 0xBF)
        text.erase(0, 3);
    out = std::move(text);
    return true;
}

// 保持键顺序，便于人工阅读。
std::vector<std::pair<std::string, std::string>> ParseIni(const std::string& text) {
    std::vector<std::pair<std::string, std::string>> items;
    size_t pos = 0;
    while (pos < text.size()) {
        size_t end = text.find('\n', pos);
        if (end == std::string::npos) end = text.size();
        std::string line = text.substr(pos, end - pos);
        pos = end + 1;
        while (!line.empty() && (line.back() == '\r' || line.back() == ' ')) line.pop_back();
        if (line.empty() || line[0] == '#' || line[0] == ';') continue;
        const size_t equals = line.find('=');
        if (equals == std::string::npos) continue;
        std::string key = line.substr(0, equals);
        std::string value = line.substr(equals + 1);
        while (!key.empty() && key.back() == ' ') key.pop_back();
        while (!value.empty() && value.front() == ' ') value.erase(0, 1);
        items.emplace_back(key, value);
    }
    return items;
}

bool WriteIni(const std::wstring& path,
              const std::vector<std::pair<std::string, std::string>>& items) {
    std::string text = "# Astral Ascent Mod Loader 配置（由面板维护）\n";
    for (const auto& kv : items) text += kv.first + "=" + kv.second + "\n";

    FILE* file = nullptr;
    if (_wfopen_s(&file, path.c_str(), L"wb") != 0 || !file) return false;
    const size_t written = fwrite(text.data(), 1, text.size(), file);
    fclose(file);
    return written == text.size();
}

bool GetValue(const std::wstring& gameDir, const std::string& key, std::string& out) {
    std::string text;
    if (!ReadAllText(ConfigPath(gameDir), text)) return false;
    for (const auto& kv : ParseIni(text)) {
        if (kv.first == key) {
            out = kv.second;
            return true;
        }
    }
    return false;
}

bool PutValue(const std::wstring& gameDir, const std::string& key, const std::string& value) {
    const std::wstring path = ConfigPath(gameDir);
    std::string text;
    ReadAllText(path, text);
    auto items = ParseIni(text);

    bool replaced = false;
    for (auto& kv : items) {
        if (kv.first == key) {
            kv.second = value;
            replaced = true;
        }
    }
    if (!replaced) items.emplace_back(key, value);
    return WriteIni(path, items);
}

}  // namespace

bool GetBool(const std::wstring& gameDir, const std::string& key, bool defaultValue) {
    std::string value;
    if (!GetValue(gameDir, key, value)) return defaultValue;
    return value == "1" || value == "true" || value == "yes" || value == "on";
}

bool SetBool(const std::wstring& gameDir, const std::string& key, bool value) {
    return PutValue(gameDir, key, value ? "1" : "0");
}

std::string GetString(const std::wstring& gameDir, const std::string& key) {
    std::string value;
    GetValue(gameDir, key, value);
    return value;
}

bool SetString(const std::wstring& gameDir, const std::string& key, const std::string& value) {
    return PutValue(gameDir, key, value);
}

}  // namespace LoaderConfig
