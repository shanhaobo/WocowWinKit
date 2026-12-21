using CommunityToolkit.Mvvm.ComponentModel;

namespace WocowWinDevSettings.Models;

public sealed record KnownFolderDefinition(
    string Key,
    string DisplayName,
    string SubFolderName,
    Guid FolderId);

public enum FolderStatus
{
    Pending,
    AlreadyAtTarget,
    NeedsMigration,
    OneDriveSkipped,
    Migrated,
    Failed
}

public partial class KnownFolderItem : ObservableObject
{
    public KnownFolderDefinition Definition { get; }

    public KnownFolderItem(KnownFolderDefinition definition)
    {
        Definition = definition;
    }

    public string Key => Definition.Key;
    public string DisplayName => Definition.DisplayName;
    public string SubFolderName => Definition.SubFolderName;
    public Guid FolderId => Definition.FolderId;

    [ObservableProperty]
    private string _currentPath = string.Empty;

    [ObservableProperty]
    private string _targetPath = string.Empty;

    [ObservableProperty]
    private bool _isOneDriveManaged;

    [ObservableProperty]
    private FolderStatus _status = FolderStatus.Pending;

    [ObservableProperty]
    private string _statusMessage = "待检测";
}

public sealed class KnownFolderSnapshot
{
    public DateTime CreatedAtUtc { get; set; } = DateTime.UtcNow;
    public string Reason { get; set; } = "BeforeMigration";
    public Dictionary<string, string> FolderPaths { get; set; } = new(StringComparer.OrdinalIgnoreCase);
}
