using System.ComponentModel;
using AstralAscentQoL.Template.Configuration;
using Reloaded.Mod.Interfaces.Structs;

namespace AstralAscentQoL.Configuration;

public class Config : Configurable<Config>
{
    [DisplayName("启用数据文件覆盖")]
    [Description("把 mods\\overrides 下的同名文件，覆盖游戏的只读数据文件读取（本地化/按键/部分数据）。")]
    [DefaultValue(true)]
    public bool EnableFileOverride { get; set; } = true;

    [DisplayName("记录文件覆盖日志")]
    [Description("每次发生覆盖时写入日志，排查用。")]
    [DefaultValue(false)]
    public bool LogFileRedirects { get; set; } = false;
}

/// <summary>
/// Allows you to override certain aspects of the configuration creation process (e.g. create multiple configurations).
/// Override elements in <see cref="ConfiguratorMixinBase"/> for finer control.
/// </summary>
public class ConfiguratorMixin : ConfiguratorMixinBase
{
}
