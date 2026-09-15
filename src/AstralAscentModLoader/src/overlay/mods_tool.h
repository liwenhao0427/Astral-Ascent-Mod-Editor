#pragma once

#include <array>
#include <string>
#include <utility>
#include <vector>

// 数据补丁工具：面板「数值调整」页用它读原始数值、写 mods/patches，并触发现有
// scripts/apply-mods.py 重新生成 mods/overrides。
//
// 注意：游戏的数值表只在启动时从磁盘读取一次，因此任何改动都需要重开游戏才生效；
// 面板只负责改值并使覆盖文件保持最新。
namespace ModsTool {

// c2dictionary 原始文件（紧凑 JSON）里读取某个键的数值。
bool ReadDictionaryNumber(const std::wstring& gameDir, const std::wstring& fileName,
                          const std::string& key, double& out);

// c2array 原始文件里读取 data[row][col][0] 的数值。
bool ReadArrayCellNumber(const std::wstring& gameDir, const std::wstring& fileName, int row,
                         int col, double& out);

// 实际生效值：先看 mods/patches 里有没有覆盖，没有才回退到游戏原始文件。
bool ReadEffectiveDictionaryNumber(const std::wstring& gameDir, const std::wstring& fileName,
                                   const std::string& key, double& out);
bool ReadEffectiveArrayCellNumber(const std::wstring& gameDir, const std::wstring& fileName,
                                  int row, int col, double& out);

// 写 c2dictionary 补丁：键值覆盖（数值写成紧凑 JSON）。
bool WriteDictionaryPatch(const std::wstring& gameDir, const std::wstring& fileName,
                          const std::vector<std::pair<std::string, std::string>>& values,
                          const std::string& comment);

// 写 c2array 补丁：单元格 [行, 列, 值]。
bool WriteArrayPatch(const std::wstring& gameDir, const std::wstring& fileName,
                     const std::vector<std::array<double, 3>>& cells, const std::string& comment);

// 调用系统 python 执行 scripts\apply-mods.py。
bool RunApplyScript(const std::wstring& gameDir, std::string& output, std::string& error);

}  // namespace ModsTool
