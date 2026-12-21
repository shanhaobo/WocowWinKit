using System.Text.Json.Serialization;

namespace WocowWinDevSettings.Models;

public sealed class AppConfig
{
    public int SchemaVersion { get; set; } = 2;
    public FolderSettingsConfig Folders { get; set; } = new();
    public TerminalSettingsConfig Terminal { get; set; } = new();
    public NetworkSettingsConfig Network { get; set; } = new();
    public List<SoftwareItemConfig> SoftwareCatalog { get; set; } = [];
    public List<AiCliItemConfig> AiCliTools { get; set; } = [];
}

public sealed class FolderSettingsConfig
{
    public string TargetParentDirectory { get; set; } = @"D:\__Sys_ShellFolders__";
    public bool CleanupOldFilesAfterMigration { get; set; } = false;
    public bool SkipOneDriveManaged { get; set; } = true;
}

public sealed class TerminalSettingsConfig
{
    public string RepoUrl { get; set; } = "https://cnb.cool/shanhaobo/wocowterm-settings.git";
    public string LocalRepoPath { get; set; } = "wocowterm-settings";
    public string PromptPreset { get; set; } = "rainbow"; // rainbow | starship | catppuccin
    public bool SetPowerShell7AsWtDefault { get; set; } = true;
    public string NerdFontReleaseTag { get; set; } = "latest";
    public string NerdFontZipName { get; set; } = "JetBrainsMono.zip";
    public string NerdFontFamilyCheck { get; set; } = "JetBrainsMono";
}

public sealed class NetworkSettingsConfig
{
    public bool EnableProxy { get; set; } = false;
    public string ProxyUrl { get; set; } = "http://127.0.0.1:7890";
    public string GitHubMirrorPrefix { get; set; } = string.Empty;
}

public enum SoftwareInstallSource
{
    PowerShell7Msi,
    Winget,
    CustomUrl
}

public sealed class SoftwareItemConfig
{
    public string Id { get; set; } = Guid.NewGuid().ToString("N")[..8];
    public string Name { get; set; } = string.Empty;
    public string Category { get; set; } = "常用工具";
    public string Description { get; set; } = string.Empty;
    [JsonConverter(typeof(JsonStringEnumConverter))]
    public SoftwareInstallSource Source { get; set; } = SoftwareInstallSource.Winget;
    public string WingetId { get; set; } = string.Empty;
    public string CustomDownloadUrl { get; set; } = string.Empty;
    public string SilentArgs { get; set; } = "/S";
    public string DetectCommand { get; set; } = string.Empty;
    public bool IsCoreDependency { get; set; } = false;
    public bool IsTerminalDependency { get; set; } = false;
    public bool IsSelected { get; set; } = true;
}
