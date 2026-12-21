using System.IO;
using System.Text.Json;
using System.Text.RegularExpressions;
using WocowWinDevSettings.Models;

namespace WocowWinDevSettings.Services;

public sealed record PowerShellInfo(
    bool IsInstalled,
    Version? Version,
    string RawVersion,
    string? ExecutablePath);

public sealed partial class PowerShellInstallService
{
    private const string LatestReleaseApiUrl = "https://api.github.com/repos/PowerShell/PowerShell/releases/latest";

    private readonly NetworkClientFactory _networkFactory;
    private readonly ProcessRunner _runner;
    private readonly LogService _log;

    public PowerShellInstallService(
        NetworkClientFactory networkFactory,
        ProcessRunner runner,
        LogService log)
    {
        _networkFactory = networkFactory;
        _runner = runner;
        _log = log;
    }

    [GeneratedRegex(@"(\d+\.\d+\.\d+)", RegexOptions.Compiled)]
    private static partial Regex VersionRegex();

    public static Version? ParseVersion(string? raw)
    {
        if (string.IsNullOrWhiteSpace(raw))
        {
            return null;
        }

        var match = VersionRegex().Match(raw);
        if (match.Success && Version.TryParse(match.Groups[1].Value, out var ver))
        {
            return ver;
        }

        return null;
    }

    public static bool IsUpToDate(Version? installed, Version? latest)
    {
        if (installed == null || latest == null)
        {
            return false;
        }

        return installed >= latest;
    }

    public async Task<PowerShellInfo> DetectInstalledAsync(CancellationToken ct = default)
    {
        ProcessRunner.RefreshProcessPath();
        string? pwshExe = ProcessRunner.FindExecutable("pwsh");
        if (string.IsNullOrWhiteSpace(pwshExe))
        {
            return new PowerShellInfo(false, null, "未安装", null);
        }

        try
        {
            var res = await _runner.RunAsync(pwshExe, "--version", streamToLog: false, ct: ct);
            string raw = string.IsNullOrWhiteSpace(res.StandardOutput) ? res.StandardError : res.StandardOutput;
            var parsed = ParseVersion(raw);
            return new PowerShellInfo(parsed != null, parsed, parsed?.ToString() ?? raw, pwshExe);
        }
        catch (Exception ex)
        {
            _log.Warn("PowerShell7", $"检测 pwsh 版本失败: {ex.Message}");
            return new PowerShellInfo(false, null, "检测失败", pwshExe);
        }
    }

    public async Task<(bool Success, string Message)> EnsurePowerShell7LatestAsync(
        NetworkSettingsConfig network,
        IProgress<string>? progress = null,
        CancellationToken ct = default)
    {
        var current = await DetectInstalledAsync(ct);
        _log.Info("PowerShell7", $"当前本机 PowerShell 7: {current.RawVersion}，正在检查最新稳定版...");
        progress?.Report("正在查询 PowerShell 最新稳定版...");

        bool handledByMsi = false;
        try
        {
            var (alreadyLatest, msiOk, detail) = await TryInstallLatestViaGitHubMsiAsync(current, network, progress, ct);
            if (alreadyLatest)
            {
                _log.Success("PowerShell7", detail);
                VerifyPs51Preserved();
                return (true, detail);
            }
            handledByMsi = msiOk;
        }
        catch (Exception ex)
        {
            _log.Warn("PowerShell7", $"GitHub Releases 最新版安装失败，将尝试 winget 备选: {ex.Message}");
        }

        if (!handledByMsi)
        {
            progress?.Report("正在使用 winget 备选方案安装/更新 PowerShell 7 最新版...");
            await InstallOrUpgradeViaWingetFallbackAsync(network, ct);
        }

        ProcessRunner.RefreshProcessPath();
        var after = await DetectInstalledAsync(ct);
        VerifyPs51Preserved();

        if (after.IsInstalled)
        {
            string okMsg = $"PowerShell 7 已就绪（当前版本 {after.RawVersion}）";
            _log.Success("PowerShell7", okMsg);
            return (true, okMsg);
        }

        string failMsg = "未能检测到已安装的 PowerShell 7，请检查网络或手动安装。";
        _log.Error("PowerShell7", failMsg);
        return (false, failMsg);
    }

    private async Task<(bool AlreadyLatest, bool InstalledOk, string Detail)> TryInstallLatestViaGitHubMsiAsync(
        PowerShellInfo current,
        NetworkSettingsConfig network,
        IProgress<string>? progress,
        CancellationToken ct)
    {
        using var client = _networkFactory.CreateClient(network);
        client.DefaultRequestHeaders.Accept.ParseAdd("application/vnd.github+json");

        string releaseJson = await client.GetStringAsync(LatestReleaseApiUrl, ct);
        using var doc = JsonDocument.Parse(releaseJson);
        var root = doc.RootElement;

        string tagName = root.GetProperty("tag_name").GetString() ?? string.Empty;
        var latestVersion = ParseVersion(tagName);

        if (IsUpToDate(current.Version, latestVersion))
        {
            return (true, true, $"PowerShell {current.Version} 已是最新稳定版 ({tagName})");
        }

        string? msiUrl = null;
        string? msiFileName = null;
        if (root.TryGetProperty("assets", out var assets))
        {
            foreach (var asset in assets.EnumerateArray())
            {
                string name = asset.GetProperty("name").GetString() ?? string.Empty;
                if (name.EndsWith("-win-x64.msi", StringComparison.OrdinalIgnoreCase) &&
                    name.StartsWith("PowerShell-", StringComparison.OrdinalIgnoreCase))
                {
                    msiFileName = name;
                    msiUrl = asset.GetProperty("browser_download_url").GetString();
                    break;
                }
            }
        }

        if (string.IsNullOrWhiteSpace(msiUrl) || string.IsNullOrWhiteSpace(msiFileName))
        {
            throw new InvalidOperationException("未在 GitHub 最新 Release 中找到 win-x64.msi 安装包。");
        }

        string downloadUrl = NetworkClientFactory.RewriteGitHubUrl(msiUrl, network.GitHubMirrorPrefix);
        string tempDir = Path.Combine(Path.GetTempPath(), "WocowWinDevSettings");
        Directory.CreateDirectory(tempDir);
        string localMsi = Path.Combine(tempDir, msiFileName);

        _log.Info("PowerShell7", $"发现最新稳定版 {tagName}，正在下载 {msiFileName} ({downloadUrl})...");
        progress?.Report($"正在下载 {msiFileName}...");

        int lastReportedPct = -1;
        var dlProgress = new Progress<double>(pct =>
        {
            int rounded = (int)Math.Floor(pct / 10.0) * 10;
            if (rounded > lastReportedPct)
            {
                lastReportedPct = rounded;
                progress?.Report($"正在下载 {msiFileName}... {rounded}%");
            }
        });

        await _networkFactory.DownloadFileAsync(client, downloadUrl, localMsi, dlProgress, ct);
        _log.Info("PowerShell7", $"下载完成，正在静默安装 {msiFileName}（如弹出 UAC 请允许）...");
        progress?.Report($"正在安装 {msiFileName}...");

        string args = $"/package \"{localMsi}\" /quiet /norestart ADD_EXPLORER_CONTEXT_MENU_OPENPOWERSHELL=1 ADD_FILE_CONTEXT_MENU_RUNPOWERSHELL=1 REGISTER_MANIFEST=1 ADD_PATH=1";

        int exitCode;
        if (OrchestratorService.IsRunningAsAdministrator())
        {
            var res = await _runner.RunAsync("msiexec.exe", args, logSource: "msiexec", ct: ct);
            exitCode = res.ExitCode;
        }
        else
        {
            exitCode = await _runner.RunElevatedAsync("msiexec.exe", args, ct: ct);
        }

        if (exitCode is 0 or 3010)
        {
            _log.Success("PowerShell7", $"MSI 安装完成 (ExitCode={exitCode})");
            return (false, true, $"已安装最新稳定版 {tagName}");
        }

        _log.Warn("PowerShell7", $"msiexec 返回非零状态码: {exitCode}");
        return (false, false, $"msiexec 退出码 {exitCode}");
    }

    private async Task InstallOrUpgradeViaWingetFallbackAsync(NetworkSettingsConfig network, CancellationToken ct)
    {
        string winget = ProcessRunner.FindExecutable("winget") ?? "winget";
        var extraEnv = SoftwareService.BuildProxyEnvironment(network);

        string installArgs = "install --id Microsoft.PowerShell --exact --source winget --accept-source-agreements --accept-package-agreements --silent --disable-interactivity";
        var res = await _runner.RunAsync(winget, installArgs, logSource: "winget", extraEnv: extraEnv, ct: ct);
        if (res.ExitCode != 0)
        {
            string upgArgs = "upgrade --id Microsoft.PowerShell --exact --source winget --accept-source-agreements --accept-package-agreements --silent --disable-interactivity";
            await _runner.RunAsync(winget, upgArgs, logSource: "winget", extraEnv: extraEnv, ct: ct);
        }
    }

    private void VerifyPs51Preserved()
    {
        if (ProcessRunner.IsPowerShell51InPath())
        {
            _log.Info("PowerShell7", "确认系统内置 PowerShell 5.1 (powershell.exe) 仍在 PATH 中正常保留。");
        }
        else
        {
            _log.Warn("PowerShell7", "警告：未在 PATH 中检测到 Windows PowerShell 5.1 (C:\\Windows\\System32\\WindowsPowerShell\\v1.0)。");
        }
    }
}
