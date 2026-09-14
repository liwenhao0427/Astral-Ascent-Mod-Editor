namespace AstralAscentQoL.Features;

/// <summary>
/// 一个可独立启停的功能模块。逻辑类功能都应实现该接口，便于统一管理。
/// </summary>
public interface IModFeature
{
    string Name { get; }
    void Start();
    void ApplyConfig();
    void Stop();
}
