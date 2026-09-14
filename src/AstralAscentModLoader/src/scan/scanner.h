#pragma once

#include <cstdint>
#include <string>
#include <vector>

// 轻量内存扫描器（面板"扫描"页使用）：支持 Int32 / Float 的首次扫描与逐次过滤。
// 扫描在后台线程执行，避免阻塞渲染线程。
namespace Scanner {

enum class ValueType { Int32, Float };
enum class Filter { Unchanged, Changed, Increased, Decreased, Exact };

struct Entry {
    uintptr_t address = 0;
    double previous = 0;
};

bool IsBusy();
size_t Count();
// 结果代数：每次扫描/过滤完成自增，面板据此刷新缓存。
uint64_t Generation();
std::vector<Entry> Snapshot();

bool FirstScan(ValueType type, const std::string& text, std::string& error);
bool NextScan(ValueType type, Filter filter, const std::string& text, std::string& error);
void Clear();

bool ReadValue(ValueType type, uintptr_t address, double& out);
void WriteValue(ValueType type, uintptr_t address, double value);
std::string FormatValue(ValueType type, double value);

}  // namespace Scanner
