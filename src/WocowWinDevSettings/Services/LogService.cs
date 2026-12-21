using System.Collections.ObjectModel;
using System.IO;
using System.Text;
using System.Windows;
using WocowWinDevSettings.Models;

namespace WocowWinDevSettings.Services;

public sealed class LogService
{
    private readonly object _fileLock = new();
    private readonly string _logDir;

    public ObservableCollection<LogEntry> Entries { get; } = [];
    public event Action<LogEntry>? EntryAdded;

    public LogService(string? baseDir = null)
    {
        _logDir = Path.Combine(baseDir ?? AppContext.BaseDirectory, "logs");
        Directory.CreateDirectory(_logDir);
    }

    public string LogDirectory => _logDir;

    public void Info(string source, string message) => Write(LogLevel.Info, source, message);
    public void Success(string source, string message) => Write(LogLevel.Success, source, message);
    public void Warn(string source, string message) => Write(LogLevel.Warning, source, message);
    public void Error(string source, string message) => Write(LogLevel.Error, source, message);

    public void Write(LogLevel level, string source, string message)
    {
        var entry = new LogEntry(DateTime.Now, level, source, message);

        try
        {
            string logFile = Path.Combine(_logDir, $"wocow-{DateTime.Now:yyyyMMdd}.log");
            lock (_fileLock)
            {
                File.AppendAllText(logFile, entry.Formatted + Environment.NewLine, new UTF8Encoding(false));
            }
        }
        catch
        {
            // Never crash application due to file log write failure.
        }

        var dispatcher = Application.Current?.Dispatcher;
        if (dispatcher != null && !dispatcher.CheckAccess())
        {
            dispatcher.BeginInvoke(() =>
            {
                AppendToCollection(entry);
            });
        }
        else
        {
            AppendToCollection(entry);
        }

        EntryAdded?.Invoke(entry);
    }

    private void AppendToCollection(LogEntry entry)
    {
        Entries.Add(entry);
        const int maxUiEntries = 2000;
        if (Entries.Count > maxUiEntries)
        {
            Entries.RemoveAt(0);
        }
    }

    public void Clear()
    {
        var dispatcher = Application.Current?.Dispatcher;
        if (dispatcher != null && !dispatcher.CheckAccess())
        {
            dispatcher.Invoke(() => Entries.Clear());
        }
        else
        {
            Entries.Clear();
        }
    }
}
