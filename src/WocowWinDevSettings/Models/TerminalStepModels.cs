using CommunityToolkit.Mvvm.ComponentModel;

namespace WocowWinDevSettings.Models;

public enum TerminalStepId
{
    SyncRepo,
    InstallNerdFontHklm,
    InstallPowerShellModules,
    DeployConfigFiles,
    ConfigureGitDelta,
    ConfigureWindowsTerminal
}

public enum StepState
{
    Idle,
    Running,
    Completed,
    Warning,
    Failed,
    Skipped
}

public partial class TerminalStepItem : ObservableObject
{
    public TerminalStepId Id { get; }
    public string Title { get; }
    public string Description { get; }

    public TerminalStepItem(TerminalStepId id, string title, string description)
    {
        Id = id;
        Title = title;
        Description = description;
    }

    [ObservableProperty]
    private bool _isSelected = true;

    [ObservableProperty]
    private StepState _state = StepState.Idle;

    [ObservableProperty]
    private string _statusMessage = "待执行";
}
