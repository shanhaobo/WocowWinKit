using System.Windows.Controls;
using WocowWinDevSettings.ViewModels;

namespace WocowWinDevSettings.Views.Pages;

public partial class OverviewPage : Page
{
    public OverviewPage(AppViewModel viewModel)
    {
        InitializeComponent();
        DataContext = viewModel;
    }
}
