using System.Collections.ObjectModel;
using System.Diagnostics;
using System.IO;
using System.Windows;
using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;
using Microsoft.Win32;
using WocowWinDevSettings.Models;
using WocowWinDevSettings.Services;

namespace WocowWinDevSettings.ViewModels;

public sealed partial class AppViewModel : ObservableObject
{
    private readonly ConfigService _configService;
    private readonly KnownFolderService _folderService;
    private readonly SoftwareService _softwareService;
    private readonly AiCliService _aiCliService;
    private readonly TerminalBeautifyService _terminalService;
    private readonly OrchestratorService _orchestrator;
    private readonly NetworkClientFactory _networkFactory;
    private readonly LogService _log;

    private CancellationTokenSource? _activeCts;

    public AppViewModel(
        ConfigService configService,
        KnownFolderService folderService,
        SoftwareService softwareService,
        AiCliService aiCliService,
        TerminalBeautifyService terminalService,
        OrchestratorService orchestrator,
        NetworkClientFactory networkFactory,
        LogService log)
    {
        _configService = configService;
        _folderService = folderService;
        _softwareService = softwareService;
        _aiCliService = aiCliService;
        _terminalService = terminalService;
        _orchestrator = orchestrator;
        _networkFactory = networkFactory;
        _log = log;

        Config = _configService.Load();
        LoadFromConfig(Config);

        foreach (var step in TerminalBeautifyService.CreateDefaultSteps())
        {
            TerminalSteps.Add(step);
        }
    }

    public AppConfig Config { get; private set; }
    public LogService Log => _log;
    public ObservableCollection<LogEntry> LogEntries => _log.Entries;
    public ObservableCollection<KnownFolderItem> Folders { get; } = [];
    public ObservableCollection<SoftwareItemViewModel> SoftwareItems { get; } = [];
    public ObservableCollection<AiCliItemViewModel> AiCliItems { get; } = [];
    public ObservableCollection<TerminalStepItem> TerminalSteps { get; } = [];

    public IReadOnlyList<string> PromptPresets { get; } = ["rainbow", "starship", "catppuccin"];
    public IReadOnlyList<SoftwareInstallSource> SoftwareSources { get; } =
    [
        SoftwareInstallSource.Winget,
        SoftwareInstallSource.CustomUrl,
        SoftwareInstallSource.PowerShell7Msi
    ];

    public string AppVersionText
    {
        get
        {
            var ver = typeof(AppViewModel).Assembly.GetName().Version;
            return ver != null ? $"v{ver.Major}.{ver.Minor}.{Math.Max(ver.Build, 0)}" : "v1.2.1";
        }
    }

    public string WindowTitle => $"WocowWinDevSettings {AppVersionText} — Windows 个人开发环境配置工具";
    public string TitleBarTitle => $"WocowWinDevSettings {AppVersionText}";

    public string ConfigFilePath => _configService.ConfigFilePath;
    public string BackupsDirectory => _configService.BackupsDirectory;
    public string LogsDirectory => _log.LogDirectory;

    // Global busy/progress state
    [ObservableProperty]
    private bool _isBusy;

    [ObservableProperty]
    private string _statusBarText = "就绪 — 正在准备环境体检";

    // Health check report
    [ObservableProperty]
    private EnvironmentHealthReport _health = new();

    // Folder settings bindings
    [ObservableProperty]
    private string _targetParentDirectory = @"D:\__Sys_ShellFolders__";

    [ObservableProperty]
    private bool _cleanupOldFilesAfterMigration;

    [ObservableProperty]
    private bool _skipOneDriveManaged = true;

    [ObservableProperty]
    private string _latestSnapshotSummary = "尚未生成快照";

    // Terminal settings bindings
    [ObservableProperty]
    private string _repoUrl = "https://cnb.cool/shanhaobo/wocowterm-settings.git";

    [ObservableProperty]
    private string _localRepoPath = "wocowterm-settings";

    partial void OnLocalRepoPathChanged(string value)
    {
        OnPropertyChanged(nameof(ResolvedLocalRepoPath));
    }

    public string ResolvedLocalRepoPath =>
        TerminalBeautifyService.ResolveLocalRepoPath(new TerminalSettingsConfig { LocalRepoPath = LocalRepoPath });

    [ObservableProperty]
    private string _promptPreset = "rainbow";

    [ObservableProperty]
    private bool _setPowerShell7AsWtDefault = true;

    // Network settings bindings
    [ObservableProperty]
    private bool _enableProxy;

    [ObservableProperty]
    private string _proxyUrl = "http://127.0.0.1:7890";

    [ObservableProperty]
    private string _gitHubMirrorPrefix = string.Empty;

    // Add-software form fields
    [ObservableProperty]
    private string _newSwName = string.Empty;

    [ObservableProperty]
    private string _newSwCategory = "常用工具";

    [ObservableProperty]
    private SoftwareInstallSource _newSwSource = SoftwareInstallSource.Winget;

    [ObservableProperty]
    private string _newSwWingetId = string.Empty;

    [ObservableProperty]
    private string _newSwCustomUrl = string.Empty;

    [ObservableProperty]
    private string _newSwSilentArgs = "/S";

    [ObservableProperty]
    private string _newSwDetectCommand = string.Empty;

    [ObservableProperty]
    private string _newSwDescription = string.Empty;

    private void LoadFromConfig(AppConfig cfg)
    {
        Config = cfg;
        TargetParentDirectory = cfg.Folders.TargetParentDirectory;
        CleanupOldFilesAfterMigration = cfg.Folders.CleanupOldFilesAfterMigration;
        SkipOneDriveManaged = cfg.Folders.SkipOneDriveManaged;

        RepoUrl = cfg.Terminal.RepoUrl;
        LocalRepoPath = cfg.Terminal.LocalRepoPath;
        PromptPreset = string.IsNullOrWhiteSpace(cfg.Terminal.PromptPreset) ? "rainbow" : cfg.Terminal.PromptPreset;
        SetPowerShell7AsWtDefault = cfg.Terminal.SetPowerShell7AsWtDefault;

        EnableProxy = cfg.Network.EnableProxy;
        ProxyUrl = cfg.Network.ProxyUrl;
        GitHubMirrorPrefix = cfg.Network.GitHubMirrorPrefix;

        SoftwareItems.Clear();
        foreach (var item in cfg.SoftwareCatalog)
        {
            SoftwareItems.Add(new SoftwareItemViewModel(item));
        }

        AiCliItems.Clear();
        foreach (var tool in cfg.AiCliTools)
        {
            AiCliItems.Add(new AiCliItemViewModel(tool));
        }

        RefreshSnapshotInfo();
    }

    public void SyncConfigFromBindings()
    {
        Config.Folders.TargetParentDirectory = TargetParentDirectory.Trim();
        Config.Folders.CleanupOldFilesAfterMigration = CleanupOldFilesAfterMigration;
        Config.Folders.SkipOneDriveManaged = SkipOneDriveManaged;

        Config.Terminal.RepoUrl = RepoUrl.Trim();
        Config.Terminal.LocalRepoPath = LocalRepoPath.Trim();
        Config.Terminal.PromptPreset = PromptPreset;
        Config.Terminal.SetPowerShell7AsWtDefault = SetPowerShell7AsWtDefault;

        Config.Network.EnableProxy = EnableProxy;
        Config.Network.ProxyUrl = ProxyUrl.Trim();
        Config.Network.GitHubMirrorPrefix = GitHubMirrorPrefix.Trim();

        Config.SoftwareCatalog = SoftwareItems.Select(x => x.Config).ToList();
        Config.AiCliTools = AiCliItems.Select(x => x.Config).ToList();
    }

    private void RefreshSnapshotInfo()
    {
        var snap = _folderService.LoadLatestSnapshot();
        LatestSnapshotSummary = snap == null
            ? "尚未生成目录快照"
            : $"最新快照: {snap.CreatedAtUtc.ToLocalTime():yyyy-MM-dd HH:mm:ss} ({snap.Reason}，含 {snap.FolderPaths.Count} 项)";
    }

    public async Task InitializeAsync()
    {
        await RunHealthCheckAsync();
        await DetectSoftwareAsync();
        await DetectAiCliAsync();
    }

    private async Task ExecuteExclusiveAsync(string initialStatus, Func<IProgress<string>, CancellationToken, Task> action)
    {
        if (IsBusy)
        {
            MessageBox.Show("当前有任务正在执行，请等待完成或先点击取消。", "提示", MessageBoxButton.OK, MessageBoxImage.Information);
            return;
        }

        SyncConfigFromBindings();
        _configService.Save(Config);

        IsBusy = true;
        StatusBarText = initialStatus;
        _activeCts = new CancellationTokenSource();

        var progress = new Progress<string>(msg => StatusBarText = msg);

        try
        {
            await action(progress, _activeCts.Token);
        }
        catch (OperationCanceledException)
        {
            StatusBarText = "任务已取消";
            _log.Warn("App", "用户取消了当前任务。");
        }
        catch (Exception ex)
        {
            StatusBarText = $"执行出错: {ex.Message}";
            _log.Error("App", $"任务异常: {ex.Message}");
            MessageBox.Show(ex.Message, "执行出错", MessageBoxButton.OK, MessageBoxImage.Error);
        }
        finally
        {
            _activeCts?.Dispose();
            _activeCts = null;
            IsBusy = false;
            RefreshSnapshotInfo();
        }
    }

    [RelayCommand]
    private void CancelActiveTask()
    {
        _activeCts?.Cancel();
        StatusBarText = "正在取消任务...";
    }

    [RelayCommand]
    private async Task RunHealthCheckAsync()
    {
        SyncConfigFromBindings();
        StatusBarText = "正在执行环境体检...";
        try
        {
            InspectFoldersInternal();
            Health = await _orchestrator.RunHealthCheckAsync(Config);
            StatusBarText = $"环境体检完成 ({Health.CheckedAt:HH:mm:ss})";
            _log.Info("HealthCheck", $"体检完成：目录 {Health.FoldersAtTarget}/{Health.FoldersTotal} 已到位，PS7={Health.PowerShell7Version}，字体HKLM={Health.NerdFontInstalledHklm}");
        }
        catch (Exception ex)
        {
            StatusBarText = $"体检失败: {ex.Message}";
            _log.Error("HealthCheck", ex.Message);
        }
    }

    [RelayCommand]
    private void InspectFolders()
    {
        SyncConfigFromBindings();
        InspectFoldersInternal();
        StatusBarText = $"已刷新 {Folders.Count} 个 Windows 用户目录状态";
    }

    private void InspectFoldersInternal()
    {
        var inspected = _folderService.InspectFolders(TargetParentDirectory);
        Folders.Clear();
        foreach (var f in inspected)
        {
            Folders.Add(f);
        }
        RefreshSnapshotInfo();
    }

    [RelayCommand]
    private void BrowseTargetParentDirectory()
    {
        var dialog = new OpenFolderDialog
        {
            Title = "选择用户目录统一父目录（例如 D:\\__Sys_ShellFolders__）",
            Multiselect = false
        };

        if (Directory.Exists(TargetParentDirectory))
        {
            dialog.InitialDirectory = TargetParentDirectory;
        }

        if (dialog.ShowDialog() == true && !string.IsNullOrWhiteSpace(dialog.FolderName))
        {
            TargetParentDirectory = dialog.FolderName;
            InspectFolders();
            SaveConfig();
        }
    }

    [RelayCommand]
    private async Task MigrateFoldersAsync()
    {
        InspectFoldersInternal();
        int oneDriveCount = Folders.Count(f => f.IsOneDriveManaged);
        if (oneDriveCount > 0 && SkipOneDriveManaged)
        {
            MessageBox.Show(
                $"检测到 {oneDriveCount} 个目录正由 OneDrive 托管，迁移时将自动跳过这些目录以避免云同步冲突。",
                "OneDrive 保护提示",
                MessageBoxButton.OK,
                MessageBoxImage.Warning);
        }

        var confirm = MessageBox.Show(
            $"即将把所有非 OneDrive 的 Windows 标准用户目录安全迁移至：\n{TargetParentDirectory}\n\n" +
            $"• 迁移前会自动生成快照备份\n• 先安全复制旧文件（不覆盖已有文件，保留 desktop.ini）\n" +
            $"• 迁移后清理旧文件：{(CleanupOldFilesAfterMigration ? "是" : "否（保留原目录）")}\n\n确定继续吗？",
            "确认迁移用户目录",
            MessageBoxButton.YesNo,
            MessageBoxImage.Question);

        if (confirm != MessageBoxResult.Yes) return;

        await ExecuteExclusiveAsync("正在迁移用户目录...", async (progress, ct) =>
        {
            var (migrated, skipped, failed) = await _folderService.MigrateAllAsync(Folders, Config.Folders, progress, ct);
            InspectFoldersInternal();
            Health = await _orchestrator.RunHealthCheckAsync(Config, ct);
            StatusBarText = $"用户目录迁移完成：成功 {migrated}，跳过 {skipped}，失败 {failed}";
        });
    }

    [RelayCommand]
    private async Task RestoreFoldersFromSnapshotAsync()
    {
        var snap = _folderService.LoadLatestSnapshot();
        if (snap == null)
        {
            MessageBox.Show("尚未找到历史快照，无法还原。", "提示", MessageBoxButton.OK, MessageBoxImage.Information);
            return;
        }

        var confirm = MessageBox.Show(
            $"确定将用户目录系统指向还原到快照？\n快照时间: {snap.CreatedAtUtc.ToLocalTime():yyyy-MM-dd HH:mm:ss}\n原因: {snap.Reason}",
            "确认还原快照",
            MessageBoxButton.YesNo,
            MessageBoxImage.Question);

        if (confirm != MessageBoxResult.Yes) return;

        await ExecuteExclusiveAsync("正在从快照还原用户目录...", async (progress, ct) =>
        {
            var (restored, failed) = await _folderService.RestoreFromSnapshotAsync(snap, progress, ct);
            InspectFoldersInternal();
            Health = await _orchestrator.RunHealthCheckAsync(Config, ct);
            StatusBarText = $"快照还原完成：恢复 {restored} 项，失败 {failed} 项";
        });
    }

    [RelayCommand]
    private async Task RestoreFoldersToDefaultsAsync()
    {
        var confirm = MessageBox.Show(
            "确定将所有非 OneDrive 的用户目录指向还原为 Windows 默认路径 (%USERPROFILE%\\...)？\n（仅恢复系统目录指向，不会删除目标盘中的文件）",
            "确认还原 Windows 默认路径",
            MessageBoxButton.YesNo,
            MessageBoxImage.Question);

        if (confirm != MessageBoxResult.Yes) return;

        await ExecuteExclusiveAsync("正在还原 Windows 默认用户目录...", async (progress, ct) =>
        {
            var (restored, failed) = await _folderService.RestoreToWindowsDefaultsAsync(SkipOneDriveManaged, progress, ct);
            InspectFoldersInternal();
            Health = await _orchestrator.RunHealthCheckAsync(Config, ct);
            StatusBarText = $"默认路径还原完成：恢复 {restored} 项，失败 {failed} 项";
        });
    }

    [RelayCommand]
    private async Task DetectSoftwareAsync()
    {
        SyncConfigFromBindings();
        StatusBarText = "正在检测软件安装状态...";
        try
        {
            await _softwareService.DetectAllAsync(SoftwareItems, Config.Network);
            int installed = SoftwareItems.Count(s => s.Status == InstallStatus.Installed);
            StatusBarText = $"软件检测完成：{installed}/{SoftwareItems.Count} 已就绪";
        }
        catch (Exception ex)
        {
            StatusBarText = $"软件检测失败: {ex.Message}";
            _log.Error("Software", ex.Message);
        }
    }

    [RelayCommand]
    private void SelectAllSoftware()
    {
        foreach (var s in SoftwareItems) s.IsSelected = true;
        SaveConfig();
    }

    [RelayCommand]
    private void SelectCoreSoftwareOnly()
    {
        foreach (var s in SoftwareItems) s.IsSelected = s.Config.IsCoreDependency;
        SaveConfig();
    }

    [RelayCommand]
    private async Task InstallSelectedSoftwareAsync()
    {
        await ExecuteExclusiveAsync("正在安装勾选软件...", async (progress, ct) =>
        {
            var (ok, fail) = await _softwareService.InstallSelectedAsync(SoftwareItems, Config.Network, progress, ct);
            Health = await _orchestrator.RunHealthCheckAsync(Config, ct);
            StatusBarText = $"软件安装完成：成功 {ok}，失败 {fail}";
        });
    }

    [RelayCommand]
    private async Task InstallSingleSoftwareAsync(SoftwareItemViewModel? item)
    {
        if (item == null) return;
        await ExecuteExclusiveAsync($"正在安装 {item.Name}...", async (progress, ct) =>
        {
            bool ok = await _softwareService.InstallItemAsync(item, Config.Network, progress, ct);
            Health = await _orchestrator.RunHealthCheckAsync(Config, ct);
            StatusBarText = ok ? $"{item.Name} 安装完成" : $"{item.Name} 安装失败，请查看日志";
        });
    }

    [RelayCommand]
    private void AddCustomSoftware()
    {
        if (string.IsNullOrWhiteSpace(NewSwName))
        {
            MessageBox.Show("请填写软件名称。", "提示", MessageBoxButton.OK, MessageBoxImage.Warning);
            return;
        }

        if (NewSwSource == SoftwareInstallSource.Winget && string.IsNullOrWhiteSpace(NewSwWingetId))
        {
            MessageBox.Show("Winget 来源必须填写 Winget ID（例如 Microsoft.VisualStudioCode）。", "提示", MessageBoxButton.OK, MessageBoxImage.Warning);
            return;
        }

        if (NewSwSource == SoftwareInstallSource.CustomUrl && string.IsNullOrWhiteSpace(NewSwCustomUrl))
        {
            MessageBox.Show("自定义下载来源必须填写安装包直链 URL。", "提示", MessageBoxButton.OK, MessageBoxImage.Warning);
            return;
        }

        var cfg = new SoftwareItemConfig
        {
            Id = Guid.NewGuid().ToString("N")[..8],
            Name = NewSwName.Trim(),
            Category = string.IsNullOrWhiteSpace(NewSwCategory) ? "自定义软件" : NewSwCategory.Trim(),
            Description = NewSwDescription.Trim(),
            Source = NewSwSource,
            WingetId = NewSwWingetId.Trim(),
            CustomDownloadUrl = NewSwCustomUrl.Trim(),
            SilentArgs = NewSwSilentArgs.Trim(),
            DetectCommand = NewSwDetectCommand.Trim(),
            IsSelected = true
        };

        SoftwareItems.Add(new SoftwareItemViewModel(cfg));
        SaveConfig();

        NewSwName = string.Empty;
        NewSwWingetId = string.Empty;
        NewSwCustomUrl = string.Empty;
        NewSwDetectCommand = string.Empty;
        NewSwDescription = string.Empty;

        StatusBarText = $"已添加自定义软件: {cfg.Name}";
        _log.Info("Software", $"新增自定义软件至清单: {cfg.Name}");
    }

    [RelayCommand]
    private void RemoveSoftware(SoftwareItemViewModel? item)
    {
        if (item == null) return;
        SoftwareItems.Remove(item);
        SaveConfig();
        StatusBarText = $"已从清单移除: {item.Name}";
    }

    [RelayCommand]
    private async Task DetectAiCliAsync()
    {
        SyncConfigFromBindings();
        StatusBarText = "正在检测 AI 编程 CLI 安装状态...";
        try
        {
            await _aiCliService.DetectAllAsync(AiCliItems);
            int installed = AiCliItems.Count(t => t.Status == InstallStatus.Installed);
            StatusBarText = $"AI CLI 检测完成：{installed}/{AiCliItems.Count} 已就绪";
        }
        catch (Exception ex)
        {
            StatusBarText = $"AI CLI 检测失败: {ex.Message}";
            _log.Error("AiCli", ex.Message);
        }
    }

    [RelayCommand]
    private async Task InstallSelectedAiCliAsync()
    {
        await ExecuteExclusiveAsync("正在通过 PowerShell 安装已勾选 AI CLI...", async (progress, ct) =>
        {
            var (ok, fail) = await _aiCliService.InstallSelectedAsync(AiCliItems, Config.Network, progress, ct);
            StatusBarText = $"AI CLI 安装完成：成功 {ok}，失败 {fail}（重开终端刷新 PATH）";
        });
    }

    [RelayCommand]
    private async Task InstallSingleAiCliAsync(AiCliItemViewModel? item)
    {
        if (item == null) return;
        await ExecuteExclusiveAsync($"正在通过 PowerShell 安装 {item.Name}...", async (progress, ct) =>
        {
            bool ok = await _aiCliService.InstallOneAsync(item, Config.Network, progress, ct);
            StatusBarText = ok ? $"{item.Name} 安装完成（重开终端生效）" : $"{item.Name} 安装失败，请查看日志";
        });
    }

    [RelayCommand]
    private void CopyAiCliCommand(AiCliItemViewModel? item)
    {
        if (item == null || string.IsNullOrWhiteSpace(item.InstallCommand)) return;
        Clipboard.SetText(item.InstallCommand.Trim());
        StatusBarText = $"已复制 {item.Name} PowerShell 安装命令";
    }

    [RelayCommand]
    private void CopyAlternativeAiCliCommand(AiCliItemViewModel? item)
    {
        if (item == null || string.IsNullOrWhiteSpace(item.AlternativeCommand)) return;
        Clipboard.SetText(item.AlternativeCommand.Trim());
        StatusBarText = $"已复制 {item.Name} {item.AlternativeLabel} 命令";
    }

    [RelayCommand]
    private void UseAlternativeAiCliCommand(AiCliItemViewModel? item)
    {
        if (item == null || string.IsNullOrWhiteSpace(item.AlternativeCommand)) return;
        item.InstallCommand = item.AlternativeCommand;
        SaveConfig();
        StatusBarText = $"已将 {item.Name} 安装命令切换为 {item.AlternativeLabel}";
    }

    [RelayCommand]
    private void OpenAiCliInTerminal(AiCliItemViewModel? item)
    {
        if (item == null) return;
        try
        {
            SyncConfigFromBindings();
            _aiCliService.OpenInExternalPowerShell(item, Config.Network);
            StatusBarText = $"已在新 PowerShell 窗口启动 {item.Name} 安装命令";
        }
        catch (Exception ex)
        {
            MessageBox.Show(ex.Message, "打开终端失败", MessageBoxButton.OK, MessageBoxImage.Error);
        }
    }

    [RelayCommand]
    private void CopyAllAiCliCommands()
    {
        var selected = AiCliItems
            .Where(t => t.IsSelected && !string.IsNullOrWhiteSpace(t.InstallCommand))
            .ToList();

        if (selected.Count == 0)
        {
            MessageBox.Show("请至少勾选一个 AI CLI 工具。", "提示", MessageBoxButton.OK, MessageBoxImage.Information);
            return;
        }

        string script = string.Join(
            Environment.NewLine + Environment.NewLine,
            selected.Select(t => $"# {t.Name}{Environment.NewLine}{t.InstallCommand.Trim()}"));
        Clipboard.SetText(script);
        StatusBarText = $"已复制 {selected.Count} 条 AI CLI PowerShell 安装命令到剪贴板";
    }

    [RelayCommand]
    private async Task ResetAiCliDefaultsAsync()
    {
        var defaults = AiCliService.CreateDefaultTools();
        AiCliItems.Clear();
        foreach (var tool in defaults)
        {
            AiCliItems.Add(new AiCliItemViewModel(tool));
        }

        SaveConfig();
        await DetectAiCliAsync();
        StatusBarText = "已恢复 Antigravity / Codex / Claude Code 默认 PowerShell 安装命令";
    }

    [RelayCommand]
    private async Task RunSelectedTerminalStepsAsync()
    {
        await ExecuteExclusiveAsync("正在执行终端美化步骤...", async (progress, ct) =>
        {
            var (ok, fail) = await _terminalService.ExecuteSelectedStepsAsync(TerminalSteps, Config.Terminal, Config.Network, progress, ct);
            Health = await _orchestrator.RunHealthCheckAsync(Config, ct);
            StatusBarText = $"终端美化完成：成功 {ok}，失败 {fail}（完全关闭并重开 Windows Terminal 生效）";
        });
    }

    [RelayCommand]
    private async Task RunSingleTerminalStepAsync(TerminalStepItem? step)
    {
        if (step == null) return;
        await ExecuteExclusiveAsync($"正在执行: {step.Title}", async (progress, ct) =>
        {
            bool ok = await _terminalService.ExecuteStepAsync(step, Config.Terminal, Config.Network, progress, ct);
            Health = await _orchestrator.RunHealthCheckAsync(Config, ct);
            StatusBarText = ok ? $"{step.Title} 完成" : $"{step.Title} 失败，请查看日志";
        });
    }

    [RelayCommand]
    private async Task RunOneClickPipelineAsync()
    {
        InspectFoldersInternal();
        var confirm = MessageBox.Show(
            $"即将按严格依赖顺序一键执行全部已选配置：\n" +
            $"1. 用户目录迁移至 {TargetParentDirectory}\n" +
            $"2. 安装核心基础 (PowerShell 7 最新稳定版 / WT / Git)\n" +
            $"3. 安装终端美化 CLI 工具与运行时\n" +
            $"4. 拉取 wocowterm-settings 到 {ResolvedLocalRepoPath} 并部署字体/主题/Profile/WT 默认配置（预设: {PromptPreset}）\n" +
            $"5. 安装清单中其余开发工具与自定义软件（含 GitHub CLI 等）\n\n确定开始一键执行吗？",
            "一键全自动配置确认",
            MessageBoxButton.YesNo,
            MessageBoxImage.Question);

        if (confirm != MessageBoxResult.Yes) return;

        await ExecuteExclusiveAsync("正在执行一键全自动配置...", async (progress, ct) =>
        {
            string summary = await _orchestrator.RunFullPipelineAsync(Config, Folders, SoftwareItems, TerminalSteps, progress, ct);
            InspectFoldersInternal();
            await _softwareService.DetectAllAsync(SoftwareItems, Config.Network, ct);
            Health = await _orchestrator.RunHealthCheckAsync(Config, ct);
            StatusBarText = summary;
            MessageBox.Show(
                $"{summary}\n\n提示：请完全关闭所有 Windows Terminal 窗口后重新打开，以刷新 PATH 并体验美化后的 PowerShell 7 终端。",
                "执行完成",
                MessageBoxButton.OK,
                MessageBoxImage.Information);
        });
    }

    [RelayCommand]
    private void SaveConfig()
    {
        SyncConfigFromBindings();
        _configService.Save(Config);
        StatusBarText = $"已保存配置 -> {ConfigFilePath}";
        _log.Info("Config", $"配置已保存至 {ConfigFilePath}");
    }

    [RelayCommand]
    private void ExportConfig()
    {
        SyncConfigFromBindings();
        var dlg = new SaveFileDialog
        {
            Title = "导出 WocowWinDevSettings 配置",
            Filter = "JSON 配置文件 (*.json)|*.json",
            FileName = "wocow-config.json"
        };

        if (dlg.ShowDialog() == true)
        {
            _configService.ExportTo(dlg.FileName, Config);
            StatusBarText = $"已导出配置 -> {dlg.FileName}";
            _log.Success("Config", $"配置已导出至 {dlg.FileName}");
        }
    }

    [RelayCommand]
    private async Task ImportConfigAsync()
    {
        var dlg = new OpenFileDialog
        {
            Title = "导入 WocowWinDevSettings 配置",
            Filter = "JSON 配置文件 (*.json)|*.json"
        };

        if (dlg.ShowDialog() == true)
        {
            try
            {
                var imported = _configService.ImportFrom(dlg.FileName);
                LoadFromConfig(imported);
                await RunHealthCheckAsync();
                await DetectSoftwareAsync();
                await DetectAiCliAsync();
                StatusBarText = $"已导入配置 <- {dlg.FileName}";
                _log.Success("Config", $"已导入配置: {dlg.FileName}");
            }
            catch (Exception ex)
            {
                MessageBox.Show($"导入失败: {ex.Message}", "错误", MessageBoxButton.OK, MessageBoxImage.Error);
            }
        }
    }

    [RelayCommand]
    private async Task TestGitHubDnsAsync()
    {
        StatusBarText = "正在检测 GitHub DNS 解析...";
        var (hijacked, detail) = await _networkFactory.CheckGitHubDnsAsync();
        Health.GitHubDnsHijacked = hijacked;
        Health.GitHubDnsDetail = detail;
        OnPropertyChanged(nameof(Health));

        if (hijacked)
        {
            _log.Warn("Network", detail);
            MessageBox.Show(detail + "\n\n建议检查 C:\\Windows\\System32\\drivers\\etc\\hosts 中的 Steam++/Watt Toolkit 残留记录。",
                "GitHub DNS 告警", MessageBoxButton.OK, MessageBoxImage.Warning);
        }
        else
        {
            _log.Success("Network", $"GitHub DNS 检测: {detail}");
        }
        StatusBarText = $"GitHub DNS: {detail}";
    }

    [RelayCommand]
    private void OpenBackupsFolder() => OpenExplorerFolder(BackupsDirectory);

    [RelayCommand]
    private void OpenLogsFolder() => OpenExplorerFolder(LogsDirectory);

    [RelayCommand]
    private void ClearLogs() => _log.Clear();

    [RelayCommand]
    private void CopyAllLogs()
    {
        string text = string.Join(Environment.NewLine, LogEntries.Select(e => e.Formatted));
        Clipboard.SetText(text);
        StatusBarText = $"已复制 {LogEntries.Count} 条日志到剪贴板";
    }

    private static void OpenExplorerFolder(string path)
    {
        Directory.CreateDirectory(path);
        Process.Start(new ProcessStartInfo("explorer.exe", $"\"{path}\"") { UseShellExecute = true });
    }
}
