using System.Diagnostics;
using System.IO;
using System.IO.Compression;
using System.Text;
using System.Text.Encodings.Web;
using System.Text.Json;
using System.Text.Json.Nodes;
using System.Text.RegularExpressions;
using WocowWinDevSettings.Interop;
using WocowWinDevSettings.Models;

namespace WocowWinDevSettings.Services;

public sealed partial class TerminalBeautifyService
{
    private static readonly UTF8Encoding Utf8NoBom = new(false);
    public const string PowerShellCoreProfileGuid = "{574e775e-4f2a-5b96-ac1e-a2962a402336}";
    public const string PowerShellCoreSource = "Windows.Terminal.PowershellCore";

    private readonly ConfigService _configService;
    private readonly NetworkClientFactory _networkFactory;
    private readonly ProcessRunner _runner;
    private readonly LogService _log;

    public TerminalBeautifyService(
        ConfigService configService,
        NetworkClientFactory networkFactory,
        ProcessRunner runner,
        LogService log)
    {
        _configService = configService;
        _networkFactory = networkFactory;
        _runner = runner;
        _log = log;
    }

    public static List<TerminalStepItem> CreateDefaultSteps() =>
    [
        new(TerminalStepId.SyncRepo, "1. 同步 wocowterm-settings 仓库", "动态 clone/pull cnb.cool 仓库到程序 .exe 同级目录，保持与 Sync-WinTerm 兼容"),
        new(TerminalStepId.InstallNerdFontHklm, "2. 安装机器级 Nerd Font (HKLM)", "从 GitHub Release 下载 JetBrainsMono NF 并按需 UAC 提权写入 C:\\Windows\\Fonts 与 HKLM"),
        new(TerminalStepId.InstallPowerShellModules, "3. 安装 PowerShell 7 模块", "通过 pwsh.exe 安装 Terminal-Icons 与 PSFzf 模块"),
        new(TerminalStepId.DeployConfigFiles, "4. 部署终端配置文件与主题", "通过 pwsh 动态解析 $PROFILE（兼容重定向后的文档目录），部署 starship/omp/fastfetch/bat 与预设开关"),
        new(TerminalStepId.ConfigureGitDelta, "5. 配置 Git Delta 分页器", "将全局 git include.path 指向本地仓库 shared/gitconfig-delta"),
        new(TerminalStepId.ConfigureWindowsTerminal, "6. 合并 Windows Terminal 设置", "UTF-8 无 BOM 合并 Catppuccin Mocha 配色、字体与留白，并将 PowerShell 7 设为默认配置")
    ];

    public static string ResolveLocalRepoPath(TerminalSettingsConfig terminal, string? baseDirectory = null)
    {
        string raw = string.IsNullOrWhiteSpace(terminal.LocalRepoPath)
            ? "wocowterm-settings"
            : terminal.LocalRepoPath;
        string expanded = Environment.ExpandEnvironmentVariables(raw).Trim();
        if (Path.IsPathRooted(expanded))
        {
            return Path.GetFullPath(expanded);
        }

        return Path.GetFullPath(Path.Combine(baseDirectory ?? AppContext.BaseDirectory, expanded));
    }

    public static string? FindWindowsTerminalSettingsPath()
    {
        string localAppData = Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData);
        string[] candidates =
        [
            Path.Combine(localAppData, "Packages", "Microsoft.WindowsTerminal_8wekyb3d8bbwe", "LocalState", "settings.json"),
            Path.Combine(localAppData, "Packages", "Microsoft.WindowsTerminalPreview_8wekyb3d8bbwe", "LocalState", "settings.json"),
            Path.Combine(localAppData, "Microsoft", "Windows Terminal", "settings.json")
        ];

        foreach (string path in candidates)
        {
            if (File.Exists(path))
            {
                return path;
            }
        }

        // If stable package folder exists even without settings.json yet
        string stableDir = Path.Combine(localAppData, "Packages", "Microsoft.WindowsTerminal_8wekyb3d8bbwe", "LocalState");
        if (Directory.Exists(stableDir))
        {
            return Path.Combine(stableDir, "settings.json");
        }

        return null;
    }

    public static string ReadCurrentPromptPreset()
    {
        string home = Environment.GetFolderPath(Environment.SpecialFolder.UserProfile);
        string file = Path.Combine(home, ".prompt-engine");
        if (!File.Exists(file))
        {
            return "未设置";
        }

        try
        {
            return File.ReadAllText(file, Utf8NoBom).Trim();
        }
        catch
        {
            return "读取失败";
        }
    }

    public async Task<bool> ExecuteStepAsync(
        TerminalStepItem step,
        TerminalSettingsConfig terminal,
        NetworkSettingsConfig network,
        IProgress<string>? progress = null,
        CancellationToken ct = default)
    {
        step.State = StepState.Running;
        step.StatusMessage = "执行中...";
        progress?.Report($"终端美化: {step.Title}");

        try
        {
            string msg = step.Id switch
            {
                TerminalStepId.SyncRepo => await SyncRepoAsync(terminal, ct),
                TerminalStepId.InstallNerdFontHklm => await InstallNerdFontHklmAsync(terminal, network, progress, ct),
                TerminalStepId.InstallPowerShellModules => await InstallPowerShellModulesAsync(ct),
                TerminalStepId.DeployConfigFiles => await DeployConfigFilesAsync(terminal, ct),
                TerminalStepId.ConfigureGitDelta => await ConfigureGitDeltaAsync(terminal, ct),
                TerminalStepId.ConfigureWindowsTerminal => await ConfigureWindowsTerminalAsync(terminal, progress, ct),
                _ => throw new NotSupportedException($"未知步骤: {step.Id}")
            };

            step.State = StepState.Completed;
            step.StatusMessage = msg;
            _log.Success("Terminal", $"{step.Title} -> {msg}");
            return true;
        }
        catch (Exception ex)
        {
            step.State = StepState.Failed;
            step.StatusMessage = ex.Message;
            _log.Error("Terminal", $"{step.Title} 失败: {ex.Message}");
            return false;
        }
    }

    public async Task<(int Succeeded, int Failed)> ExecuteSelectedStepsAsync(
        IEnumerable<TerminalStepItem> steps,
        TerminalSettingsConfig terminal,
        NetworkSettingsConfig network,
        IProgress<string>? progress = null,
        CancellationToken ct = default)
    {
        int ok = 0;
        int fail = 0;
        foreach (var step in steps.Where(s => s.IsSelected))
        {
            ct.ThrowIfCancellationRequested();
            if (await ExecuteStepAsync(step, terminal, network, progress, ct))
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

    private async Task<string> SyncRepoAsync(TerminalSettingsConfig terminal, CancellationToken ct)
    {
        ProcessRunner.RefreshProcessPath();
        string git = ProcessRunner.FindExecutable("git")
                     ?? throw new InvalidOperationException("未检测到 git.exe，请先安装 Git for Windows。");

        string localPath = ResolveLocalRepoPath(terminal);
        string gitDir = Path.Combine(localPath, ".git");

        if (Directory.Exists(gitDir))
        {
            _log.Info("Terminal", $"仓库已存在，执行 git pull 更新: {localPath}");
            var pullRes = await _runner.RunAsync(git, $"-C \"{localPath}\" pull --ff-only", logSource: "git", ct: ct);
            if (!pullRes.Success)
            {
                _log.Warn("Terminal", $"git pull 未能快进更新（可能存在本地改动），继续使用当前本地仓库: {pullRes.StandardError}");
            }
        }
        else
        {
            string? parent = Path.GetDirectoryName(localPath);
            if (!string.IsNullOrWhiteSpace(parent))
            {
                Directory.CreateDirectory(parent);
            }

            if (Directory.Exists(localPath) && Directory.EnumerateFileSystemEntries(localPath).Any())
            {
                throw new InvalidOperationException($"目标仓库目录非空且不是 git 仓库: {localPath}");
            }

            _log.Info("Terminal", $"正在克隆 {terminal.RepoUrl} -> {localPath}");
            var cloneRes = await _runner.RunAsync(git, $"clone \"{terminal.RepoUrl}\" \"{localPath}\"", logSource: "git", ct: ct);
            if (!cloneRes.Success)
            {
                throw new InvalidOperationException($"git clone 失败 (ExitCode={cloneRes.ExitCode}): {cloneRes.StandardError}");
            }
        }

        string sharedDir = Path.Combine(localPath, "config", "shared");
        string winDir = Path.Combine(localPath, "config", "windows");
        if (!Directory.Exists(sharedDir) || !Directory.Exists(winDir))
        {
            throw new DirectoryNotFoundException($"仓库缺少 config/shared 或 config/windows 目录: {localPath}");
        }

        return $"仓库就绪 ({localPath})";
    }

    private async Task<string> InstallNerdFontHklmAsync(
        TerminalSettingsConfig terminal,
        NetworkSettingsConfig network,
        IProgress<string>? progress,
        CancellationToken ct)
    {
        if (FontNative.IsFontRegisteredInHklm(terminal.NerdFontFamilyCheck))
        {
            return $"已检测到机器级注册 ({terminal.NerdFontFamilyCheck})";
        }

        string rawUrl = terminal.NerdFontReleaseTag.Equals("latest", StringComparison.OrdinalIgnoreCase)
            ? $"https://github.com/ryanoasis/nerd-fonts/releases/latest/download/{terminal.NerdFontZipName}"
            : $"https://github.com/ryanoasis/nerd-fonts/releases/download/{terminal.NerdFontReleaseTag}/{terminal.NerdFontZipName}";

        string downloadUrl = NetworkClientFactory.RewriteGitHubUrl(rawUrl, network.GitHubMirrorPrefix);
        string tempRoot = Path.Combine(Path.GetTempPath(), "WocowWinDevSettings", "fonts");
        string zipPath = Path.Combine(tempRoot, terminal.NerdFontZipName);
        string extractDir = Path.Combine(tempRoot, Path.GetFileNameWithoutExtension(terminal.NerdFontZipName));

        Directory.CreateDirectory(tempRoot);
        _log.Info("Terminal", $"正在下载 Nerd Font: {downloadUrl}");
        progress?.Report($"正在下载字体 {terminal.NerdFontZipName}...");

        using var client = _networkFactory.CreateClient(network);
        await _networkFactory.DownloadFileAsync(client, downloadUrl, zipPath, null, ct);

        if (Directory.Exists(extractDir))
        {
            Directory.Delete(extractDir, recursive: true);
        }

        progress?.Report("正在解压并注册机器级字体 (HKLM)...");
        ZipFile.ExtractToDirectory(zipPath, extractDir);

        var fontFiles = Directory.EnumerateFiles(extractDir, "*.*", SearchOption.AllDirectories)
            .Where(f =>
            {
                string ext = Path.GetExtension(f).ToLowerInvariant();
                return ext is ".ttf" or ".otf";
            })
            .ToList();

        if (fontFiles.Count == 0)
        {
            throw new InvalidOperationException("下载的字体压缩包中未找到 .ttf/.otf 文件。");
        }

        int installedCount = 0;
        if (OrchestratorService.IsRunningAsAdministrator())
        {
            foreach (string fontFile in fontFiles)
            {
                ct.ThrowIfCancellationRequested();
                var (_, regName) = FontNative.InstallMachineFont(fontFile);
                installedCount++;
                _log.Info("Font", $"已注册 HKLM 字体: {regName}");
            }

            FontNative.BroadcastFontChange();
        }
        else
        {
            string exePath = Environment.ProcessPath
                             ?? throw new InvalidOperationException("无法定位当前程序路径以执行提权字体安装。");
            _log.Info("Font", $"正在按需弹出 UAC 提权注册 {fontFiles.Count} 个机器级字体文件 (HKLM)...");
            int exitCode = await _runner.RunElevatedAsync(exePath, $"--install-fonts \"{extractDir}\"", ct: ct);
            if (exitCode != 0)
            {
                throw new InvalidOperationException($"提权安装机器级字体失败 (ExitCode={exitCode})，请确认已允许 UAC 提示。");
            }
            installedCount = fontFiles.Count;
        }

        return $"已安装并注册 {installedCount} 个机器级字体文件 (HKLM)";
    }

    private async Task<string> InstallPowerShellModulesAsync(CancellationToken ct)
    {
        ProcessRunner.RefreshProcessPath();
        string pwsh = ProcessRunner.FindExecutable("pwsh")
                      ?? throw new InvalidOperationException("未找到 PowerShell 7 (pwsh.exe)，请先安装 PowerShell 7 最新版。");

        string script = """
            $ErrorActionPreference = 'Stop'
            $ProgressPreference = 'SilentlyContinue'
            [Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
            if (Get-PSRepository -Name PSGallery -ErrorAction SilentlyContinue) {
                Set-PSRepository -Name PSGallery -InstallationPolicy Trusted -ErrorAction SilentlyContinue
            }
            foreach ($m in 'Terminal-Icons', 'PSFzf') {
                if (-not (Get-Module -ListAvailable -Name $m)) {
                    Write-Output "Installing module: $m"
                    Install-Module -Name $m -Repository PSGallery -Scope CurrentUser -Force -AllowClobber
                } else {
                    Write-Output "Module already installed: $m"
                }
            }
            """;

        string encoded = Convert.ToBase64String(Encoding.Unicode.GetBytes(script));
        var res = await _runner.RunAsync(pwsh, $"-NoProfile -NonInteractive -EncodedCommand {encoded}", logSource: "pwsh-modules", ct: ct);
        if (!res.Success)
        {
            throw new InvalidOperationException($"PS 模块安装失败 (ExitCode={res.ExitCode}): {res.StandardError}");
        }

        return "Terminal-Icons & PSFzf 已就绪";
    }

    private async Task<string> DeployConfigFilesAsync(TerminalSettingsConfig terminal, CancellationToken ct)
    {
        ProcessRunner.RefreshProcessPath();
        string pwsh = ProcessRunner.FindExecutable("pwsh")
                      ?? throw new InvalidOperationException("未找到 PowerShell 7 (pwsh.exe)，无法解析 PS7 $PROFILE 路径。");

        string localRepo = ResolveLocalRepoPath(terminal);
        string sharedDir = Path.Combine(localRepo, "config", "shared");
        string winDir = Path.Combine(localRepo, "config", "windows");
        if (!Directory.Exists(sharedDir) || !Directory.Exists(winDir))
        {
            throw new DirectoryNotFoundException("请先执行“同步 wocowterm-settings 仓库”步骤。");
        }

        // Resolve $PROFILE via pwsh.exe so redirected Documents folders are honored automatically!
        var profileRes = await _runner.RunAsync(pwsh, "-NoProfile -NonInteractive -Command \"$PROFILE\"", streamToLog: false, ct: ct);
        string profilePath = profileRes.StandardOutput.Split(['\r', '\n'], StringSplitOptions.RemoveEmptyEntries).FirstOrDefault()?.Trim() ?? string.Empty;
        if (string.IsNullOrWhiteSpace(profilePath))
        {
            throw new InvalidOperationException("无法通过 pwsh.exe 解析 $PROFILE 路径。");
        }

        string home = Environment.GetFolderPath(Environment.SpecialFolder.UserProfile);
        string appData = Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData);
        string cfgDir = Path.Combine(home, ".config");
        string poshDir = Path.Combine(home, ".poshthemes");
        string ffDir = Path.Combine(cfgDir, "fastfetch");
        string batThemeDir = Path.Combine(appData, "bat", "themes");

        Directory.CreateDirectory(Path.GetDirectoryName(profilePath)!);
        Directory.CreateDirectory(cfgDir);
        Directory.CreateDirectory(poshDir);
        Directory.CreateDirectory(ffDir);
        Directory.CreateDirectory(batThemeDir);

        // Backup existing $PROFILE
        if (File.Exists(profilePath))
        {
            File.Copy(profilePath, profilePath + ".bak", overwrite: true);
            string backupCopy = Path.Combine(_configService.BackupsDirectory, $"profile-{DateTime.Now:yyyyMMdd-HHmmss}.ps1.bak");
            File.Copy(profilePath, backupCopy, overwrite: true);
            _log.Info("Terminal", $"已备份原 $PROFILE -> {profilePath}.bak");
        }

        File.Copy(Path.Combine(winDir, "Microsoft.PowerShell_profile.ps1"), profilePath, overwrite: true);
        File.Copy(Path.Combine(sharedDir, "starship.toml"), Path.Combine(cfgDir, "starship.toml"), overwrite: true);
        File.Copy(Path.Combine(sharedDir, "catppuccin_mocha.omp.json"), Path.Combine(cfgDir, "catppuccin_mocha.omp.json"), overwrite: true);
        File.Copy(Path.Combine(sharedDir, "powerlevel10k_rainbow.omp.json"), Path.Combine(poshDir, "powerlevel10k_rainbow.omp.json"), overwrite: true);
        File.Copy(Path.Combine(sharedDir, "fastfetch.jsonc"), Path.Combine(ffDir, "config.jsonc"), overwrite: true);
        File.Copy(Path.Combine(sharedDir, "Catppuccin Mocha.tmTheme"), Path.Combine(batThemeDir, "Catppuccin Mocha.tmTheme"), overwrite: true);

        // Build bat theme cache if bat is installed
        string? batExe = ProcessRunner.FindExecutable("bat");
        if (!string.IsNullOrWhiteSpace(batExe))
        {
            var batRes = await _runner.RunAsync(batExe, "cache --build", logSource: "bat", ct: ct);
            if (!batRes.Success)
            {
                _log.Warn("Terminal", $"bat cache --build 返回非零状态码: {batRes.StandardError}");
            }
        }
        else
        {
            _log.Warn("Terminal", "未检测到 bat，跳过 bat cache --build（安装 bat 后可重新运行本步骤）。");
        }

        // Write ~/.prompt-engine (UTF-8 no BOM, no trailing newline)
        string preset = string.IsNullOrWhiteSpace(terminal.PromptPreset) ? "rainbow" : terminal.PromptPreset.Trim().ToLowerInvariant();
        File.WriteAllText(Path.Combine(home, ".prompt-engine"), preset, Utf8NoBom);

        // Write ~/.winterm-repo (for Sync-WinTerm compatibility)
        File.WriteAllText(Path.Combine(home, ".winterm-repo"), localRepo, Utf8NoBom);

        return $"配置已部署至 {profilePath}（预设={preset}）";
    }

    private async Task<string> ConfigureGitDeltaAsync(TerminalSettingsConfig terminal, CancellationToken ct)
    {
        ProcessRunner.RefreshProcessPath();
        string git = ProcessRunner.FindExecutable("git")
                     ?? throw new InvalidOperationException("未检测到 git.exe。");

        string localRepo = ResolveLocalRepoPath(terminal);
        string deltaPath = Path.Combine(localRepo, "config", "shared", "gitconfig-delta");
        if (!File.Exists(deltaPath))
        {
            throw new FileNotFoundException("找不到 shared/gitconfig-delta，请先同步仓库。", deltaPath);
        }

        string gitIncludePath = deltaPath.Replace('\\', '/');
        var existing = await _runner.RunAsync(git, "config --global --get-all include.path", streamToLog: false, ct: ct);
        var lines = existing.StandardOutput
            .Split(['\r', '\n'], StringSplitOptions.RemoveEmptyEntries | StringSplitOptions.TrimEntries);

        if (!lines.Contains(gitIncludePath, StringComparer.OrdinalIgnoreCase))
        {
            var addRes = await _runner.RunAsync(git, $"config --global --add include.path \"{gitIncludePath}\"", logSource: "git", ct: ct);
            if (!addRes.Success)
            {
                throw new InvalidOperationException($"配置 git include.path 失败: {addRes.StandardError}");
            }
        }

        return $"git delta 已关联 -> {gitIncludePath}";
    }

    private async Task<string> ConfigureWindowsTerminalAsync(
        TerminalSettingsConfig terminal,
        IProgress<string>? progress,
        CancellationToken ct)
    {
        string localRepo = ResolveLocalRepoPath(terminal);
        string defaultsJsoncPath = Path.Combine(localRepo, "config", "windows", "windows-terminal-defaults.jsonc");
        if (!File.Exists(defaultsJsoncPath))
        {
            throw new FileNotFoundException("找不到 windows-terminal-defaults.jsonc，请先同步仓库。", defaultsJsoncPath);
        }

        string wtSettingsPath = await EnsureWindowsTerminalSettingsInitializedAsync(progress, ct);

        string existingJson;
        if (File.Exists(wtSettingsPath))
        {
            string stamp = DateTime.Now.ToString("yyyyMMddHHmmss");
            string localBak = $"{wtSettingsPath}.bak-{stamp}";
            File.Copy(wtSettingsPath, localBak, overwrite: true);
            File.Copy(wtSettingsPath, Path.Combine(_configService.BackupsDirectory, $"wt-settings-{stamp}.json.bak"), overwrite: true);
            _log.Info("Terminal", $"已备份 Windows Terminal settings.json -> {localBak}");
            existingJson = File.ReadAllText(wtSettingsPath, Utf8NoBom);
        }
        else
        {
            Directory.CreateDirectory(Path.GetDirectoryName(wtSettingsPath)!);
            existingJson = "{}";
        }

        string defaultsJsonc = File.ReadAllText(defaultsJsoncPath, Utf8NoBom);
        string merged = MergeWindowsTerminalSettingsJson(existingJson, defaultsJsonc, terminal.SetPowerShell7AsWtDefault);

        // Write strictly UTF-8 without BOM!
        File.WriteAllText(wtSettingsPath, merged, Utf8NoBom);

        return terminal.SetPowerShell7AsWtDefault
            ? "WT 配色/字体已合并，且默认终端已切为 PowerShell 7"
            : "WT 配色/字体已合并（UTF-8 无 BOM）";
    }

    /// <summary>
    /// Ensures Windows Terminal has generated its settings.json on a fresh machine by launching wt.exe once minimized,
    /// waiting for settings.json to appear, and closing only the newly spawned WindowsTerminal process.
    /// </summary>
    private async Task<string> EnsureWindowsTerminalSettingsInitializedAsync(
        IProgress<string>? progress,
        CancellationToken ct)
    {
        string? wtSettingsPath = FindWindowsTerminalSettingsPath();
        if (!string.IsNullOrWhiteSpace(wtSettingsPath) && File.Exists(wtSettingsPath))
        {
            return wtSettingsPath;
        }

        ProcessRunner.RefreshProcessPath();
        string? wtExe = ProcessRunner.FindExecutable("wt");
        if (string.IsNullOrWhiteSpace(wtExe))
        {
            if (!string.IsNullOrWhiteSpace(wtSettingsPath))
            {
                return wtSettingsPath;
            }
            throw new FileNotFoundException("未检测到 Windows Terminal (wt.exe) 及 settings.json，请先安装 Windows Terminal。");
        }

        _log.Info("Terminal", "未检测到 Windows Terminal settings.json，正在静默拉起 wt.exe 完成首次初始化...");
        progress?.Report("正在初始化 Windows Terminal 配置文件...");

        var existingPids = Process.GetProcessesByName("WindowsTerminal")
            .Select(p =>
            {
                try { return p.Id; } finally { p.Dispose(); }
            })
            .ToHashSet();

        try
        {
            using var starter = Process.Start(new ProcessStartInfo
            {
                FileName = wtExe,
                UseShellExecute = true,
                WindowStyle = ProcessWindowStyle.Minimized
            });
        }
        catch (Exception ex)
        {
            _log.Warn("Terminal", $"拉起 wt.exe 初始化失败: {ex.Message}");
        }

        try
        {
            // Poll up to 12 seconds for WT to create and flush settings.json
            for (int i = 0; i < 24; i++)
            {
                ct.ThrowIfCancellationRequested();
                await Task.Delay(500, ct);

                wtSettingsPath = FindWindowsTerminalSettingsPath();
                if (!string.IsNullOrWhiteSpace(wtSettingsPath) && File.Exists(wtSettingsPath))
                {
                    var fi = new FileInfo(wtSettingsPath);
                    if (fi.Length > 10)
                    {
                        await Task.Delay(400, ct);
                        _log.Success("Terminal", $"Windows Terminal 首次初始化成功: {wtSettingsPath}");
                        break;
                    }
                }
            }
        }
        finally
        {
            // Gracefully close only the WindowsTerminal instance(s) spawned by our initialization
            foreach (var proc in Process.GetProcessesByName("WindowsTerminal"))
            {
                try
                {
                    if (!existingPids.Contains(proc.Id))
                    {
                        if (!proc.CloseMainWindow() || !proc.WaitForExit(2000))
                        {
                            proc.Kill(entireProcessTree: true);
                        }
                    }
                }
                catch
                {
                    // Ignore already exited processes
                }
                finally
                {
                    proc.Dispose();
                }
            }
        }

        wtSettingsPath = FindWindowsTerminalSettingsPath();
        if (!string.IsNullOrWhiteSpace(wtSettingsPath))
        {
            return wtSettingsPath;
        }

        throw new FileNotFoundException("Windows Terminal 自动初始化未能生成 settings.json，请手动打开一次 Windows Terminal 后重试。");
    }

    [GeneratedRegex(@"^\s*//.*$", RegexOptions.Multiline | RegexOptions.Compiled)]
    private static partial Regex LineCommentRegex();

    /// <summary>
    /// Pure helper for merging wocowterm-settings defaults, Catppuccin Mocha scheme, and PowerShell 7 defaultProfile.
    /// </summary>
    public static string MergeWindowsTerminalSettingsJson(
        string existingSettingsJson,
        string defaultsJsonc,
        bool setPowerShell7AsDefault)
    {
        var parseOptions = new JsonDocumentOptions
        {
            CommentHandling = JsonCommentHandling.Skip,
            AllowTrailingCommas = true
        };

        var root = JsonNode.Parse(string.IsNullOrWhiteSpace(existingSettingsJson) ? "{}" : existingSettingsJson, null, parseOptions)?.AsObject()
                   ?? new JsonObject();

        string cleanedDefaults = LineCommentRegex().Replace(defaultsJsonc, string.Empty);
        var defaultsDoc = JsonNode.Parse(cleanedDefaults, null, parseOptions)?.AsObject()
                          ?? throw new InvalidDataException("无法解析 windows-terminal-defaults.jsonc");

        // Ensure profiles & profiles.defaults
        var profiles = root["profiles"] as JsonObject ?? new JsonObject();
        root["profiles"] = profiles;

        var profDefaults = profiles["defaults"] as JsonObject ?? new JsonObject();
        profiles["defaults"] = profDefaults;

        profDefaults["font"] = new JsonObject
        {
            ["face"] = "JetBrainsMono NF",
            ["size"] = 11.0,
            ["weight"] = "normal"
        };
        profDefaults["colorScheme"] = "Catppuccin Mocha";
        profDefaults["padding"] = "12";
        profDefaults["antialiasingMode"] = "grayscale";
        profDefaults["cursorShape"] = "filledBox";
        profDefaults["useAcrylic"] = false;
        profDefaults["opacity"] = 97;
        profDefaults["scrollbarState"] = "hidden";
        profDefaults["snapOnInput"] = true;

        // Merge Catppuccin Mocha scheme if missing
        var schemes = root["schemes"] as JsonArray ?? new JsonArray();
        root["schemes"] = schemes;

        var catScheme = (defaultsDoc["schemes"] as JsonArray)?.FirstOrDefault()?.DeepClone();
        if (catScheme != null)
        {
            bool exists = schemes.Any(s =>
                string.Equals(s?["name"]?.GetValue<string>(), "Catppuccin Mocha", StringComparison.OrdinalIgnoreCase));
            if (!exists)
            {
                schemes.Add(catScheme);
            }
        }

        // Switch defaultProfile to PowerShell 7 if requested
        if (setPowerShell7AsDefault)
        {
            var list = profiles["list"] as JsonArray ?? new JsonArray();
            profiles["list"] = list;

            string? ps7Guid = null;
            foreach (var entry in list)
            {
                if (entry is not JsonObject obj) continue;

                string? source = obj["source"]?.GetValue<string>();
                string? guid = obj["guid"]?.GetValue<string>();
                string? cmd = obj["commandline"]?.GetValue<string>();

                if (string.Equals(source, PowerShellCoreSource, StringComparison.OrdinalIgnoreCase) ||
                    string.Equals(guid, PowerShellCoreProfileGuid, StringComparison.OrdinalIgnoreCase) ||
                    (!string.IsNullOrWhiteSpace(cmd) && cmd.Contains("pwsh", StringComparison.OrdinalIgnoreCase)))
                {
                    ps7Guid = guid;
                    obj["hidden"] = false;
                    break;
                }
            }

            if (string.IsNullOrWhiteSpace(ps7Guid))
            {
                ps7Guid = PowerShellCoreProfileGuid;
                list.Add(new JsonObject
                {
                    ["guid"] = PowerShellCoreProfileGuid,
                    ["hidden"] = false,
                    ["name"] = "PowerShell",
                    ["source"] = PowerShellCoreSource
                });
            }

            root["defaultProfile"] = ps7Guid;
        }

        var writeOptions = new JsonSerializerOptions
        {
            WriteIndented = true,
            Encoder = JavaScriptEncoder.UnsafeRelaxedJsonEscaping
        };
        return root.ToJsonString(writeOptions);
    }
}
