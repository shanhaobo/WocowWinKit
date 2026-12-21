using System.IO;
using System.Text.Json.Nodes;
using WocowWinDevSettings.Models;
using WocowWinDevSettings.Services;
using Xunit;

namespace WocowWinDevSettings.Tests;

public sealed class CoreServicesTests
{
    [Theory]
    [InlineData("PowerShell 7.7.1", "v7.7.1", true)]
    [InlineData("PowerShell 7.8.0", "v7.7.1", true)]
    [InlineData("PowerShell 7.6.11", "v7.7.1", false)]
    [InlineData("PowerShell 7.5.4", "v7.7.1", false)]
    [InlineData("", "v7.7.1", false)]
    public void PowerShellLatestComparison_WorksAsExpected(string installedRaw, string latestTag, bool expectedUpToDate)
    {
        var installed = PowerShellInstallService.ParseVersion(installedRaw);
        var latest = PowerShellInstallService.ParseVersion(latestTag);
        Assert.Equal(expectedUpToDate, PowerShellInstallService.IsUpToDate(installed, latest));
    }

    [Theory]
    [InlineData(-1978335107, "0x8A15007D", "管理员")]
    [InlineData(-1978335215, "0x8A150011", "网络下载失败")]
    [InlineData(-1978335216, "0x8A150010", "哈希校验")]
    [InlineData(-1978335164, "0x8A150044", "软件源")]
    public void FormatWingetError_TranslatesKnownHResultCodes(int exitCode, string expectedHex, string expectedKeyword)
    {
        string formatted = SoftwareService.FormatWingetError(exitCode);
        Assert.Contains(expectedHex, formatted);
        Assert.Contains(expectedKeyword, formatted);
    }

    [Fact]
    public void ResolveLocalRepoPath_ResolvesRelativePathNextToExe()
    {
        var cfg = new TerminalSettingsConfig { LocalRepoPath = "wocowterm-settings" };
        string resolved = TerminalBeautifyService.ResolveLocalRepoPath(cfg, @"D:\Tools\WocowApp");
        Assert.Equal(@"D:\Tools\WocowApp\wocowterm-settings", resolved);

        var absCfg = new TerminalSettingsConfig { LocalRepoPath = @"E:\Custom\term" };
        Assert.Equal(@"E:\Custom\term", TerminalBeautifyService.ResolveLocalRepoPath(absCfg, @"D:\Tools\WocowApp"));
    }

    [Theory]
    [InlineData("https://github.com/PowerShell/PowerShell/releases/download/v7.7.1/PowerShell-7.7.1-win-x64.msi", "https://ghfast.top", "https://ghfast.top/https://github.com/PowerShell/PowerShell/releases/download/v7.7.1/PowerShell-7.7.1-win-x64.msi")]
    [InlineData("https://github.com/ryanoasis/nerd-fonts/releases/latest/download/JetBrainsMono.zip", "https://ghfast.top/", "https://ghfast.top/https://github.com/ryanoasis/nerd-fonts/releases/latest/download/JetBrainsMono.zip")]
    [InlineData("https://cnb.cool/shanhaobo/wocowterm-settings.git", "https://ghfast.top/", "https://cnb.cool/shanhaobo/wocowterm-settings.git")]
    [InlineData("https://github.com/foo/bar", "", "https://github.com/foo/bar")]
    public void RewriteGitHubUrl_HandlesMirrorsAndNonGitHubUrls(string url, string mirror, string expected)
    {
        string result = NetworkClientFactory.RewriteGitHubUrl(url, mirror);
        Assert.Equal(expected, result);
        Assert.Equal(expected, NetworkClientFactory.RewriteGitHubUrl(result, mirror));
    }

    [Theory]
    [InlineData(@"C:\Users\alice\OneDrive\Documents", true)]
    [InlineData(@"C:\Users\alice\OneDrive - Contoso\Desktop", true)]
    [InlineData(@"D:\__Sys_ShellFolders__\Documents", false)]
    [InlineData(@"C:\Users\alice\Downloads", false)]
    public void IsOneDrivePath_DetectsManagedFolders(string path, bool expected)
    {
        var roots = new[] { @"C:\Users\alice\OneDrive" };
        Assert.Equal(expected, KnownFolderService.IsOneDrivePath(path, roots));
    }

    [Fact]
    public void SafeCopyDirectory_PreservesExistingTargetFilesAndCopiesNewOnes()
    {
        string root = Path.Combine(Path.GetTempPath(), "wocow-test-" + Guid.NewGuid().ToString("N")[..8]);
        string src = Path.Combine(root, "src");
        string dst = Path.Combine(root, "dst");

        try
        {
            Directory.CreateDirectory(Path.Combine(src, "sub"));
            Directory.CreateDirectory(dst);

            File.WriteAllText(Path.Combine(src, "conflict.txt"), "OLD_CONTENT");
            File.WriteAllText(Path.Combine(dst, "conflict.txt"), "EXISTING_TARGET_CONTENT");
            File.WriteAllText(Path.Combine(src, "sub", "hello.txt"), "NEW_FILE");

            var copied = KnownFolderService.SafeCopyDirectory(src, dst);

            Assert.Equal("EXISTING_TARGET_CONTENT", File.ReadAllText(Path.Combine(dst, "conflict.txt")));
            Assert.Equal("NEW_FILE", File.ReadAllText(Path.Combine(dst, "sub", "hello.txt")));
            Assert.Single(copied);
        }
        finally
        {
            if (Directory.Exists(root))
            {
                Directory.Delete(root, recursive: true);
            }
        }
    }

    [Fact]
    public void MergeWindowsTerminalSettingsJson_MergesThemeFontAndSetsPs7DefaultIdempotently()
    {
        string existingWt = """
            {
              // existing comment
              "defaultProfile": "{61c54bbd-c2c6-5271-96e7-009a87ff44bf}",
              "profiles": {
                "defaults": {},
                "list": [
                  { "guid": "{61c54bbd-c2c6-5271-96e7-009a87ff44bf}", "name": "Windows PowerShell" }
                ]
              },
              "schemes": []
            }
            """;

        string defaultsJsonc = """
            // Catppuccin Mocha scheme
            {
              "schemes": [
                {
                  "name": "Catppuccin Mocha",
                  "background": "#1E1E2E",
                  "foreground": "#CDD6F4"
                }
              ]
            }
            """;

        string mergedOnce = TerminalBeautifyService.MergeWindowsTerminalSettingsJson(existingWt, defaultsJsonc, setPowerShell7AsDefault: true);
        string mergedTwice = TerminalBeautifyService.MergeWindowsTerminalSettingsJson(mergedOnce, defaultsJsonc, setPowerShell7AsDefault: true);

        var root = JsonNode.Parse(mergedTwice)!.AsObject();
        Assert.Equal(TerminalBeautifyService.PowerShellCoreProfileGuid, root["defaultProfile"]!.GetValue<string>());
        Assert.Equal("JetBrainsMono NF", root["profiles"]!["defaults"]!["font"]!["face"]!.GetValue<string>());
        Assert.Equal("Catppuccin Mocha", root["profiles"]!["defaults"]!["colorScheme"]!.GetValue<string>());

        var schemes = root["schemes"]!.AsArray();
        Assert.Single(schemes);
        Assert.Equal("Catppuccin Mocha", schemes[0]!["name"]!.GetValue<string>());
    }

    [Fact]
    public void ConfigService_RoundTripsPortableConfigWithoutBom()
    {
        string tempDir = Path.Combine(Path.GetTempPath(), "wocow-cfg-" + Guid.NewGuid().ToString("N")[..8]);
        try
        {
            var svc = new ConfigService(tempDir);
            var cfg = svc.Load();

            Assert.Equal(@"D:\__Sys_ShellFolders__", cfg.Folders.TargetParentDirectory);
            Assert.Equal("wocowterm-settings", cfg.Terminal.LocalRepoPath);
            Assert.Equal("rainbow", cfg.Terminal.PromptPreset);
            Assert.Contains(cfg.SoftwareCatalog, s => s.Id == "pwsh7");
            Assert.Contains(cfg.SoftwareCatalog, s => s.Id == "gh" && s.WingetId == "GitHub.cli" && s.DetectCommand == "gh");

            // Verify UTF-8 without BOM
            byte[] rawBytes = File.ReadAllBytes(svc.ConfigFilePath);
            Assert.False(rawBytes.Length >= 3 && rawBytes[0] == 0xEF && rawBytes[1] == 0xBB && rawBytes[2] == 0xBF);

            cfg.Terminal.PromptPreset = "starship";
            svc.Save(cfg);

            var reloaded = svc.Load();
            Assert.Equal("starship", reloaded.Terminal.PromptPreset);
        }
        finally
        {
            if (Directory.Exists(tempDir))
            {
                Directory.Delete(tempDir, recursive: true);
            }
        }
    }

    [Fact]
    public void ConfigService_MigratesLegacySchemaV1ConfigToIncludeGitHubCli()
    {
        string tempDir = Path.Combine(Path.GetTempPath(), "wocow-cfg-v1-" + Guid.NewGuid().ToString("N")[..8]);
        try
        {
            Directory.CreateDirectory(tempDir);
            var svc = new ConfigService(tempDir);
            string legacyJson = """
                {
                  "schemaVersion": 1,
                  "softwareCatalog": [
                    {
                      "id": "git",
                      "name": "Git for Windows",
                      "source": "Winget",
                      "wingetId": "Git.Git",
                      "detectCommand": "git",
                      "isSelected": true
                    }
                  ]
                }
                """;
            File.WriteAllText(svc.ConfigFilePath, legacyJson);

            var migrated = svc.Load();
            Assert.Equal(ConfigService.CurrentSchemaVersion, migrated.SchemaVersion);
            Assert.Contains(migrated.SoftwareCatalog, s => s.Id == "gh" && s.WingetId == "GitHub.cli");

            // Saving after user removes gh keeps it removed on next load
            migrated.SoftwareCatalog.RemoveAll(s => s.Id == "gh");
            svc.Save(migrated);

            var reloaded = svc.Load();
            Assert.DoesNotContain(reloaded.SoftwareCatalog, s => s.Id == "gh");
        }
        finally
        {
            if (Directory.Exists(tempDir))
            {
                Directory.Delete(tempDir, recursive: true);
            }
        }
    }

    [Fact]
    public void AiCliService_ProvidesOfficialPowerShellCommandsAndWrapsProxy()
    {
        var defaults = AiCliService.CreateDefaultTools();
        Assert.Contains(defaults, t => t.Id == "antigravity" && t.PowerShellInstallCommand == "irm https://antigravity.google/cli/install.ps1 | iex" && t.DetectCommand == "agy");
        Assert.Contains(defaults, t => t.Id == "codex" && t.PowerShellInstallCommand == "irm https://chatgpt.com/codex/install.ps1 | iex" && t.AlternativeCommand == "npm install -g @openai/codex" && t.DetectCommand == "codex");
        Assert.Contains(defaults, t => t.Id == "claude-code" && t.PowerShellInstallCommand == "irm https://claude.ai/install.ps1 | iex" && t.AlternativeCommand == "npm install -g @anthropic-ai/claude-code" && t.DetectCommand == "claude");

        var network = new NetworkSettingsConfig { EnableProxy = true, ProxyUrl = "http://127.0.0.1:7890" };
        string wrapped = AiCliService.BuildWrappedScript("irm https://claude.ai/install.ps1 | iex", network);
        Assert.Contains("$env:HTTPS_PROXY = 'http://127.0.0.1:7890'", wrapped);
        Assert.Contains("DefaultWebProxy", wrapped);
        Assert.Contains("irm https://claude.ai/install.ps1 | iex", wrapped);

        string encoded = AiCliService.EncodePowerShellCommand(wrapped);
        string decoded = System.Text.Encoding.Unicode.GetString(Convert.FromBase64String(encoded));
        Assert.Equal(wrapped, decoded);
    }

    [Fact]
    public void ConfigService_PopulatesDefaultAiCliToolsWhenMissingFromExistingConfig()
    {
        string tempDir = Path.Combine(Path.GetTempPath(), "wocow-aicli-" + Guid.NewGuid().ToString("N")[..8]);
        try
        {
            Directory.CreateDirectory(tempDir);
            var svc = new ConfigService(tempDir);
            File.WriteAllText(svc.ConfigFilePath, """{ "schemaVersion": 2 }""");

            var cfg = svc.Load();
            Assert.Equal(3, cfg.AiCliTools.Count);
            Assert.Contains(cfg.AiCliTools, t => t.Id == "antigravity");
            Assert.Contains(cfg.AiCliTools, t => t.Id == "codex");
            Assert.Contains(cfg.AiCliTools, t => t.Id == "claude-code");
        }
        finally
        {
            if (Directory.Exists(tempDir))
            {
                Directory.Delete(tempDir, recursive: true);
            }
        }
    }
}
