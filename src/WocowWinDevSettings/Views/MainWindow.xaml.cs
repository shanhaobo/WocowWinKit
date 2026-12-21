using System.Windows;
using WocowWinDevSettings.ViewModels;
using WocowWinDevSettings.Views.Pages;
using Wpf.Ui.Abstractions;
using Wpf.Ui.Controls;

namespace WocowWinDevSettings.Views;

public partial class MainWindow : FluentWindow
{
    private readonly AppViewModel _viewModel;

    public MainWindow(AppViewModel viewModel, INavigationViewPageProvider pageProvider)
    {
        InitializeComponent();
        _viewModel = viewModel;
        DataContext = viewModel;

        RootNavigation.SetPageProviderService(pageProvider);
        Loaded += OnLoaded;
    }

    private async void OnLoaded(object sender, RoutedEventArgs e)
    {
        RootNavigation.Navigate(typeof(OverviewPage));
        await _viewModel.InitializeAsync();
    }
}
