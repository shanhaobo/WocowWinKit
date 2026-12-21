using System.Windows.Controls;
using WocowWinDevSettings.ViewModels;

namespace WocowWinDevSettings.Views.Pages;

public partial class FoldersPage : Page
{
    public FoldersPage(AppViewModel viewModel)
    {
        InitializeComponent();
        DataContext = viewModel;
    }
}
