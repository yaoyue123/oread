using Microsoft.UI.Composition.SystemBackdrops;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Media;
using Microsoft.UI.Windowing;
using Windows.Graphics;
using Oread.Interop;
using Oread.Models;
using Oread.Views;
using Windows.Storage.Pickers;
using Windows.ApplicationModel.DataTransfer;

namespace Oread;

public sealed partial class MainWindow : Window
{
    private readonly HomeView _home;

    public MainWindow()
    {
        InitializeComponent();
        ExtendsContentIntoTitleBar = true;
        SetTitleBar(AppTitleBar);
        try { SystemBackdrop = new MicaBackdrop(); } catch { }

        try
        {
            var area = DisplayArea.GetFromWindowId(AppWindow.Id, DisplayAreaFallback.Primary);
            if (area is not null)
            {
                var work = area.WorkArea;
                var width = Math.Min(1600, Math.Max(960, work.Width - 100));
                var height = Math.Min(1000, Math.Max(620, work.Height - 100));
                AppWindow.Resize(new SizeInt32(width, height));
                AppWindow.Move(new PointInt32(work.X + (work.Width - width) / 2, work.Y + (work.Height - height) / 2));
            }
        }
        catch { }
        ApplySavedTheme();
        try { AppWindow.SetIcon("Assets/oread.ico"); } catch { }
        Closed += (_, _) =>
        {
            try
            {
                var dir = System.IO.Path.Combine(System.IO.Path.GetTempPath(), "oread", "documents");
                if (System.IO.Directory.Exists(dir)) System.IO.Directory.Delete(dir, true);
            }
            catch { }
        };

        _home = new HomeView();
        _home.OpenRequested += async (_, _) => await PickAndOpenAsync();
        _home.RecentSelected += async (_, entry) => await OpenDocumentAsync(entry.Path);
        _home.ConvertOfdRequested += async (_, _) => await PickAndConvertAsync(".ofd");
        _home.ConvertCajRequested += async (_, _) => await PickAndConvertAsync(".caj", ".kdh", ".nh", ".teb");
        var homeTab = new TabViewItem
        {
            Header = "首页",
            IsClosable = false,
            Content = _home,
            IconSource = new SymbolIconSource { Symbol = Symbol.Home },
        };
        Tabs.TabItems.Add(homeTab);
        Tabs.SelectedItem = homeTab;
    }

    private async void Tabs_AddTabButtonClick(TabView sender, object args) => await PickAndOpenAsync();

    private void ApplySavedTheme()
    {
        var value = SettingsStore.Read("theme");
        RootGrid.RequestedTheme = value switch
        {
            "dark" => ElementTheme.Dark,
            "light" => ElementTheme.Light,
            _ => ElementTheme.Default,
        };
        UpdateThemeIcon();
    }

    private void UpdateThemeIcon()
    {
        var dark = RootGrid.ActualTheme == ElementTheme.Dark;
        ThemeIcon.Glyph = dark ? "" : "";
    }

    private void ThemeButton_Click(object sender, RoutedEventArgs e)
    {
        var next = RootGrid.ActualTheme == ElementTheme.Dark ? ElementTheme.Light : ElementTheme.Dark;
        RootGrid.RequestedTheme = next;
        SettingsStore.Write("theme", next == ElementTheme.Dark ? "dark" : "light");
        UpdateThemeIcon();
    }

    private async void Tabs_TabCloseRequested(TabView sender, TabViewTabCloseRequestedEventArgs args)
    {
        if (args.Tab is not TabViewItem item || !item.IsClosable) return;
        if (item.Content is DocumentView document && !await document.ConfirmCloseAsync()) return;
        sender.TabItems.Remove(item);
        if (sender.TabItems.Count == 0) sender.TabItems.Add(CreateHomeTab());
    }

    private void Tabs_SelectionChanged(object sender, SelectionChangedEventArgs e)
    {
        if (Tabs.SelectedItem is TabViewItem item)
        {
            TitleBarDocument.Text = item.Header?.ToString() ?? "本地文档工作台";
        }
    }

    private TabViewItem CreateHomeTab()
    {
        var home = new HomeView();
        home.OpenRequested += async (_, _) => await PickAndOpenAsync();
        home.RecentSelected += async (_, entry) => await OpenDocumentAsync(entry.Path);
        home.ConvertOfdRequested += async (_, _) => await PickAndConvertAsync(".ofd");
        home.ConvertCajRequested += async (_, _) => await PickAndConvertAsync(".caj", ".kdh", ".nh", ".teb");
        return new TabViewItem
        {
            Header = "首页",
            IsClosable = false,
            Content = home,
            IconSource = new SymbolIconSource { Symbol = Symbol.Home },
        };
    }

    private async Task PickAndOpenAsync()
    {
        var file = await PickFileAsync(new[] { ".ofd", ".caj", ".kdh", ".nh", ".teb", ".pdf" });
        if (file is not null) await OpenDocumentAsync(file.Path);
    }

    private async Task<Windows.Storage.StorageFile?> PickFileAsync(string[] extensions)
    {
        var picker = new FileOpenPicker();
        picker.ViewMode = PickerViewMode.List;
        picker.SuggestedStartLocation = PickerLocationId.DocumentsLibrary;
        foreach (var ext in extensions) picker.FileTypeFilter.Add(ext);
        var handle = WinRT.Interop.WindowNative.GetWindowHandle(this);
        WinRT.Interop.InitializeWithWindow.Initialize(picker, handle);
        return await picker.PickSingleFileAsync();
    }

    private async Task PickAndConvertAsync(params string[] extensions)
    {
        var file = await PickFileAsync(extensions);
        if (file is null) return;
        try
        {
            var info = await Task.Run(() => Engine.Open(file.Path));
            var picker = new FileSavePicker
            {
                SuggestedFileName = System.IO.Path.GetFileNameWithoutExtension(file.Name) + ".pdf",
                SuggestedStartLocation = PickerLocationId.DocumentsLibrary,
            };
            picker.FileTypeChoices.Add("PDF 文档", new List<string> { ".pdf" });
            WinRT.Interop.InitializeWithWindow.Initialize(picker, WinRT.Interop.WindowNative.GetWindowHandle(this));
            var target = await picker.PickSaveFileAsync();
            if (target is null) return;
            File.Copy(info.PdfPath, target.Path, true);
        }
        catch (Exception error)
        {
            await ShowErrorAsync("转换失败", error.Message);
        }
    }

    public async Task OpenPathAsync(string path) => await OpenDocumentAsync(path);

    private async Task OpenDocumentAsync(string path)
    {
        try
        {
            var info = await Task.Run(() => Engine.Open(path));
            var view = new DocumentView(info, this);
            view.OpenRequested += async (_, _) => await PickAndOpenAsync();
            var tab = new TabViewItem
            {
                Header = info.Name,
                IsClosable = true,
                Content = view,
                IconSource = new SymbolIconSource { Symbol = Symbol.Document },
            };
            view.CloseRequested += (_, _) => Tabs.TabItems.Remove(tab);
            Tabs.TabItems.Add(tab);
            Tabs.SelectedItem = tab;
            TitleBarDocument.Text = info.DisplayTitle;
            RecentStore.Record(info);
            _home.RefreshRecent();
        }
        catch (Exception error)
        {
            await ShowErrorAsync("无法打开文档", error.Message);
        }
    }

    private void RootGrid_DragOver(object sender, DragEventArgs e)
    {
        e.AcceptedOperation = DataPackageOperation.Copy;
        e.DragUIOverride.Caption = "用开阅打开";
        e.DragUIOverride.IsCaptionVisible = true;
    }

    private async void RootGrid_Drop(object sender, DragEventArgs e)
    {
        if (!e.DataView.Contains(StandardDataFormats.StorageItems)) return;
        var items = await e.DataView.GetStorageItemsAsync();
        foreach (var item in items)
        {
            if (item is Windows.Storage.StorageFile file && IsSupported(file.Path))
            {
                await OpenDocumentAsync(file.Path);
                return;
            }
        }
    }

    private static bool IsSupported(string path)
    {
        var ext = System.IO.Path.GetExtension(path);
        return ext.Equals(".ofd", StringComparison.OrdinalIgnoreCase)
            || ext.Equals(".caj", StringComparison.OrdinalIgnoreCase)
            || ext.Equals(".kdh", StringComparison.OrdinalIgnoreCase)
            || ext.Equals(".nh", StringComparison.OrdinalIgnoreCase)
            || ext.Equals(".teb", StringComparison.OrdinalIgnoreCase)
            || ext.Equals(".pdf", StringComparison.OrdinalIgnoreCase);
    }

    private async Task ShowErrorAsync(string title, string message)
    {
        var dialog = new ContentDialog
        {
            Title = title,
            Content = message,
            CloseButtonText = "知道了",
            XamlRoot = Tabs.XamlRoot,
        };
        await dialog.ShowAsync();
    }
}
