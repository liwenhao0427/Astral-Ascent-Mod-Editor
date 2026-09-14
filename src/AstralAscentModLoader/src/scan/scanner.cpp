#include "scanner.h"

#include <windows.h>

#include <atomic>
#include <cmath>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <mutex>
#include <thread>

namespace Scanner {
namespace {

std::mutex g_mutex;
std::vector<Entry> g_results;
uint64_t g_generation = 0;
std::atomic<bool> g_busy{false};

constexpr size_t kMaxResults = 50000;
constexpr size_t kChunkSize = 16 * 1024 * 1024;

bool ParseNumber(const std::string& text, ValueType type, double& out) {
    if (text.empty()) return false;
    char* end = nullptr;
    if (type == ValueType::Int32) {
        const long value = std::strtol(text.c_str(), &end, 0);
        if (end == text.c_str()) return false;
        out = static_cast<double>(value);
    } else {
        const float value = std::strtof(text.c_str(), &end);
        if (end == text.c_str()) return false;
        out = static_cast<double>(value);
    }
    return true;
}

bool IsScannable(const MEMORY_BASIC_INFORMATION& mbi) {
    if (mbi.State != MEM_COMMIT) return false;
    if (mbi.Type != MEM_PRIVATE) return false;
    const DWORD p = mbi.Protect;
    if (p & (PAGE_NOACCESS | PAGE_GUARD)) return false;
    return p == PAGE_READWRITE || p == PAGE_WRITECOPY ||
           p == PAGE_EXECUTE_READWRITE || p == PAGE_EXECUTE_WRITECOPY;
}

bool MatchBuf(const uint8_t* p, ValueType type, double target, double& valueOut) {
    if (type == ValueType::Int32) {
        int32_t v;
        std::memcpy(&v, p, 4);
        if (static_cast<double>(v) != target) return false;
        valueOut = static_cast<double>(v);
    } else {
        float v;
        std::memcpy(&v, p, 4);
        if (std::fabs(static_cast<double>(v) - target) > 1e-4) return false;
        valueOut = static_cast<double>(v);
    }
    return true;
}

void DoFirstScan(ValueType type, std::string text) {
    double target = 0;
    std::vector<Entry> found;
    if (ParseNumber(text, type, target)) {
        SYSTEM_INFO si;
        GetSystemInfo(&si);
        uintptr_t addr = reinterpret_cast<uintptr_t>(si.lpMinimumApplicationAddress);
        const uintptr_t maxAddr = reinterpret_cast<uintptr_t>(si.lpMaximumApplicationAddress);
        MEMORY_BASIC_INFORMATION mbi{};
        std::vector<uint8_t> buffer(kChunkSize);

        while (addr < maxAddr && found.size() < kMaxResults) {
            if (VirtualQuery(reinterpret_cast<LPCVOID>(addr), &mbi, sizeof(mbi)) == 0) break;
            const uintptr_t base = reinterpret_cast<uintptr_t>(mbi.BaseAddress);
            const size_t regionSize = mbi.RegionSize;
            if (regionSize == 0) break;

            if (IsScannable(mbi)) {
                size_t done = 0;
                while (done + 4 <= regionSize && found.size() < kMaxResults) {
                    const size_t remaining = regionSize - done;
                    const size_t chunk = kChunkSize < remaining ? kChunkSize : remaining;
                    SIZE_T read = 0;
                    if (!ReadProcessMemory(GetCurrentProcess(),
                                           reinterpret_cast<LPCVOID>(base + done),
                                           buffer.data(), chunk, &read) || read < 4) {
                        break;
                    }
                    for (size_t off = 0; off + 4 <= read && found.size() < kMaxResults; off += 4) {
                        double v = 0;
                        if (MatchBuf(buffer.data() + off, type, target, v))
                            found.push_back({base + done + off, v});
                    }
                    done += read;
                }
            }
            addr = base + regionSize;
        }
    }
    {
        std::lock_guard<std::mutex> lock(g_mutex);
        g_results = std::move(found);
        ++g_generation;
    }
    g_busy = false;
}

void DoNextScan(ValueType type, Filter filter, std::string text) {
    double target = 0;
    const bool hasTarget = ParseNumber(text, type, target);

    std::vector<Entry> current;
    {
        std::lock_guard<std::mutex> lock(g_mutex);
        current = g_results;
    }

    std::vector<Entry> kept;
    kept.reserve(current.size());
    for (const auto& entry : current) {
        double now = 0;
        if (!ReadValue(type, entry.address, now)) continue;
        bool pass = false;
        switch (filter) {
            case Filter::Unchanged: pass = std::fabs(now - entry.previous) <= 1e-4; break;
            case Filter::Changed:   pass = std::fabs(now - entry.previous) > 1e-4; break;
            case Filter::Increased: pass = now > entry.previous; break;
            case Filter::Decreased: pass = now < entry.previous; break;
            case Filter::Exact:     pass = hasTarget &&
                (type == ValueType::Int32 ? static_cast<double>(static_cast<int32_t>(now)) == target
                                          : std::fabs(now - target) <= 1e-4); break;
        }
        if (pass) kept.push_back({entry.address, now});
    }

    {
        std::lock_guard<std::mutex> lock(g_mutex);
        g_results = std::move(kept);
        ++g_generation;
    }
    g_busy = false;
}

void StartWorker(void (*fn)(ValueType, Filter, std::string), ValueType type,
                 Filter filter, const std::string& text) {
    std::thread worker(fn, type, filter, text);
    worker.detach();
}

void FirstWorker(ValueType type, Filter, std::string text) { DoFirstScan(type, text); }
void NextWorker(ValueType type, Filter filter, std::string text) { DoNextScan(type, filter, text); }

}  // namespace

bool IsBusy() { return g_busy.load(); }

size_t Count() {
    std::lock_guard<std::mutex> lock(g_mutex);
    return g_results.size();
}

uint64_t Generation() {
    std::lock_guard<std::mutex> lock(g_mutex);
    return g_generation;
}

std::vector<Entry> Snapshot() {
    std::lock_guard<std::mutex> lock(g_mutex);
    return g_results;
}

bool FirstScan(ValueType type, const std::string& text, std::string& error) {
    if (g_busy.exchange(true)) {
        error = "上一次扫描尚未结束";
        return false;
    }
    StartWorker(&FirstWorker, type, Filter::Exact, text);
    return true;
}

bool NextScan(ValueType type, Filter filter, const std::string& text, std::string& error) {
    if (g_busy.exchange(true)) {
        error = "上一次扫描尚未结束";
        return false;
    }
    StartWorker(&NextWorker, type, filter, text);
    return true;
}

void Clear() {
    std::lock_guard<std::mutex> lock(g_mutex);
    g_results.clear();
    ++g_generation;
}

bool ReadValue(ValueType type, uintptr_t address, double& out) {
    uint8_t buf[4];
    SIZE_T read = 0;
    if (!ReadProcessMemory(GetCurrentProcess(), reinterpret_cast<LPCVOID>(address),
                           buf, 4, &read) || read != 4) {
        return false;
    }
    if (type == ValueType::Int32) {
        int32_t v;
        std::memcpy(&v, buf, 4);
        out = static_cast<double>(v);
    } else {
        float v;
        std::memcpy(&v, buf, 4);
        out = static_cast<double>(v);
    }
    return true;
}

void WriteValue(ValueType type, uintptr_t address, double value) {
    uint8_t buf[4];
    if (type == ValueType::Int32) {
        const int32_t v = static_cast<int32_t>(value);
        std::memcpy(buf, &v, 4);
    } else {
        const float v = static_cast<float>(value);
        std::memcpy(buf, &v, 4);
    }
    SIZE_T written = 0;
    WriteProcessMemory(GetCurrentProcess(), reinterpret_cast<LPVOID>(address), buf, 4, &written);
}

std::string FormatValue(ValueType type, double value) {
    char text[64];
    if (type == ValueType::Int32)
        std::snprintf(text, sizeof(text), "%d", static_cast<int32_t>(value));
    else
        std::snprintf(text, sizeof(text), "%.4g", value);
    return text;
}

}  // namespace Scanner
