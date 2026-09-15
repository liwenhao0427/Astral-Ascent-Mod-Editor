#pragma once

#include <string>

// 加载器配置：mods/loader.ini（简单的 key=value，UTF-8）。
// 面板改完写回文件，游戏下次启动时由 DllMain 读取生效。
namespace LoaderConfig {

bool GetBool(const std::wstring& gameDir, const std::string& key, bool defaultValue);
bool SetBool(const std::wstring& gameDir, const std::string& key, bool value);

std::string GetString(const std::wstring& gameDir, const std::string& key);
bool SetString(const std::wstring& gameDir, const std::string& key, const std::string& value);

}  // namespace LoaderConfig
