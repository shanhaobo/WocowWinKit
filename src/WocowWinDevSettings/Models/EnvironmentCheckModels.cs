namespace WocowWinDevSettings.Models;

public sealed class EnvironmentHealthReport
{
    public DateTime CheckedAt { get; set; } = DateTime.Now;
    public bool IsAdministrator { get; set; }
    public string PowerShell7Version { get; set; } = "未安装";
    public bool PowerShell7Installed { get; set; }
    public string ExecutionPrivilegeSummary => IsAdministrator ? "管理员权限" : "普通用户（字体/MSI 按需提权）";
    public bool PowerShell51InPath { get; set; }
    public bool WindowsTerminalInstalled { get; set; }
    public bool GitInstalled { get; set; }
    public bool WingetAvailable { get; set; }
    public bool NerdFontInstalledHklm { get; set; }
    public bool RepoCloned { get; set; }
    public string CurrentPromptPreset { get; set; } = "未设置";
    public int FoldersTotal { get; set; }
    public int FoldersAtTarget { get; set; }
    public int FoldersOneDriveCount { get; set; }
    public bool GitHubDnsHijacked { get; set; }
    public string GitHubDnsDetail { get; set; } = "未检测";
}

public enum LogLevel
{
    Info,
    Success,
    Warning,
    Error
}

public sealed record LogEntry(
    DateTime Timestamp,
    LogLevel Level,
    string Source,
    string Message)
{
    public string Formatted => $"[{Timestamp:HH:mm:ss}] [{Level,-7}] [{Source}] {Message}";
}
