#pragma once

#include <string>

// 极简日志模块：把日志追加写入游戏目录下的 aa_ModLoader.log（UTF-8）。
namespace Log {
    void Init(const std::wstring& gameDir);
    void Info(const std::wstring& msg);
}
