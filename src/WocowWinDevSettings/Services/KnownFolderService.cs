using System.IO;
using System.Text;
using System.Text.Json;
using WocowWinDevSettings.Interop;
using WocowWinDevSettings.Models;

namespace WocowWinDevSettings.Services;

public sealed class KnownFolderService
{
    private static readonly UTF8Encoding Utf8NoBom = new(false);

    public static readonly IReadOnlyList<KnownFolderDefinition> AllDefinitions =
    [
        new("Desktop", "桌面", "Desktop", KnownFolderNative.Desktop),
        new("Documents", "文档", "Documents", KnownFolderNative.Documents),
        new("Downloads", "下载", "Downloads", KnownFolderNative.Downloads),
        new("Pictures", "图片", "Pictures", KnownFolderNative.Pictures),
        new("Music", "音乐", "Music", KnownFolderNative.Music),
        new("Videos", "视频", "Videos", KnownFolderNative.Videos),
        new("Favorites", "收藏夹", "Favorites", KnownFolderNative.Favorites),
        new("Links", "链接", "Links", KnownFolderNative.Links),
        new("SavedGames", "保存的游戏", "Saved Games", KnownFolderNative.SavedGames),
        new("Contacts", "联系人", "Contacts", KnownFolderNative.Contacts),
        new("Searches", "搜索", "Searches", KnownFolderNative.Searches),
        new("Objects3D", "3D 对象", "3D Objects", KnownFolderNative.Objects3D)
    ];

    private readonly ConfigService _configService;
    private readonly LogService _log;

    public KnownFolderService(ConfigService configService, LogService log)
    {
        _configService = configService;
        _log = log;
    }

    public static bool IsOneDrivePath(string? path, IEnumerable<string>? oneDriveRoots = null)
    {
        if (string.IsNullOrWhiteSpace(path))
        {
            return false;
        }

        string normalized = NormalizePath(path);
        var roots = oneDriveRoots ?? GetEnvironmentOneDriveRoots();

        foreach (string root in roots)
        {
            if (string.IsNullOrWhiteSpace(root)) continue;
            string normRoot = NormalizePath(root);
            if (normalized.Equals(normRoot, StringComparison.OrdinalIgnoreCase) ||
                normalized.StartsWith(normRoot + Path.DirectorySeparatorChar, StringComparison.OrdinalIgnoreCase))
            {
                return true;
            }
        }

        // Heuristic fallback: path segment starting with OneDrive (e.g. C:\Users\foo\OneDrive - Company\Documents)
        string[] segments = normalized.Split(Path.DirectorySeparatorChar, StringSplitOptions.RemoveEmptyEntries);
        return segments.Any(s =>
            s.Equals("OneDrive", StringComparison.OrdinalIgnoreCase) ||
            s.StartsWith("OneDrive ", StringComparison.OrdinalIgnoreCase) ||
            s.StartsWith("OneDrive-", StringComparison.OrdinalIgnoreCase));
    }

    private static IEnumerable<string> GetEnvironmentOneDriveRoots()
    {
        foreach (string varName in new[] { "OneDrive", "OneDriveConsumer", "OneDriveCommercial" })
        {
            string? val = Environment.GetEnvironmentVariable(varName);
            if (!string.IsNullOrWhiteSpace(val))
            {
                yield return val;
            }
        }
    }

    public List<KnownFolderItem> InspectFolders(string targetParentDirectory)
    {
        var items = new List<KnownFolderItem>(AllDefinitions.Count);
        string expandedParent = Environment.ExpandEnvironmentVariables(targetParentDirectory ?? string.Empty).Trim();

        foreach (var def in AllDefinitions)
        {
            var item = new KnownFolderItem(def);
            string current = KnownFolderNative.GetPath(def.FolderId) ?? string.Empty;
            string target = string.IsNullOrWhiteSpace(expandedParent)
                ? string.Empty
                : Path.Combine(expandedParent, def.SubFolderName);

            item.CurrentPath = current;
            item.TargetPath = target;
            item.IsOneDriveManaged = IsOneDrivePath(current);

            if (string.IsNullOrWhiteSpace(current))
            {
                item.Status = FolderStatus.Failed;
                item.StatusMessage = "无法读取当前路径";
            }
            else if (item.IsOneDriveManaged)
            {
                item.Status = FolderStatus.OneDriveSkipped;
                item.StatusMessage = "OneDrive 托管（将跳过以防同步冲突）";
            }
            else if (!string.IsNullOrWhiteSpace(target) && PathsEqual(current, target))
            {
                item.Status = FolderStatus.AlreadyAtTarget;
                item.StatusMessage = "已在目标路径";
            }
            else
            {
                item.Status = FolderStatus.NeedsMigration;
                item.StatusMessage = "待迁移";
            }

            items.Add(item);
        }

        return items;
    }

    public KnownFolderSnapshot SaveSnapshot(string reason)
    {
        var snapshot = new KnownFolderSnapshot
        {
            CreatedAtUtc = DateTime.UtcNow,
            Reason = reason
        };

        foreach (var def in AllDefinitions)
        {
            string? path = KnownFolderNative.GetPath(def.FolderId);
            if (!string.IsNullOrWhiteSpace(path))
            {
                snapshot.FolderPaths[def.Key] = path;
            }
        }

        Directory.CreateDirectory(_configService.BackupsDirectory);
        string json = JsonSerializer.Serialize(snapshot, ConfigService.JsonOptions);

        string timestamped = Path.Combine(_configService.BackupsDirectory, $"folders-snapshot-{DateTime.Now:yyyyMMdd-HHmmss}.json");
        string latest = Path.Combine(_configService.BackupsDirectory, "folders-snapshot-latest.json");

        File.WriteAllText(timestamped, json, Utf8NoBom);
        File.WriteAllText(latest, json, Utf8NoBom);
        _log.Info("KnownFolders", $"已保存目录快照 -> {timestamped}");
        return snapshot;
    }

    public KnownFolderSnapshot? LoadLatestSnapshot()
    {
        string latest = Path.Combine(_configService.BackupsDirectory, "folders-snapshot-latest.json");
        if (!File.Exists(latest))
        {
            return null;
        }

        string json = File.ReadAllText(latest, Utf8NoBom);
        return JsonSerializer.Deserialize<KnownFolderSnapshot>(json, ConfigService.JsonOptions);
    }

    public async Task<(int Migrated, int Skipped, int Failed)> MigrateAllAsync(
        IReadOnlyList<KnownFolderItem> folders,
        FolderSettingsConfig settings,
        IProgress<string>? progress = null,
        CancellationToken ct = default)
    {
        string parentDir = Environment.ExpandEnvironmentVariables(settings.TargetParentDirectory).Trim();
        if (string.IsNullOrWhiteSpace(parentDir) || !Path.IsPathRooted(parentDir))
        {
            throw new ArgumentException("请指定有效的绝对路径作为目标父目录（例如 D:\\__Sys_ShellFolders__）。");
        }

        string? rootDrive = Path.GetPathRoot(parentDir);
        if (string.IsNullOrWhiteSpace(rootDrive) || !Directory.Exists(rootDrive))
        {
            throw new DirectoryNotFoundException($"目标磁盘不存在: {rootDrive}");
        }

        Directory.CreateDirectory(parentDir);
        SaveSnapshot("BeforeMigration");

        int migrated = 0;
        int skipped = 0;
        int failed = 0;

        await Task.Run(() =>
        {
            foreach (var item in folders)
            {
                ct.ThrowIfCancellationRequested();

                string current = KnownFolderNative.GetPath(item.FolderId) ?? item.CurrentPath;
                string target = Path.Combine(parentDir, item.SubFolderName);
                item.TargetPath = target;

                if (string.IsNullOrWhiteSpace(current))
                {
                    item.Status = FolderStatus.Failed;
                    item.StatusMessage = "无法读取原路径";
                    failed++;
                    continue;
                }

                if (IsOneDrivePath(current) && settings.SkipOneDriveManaged)
                {
                    item.IsOneDriveManaged = true;
                    item.Status = FolderStatus.OneDriveSkipped;
                    item.StatusMessage = "已跳过（OneDrive 托管）";
                    _log.Warn("KnownFolders", $"跳过 [{item.DisplayName}]：当前路径在 OneDrive 下 ({current})");
                    skipped++;
                    continue;
                }

                if (PathsEqual(current, target))
                {
                    item.Status = FolderStatus.AlreadyAtTarget;
                    item.StatusMessage = "已在目标路径";
                    skipped++;
                    continue;
                }

                try
                {
                    progress?.Report($"正在迁移 [{item.DisplayName}] -> {target}");
                    _log.Info("KnownFolders", $"开始迁移 [{item.DisplayName}]: {current} -> {target}");

                    Directory.CreateDirectory(target);

                    bool canCopy = Directory.Exists(current) && !IsSubPathOf(target, current) && !IsSubPathOf(current, target);
                    var copiedFiles = new List<string>();
                    if (canCopy)
                    {
                        copiedFiles = SafeCopyDirectory(current, target, ct);
                        _log.Info("KnownFolders", $"[{item.DisplayName}] 安全复制完成，共复制 {copiedFiles.Count} 个文件");
                    }

                    KnownFolderNative.SetPath(item.FolderId, target);
                    KnownFolderNative.NotifyShellChanged(target);

                    if (settings.CleanupOldFilesAfterMigration && canCopy && copiedFiles.Count > 0)
                    {
                        int removed = CleanupCopiedFiles(current, target, copiedFiles);
                        _log.Info("KnownFolders", $"[{item.DisplayName}] 已按选项清理旧文件 {removed} 个");
                    }

                    item.CurrentPath = target;
                    item.Status = FolderStatus.Migrated;
                    item.StatusMessage = $"迁移成功（复制 {copiedFiles.Count} 文件）";
                    _log.Success("KnownFolders", $"[{item.DisplayName}] 已重定向至 {target}");
                    migrated++;
                }
                catch (Exception ex)
                {
                    item.Status = FolderStatus.Failed;
                    item.StatusMessage = $"失败: {ex.Message}";
                    _log.Error("KnownFolders", $"[{item.DisplayName}] 迁移失败: {ex.Message}");
                    failed++;
                }
            }

            KnownFolderNative.NotifyShellChanged(parentDir);
        }, ct);

        return (migrated, skipped, failed);
    }

    public async Task<(int Restored, int Failed)> RestoreFromSnapshotAsync(
        KnownFolderSnapshot snapshot,
        IProgress<string>? progress = null,
        CancellationToken ct = default)
    {
        SaveSnapshot("BeforeRestoreSnapshot");
        return await RestoreMapAsync(snapshot.FolderPaths, progress, ct);
    }

    public async Task<(int Restored, int Failed)> RestoreToWindowsDefaultsAsync(
        bool skipOneDrive,
        IProgress<string>? progress = null,
        CancellationToken ct = default)
    {
        SaveSnapshot("BeforeRestoreDefaults");
        string userProfile = Environment.GetFolderPath(Environment.SpecialFolder.UserProfile);
        var defaultMap = new Dictionary<string, string>(StringComparer.OrdinalIgnoreCase);

        foreach (var def in AllDefinitions)
        {
            string? current = KnownFolderNative.GetPath(def.FolderId);
            if (skipOneDrive && IsOneDrivePath(current))
            {
                _log.Warn("KnownFolders", $"还原默认时跳过 OneDrive 托管目录 [{def.DisplayName}]");
                continue;
            }

            defaultMap[def.Key] = Path.Combine(userProfile, def.SubFolderName);
        }

        return await RestoreMapAsync(defaultMap, progress, ct);
    }

    private async Task<(int Restored, int Failed)> RestoreMapAsync(
        Dictionary<string, string> targetMap,
        IProgress<string>? progress,
        CancellationToken ct)
    {
        int restored = 0;
        int failed = 0;

        await Task.Run(() =>
        {
            foreach (var def in AllDefinitions)
            {
                ct.ThrowIfCancellationRequested();
                if (!targetMap.TryGetValue(def.Key, out string? targetPath) || string.IsNullOrWhiteSpace(targetPath))
                {
                    continue;
                }

                string? current = KnownFolderNative.GetPath(def.FolderId);
                if (!string.IsNullOrWhiteSpace(current) && PathsEqual(current, targetPath))
                {
                    continue;
                }

                try
                {
                    progress?.Report($"正在还原 [{def.DisplayName}] -> {targetPath}");
                    Directory.CreateDirectory(targetPath);
                    KnownFolderNative.SetPath(def.FolderId, targetPath);
                    KnownFolderNative.NotifyShellChanged(targetPath);
                    _log.Success("KnownFolders", $"已还原 [{def.DisplayName}] 指向 -> {targetPath}");
                    restored++;
                }
                catch (Exception ex)
                {
                    _log.Error("KnownFolders", $"还原 [{def.DisplayName}] 失败: {ex.Message}");
                    failed++;
                }
            }

            KnownFolderNative.NotifyShellChanged();
        }, ct);

        return (restored, failed);
    }

    /// <summary>
    /// Recursively copies files from sourceDir to targetDir without overwriting existing files at target.
    /// Preserves desktop.ini and skips reparse points (junctions/symlinks) to prevent infinite loops.
    /// </summary>
    public static List<string> SafeCopyDirectory(string sourceDir, string targetDir, CancellationToken ct = default)
    {
        var copiedRelativePaths = new List<string>();
        Directory.CreateDirectory(targetDir);

        var stack = new Stack<(string Src, string Dst)>();
        stack.Push((sourceDir, targetDir));

        while (stack.Count > 0)
        {
            ct.ThrowIfCancellationRequested();
            var (curSrc, curDst) = stack.Pop();
            Directory.CreateDirectory(curDst);

            IEnumerable<string> files;
            try
            {
                files = Directory.EnumerateFiles(curSrc);
            }
            catch
            {
                continue;
            }

            foreach (string srcFile in files)
            {
                ct.ThrowIfCancellationRequested();
                string fileName = Path.GetFileName(srcFile);
                string dstFile = Path.Combine(curDst, fileName);

                try
                {
                    if (File.Exists(dstFile))
                    {
                        // Never overwrite existing file at destination to guarantee zero data loss.
                        continue;
                    }

                    File.Copy(srcFile, dstFile, overwrite: false);
                    // Preserve hidden/system attributes for desktop.ini so Explorer shows localized Chinese folder names.
                    if (fileName.Equals("desktop.ini", StringComparison.OrdinalIgnoreCase))
                    {
                        File.SetAttributes(dstFile, File.GetAttributes(srcFile));
                        var dstDirInfo = new DirectoryInfo(curDst);
                        dstDirInfo.Attributes |= FileAttributes.ReadOnly;
                    }

                    copiedRelativePaths.Add(Path.GetRelativePath(sourceDir, srcFile));
                }
                catch
                {
                    // Skip locked/unreadable individual files without aborting the rest of migration.
                }
            }

            IEnumerable<string> subDirs;
            try
            {
                subDirs = Directory.EnumerateDirectories(curSrc);
            }
            catch
            {
                continue;
            }

            foreach (string subDir in subDirs)
            {
                try
                {
                    var attrs = File.GetAttributes(subDir);
                    if ((attrs & FileAttributes.ReparsePoint) != 0)
                    {
                        // Skip symlinks/junctions safely.
                        continue;
                    }

                    string dirName = Path.GetFileName(subDir);
                    stack.Push((subDir, Path.Combine(curDst, dirName)));
                }
                catch
                {
                    // Skip inaccessible directory.
                }
            }
        }

        return copiedRelativePaths;
    }

    private static int CleanupCopiedFiles(string sourceDir, string targetDir, IReadOnlyList<string> copiedRelativePaths)
    {
        int removed = 0;
        foreach (string rel in copiedRelativePaths)
        {
            if (Path.GetFileName(rel).Equals("desktop.ini", StringComparison.OrdinalIgnoreCase))
            {
                continue;
            }

            string srcFile = Path.Combine(sourceDir, rel);
            string dstFile = Path.Combine(targetDir, rel);
            try
            {
                if (File.Exists(srcFile) && File.Exists(dstFile) &&
                    new FileInfo(srcFile).Length == new FileInfo(dstFile).Length)
                {
                    File.Delete(srcFile);
                    removed++;
                }
            }
            catch
            {
                // Ignore locked files during optional cleanup.
            }
        }
        return removed;
    }

    public static string NormalizePath(string path)
    {
        return Path.GetFullPath(path.Trim()).TrimEnd(Path.DirectorySeparatorChar, Path.AltDirectorySeparatorChar);
    }

    public static bool PathsEqual(string a, string b)
    {
        try
        {
            return NormalizePath(a).Equals(NormalizePath(b), StringComparison.OrdinalIgnoreCase);
        }
        catch
        {
            return string.Equals(a?.Trim(), b?.Trim(), StringComparison.OrdinalIgnoreCase);
        }
    }

    public static bool IsSubPathOf(string candidateChild, string potentialParent)
    {
        try
        {
            string child = NormalizePath(candidateChild);
            string parent = NormalizePath(potentialParent);
            return child.StartsWith(parent + Path.DirectorySeparatorChar, StringComparison.OrdinalIgnoreCase);
        }
        catch
        {
            return false;
        }
    }
}
