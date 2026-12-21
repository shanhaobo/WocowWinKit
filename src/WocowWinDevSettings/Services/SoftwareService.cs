using System.IO;
using WocowWinDevSettings.Models;

namespace WocowWinDevSettings.Services;

public sealed class SoftwareService
{
    // Common Winget HRESULT exit codes
    private const int WingetAlreadyInstalledCode = -1978335189;     // 0x8A15002B
    private const int WingetNoUpgradeAvailable = -1978335212;       // 0x8A150014
    private const int WingetUpdateNotApplicable = -1978335188;      // 0x8A15002C
    private const int WingetAdminContextProhibited = -1978335107;   // 0x8A15007D

    private readonly PowerShellInstallService _pwshService;
    private readonly NetworkClientFactory _networkFactory;
    private readonly ProcessRunner _runner;
    private readonly LogService _log;

    public SoftwareService(
        PowerShellInstallService pwshService,
        NetworkClientFactory networkFactory,
        ProcessRunner runner,
        LogService log)
    {
        _pwshService = pwshService;
        _networkFactory = networkFactory;
        _runner = runner;
        _log = log;
    }

    public static Dictionary<string, string>? BuildProxyEnvironment(NetworkSettingsConfig network)
    {
        if (!network.EnableProxy || string.IsNullOrWhiteSpace(network.ProxyUrl))
        {
            return null;
        }

        string proxy = network.ProxyUrl.Trim();
        return new Dictionary<string, string>(StringComparer.OrdinalIgnoreCase)
        {
            ["HTTP_PROXY"] = proxy,
            ["HTTPS_PROXY"] = proxy,
            ["ALL_PROXY"] = proxy
        };
    }

    public static string FormatWingetError(int exitCode, string? stdout = null, string? stderr = null)
    {
        string hex = $"0x{unchecked((uint)exitCode):X8}";
        string reason = exitCode switch
        {
            -1978335216 => "安装包哈希校验不匹配（下载不完整或上游刚更新）",
            -1978335215 => "网络下载失败或连接超时（可开启代理后重试）",
            -1978335211 => "未找到适用于当前系统的安装包或架构",
            -1978335191 => "安装包执行失败或被安全软件拦截",
            -1978335164 => "winget 软件源连接/索引更新失败",
            -1978335147 or -1978335146 => "安装程序被占用或系统需要重启后继续",
            WingetAdminContextProhibited => "winget 禁止在管理员上下文中安装用户级便携包，请以普通用户身份运行本软件",
            _ => string.Empty
        };

        if (!string.IsNullOrWhiteSpace(reason))
        {
            return $"{reason} ({hex})";
        }

        string? lastLine = (string.IsNullOrWhiteSpace(stderr) ? stdout : stderr)?
            .Split(['\r', '\n'], StringSplitOptions.RemoveEmptyEntries | StringSplitOptions.TrimEntries)
            .LastOrDefault(l => l.Length > 2 && !l.All(c => c is '-' or '\\' or '|' or '/' or '█' or '▒'));

        return string.IsNullOrWhiteSpace(lastLine)
            ? $"winget 退出码 {exitCode} ({hex})"
            : $"{lastLine} ({hex})";
    }

    public async Task DetectAllAsync(
        IEnumerable<SoftwareItemViewModel> items,
        NetworkSettingsConfig network,
        CancellationToken ct = default)
    {
        ProcessRunner.RefreshProcessPath();
        foreach (var item in items)
        {
            ct.ThrowIfCancellationRequested();
            await DetectOneAsync(item, network, ct);
        }
    }

    public async Task DetectOneAsync(
        SoftwareItemViewModel item,
        NetworkSettingsConfig network,
        CancellationToken ct = default)
    {
        if (item.Config.Source == SoftwareInstallSource.PowerShell7Msi)
        {
            var info = await _pwshService.DetectInstalledAsync(ct);
            item.InstalledVersion = info.RawVersion;
            if (!info.IsInstalled)
            {
                item.Status = InstallStatus.NotInstalled;
                item.StatusMessage = "未安装（点击安装最新稳定版）";
            }
            else
            {
                item.Status = InstallStatus.Installed;
                item.StatusMessage = $"已安装 ({info.RawVersion})";
            }
            return;
        }

        if (!string.IsNullOrWhiteSpace(item.Config.DetectCommand))
        {
            string? exe = ProcessRunner.FindExecutable(item.Config.DetectCommand);
            if (!string.IsNullOrWhiteSpace(exe))
            {
                item.Status = InstallStatus.Installed;
                item.InstalledVersion = "已就绪";
                item.StatusMessage = $"已安装 ({Path.GetFileName(exe)})";
                return;
            }
        }

        if (item.Config.Source == SoftwareInstallSource.Winget && !string.IsNullOrWhiteSpace(item.Config.WingetId))
        {
            string? winget = ProcessRunner.FindExecutable("winget");
            if (!string.IsNullOrWhiteSpace(winget))
            {
                try
                {
                    var res = await _runner.RunAsync(
                        winget,
                        $"list --id \"{item.Config.WingetId}\" --exact --accept-source-agreements --disable-interactivity",
                        streamToLog: false,
                        ct: ct);

                    if (res.ExitCode == 0 && res.StandardOutput.Contains(item.Config.WingetId, StringComparison.OrdinalIgnoreCase))
                    {
                        item.Status = InstallStatus.Installed;
                        item.InstalledVersion = "winget 已装";
                        item.StatusMessage = "已通过 winget 检测到";
                        return;
                    }
                }
                catch
                {
                    // Fall through to NotInstalled
                }
            }
        }

        item.Status = InstallStatus.NotInstalled;
        item.InstalledVersion = "-";
        item.StatusMessage = "未安装";
    }

    public async Task<bool> InstallItemAsync(
        SoftwareItemViewModel item,
        NetworkSettingsConfig network,
        IProgress<string>? progress = null,
        CancellationToken ct = default)
    {
        item.Status = InstallStatus.Installing;
        item.StatusMessage = "安装中...";
        progress?.Report($"正在安装 {item.Name}...");

        try
        {
            bool ok;
            string detail;

            switch (item.Config.Source)
            {
                case SoftwareInstallSource.PowerShell7Msi:
                    (ok, detail) = await _pwshService.EnsurePowerShell7LatestAsync(network, progress, ct);
                    break;

                case SoftwareInstallSource.Winget:
                    (ok, detail) = await InstallViaWingetAsync(item.Config, network, ct);
                    break;

                case SoftwareInstallSource.CustomUrl:
                    (ok, detail) = await InstallViaCustomUrlAsync(item.Config, network, progress, ct);
                    break;

                default:
                    ok = false;
                    detail = $"不支持的安装来源: {item.Config.Source}";
                    break;
            }

            ProcessRunner.RefreshProcessPath();
            if (ok)
            {
                await DetectOneAsync(item, network, ct);
                if (item.Status != InstallStatus.Installed)
                {
                    item.Status = InstallStatus.Installed;
                    item.StatusMessage = detail;
                }
                _log.Success("Software", $"{item.Name}: {detail}");
                return true;
            }

            item.Status = InstallStatus.Failed;
            item.StatusMessage = detail;
            _log.Error("Software", $"{item.Name} 安装失败: {detail}");
            return false;
        }
        catch (Exception ex)
        {
            item.Status = InstallStatus.Failed;
            item.StatusMessage = ex.Message;
            _log.Error("Software", $"{item.Name} 安装异常: {ex.Message}");
            return false;
        }
    }

    private async Task<(bool Success, string Detail)> InstallViaWingetAsync(
        SoftwareItemConfig cfg,
        NetworkSettingsConfig network,
        CancellationToken ct)
    {
        if (string.IsNullOrWhiteSpace(cfg.WingetId))
        {
            return (false, "未配置 Winget ID");
        }

        string? winget = ProcessRunner.FindExecutable("winget");
        if (string.IsNullOrWhiteSpace(winget))
        {
            return (false, "未找到 winget.exe，请先安装 Microsoft App Installer");
        }

        var extraEnv = BuildProxyEnvironment(network);
        string baseArgs = $"install --id \"{cfg.WingetId}\" --exact --source winget --accept-source-agreements --accept-package-agreements --silent --disable-interactivity";
        string args = baseArgs;

        // Pass --proxy to winget when HTTP/HTTPS proxy is configured
        bool usedProxyFlag = false;
        if (network.EnableProxy && !string.IsNullOrWhiteSpace(network.ProxyUrl))
        {
            string trimmedProxy = network.ProxyUrl.Trim();
            if (trimmedProxy.StartsWith("http://", StringComparison.OrdinalIgnoreCase) ||
                trimmedProxy.StartsWith("https://", StringComparison.OrdinalIgnoreCase))
            {
                args = $"{baseArgs} --proxy \"{trimmedProxy}\"";
                usedProxyFlag = true;
            }
        }

        _log.Info("Software", $"winget 安装 {cfg.Name} ({cfg.WingetId})...");
        var res = await _runner.RunAsync(winget, args, logSource: $"winget/{cfg.WingetId}", extraEnv: extraEnv, ct: ct);

        // Older winget builds might reject --proxy; retry seamlessly without --proxy
        if (usedProxyFlag && !res.Success &&
            (res.StandardOutput.Contains("--proxy", StringComparison.OrdinalIgnoreCase) ||
             res.StandardError.Contains("--proxy", StringComparison.OrdinalIgnoreCase)))
        {
            _log.Warn("Software", "当前 winget 版本不支持 --proxy 参数，将改用环境变量代理重试...");
            res = await _runner.RunAsync(winget, baseArgs, logSource: $"winget/{cfg.WingetId}", extraEnv: extraEnv, ct: ct);
        }

        if (res.ExitCode == 0 ||
            res.ExitCode == WingetAlreadyInstalledCode ||
            res.ExitCode == WingetNoUpgradeAvailable ||
            res.ExitCode == WingetUpdateNotApplicable ||
            res.StandardOutput.Contains("已安装", StringComparison.OrdinalIgnoreCase) ||
            res.StandardOutput.Contains("already installed", StringComparison.OrdinalIgnoreCase))
        {
            return (true, "安装/校验成功");
        }

        return (false, FormatWingetError(res.ExitCode, res.StandardOutput, res.StandardError));
    }

    private async Task<(bool Success, string Detail)> InstallViaCustomUrlAsync(
        SoftwareItemConfig cfg,
        NetworkSettingsConfig network,
        IProgress<string>? progress,
        CancellationToken ct)
    {
        if (string.IsNullOrWhiteSpace(cfg.CustomDownloadUrl))
        {
            return (false, "未配置下载链接");
        }

        string url = NetworkClientFactory.RewriteGitHubUrl(cfg.CustomDownloadUrl, network.GitHubMirrorPrefix);
        string fileName = Path.GetFileName(new Uri(cfg.CustomDownloadUrl).AbsolutePath);
        if (string.IsNullOrWhiteSpace(fileName))
        {
            fileName = $"{cfg.Id}-installer.exe";
        }

        string tempPath = Path.Combine(Path.GetTempPath(), "WocowWinDevSettings", fileName);
        _log.Info("Software", $"正在下载 {cfg.Name}: {url}");
        progress?.Report($"正在下载 {cfg.Name}...");

        using var client = _networkFactory.CreateClient(network);
        await _networkFactory.DownloadFileAsync(client, url, tempPath, null, ct);

        progress?.Report($"正在安装 {cfg.Name}...");
        int exitCode;
        if (tempPath.EndsWith(".msi", StringComparison.OrdinalIgnoreCase))
        {
            string msiArgs = $"/package \"{tempPath}\" /quiet /norestart {cfg.SilentArgs}".Trim();
            exitCode = OrchestratorService.IsRunningAsAdministrator()
                ? (await _runner.RunAsync("msiexec.exe", msiArgs, logSource: cfg.Name, ct: ct)).ExitCode
                : await _runner.RunElevatedAsync("msiexec.exe", msiArgs, ct: ct);
        }
        else
        {
            var res = await _runner.RunAsync(tempPath, cfg.SilentArgs ?? string.Empty, logSource: cfg.Name, ct: ct);
            exitCode = res.ExitCode;
        }

        return exitCode is 0 or 3010
            ? (true, $"自定义安装完成 (ExitCode={exitCode})")
            : (false, $"安装程序返回错误码 {exitCode}");
    }

    public async Task<(int Succeeded, int Failed)> InstallSelectedAsync(
        IEnumerable<SoftwareItemViewModel> items,
        NetworkSettingsConfig network,
        IProgress<string>? progress = null,
        CancellationToken ct = default)
    {
        int ok = 0;
        int fail = 0;

        foreach (var item in items.Where(i => i.IsSelected))
        {
            ct.ThrowIfCancellationRequested();
            if (await InstallItemAsync(item, network, progress, ct))
            {
                ok++;
            }
            else
            {
                fail++;
            }
        }

        return (ok, fail);
    }
}
