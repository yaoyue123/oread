using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using Oread.Models;

namespace Oread.Views;

public sealed partial class HomeView : UserControl
{
    public event EventHandler? OpenRequested;
    public event EventHandler<RecentEntry>? RecentSelected;
    public event EventHandler? ConvertOfdRequested;
    public event EventHandler? ConvertCajRequested;

    public HomeView()
    {
        InitializeComponent();
        Nav.SelectedItem = RecentItem;
        RefreshRecent();
    }

    public void RefreshRecent()
    {
        if (RecentHost is null) return;
        RecentHost.Children.Clear();
        var entries = RecentStore.Load();
        if (entries.Count == 0)
        {
            RecentHost.Children.Add(new StackPanel
            {
                Spacing = 3,
                Children =
                {
                    new TextBlock { Text = "还没有最近记录", FontWeight = Microsoft.UI.Text.FontWeights.SemiBold },
                    new TextBlock
                    {
                        Text = "把文档拖到窗口，或点击右上角“打开文件”。",
                        Foreground = (Microsoft.UI.Xaml.Media.Brush)Application.Current.Resources["TextFillColorSecondaryBrush"],
                        FontSize = 12,
                    },
                },
            });
            return;
        }

        foreach (var entry in entries)
        {
            var button = new Button
            {
                HorizontalAlignment = HorizontalAlignment.Stretch,
                HorizontalContentAlignment = HorizontalAlignment.Left,
                Padding = new Thickness(10, 8, 10, 8),
                Background = new Microsoft.UI.Xaml.Media.SolidColorBrush(Microsoft.UI.Colors.Transparent),
                BorderThickness = new Thickness(0),
                Content = BuildRecentContent(entry),
            };
            button.Click += (_, _) => RecentSelected?.Invoke(this, entry);
            RecentHost.Children.Add(button);
        }
    }

    private static UIElement BuildRecentContent(RecentEntry entry)
    {
        var grid = new Grid { ColumnSpacing = 12 };
        grid.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(42) });
        grid.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
        grid.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });

        var badge = new Border
        {
            Width = 38,
            Height = 46,
            CornerRadius = new CornerRadius(5),
            Background = (Microsoft.UI.Xaml.Media.Brush)Application.Current.Resources["AccentFillColorDefaultBrush"],
            Child = new TextBlock
            {
                Text = entry.Format,
                FontSize = 9,
                FontWeight = Microsoft.UI.Text.FontWeights.Bold,
                Foreground = new Microsoft.UI.Xaml.Media.SolidColorBrush(Microsoft.UI.Colors.White),
                HorizontalAlignment = HorizontalAlignment.Center,
                VerticalAlignment = VerticalAlignment.Center,
            },
        };
        grid.Children.Add(badge);

        var text = new StackPanel { Spacing = 2, VerticalAlignment = VerticalAlignment.Center };
        text.Children.Add(new TextBlock { Text = entry.Name, FontSize = 13, FontWeight = Microsoft.UI.Text.FontWeights.SemiBold });
        text.Children.Add(new TextBlock
        {
            Text = entry.Path,
            FontSize = 10,
            Foreground = (Microsoft.UI.Xaml.Media.Brush)Application.Current.Resources["TextFillColorTertiaryBrush"],
            TextTrimming = TextTrimming.CharacterEllipsis,
        });
        Grid.SetColumn(text, 1);
        grid.Children.Add(text);

        var time = new TextBlock
        {
            Text = FormatRelative(entry.OpenedAt),
            FontSize = 10,
            Foreground = (Microsoft.UI.Xaml.Media.Brush)Application.Current.Resources["TextFillColorTertiaryBrush"],
            VerticalAlignment = VerticalAlignment.Center,
        };
        Grid.SetColumn(time, 2);
        grid.Children.Add(time);
        return grid;
    }

    private static string FormatRelative(long unixSeconds)
    {
        var time = DateTimeOffset.FromUnixTimeSeconds(unixSeconds);
        var delta = DateTimeOffset.UtcNow - time;
        if (delta.TotalMinutes < 1) return "刚刚";
        if (delta.TotalHours < 1) return $"{Math.Max(1, (int)delta.TotalMinutes)} 分钟前";
        if (delta.TotalDays < 1) return $"{Math.Max(1, (int)delta.TotalHours)} 小时前";
        if (delta.TotalDays < 7) return $"{Math.Max(1, (int)delta.TotalDays)} 天前";
        return time.ToLocalTime().ToString("MM-dd");
    }

    private async void Nav_ItemInvoked(NavigationView sender, NavigationViewItemInvokedEventArgs args)
    {
        if (args.InvokedItemContainer is not NavigationViewItem item || item.Tag as string != "queue") return;
        var dialog = new ContentDialog
        {
            Title = "转换队列",
            Content = "暂无任务。OFD → PDF、CAJ/KDH → PDF 可在“快速开始”中直接导出；批量队列将在 M3 接入。",
            CloseButtonText = "知道了",
            XamlRoot = XamlRoot,
        };
        await dialog.ShowAsync();
    }

    private void OpenButton_Click(object sender, RoutedEventArgs e) =>
        OpenRequested?.Invoke(this, EventArgs.Empty);

    private void ConvertOfd_Click(object sender, RoutedEventArgs e) =>
        ConvertOfdRequested?.Invoke(this, EventArgs.Empty);

    private void ConvertCaj_Click(object sender, RoutedEventArgs e) =>
        ConvertCajRequested?.Invoke(this, EventArgs.Empty);
}
