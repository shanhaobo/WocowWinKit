using CommunityToolkit.Mvvm.ComponentModel;

namespace WocowWinDevSettings.Models;

public sealed class AiCliItemConfig
{
    public string Id { get; set; } = string.Empty;
    public string Name { get; set; } = string.Empty;
    public string Vendor { get; set; } = string.Empty;
    public string Description { get; set; } = string.Empty;
    public string PowerShellInstallCommand { get; set; } = string.Empty;
    public string AlternativeCommand { get; set; } = string.Empty;
    public string AlternativeLabel { get; set; } = string.Empty;
    public string DetectCommand { get; set; } = string.Empty;
    public string VersionArgs { get; set; } = "--version";
    public string DocsUrl { get; set; } = string.Empty;
    public bool IsSelected { get; set; } = true;
}

public partial class AiCliItemViewModel : ObservableObject
{
    public AiCliItemConfig Config { get; }

    public AiCliItemViewModel(AiCliItemConfig config)
    {
        Config = config;
        _isSelected = config.IsSelected;
        _installCommand = config.PowerShellInstallCommand;
    }

    public string Id => Config.Id;
    public string Name => Config.Name;
    public string Vendor => Config.Vendor;
    public string Description => Config.Description;
    public string DetectCommand => Config.DetectCommand;
    public string AlternativeCommand => Config.AlternativeCommand;
    public string AlternativeLabel => string.IsNullOrWhiteSpace(Config.AlternativeLabel) ? "备选命令" : Config.AlternativeLabel;
    public bool HasAlternativeCommand => !string.IsNullOrWhiteSpace(Config.AlternativeCommand);
    public string DocsUrl => Config.DocsUrl;
    public string VerifyHint => string.IsNullOrWhiteSpace(Config.DetectCommand)
        ? string.Empty
        : $"验证命令: {Config.DetectCommand} {Config.VersionArgs}  |  启动命令: {Config.DetectCommand}";

    [ObservableProperty]
    private bool _isSelected;

    partial void OnIsSelectedChanged(bool value)
    {
        Config.IsSelected = value;
    }

    [ObservableProperty]
    private string _installCommand;

    partial void OnInstallCommandChanged(string value)
    {
        Config.PowerShellInstallCommand = value;
    }

    [ObservableProperty]
    private InstallStatus _status = InstallStatus.Unknown;

    [ObservableProperty]
    private string _installedVersion = "-";

    [ObservableProperty]
    private string _statusMessage = "未检测";
}
