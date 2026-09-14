using Reloaded.Hooks.ReloadedII.Interfaces;
using Reloaded.Mod.Interfaces;
using AstralAscentQoL.Configuration;
using AstralAscentQoL.Features;
using AstralAscentQoL.Template;

namespace AstralAscentQoL;

/// <summary>
/// Astral Ascent 功能增强 Mod 入口。各功能以 <see cref="IModFeature"/> 模块形式挂载。
/// </summary>
public class Mod : ModBase // <= Do not Remove.
{
    private readonly IModLoader _modLoader;
    private readonly IReloadedHooks? _hooks;
    private readonly ILogger _logger;
    private readonly IMod _owner;
    private Config _configuration;
    private readonly IModConfig _modConfig;

    private readonly List<IModFeature> _features = new();

    public Mod(ModContext context)
    {
        _modLoader = context.ModLoader;
        _hooks = context.Hooks;
        _logger = context.Logger;
        _owner = context.Owner;
        _configuration = context.Configuration;
        _modConfig = context.ModConfig;

        // For more information about this template, please see
        // https://reloaded-project.github.io/Reloaded-II/ModTemplate/

        if (_hooks is null)
        {
            _logger.WriteLine($"[{_modConfig.ModId}] 缺少 reloaded.sharedlib.hooks 依赖，逻辑功能不可用");
            return;
        }

        // 在这里注册功能模块。
        _features.Add(new FileOverrideFeature(_logger, _configuration, _hooks));

        foreach (var feature in _features)
        {
            try
            {
                feature.Start();
            }
            catch (Exception ex)
            {
                _logger.WriteLine($"[{_modConfig.ModId}] 功能 [{feature.Name}] 启动失败: {ex}");
            }
        }

        _logger.WriteLine($"[{_modConfig.ModId}] 已加载，功能数: {_features.Count}");
    }

    #region Standard Overrides
    public override void ConfigurationUpdated(Config configuration)
    {
        _configuration = configuration;
        foreach (var feature in _features)
        {
            try
            {
                feature.ApplyConfig();
            }
            catch (Exception ex)
            {
                _logger.WriteLine($"[{_modConfig.ModId}] 功能 [{feature.Name}] 应用配置失败: {ex}");
            }
        }
        _logger.WriteLine($"[{_modConfig.ModId}] 配置已更新");
    }
    #endregion

    #region For Exports, Serialization etc.
#pragma warning disable CS8618 // Non-nullable field must contain a non-null value when exiting constructor. Consider declaring as nullable.
    public Mod() { }
#pragma warning restore CS8618
    #endregion
}
