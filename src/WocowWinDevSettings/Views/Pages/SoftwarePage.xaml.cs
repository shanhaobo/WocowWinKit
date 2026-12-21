using System.Windows.Controls;
using WocowWinDevSettings.ViewModels;

namespace WocowWinDevSettings.Views.Pages;

public partial class SoftwarePage : Page
{
    public SoftwarePage(AppViewModel viewModel)
    {
        InitializeComponent();
        DataContext = viewModel;
    }
}
