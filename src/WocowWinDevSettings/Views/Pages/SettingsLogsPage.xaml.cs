using System.Windows.Controls;
using WocowWinDevSettings.ViewModels;

namespace WocowWinDevSettings.Views.Pages;

public partial class SettingsLogsPage : Page
{
    public SettingsLogsPage(AppViewModel viewModel)
    {
        InitializeComponent();
        DataContext = viewModel;
    }
}
