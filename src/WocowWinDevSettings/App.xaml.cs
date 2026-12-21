using System.IO;
using System.Windows;
using Microsoft.Extensions.DependencyInjection;
using WocowWinDevSettings.Interop;
using WocowWinDevSettings.Services;
using WocowWinDevSettings.ViewModels;
using WocowWinDevSettings.Views;
using WocowWinDevSettings.Views.Pages;
using Wpf.Ui.Abstractions;

namespace WocowWinDevSettings;

public partial class App : Application
{
    public IServiceProvider Services { get; private set; } = null!;

    protected override void OnStartup(StartupEventArgs e)
    {
        // Internal elevated worker mode for machine-level HKLM font registration (triggered on demand via UAC).
        if (e.Args.Length >= 2 && string.Equals(e.Args[0], "--install-fonts", StringComparison.OrdinalIgnoreCase))
        {
            int code = RunElevatedFontInstaller(e.Args[1]);
            Shutdown(code);
            return;
        }

        base.OnStartup(e);

        var services = new ServiceCollection();

        // Core services
        services.AddSingleton<LogService>();
        services.AddSingleton<ConfigService>();
        services.AddSingleton<NetworkClientFactory>();
        services.AddSingleton<ProcessRunner>();
        services.AddSingleton<KnownFolderService>();
        services.AddSingleton<PowerShellInstallService>();
        services.AddSingleton<SoftwareService>();
        services.AddSingleton<AiCliService>();
        services.AddSingleton<TerminalBeautifyService>();
        services.AddSingleton<OrchestratorService>();

        // ViewModels
        services.AddSingleton<AppViewModel>();

        // Navigation provider & Views
        services.AddSingleton<INavigationViewPageProvider, DiPageProvider>();
        services.AddSingleton<MainWindow>();
        services.AddSingleton<OverviewPage>();
        services.AddSingleton<FoldersPage>();
        services.AddSingleton<SoftwarePage>();
        services.AddSingleton<AiCliPage>();
        services.AddSingleton<TerminalPage>();
        services.AddSingleton<SettingsLogsPage>();

        Services = services.BuildServiceProvider();

        DispatcherUnhandledException += (_, args) =>
        {
            var log = Services.GetRequiredService<LogService>();
            log.Error("Unhandled", args.Exception.ToString());
            MessageBox.Show($"发生未处理异常:\n{args.Exception.Message}", "错误", MessageBoxButton.OK, MessageBoxImage.Error);
            args.Handled = true;
        };

        var mainWindow = Services.GetRequiredService<MainWindow>();
        MainWindow = mainWindow;
        mainWindow.Show();
    }

    private static int RunElevatedFontInstaller(string fontDir)
    {
        try
        {
            if (!Directory.Exists(fontDir))
            {
                return 2;
            }

            var fontFiles = Directory.EnumerateFiles(fontDir, "*.*", SearchOption.AllDirectories)
                .Where(f =>
                {
                    string ext = Path.GetExtension(f).ToLowerInvariant();
                    return ext is ".ttf" or ".otf";
                })
                .ToList();

            if (fontFiles.Count == 0)
            {
                return 3;
            }

            foreach (string fontFile in fontFiles)
            {
                FontNative.InstallMachineFont(fontFile);
            }

            FontNative.BroadcastFontChange();
            return 0;
        }
        catch
        {
            return 1;
        }
    }
}

internal sealed class DiPageProvider(IServiceProvider serviceProvider) : INavigationViewPageProvider
{
    public object? GetPage(Type pageType) => serviceProvider.GetService(pageType);
}
