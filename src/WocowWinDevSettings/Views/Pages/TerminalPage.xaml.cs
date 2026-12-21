using System.Windows.Controls;
using WocowWinDevSettings.ViewModels;

namespace WocowWinDevSettings.Views.Pages;

public partial class TerminalPage : Page
{
    public TerminalPage(AppViewModel viewModel)
    {
        InitializeComponent();
        DataContext = viewModel;
    }
}
