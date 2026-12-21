using System.Diagnostics;
using System.IO;
using System.Text;
using Microsoft.Win32;

namespace WocowWinDevSettings.Services;

public sealed record ProcessResult(int ExitCode, string StandardOutput, string StandardError)
{
    public bool Success => ExitCode == 0;
}

public sealed class ProcessRunner
{
    private readonly LogService _log;

    public ProcessRunner(LogService log)
    {
        _log = log;
    }

    public async Task<ProcessResult> RunAsync(
        string fileName,
        string arguments,
        string? workingDirectory = null,
        string? logSource = null,
        bool streamToLog = true,
        Dictionary<string, string>? extraEnv = null,
        CancellationToken ct = default)
    {
        var psi = new ProcessStartInfo
        {
            FileName = fileName,
            Arguments = arguments,
            WorkingDirectory = string.IsNullOrWhiteSpace(workingDirectory) ? Environment.CurrentDirectory : workingDirectory,
            RedirectStandardOutput = true,
            RedirectStandardError = true,
            UseShellExecute = false,
            CreateNoWindow = true,
            StandardOutputEncoding = Encoding.UTF8,
            StandardErrorEncoding = Encoding.UTF8
        };

        if (extraEnv != null)
        {
            foreach (var kv in extraEnv)
            {
                psi.Environment[kv.Key] = kv.Value;
            }
        }

        var stdout = new StringBuilder();
        var stderr = new StringBuilder();

        using var process = new Process { StartInfo = psi, EnableRaisingEvents = true };

        process.OutputDataReceived += (_, e) =>
        {
            if (e.Data == null) return;
            stdout.AppendLine(e.Data);
            if (streamToLog && !string.IsNullOrWhiteSpace(e.Data))
            {
                _log.Info(logSource ?? Path.GetFileNameWithoutExtension(fileName), e.Data);
            }
        };

        process.ErrorDataReceived += (_, e) =>
        {
            if (e.Data == null) return;
            stderr.AppendLine(e.Data);
            if (streamToLog && !string.IsNullOrWhiteSpace(e.Data))
            {
                _log.Warn(logSource ?? Path.GetFileNameWithoutExtension(fileName), e.Data);
            }
        };

        process.Start();
        process.BeginOutputReadLine();
        process.BeginErrorReadLine();

        try
        {
            await process.WaitForExitAsync(ct);
        }
        catch (OperationCanceledException)
        {
            try
            {
                if (!process.HasExited)
                {
                    process.Kill(entireProcessTree: true);
                }
            }
            catch
            {
                // Ignore kill errors.
            }
            throw;
        }

        return new ProcessResult(process.ExitCode, stdout.ToString().Trim(), stderr.ToString().Trim());
    }

    /// <summary>
    /// Runs a process with UAC elevation (Verb = "runas") when Administrator privileges are required (e.g. MSI or HKLM fonts).
    /// </summary>
    public async Task<int> RunElevatedAsync(
        string fileName,
        string arguments,
        string? workingDirectory = null,
        CancellationToken ct = default)
    {
        var psi = new ProcessStartInfo
        {
            FileName = fileName,
            Arguments = arguments,
            WorkingDirectory = string.IsNullOrWhiteSpace(workingDirectory) ? Environment.CurrentDirectory : workingDirectory,
            UseShellExecute = true,
            Verb = "runas",
            WindowStyle = ProcessWindowStyle.Hidden
        };

        using var process = Process.Start(psi)
                            ?? throw new InvalidOperationException($"无法以管理员权限启动进程: {fileName}");
        await process.WaitForExitAsync(ct);
        return process.ExitCode;
    }

    /// <summary>
    /// Refreshes the current process PATH from Machine and User registry keys so newly installed CLI tools are found immediately.
    /// </summary>
    public static void RefreshProcessPath()
    {
        try
        {
            string? machinePath = Registry.LocalMachine
                .OpenSubKey(@"SYSTEM\CurrentControlSet\Control\Session Manager\Environment")
                ?.GetValue("Path", string.Empty, RegistryValueOptions.DoNotExpandEnvironmentNames) as string;

            string? userPath = Registry.CurrentUser
                .OpenSubKey(@"Environment")
                ?.GetValue("Path", string.Empty, RegistryValueOptions.DoNotExpandEnvironmentNames) as string;

            string combined = string.Join(";",
                new[] { machinePath, userPath }
                    .Where(p => !string.IsNullOrWhiteSpace(p))
                    .Select(p => Environment.ExpandEnvironmentVariables(p!)));

            if (!string.IsNullOrWhiteSpace(combined))
            {
                Environment.SetEnvironmentVariable("PATH", combined, EnvironmentVariableTarget.Process);
            }
        }
        catch
        {
            // Ignore registry access failures.
        }
    }

    public static string? FindExecutable(string commandName)
    {
        if (string.IsNullOrWhiteSpace(commandName))
        {
            return null;
        }

        // Known well-known installation paths checked first for critical tools
        var wellKnown = commandName.ToLowerInvariant() switch
        {
            "pwsh" => new[]
            {
                @"C:\Program Files\PowerShell\7\pwsh.exe",
                Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ProgramFiles), "PowerShell", "7", "pwsh.exe")
            },
            "git" => new[]
            {
                @"C:\Program Files\Git\cmd\git.exe",
                @"C:\Program Files\Git\bin\git.exe"
            },
            "gh" => new[]
            {
                @"C:\Program Files\GitHub CLI\gh.exe",
                Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ProgramFiles), "GitHub CLI", "gh.exe"),
                Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ProgramFilesX86), "GitHub CLI", "gh.exe")
            },
            "agy" => new[]
            {
                Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), "agy", "bin", "agy.exe"),
                Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.UserProfile), ".gemini", "antigravity-cli", "bin", "agy.exe")
            },
            "codex" => new[]
            {
                Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.UserProfile), ".codex", "bin", "codex.exe"),
                Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), "codex", "codex.exe"),
                Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData), "npm", "codex.cmd")
            },
            "claude" => new[]
            {
                Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.UserProfile), ".local", "bin", "claude.exe"),
                Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData), "npm", "claude.cmd")
            },
            "wt" => new[]
            {
                Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), "Microsoft", "WindowsApps", "wt.exe")
            },
            "winget" => new[]
            {
                Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), "Microsoft", "WindowsApps", "winget.exe")
            },
            _ => Array.Empty<string>()
        };

        foreach (string candidate in wellKnown)
        {
            if (File.Exists(candidate))
            {
                return candidate;
            }
        }

        string pathEnv = Environment.GetEnvironmentVariable("PATH") ?? string.Empty;
        string[] extensions = Path.HasExtension(commandName)
            ? [""]
            : [".exe", ".cmd", ".bat", ".com"];

        foreach (string rawDir in pathEnv.Split(';', StringSplitOptions.RemoveEmptyEntries | StringSplitOptions.TrimEntries))
        {
            string dir = rawDir.Trim('"');
            if (string.IsNullOrWhiteSpace(dir)) continue;

            foreach (string ext in extensions)
            {
                string full = Path.Combine(dir, commandName + ext);
                if (File.Exists(full))
                {
                    return full;
                }
            }
        }

        return null;
    }

    public static bool IsPowerShell51InPath()
    {
        string? ps51 = FindExecutable("powershell");
        return !string.IsNullOrWhiteSpace(ps51) && File.Exists(ps51);
    }
}
