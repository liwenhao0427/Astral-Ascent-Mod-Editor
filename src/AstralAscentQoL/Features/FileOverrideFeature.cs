using System.Runtime.InteropServices;
using AstralAscentQoL.Configuration;
using Reloaded.Hooks.Definitions;
using IReloadedHooks = Reloaded.Hooks.ReloadedII.Interfaces.IReloadedHooks;
using Reloaded.Mod.Interfaces;

namespace AstralAscentQoL.Features;

/// <summary>
/// 数据文件覆盖功能（ModImport 思路）。
/// 内联挂钩 kernel32!CreateFileW，把对 mods\overrides\ 下同名文件的只读打开重定向到覆盖文件。
/// 原始游戏文件零改动。
/// </summary>
public sealed class FileOverrideFeature : IModFeature
{
    private const uint GenericWrite = 0x40000000;
    private const uint OpenExisting = 3;
    private const uint OpenAlways = 4;

    private readonly ILogger _logger;
    private readonly Config _config;
    private readonly IReloadedHooks _hooks;
    private readonly string _overridesDir;

    private IHook<CreateFileWDelegate>? _hook;
    private Dictionary<string, string> _overrides = new(StringComparer.OrdinalIgnoreCase);

    private delegate IntPtr CreateFileWDelegate(
        IntPtr lpFileName, uint dwDesiredAccess, uint dwShareMode,
        IntPtr lpSecurityAttributes, uint dwCreationDisposition,
        uint dwFlagsAndAttributes, IntPtr hTemplateFile);

    [DllImport("kernel32.dll", CharSet = CharSet.Ansi, SetLastError = true)]
    private static extern IntPtr GetModuleHandle(string lpModuleName);

    [DllImport("kernel32.dll", CharSet = CharSet.Ansi, SetLastError = true)]
    private static extern IntPtr GetProcAddress(IntPtr hModule, string lpProcName);

    public string Name => "数据文件覆盖";

    public FileOverrideFeature(ILogger logger, Config config, IReloadedHooks hooks)
    {
        _logger = logger;
        _config = config;
        _hooks = hooks;

        var gameDir = Path.GetDirectoryName(Environment.ProcessPath) ?? AppContext.BaseDirectory;
        _overridesDir = Path.Combine(gameDir, "mods", "overrides");
    }

    public void Start()
    {
        RebuildIndex();

        var module = GetModuleHandle("kernel32.dll");
        var address = module == IntPtr.Zero ? IntPtr.Zero : GetProcAddress(module, "CreateFileW");
        if (address == IntPtr.Zero)
        {
            _logger.WriteLine($"[{Name}] 找不到 kernel32!CreateFileW，功能未启用");
            return;
        }

        _hook = _hooks.CreateHook<CreateFileWDelegate>(CreateFileWHook, address);
        _hook.Activate();
        _logger.WriteLine($"[{Name}] 已挂钩 CreateFileW，覆盖目录: {_overridesDir}，条目数: {_overrides.Count}");
    }

    public void ApplyConfig()
    {
        RebuildIndex();
    }

    public void Stop()
    {
        _hook?.Disable();
    }

    private void RebuildIndex()
    {
        var map = new Dictionary<string, string>(StringComparer.OrdinalIgnoreCase);
        try
        {
            if (Directory.Exists(_overridesDir))
            {
                foreach (var file in Directory.EnumerateFiles(_overridesDir, "*", SearchOption.AllDirectories))
                    map[Path.GetFileName(file)] = file;
            }
        }
        catch (Exception ex)
        {
            _logger.WriteLine($"[{Name}] 扫描覆盖目录失败: {ex.Message}");
        }
        _overrides = map;
    }

    private IntPtr CreateFileWHook(
        IntPtr lpFileName, uint dwDesiredAccess, uint dwShareMode,
        IntPtr lpSecurityAttributes, uint dwCreationDisposition,
        uint dwFlagsAndAttributes, IntPtr hTemplateFile)
    {
        var original = _hook!.OriginalFunction;

        if (_config.EnableFileOverride && lpFileName != IntPtr.Zero && (dwDesiredAccess & GenericWrite) == 0
            && (dwCreationDisposition == OpenExisting || dwCreationDisposition == OpenAlways))
        {
            var name = Marshal.PtrToStringUni(lpFileName);
            if (!string.IsNullOrEmpty(name))
            {
                var baseName = Path.GetFileName(name);
                if (_overrides.TryGetValue(baseName, out var overridePath))
                {
                    if (_config.LogFileRedirects)
                        _logger.WriteLine($"[{Name}] {name} -> {overridePath}");

                    var buffer = Marshal.StringToHGlobalUni(overridePath);
                    try
                    {
                        return original(buffer, dwDesiredAccess, dwShareMode, lpSecurityAttributes,
                                        dwCreationDisposition, dwFlagsAndAttributes, hTemplateFile);
                    }
                    finally
                    {
                        Marshal.FreeHGlobal(buffer);
                    }
                }
            }
        }

        return original(lpFileName, dwDesiredAccess, dwShareMode, lpSecurityAttributes,
                        dwCreationDisposition, dwFlagsAndAttributes, hTemplateFile);
    }
}
