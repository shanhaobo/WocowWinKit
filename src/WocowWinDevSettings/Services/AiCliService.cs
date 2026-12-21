using System.Diagnostics;
using System.IO;
using System.Text;
using WocowWinDevSettings.Models;

namespace WocowWinDevSettings.Services;

public sealed class AiCliService
{
    private readonly ProcessRunner _runner;
    private readonly LogService _log;

    public AiCliService(ProcessRunner runner, LogService log)
    {
        _runner = runner;
        _log = log;
    }

    public static List<AiCliItemConfig> CreateDefaultTools()
    {
        return
        [
            new AiCliItemConfig
            {
                Id = "antigravity",
                Name = "Antigravity CLI (agy)",
                Vendor = "Google",
                Description = "Google Antigravity 官方终端 AI 编程助手，安装至 %LOCALAPPDATA%\\agy\\bin 并自动加入 PATH。",
                PowerShellInstallCommand = "irm https://antigravity.google/cli/install.ps1 | iex",
                DetectCommand = "agy",
                VersionArgs = "--version",
                DocsUrl = "https://antigravity.google/docs/cli/reference",
                IsSelected = true
            },
            new AiCliItemConfig
            {
                Id = "codex",
                Name = "OpenAI Codex CLI (codex)",
                Vendor = "OpenAI",
                Description = "OpenAI 官方终端编码代理，支持原生 PowerShell 脚本安装，也可通过 Node.js npm 全局安装。",
                PowerShellInstallCommand = "irm https://chatgpt.com/codex/install.ps1 | iex",
                AlternativeCommand = "npm install -g @openai/codex",
                AlternativeLabel = "npm 备选",
                DetectCommand = "codex",
                VersionArgs = "--version",
                DocsUrl = "https://github.com/openai/codex",
                IsSelected = true
            },
            new AiCliItemConfig
            {
                Id = "claude-code",
                Name = "Claude Code (claude)",
                Vendor = "Anthropic",
                Description = "Anthropic 官方终端 AI 编程助手，推荐先安装 Git for Windows，原生脚本无需管理员权限。",
                PowerShellInstallCommand = "irm https://claude.ai/install.ps1 | iex",
                AlternativeCommand = "npm install -g @anthropic-ai/claude-code",
                AlternativeLabel = "npm 备选",
                DetectCommand = "claude",
                VersionArgs = "--version",
                DocsUrl = "https://docs.anthropic.com/en/docs/claude-code",
                IsSelected = true
            }
        ];
    }

    public static string BuildWrappedScript(string command, NetworkSettingsConfig network)
    {
        var sb = new StringBuilder();
        sb.AppendLine("$ErrorActionPreference = 'Stop'");
        sb.AppendLine("[Console]::OutputEncoding = [System.Text.UTF8Encoding]::new($false)");
        sb.AppendLine("try { [System.Net.ServicePointManager]::SecurityProtocol = [System.Net.ServicePointManager]::SecurityProtocol -bor [System.Net.SecurityProtocolType]::Tls12 } catch {}");

        if (network.EnableProxy && !string.IsNullOrWhiteSpace(network.ProxyUrl))
        {
            string escapedProxy = network.ProxyUrl.Trim().Replace("'", "''");
            sb.AppendLine($"$env:HTTP_PROXY = '{escapedProxy}'");
            sb.AppendLine($"$env:HTTPS_PROXY = '{escapedProxy}'");
            sb.AppendLine($"$env:ALL_PROXY = '{escapedProxy}'");
            sb.AppendLine($"try {{ [System.Net.WebRequest]::DefaultWebProxy = New-Object System.Net.WebProxy('{escapedProxy}') }} catch {{}}");
        }

        sb.AppendLine(command.Trim());
        return sb.ToString();
    }

    public static string EncodePowerShellCommand(string script)
    {
        byte[] bytes = Encoding.Unicode.GetBytes(script);
        return Convert.ToBase64String(bytes);
    }

    public static string ResolvePowerShellHost()
    {
        return ProcessRunner.FindExecutable("pwsh")
               ?? ProcessRunner.FindExecutable("powershell")
               ?? "powershell.exe";
    }

    public async Task DetectAllAsync(IEnumerable<AiCliItemViewModel> items, CancellationToken ct = default)
    {
        ProcessRunner.RefreshProcessPath();
        foreach (var item in items)
        {
            ct.ThrowIfCancellationRequested();
            await DetectOneAsync(item, ct);
        }
    }

    public async Task DetectOneAsync(AiCliItemViewModel item, CancellationToken ct = default)
    {
        if (string.IsNullOrWhiteSpace(item.Config.DetectCommand))
        {
            item.Status = InstallStatus.Unknown;
            item.InstalledVersion = "-";
            item.StatusMessage = "未配置检测命令";
            return;
        }

        string? exe = ProcessRunner.FindExecutable(item.Config.DetectCommand);
        if (string.IsNullOrWhiteSpace(exe))
        {
            item.Status = InstallStatus.NotInstalled;
            item.InstalledVersion = "-";
            item.StatusMessage = "未安装";
            return;
        }

        string versionText = "已就绪";
        try
        {
            string fileName = exe;
            string args = item.Config.VersionArgs;
            if (exe.EndsWith(".cmd", StringComparison.OrdinalIgnoreCase) ||
                exe.EndsWith(".bat", StringComparison.OrdinalIgnoreCase))
            {
                fileName = "cmd.exe";
                args = $"/c \"\"{exe}\" {item.Config.VersionArgs}\"";
            }

            using var timeoutCts = CancellationTokenSource.CreateLinkedTokenSource(ct);
            timeoutCts.CancelAfter(TimeSpan.FromSeconds(8));
            var res = await _runner.RunAsync(fileName, args, streamToLog: false, ct: timeoutCts.Token);
            string output = string.IsNullOrWhiteSpace(res.StandardOutput) ? res.StandardError : res.StandardOutput;
            string? firstLine = output
                .Split(['\r', '\n'], StringSplitOptions.RemoveEmptyEntries | StringSplitOptions.TrimEntries)
                .FirstOrDefault();

            if (res.Success && !string.IsNullOrWhiteSpace(firstLine))
            {
                versionText = firstLine.Length > 40 ? firstLine[..40] + "…" : firstLine;
            }
        }
        catch
        {
            // Keep "已就绪" if version probe fails or times out.
        }

        item.Status = InstallStatus.Installed;
        item.InstalledVersion = versionText;
        item.StatusMessage = $"已安装 ({versionText})";
    }

    public async Task<bool> InstallOneAsync(
        AiCliItemViewModel item,
        NetworkSettingsConfig network,
        IProgress<string>? progress = null,
        CancellationToken ct = default)
    {
        string command = item.InstallCommand?.Trim() ?? string.Empty;
        if (string.IsNullOrWhiteSpace(command))
        {
            item.Status = InstallStatus.Failed;
            item.StatusMessage = "安装命令为空";
            return false;
        }

        item.Status = InstallStatus.Installing;
        item.StatusMessage = "正在通过 PowerShell 安装...";
        progress?.Report($"正在安装 {item.Name}...");

        string psHost = ResolvePowerShellHost();
        string script = BuildWrappedScript(command, network);
        string encoded = EncodePowerShellCommand(script);
        var extraEnv = SoftwareService.BuildProxyEnvironment(network);

        _log.Info("AiCli", $"使用 {Path.GetFileName(psHost)} 安装 {item.Name}: {command}");

        try
        {
            var res = await _runner.RunAsync(
                psHost,
                $"-NoProfile -ExecutionPolicy Bypass -EncodedCommand {encoded}",
                logSource: $"AiCli/{item.Id}",
                extraEnv: extraEnv,
                ct: ct);

            ProcessRunner.RefreshProcessPath();
            if (res.Success)
            {
                await DetectOneAsync(item, ct);
                if (item.Status != InstallStatus.Installed)
                {
                    item.Status = InstallStatus.Installed;
                    item.StatusMessage = "命令执行成功（重开终端后生效）";
                }
                _log.Success("AiCli", $"{item.Name} 安装完成。");
                return true;
            }

            string? errLine = (string.IsNullOrWhiteSpace(res.StandardError) ? res.StandardOutput : res.StandardError)
                .Split(['\r', '\n'], StringSplitOptions.RemoveEmptyEntries | StringSplitOptions.TrimEntries)
                .LastOrDefault();

            item.Status = InstallStatus.Failed;
            item.StatusMessage = string.IsNullOrWhiteSpace(errLine)
                ? $"PowerShell 返回退出码 {res.ExitCode}"
                : errLine;
            _log.Error("AiCli", $"{item.Name} 安装失败 (ExitCode={res.ExitCode}): {item.StatusMessage}");
            return false;
        }
        catch (OperationCanceledException)
        {
            item.Status = InstallStatus.Unknown;
            item.StatusMessage = "已取消";
            throw;
        }
        catch (Exception ex)
        {
            item.Status = InstallStatus.Failed;
            item.StatusMessage = ex.Message;
            _log.Error("AiCli", $"{item.Name} 安装异常: {ex.Message}");
            return false;
        }
    }

    public async Task<(int Succeeded, int Failed)> InstallSelectedAsync(
        IEnumerable<AiCliItemViewModel> items,
        NetworkSettingsConfig network,
        IProgress<string>? progress = null,
        CancellationToken ct = default)
    {
        int ok = 0;
        int fail = 0;

        foreach (var item in items.Where(i => i.IsSelected))
        {
            ct.ThrowIfCancellationRequested();
            if (await InstallOneAsync(item, network, progress, ct))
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

    public void OpenInExternalPowerShell(AiCliItemViewModel item, NetworkSettingsConfig network)
    {
        string command = item.InstallCommand?.Trim() ?? string.Empty;
        if (string.IsNullOrWhiteSpace(command))
        {
            throw new InvalidOperationException("安装命令为空，无法在 PowerShell 中打开。");
        }

        string psHost = ResolvePowerShellHost();
        string script = BuildWrappedScript(command, network);
        string encoded = EncodePowerShellCommand(script);

        Process.Start(new ProcessStartInfo
        {
            FileName = psHost,
            Arguments = $"-NoExit -ExecutionPolicy Bypass -EncodedCommand {encoded}",
            UseShellExecute = true
        });
        _log.Info("AiCli", $"已在新 PowerShell 窗口启动 {item.Name} 安装命令。");
    }
}
