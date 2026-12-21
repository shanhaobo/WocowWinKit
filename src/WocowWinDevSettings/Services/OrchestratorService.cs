using System.IO;
using System.Security.Principal;
using WocowWinDevSettings.Interop;
using WocowWinDevSettings.Models;

namespace WocowWinDevSettings.Services;

public sealed class OrchestratorService
{
    private readonly KnownFolderService _folderService;
    private readonly PowerShellInstallService _pwshService;
    private readonly SoftwareService _softwareService;
    private readonly TerminalBeautifyService _terminalService;
    private readonly NetworkClientFactory _networkFactory;
    private readonly LogService _log;

    public OrchestratorService(
        KnownFolderService folderService,
        PowerShellInstallService pwshService,
        SoftwareService softwareService,
        TerminalBeautifyService terminalService,
        NetworkClientFactory networkFactory,
        LogService log)
    {
        _folderService = folderService;
        _pwshService = pwshService;
        _softwareService = softwareService;
        _terminalService = terminalService;
        _networkFactory = networkFactory;
        _log = log;
    }

    public static bool IsRunningAsAdministrator()
    {
        try
        {
            using var identity = WindowsIdentity.GetCurrent();
            var principal = new WindowsPrincipal(identity);
            return principal.IsInRole(WindowsBuiltInRole.Administrator);
        }
        catch
        {
            return false;
        }
    }

    public async Task<EnvironmentHealthReport> RunHealthCheckAsync(AppConfig config, CancellationToken ct = default)
    {
        ProcessRunner.RefreshProcessPath();
        var report = new EnvironmentHealthReport
        {
            CheckedAt = DateTime.Now,
            IsAdministrator = IsRunningAsAdministrator()
        };

        // 1. Folders
        var folders = _folderService.InspectFolders(config.Folders.TargetParentDirectory);
        report.FoldersTotal = folders.Count;
        report.FoldersAtTarget = folders.Count(f => f.Status == FolderStatus.AlreadyAtTarget);
        report.FoldersOneDriveCount = folders.Count(f => f.IsOneDriveManaged);

        // 2. PowerShell 7 & 5.1
        var pwshInfo = await _pwshService.DetectInstalledAsync(ct);
        report.PowerShell7Version = pwshInfo.RawVersion;
        report.PowerShell7Installed = pwshInfo.IsInstalled;
        report.PowerShell51InPath = ProcessRunner.IsPowerShell51InPath();

        // 3. Core tools
        report.WindowsTerminalInstalled = ProcessRunner.FindExecutable("wt") != null || TerminalBeautifyService.FindWindowsTerminalSettingsPath() != null;
        report.GitInstalled = ProcessRunner.FindExecutable("git") != null;
        report.WingetAvailable = ProcessRunner.FindExecutable("winget") != null;

        // 4. Terminal beautify status
        report.NerdFontInstalledHklm = FontNative.IsFontRegisteredInHklm(config.Terminal.NerdFontFamilyCheck);
        string localRepo = TerminalBeautifyService.ResolveLocalRepoPath(config.Terminal);
        report.RepoCloned = Directory.Exists(Path.Combine(localRepo, ".git"));
        report.CurrentPromptPreset = TerminalBeautifyService.ReadCurrentPromptPreset();

        // 5. GitHub DNS hijack check
        var (hijacked, detail) = await _networkFactory.CheckGitHubDnsAsync(ct);
        report.GitHubDnsHijacked = hijacked;
        report.GitHubDnsDetail = detail;

        return report;
    }

    /// <summary>
    /// Executes the complete setup pipeline in strict dependency order:
    /// 1. User Folder Redirection -> 2. Core Dependencies (PS7 / WT / Git) ->
    /// 3. Terminal CLI Dependencies -> 4. wocowterm-settings Beautify -> 5. Remaining Selected Software
    /// </summary>
    public async Task<string> RunFullPipelineAsync(
        AppConfig config,
        IReadOnlyList<KnownFolderItem> folders,
        IReadOnlyList<SoftwareItemViewModel> softwareItems,
        IReadOnlyList<TerminalStepItem> terminalSteps,
        IProgress<string>? progress = null,
        CancellationToken ct = default)
    {
        _log.Info("Pipeline", "========== 开始一键按依赖顺序全自动执行 ==========");

        // Stage 1: Known Folders (must happen BEFORE deploying $PROFILE!)
        progress?.Report("[阶段 1/5] 正在重定向 Windows 用户目录...");
        var (migrated, skippedFolders, failedFolders) = await _folderService.MigrateAllAsync(folders, config.Folders, progress, ct);
        _log.Info("Pipeline", $"阶段 1 完成: 迁移 {migrated}，跳过 {skippedFolders}，失败 {failedFolders}");

        // Stage 2: Core Dependencies (PowerShell 7 latest, Windows Terminal, Git)
        progress?.Report("[阶段 2/5] 正在安装核心基础依赖 (PowerShell 7 最新版 / WT / Git)...");
        var coreItems = softwareItems.Where(s => s.IsSelected && s.Config.IsCoreDependency).ToList();
        var (coreOk, coreFail) = await _softwareService.InstallSelectedAsync(coreItems, config.Network, progress, ct);
        _log.Info("Pipeline", $"阶段 2 完成: 成功 {coreOk}，失败 {coreFail}");

        // Stage 3: Terminal CLI dependencies (zoxide, fzf, rg, fd, bat, eza, delta, starship, omp, fastfetch, node)
        progress?.Report("[阶段 3/5] 正在安装终端美化 CLI 工具与运行时...");
        var termDepItems = softwareItems.Where(s => s.IsSelected && !s.Config.IsCoreDependency && s.Config.IsTerminalDependency).ToList();
        var (termDepOk, termDepFail) = await _softwareService.InstallSelectedAsync(termDepItems, config.Network, progress, ct);
        _log.Info("Pipeline", $"阶段 3 完成: 成功 {termDepOk}，失败 {termDepFail}");

        // Stage 4: wocowterm-settings Terminal Beautify
        progress?.Report("[阶段 4/5] 正在执行 wocowterm-settings 终端美化编排...");
        var (termOk, termFail) = await _terminalService.ExecuteSelectedStepsAsync(terminalSteps, config.Terminal, config.Network, progress, ct);
        _log.Info("Pipeline", $"阶段 4 完成: 成功 {termOk}，失败 {termFail}");

        // Stage 5: Remaining dev tools & user-added software
        progress?.Report("[阶段 5/5] 正在安装清单中其余开发工具与自定义软件...");
        var extraItems = softwareItems.Where(s => s.IsSelected && !s.Config.IsCoreDependency && !s.Config.IsTerminalDependency).ToList();
        var (extraOk, extraFail) = await _softwareService.InstallSelectedAsync(extraItems, config.Network, progress, ct);
        _log.Info("Pipeline", $"阶段 5 完成: 成功 {extraOk}，失败 {extraFail}");

        string summary = $"全流程执行完毕 | 目录: {migrated}迁移/{skippedFolders}跳过/{failedFolders}失败 | 软件: {coreOk + termDepOk + extraOk}成功/{coreFail + termDepFail + extraFail}失败 | 终端美化: {termOk}成功/{termFail}失败";
        _log.Success("Pipeline", summary);
        progress?.Report(summary);
        return summary;
    }
}
