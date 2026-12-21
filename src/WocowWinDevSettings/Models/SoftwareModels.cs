using CommunityToolkit.Mvvm.ComponentModel;

namespace WocowWinDevSettings.Models;

public enum InstallStatus
{
    Unknown,
    Installed,
    UpgradeNeeded,
    NotInstalled,
    Installing,
    Failed
}

public partial class SoftwareItemViewModel : ObservableObject
{
    public SoftwareItemConfig Config { get; }

    public SoftwareItemViewModel(SoftwareItemConfig config)
    {
        Config = config;
        _isSelected = config.IsSelected;
    }

    public string Id => Config.Id;
    public string Name => Config.Name;
    public string Category => Config.Category;
    public string Description => Config.Description;
    public string SourceDisplay => Config.Source switch
    {
        SoftwareInstallSource.PowerShell7Msi => "GitHub 最新稳定版 MSI / Winget",
        SoftwareInstallSource.Winget => $"winget: {Config.WingetId}",
        SoftwareInstallSource.CustomUrl => $"URL: {Config.CustomDownloadUrl}",
        _ => Config.Source.ToString()
    };

    [ObservableProperty]
    private bool _isSelected;

    partial void OnIsSelectedChanged(bool value)
    {
        Config.IsSelected = value;
    }

    [ObservableProperty]
    private InstallStatus _status = InstallStatus.Unknown;

    [ObservableProperty]
    private string _installedVersion = "-";

    [ObservableProperty]
    private string _statusMessage = "未检测";
}
