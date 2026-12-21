using System.Windows.Controls;
using WocowWinDevSettings.ViewModels;

namespace WocowWinDevSettings.Views.Pages;

public partial class AiCliPage : Page
{
    public AiCliPage(AppViewModel viewModel)
    {
        InitializeComponent();
        DataContext = viewModel;
    }
}
