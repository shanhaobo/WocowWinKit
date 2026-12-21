using System.IO;
using System.Text;
using System.Text.Json;
using WocowWinDevSettings.Models;

namespace WocowWinDevSettings.Services;

public sealed class ConfigService
{
    public const int CurrentSchemaVersion = 2;
    private static readonly UTF8Encoding Utf8NoBom = new(false);

    public static readonly JsonSerializerOptions JsonOptions = new()
    {
        WriteIndented = true,
        PropertyNamingPolicy = JsonNamingPolicy.CamelCase,
        PropertyNameCaseInsensitive = true
    };

    public string BaseDirectory { get; }
    public string ConfigFilePath => Path.Combine(BaseDirectory, "wocow-config.json");
    public string BackupsDirectory => Path.Combine(BaseDirectory, "backups");

    public ConfigService(string? baseDir = null)
    {
        BaseDirectory = baseDir ?? AppContext.BaseDirectory;
        Directory.CreateDirectory(BackupsDirectory);
    }

    public AppConfig Load()
    {
        if (!File.Exists(ConfigFilePath))
        {
            var defaults = CreateDefaultConfig();
            Save(defaults);
            return defaults;
        }

        try
        {
            string json = File.ReadAllText(ConfigFilePath, Utf8NoBom);
            var cfg = JsonSerializer.Deserialize<AppConfig>(json, JsonOptions) ?? CreateDefaultConfig();
            EnsureDefaults(cfg);
            return cfg;
        }
        catch
        {
            var defaults = CreateDefaultConfig();
            return defaults;
        }
    }

    public void Save(AppConfig config)
    {
        Directory.CreateDirectory(BaseDirectory);
        string json = JsonSerializer.Serialize(config, JsonOptions);
        File.WriteAllText(ConfigFilePath, json, Utf8NoBom);
    }

    public void ExportTo(string targetPath, AppConfig config)
    {
        string json = JsonSerializer.Serialize(config, JsonOptions);
        File.WriteAllText(targetPath, json, Utf8NoBom);
    }

    public AppConfig ImportFrom(string sourcePath)
    {
        string json = File.ReadAllText(sourcePath, Utf8NoBom);
        var cfg = JsonSerializer.Deserialize<AppConfig>(json, JsonOptions)
                  ?? throw new InvalidDataException("配置文件格式无效。");
        EnsureDefaults(cfg);
        Save(cfg);
        return cfg;
    }

    private static void EnsureDefaults(AppConfig cfg)
    {
        cfg.Folders ??= new FolderSettingsConfig();
        cfg.Terminal ??= new TerminalSettingsConfig();
        if (string.IsNullOrWhiteSpace(cfg.Terminal.LocalRepoPath) ||
            cfg.Terminal.LocalRepoPath.Equals(@"%USERPROFILE%\.wocow\wocowterm-settings", StringComparison.OrdinalIgnoreCase))
        {
            cfg.Terminal.LocalRepoPath = "wocowterm-settings";
        }
        cfg.Network ??= new NetworkSettingsConfig();
        if (cfg.SoftwareCatalog == null || cfg.SoftwareCatalog.Count == 0)
        {
            cfg.SoftwareCatalog = CreateDefaultSoftwareCatalog();
        }
        else
        {
            var pwshItem = cfg.SoftwareCatalog.FirstOrDefault(s => s.Id == "pwsh7");
            if (pwshItem != null && pwshItem.Name.Contains("7.6.11"))
            {
                pwshItem.Name = "PowerShell 7 (最新稳定版)";
            }

            if (cfg.SchemaVersion < 2)
            {
                bool hasGh = cfg.SoftwareCatalog.Any(s =>
                    string.Equals(s.Id, "gh", StringComparison.OrdinalIgnoreCase) ||
                    string.Equals(s.WingetId, "GitHub.cli", StringComparison.OrdinalIgnoreCase));
                if (!hasGh)
                {
                    cfg.SoftwareCatalog.Add(CreateDefaultSoftwareCatalog().First(s => s.Id == "gh"));
                }
            }
        }

        if (cfg.AiCliTools == null || cfg.AiCliTools.Count == 0)
        {
            cfg.AiCliTools = AiCliService.CreateDefaultTools();
        }

        if (cfg.SchemaVersion < CurrentSchemaVersion)
        {
            cfg.SchemaVersion = CurrentSchemaVersion;
        }
    }

    public static AppConfig CreateDefaultConfig()
    {
        return new AppConfig
        {
            SchemaVersion = CurrentSchemaVersion,
            Folders = new FolderSettingsConfig
            {
                TargetParentDirectory = @"D:\__Sys_ShellFolders__",
                CleanupOldFilesAfterMigration = false,
                SkipOneDriveManaged = true
            },
            Terminal = new TerminalSettingsConfig
            {
                RepoUrl = "https://cnb.cool/shanhaobo/wocowterm-settings.git",
                LocalRepoPath = "wocowterm-settings",
                PromptPreset = "rainbow",
                SetPowerShell7AsWtDefault = true,
                NerdFontReleaseTag = "latest",
                NerdFontZipName = "JetBrainsMono.zip",
                NerdFontFamilyCheck = "JetBrainsMono"
            },
            Network = new NetworkSettingsConfig
            {
                EnableProxy = false,
                ProxyUrl = "http://127.0.0.1:7890",
                GitHubMirrorPrefix = string.Empty
            },
            SoftwareCatalog = CreateDefaultSoftwareCatalog(),
            AiCliTools = AiCliService.CreateDefaultTools()
        };
    }

    public static List<SoftwareItemConfig> CreateDefaultSoftwareCatalog()
    {
        return
        [
            new SoftwareItemConfig
            {
                Id = "pwsh7",
                Name = "PowerShell 7 (最新稳定版)",
                Category = "核心基础",
                Description = "现代跨平台 PowerShell 7，自动安装/更新至 GitHub 最新稳定版 MSI，保留系统 5.1 不动",
                Source = SoftwareInstallSource.PowerShell7Msi,
                WingetId = "Microsoft.PowerShell",
                DetectCommand = "pwsh",
                IsCoreDependency = true,
                IsSelected = true
            },
            new SoftwareItemConfig
            {
                Id = "wt",
                Name = "Windows Terminal",
                Category = "核心基础",
                Description = "微软现代多标签终端，支持 Catppuccin 配色与 Nerd Font",
                Source = SoftwareInstallSource.Winget,
                WingetId = "Microsoft.WindowsTerminal",
                DetectCommand = "wt",
                IsCoreDependency = true,
                IsSelected = true
            },
            new SoftwareItemConfig
            {
                Id = "git",
                Name = "Git for Windows",
                Category = "核心基础",
                Description = "拉取 wocowterm-settings 仓库与日常开发必备",
                Source = SoftwareInstallSource.Winget,
                WingetId = "Git.Git",
                DetectCommand = "git",
                IsCoreDependency = true,
                IsSelected = true
            },
            new SoftwareItemConfig
            {
                Id = "zoxide",
                Name = "zoxide",
                Category = "终端美化 CLI",
                Description = "智能目录跳转 (cd / cdi)",
                Source = SoftwareInstallSource.Winget,
                WingetId = "ajeetdsouza.zoxide",
                DetectCommand = "zoxide",
                IsTerminalDependency = true,
                IsSelected = true
            },
            new SoftwareItemConfig
            {
                Id = "fzf",
                Name = "fzf",
                Category = "终端美化 CLI",
                Description = "命令行模糊搜索 (Ctrl+R / Ctrl+T / Alt+C)",
                Source = SoftwareInstallSource.Winget,
                WingetId = "junegunn.fzf",
                DetectCommand = "fzf",
                IsTerminalDependency = true,
                IsSelected = true
            },
            new SoftwareItemConfig
            {
                Id = "ripgrep",
                Name = "ripgrep (rg)",
                Category = "终端美化 CLI",
                Description = "极速文本搜索工具",
                Source = SoftwareInstallSource.Winget,
                WingetId = "BurntSushi.ripgrep.MSVC",
                DetectCommand = "rg",
                IsTerminalDependency = true,
                IsSelected = true
            },
            new SoftwareItemConfig
            {
                Id = "fd",
                Name = "fd",
                Category = "终端美化 CLI",
                Description = "现代化 find 替代工具",
                Source = SoftwareInstallSource.Winget,
                WingetId = "sharkdp.fd",
                DetectCommand = "fd",
                IsTerminalDependency = true,
                IsSelected = true
            },
            new SoftwareItemConfig
            {
                Id = "bat",
                Name = "bat",
                Category = "终端美化 CLI",
                Description = "带语法高亮和 Catppuccin 主题的 cat 替代工具",
                Source = SoftwareInstallSource.Winget,
                WingetId = "sharkdp.bat",
                DetectCommand = "bat",
                IsTerminalDependency = true,
                IsSelected = true
            },
            new SoftwareItemConfig
            {
                Id = "eza",
                Name = "eza",
                Category = "终端美化 CLI",
                Description = "带图标与 Git 状态的现代 ls 替代工具 (ll/la/lt)",
                Source = SoftwareInstallSource.Winget,
                WingetId = "eza-community.eza",
                DetectCommand = "eza",
                IsTerminalDependency = true,
                IsSelected = true
            },
            new SoftwareItemConfig
            {
                Id = "delta",
                Name = "git-delta",
                Category = "终端美化 CLI",
                Description = "高亮分栏 Git Diff 分页器",
                Source = SoftwareInstallSource.Winget,
                WingetId = "dandavison.delta",
                DetectCommand = "delta",
                IsTerminalDependency = true,
                IsSelected = true
            },
            new SoftwareItemConfig
            {
                Id = "starship",
                Name = "Starship",
                Category = "终端美化 CLI",
                Description = "双行 Catppuccin 提示符引擎（可选预设）",
                Source = SoftwareInstallSource.Winget,
                WingetId = "Starship.Starship",
                DetectCommand = "starship",
                IsTerminalDependency = true,
                IsSelected = true
            },
            new SoftwareItemConfig
            {
                Id = "ohmyposh",
                Name = "Oh My Posh",
                Category = "终端美化 CLI",
                Description = "默认 rainbow / catppuccin 提示符引擎",
                Source = SoftwareInstallSource.Winget,
                WingetId = "JanDeDobbeleer.OhMyPosh",
                DetectCommand = "oh-my-posh",
                IsTerminalDependency = true,
                IsSelected = true
            },
            new SoftwareItemConfig
            {
                Id = "fastfetch",
                Name = "Fastfetch",
                Category = "终端美化 CLI",
                Description = "Catppuccin Mocha 风格系统信息卡 (ff/neofetch)",
                Source = SoftwareInstallSource.Winget,
                WingetId = "Fastfetch-cli.Fastfetch",
                DetectCommand = "fastfetch",
                IsTerminalDependency = true,
                IsSelected = true
            },
            new SoftwareItemConfig
            {
                Id = "nodejs",
                Name = "Node.js LTS",
                Category = "运行时",
                Description = "wocowterm-settings 及 claude-hud 所需运行时",
                Source = SoftwareInstallSource.Winget,
                WingetId = "OpenJS.NodeJS.LTS",
                DetectCommand = "node",
                IsTerminalDependency = true,
                IsSelected = true
            },
            new SoftwareItemConfig
            {
                Id = "gh",
                Name = "GitHub CLI (gh)",
                Category = "开发工具",
                Description = "GitHub 官方命令行工具（PR / Issue / Release / Actions / 仓库管理）",
                Source = SoftwareInstallSource.Winget,
                WingetId = "GitHub.cli",
                DetectCommand = "gh",
                IsSelected = true
            }
        ];
    }
}
