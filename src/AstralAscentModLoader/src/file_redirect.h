#pragma once

#include <string>

// 文件覆盖（ModImport 思路）：
// 扫描 <游戏目录>\mods\overrides\ 下的所有文件，按“文件名”建立索引；
// 当游戏以只读方式打开同名文件时，重定向到覆盖文件。原始文件零改动。
namespace FileRedirect {
    void Init(const std::wstring& gameDir);
    void SetEnabled(bool enabled);
    bool IsEnabled();
}
