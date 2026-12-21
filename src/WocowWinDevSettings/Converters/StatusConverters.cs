using System.Globalization;
using System.Windows;
using System.Windows.Data;
using System.Windows.Media;
using WocowWinDevSettings.Models;

namespace WocowWinDevSettings.Converters;

public sealed class BoolToVisibilityConverter : IValueConverter
{
    public bool Invert { get; set; }

    public object Convert(object value, Type targetType, object parameter, CultureInfo culture)
    {
        bool b = value is true;
        if (Invert) b = !b;
        return b ? Visibility.Visible : Visibility.Collapsed;
    }

    public object ConvertBack(object value, Type targetType, object parameter, CultureInfo culture)
        => throw new NotSupportedException();
}

public sealed class InverseBoolConverter : IValueConverter
{
    public object Convert(object value, Type targetType, object parameter, CultureInfo culture)
        => value is bool b ? !b : true;

    public object ConvertBack(object value, Type targetType, object parameter, CultureInfo culture)
        => value is bool b ? !b : false;
}

public sealed class StatusToBrushConverter : IValueConverter
{
    private static readonly SolidColorBrush GreenBrush = new(Color.FromRgb(0x4E, 0xC9, 0x70));
    private static readonly SolidColorBrush BlueBrush = new(Color.FromRgb(0x58, 0xA6, 0xFF));
    private static readonly SolidColorBrush AmberBrush = new(Color.FromRgb(0xF5, 0xA6, 0x23));
    private static readonly SolidColorBrush RedBrush = new(Color.FromRgb(0xF3, 0x67, 0x67));
    private static readonly SolidColorBrush GrayBrush = new(Color.FromRgb(0x9A, 0xA0, 0xA6));

    public object Convert(object value, Type targetType, object parameter, CultureInfo culture)
    {
        return value switch
        {
            FolderStatus.AlreadyAtTarget or FolderStatus.Migrated => GreenBrush,
            FolderStatus.NeedsMigration => BlueBrush,
            FolderStatus.OneDriveSkipped => AmberBrush,
            FolderStatus.Failed => RedBrush,

            InstallStatus.Installed => GreenBrush,
            InstallStatus.Installing => BlueBrush,
            InstallStatus.UpgradeNeeded => AmberBrush,
            InstallStatus.NotInstalled => GrayBrush,
            InstallStatus.Failed => RedBrush,

            StepState.Completed => GreenBrush,
            StepState.Running => BlueBrush,
            StepState.Warning or StepState.Skipped => AmberBrush,
            StepState.Failed => RedBrush,

            LogLevel.Success => GreenBrush,
            LogLevel.Warning => AmberBrush,
            LogLevel.Error => RedBrush,
            LogLevel.Info => GrayBrush,

            bool ok => ok ? GreenBrush : AmberBrush,

            _ => GrayBrush
        };
    }

    public object ConvertBack(object value, Type targetType, object parameter, CultureInfo culture)
        => throw new NotSupportedException();
}
