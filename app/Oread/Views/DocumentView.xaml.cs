using System.Diagnostics;
using System.Runtime.InteropServices.WindowsRuntime;
using System.Globalization;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Input;
using Microsoft.UI.Xaml.Media.Imaging;
using Oread.Interop;
using Oread.Models;
using Windows.Storage.Pickers;

namespace Oread.Views;

public sealed partial class DocumentView : UserControl
{
    private readonly DocumentInfo _info;
    private readonly Window _window;
    private string _pdfPath;
    private bool _annotationTool;
    private Windows.Foundation.Point _dragStart;
    private Microsoft.UI.Xaml.Shapes.Rectangle? _draft;
    private int _pageIndex;
    private int _pageCount;
    private List<(double Width, double Height)> _pageSizes;
    private readonly Stack<EditSnapshot> _undo = new();
    private readonly Stack<EditSnapshot> _redo = new();
    private int _rotation;
    private double _zoom = 1;
    private FitMode _fitMode = FitMode.Width;
    private bool _rendering;
    private bool _closing;
    private bool _readMode;
    private int _renderVersion;
    private double _displayWidth;

    private enum FitMode { Width, Page, Custom }

    private sealed record EditSnapshot(
        string PdfPath,
        int PageCount,
        List<(double Width, double Height)> PageSizes,
        int PageIndex,
        int Rotation);

    private (double Width, double Height) PageSize(int index) =>
        index >= 0 && index < _pageSizes.Count ? _pageSizes[index] : (595.28, 841.89);


    public event EventHandler? OpenRequested;
    public event EventHandler? CloseRequested;

    public DocumentView(DocumentInfo info, Window window)
    {
        _info = info;
        _window = window;
        _pdfPath = info.PdfPath;
        _pageCount = Math.Max(1, info.Pages);
        _pageSizes = info.PageSizes
            .Select(pair => pair.Length >= 2
                ? ((double)pair[0], (double)pair[1])
                : (595.28, 841.89))
            .Take(_pageCount)
            .ToList();
        while (_pageSizes.Count < _pageCount) _pageSizes.Add((595.28, 841.89));
        InitializeComponent();
        TitleText.Text = info.DisplayTitle;
        MetaText.Text = $"{info.Name}\n{info.Note}";
        FormatText.Text = string.IsNullOrWhiteSpace(info.Variant) || info.Variant == info.Format ? info.Format : $"{info.Format} · {info.Variant}";
        PagesText.Text = info.Pages.ToString(CultureInfo.InvariantCulture);
        SizeText.Text = FormatSize(info.Size);
        PathText.Text = info.Path;
        Loaded += OnLoaded;
        var ctrlF = new Microsoft.UI.Xaml.Input.KeyboardAccelerator { Key = Windows.System.VirtualKey.F, Modifiers = Windows.System.VirtualKeyModifiers.Control };
        ctrlF.Invoked += (_, args) => { args.Handled = true; Search_Click(this, new RoutedEventArgs()); };
        KeyboardAccelerators.Add(ctrlF);
        var ctrlS = new Microsoft.UI.Xaml.Input.KeyboardAccelerator { Key = Windows.System.VirtualKey.S, Modifiers = Windows.System.VirtualKeyModifiers.Control };
        ctrlS.Invoked += (_, args) => { args.Handled = true; Save_Click(this, new RoutedEventArgs()); };
        KeyboardAccelerators.Add(ctrlS);
        var ctrlP = new Microsoft.UI.Xaml.Input.KeyboardAccelerator { Key = Windows.System.VirtualKey.P, Modifiers = Windows.System.VirtualKeyModifiers.Control };
        ctrlP.Invoked += (_, args) => { args.Handled = true; Print_Click(this, new RoutedEventArgs()); };
        KeyboardAccelerators.Add(ctrlP);
        var rotate = new Microsoft.UI.Xaml.Input.KeyboardAccelerator { Key = Windows.System.VirtualKey.R };
        rotate.Invoked += (_, args) => { args.Handled = true; Rotate_Click(this, new RoutedEventArgs()); };
        KeyboardAccelerators.Add(rotate);
        var undo = new Microsoft.UI.Xaml.Input.KeyboardAccelerator { Key = Windows.System.VirtualKey.Z, Modifiers = Windows.System.VirtualKeyModifiers.Control };
        undo.Invoked += (_, args) => { args.Handled = true; Undo_Click(this, new RoutedEventArgs()); };
        KeyboardAccelerators.Add(undo);
        var redo = new Microsoft.UI.Xaml.Input.KeyboardAccelerator { Key = Windows.System.VirtualKey.Y, Modifiers = Windows.System.VirtualKeyModifiers.Control };
        redo.Invoked += (_, args) => { args.Handled = true; Redo_Click(this, new RoutedEventArgs()); };
        KeyboardAccelerators.Add(redo);
    }

    private async void OnLoaded(object sender, RoutedEventArgs e)
    {
        Focus(FocusState.Programmatic);
        BuildPageList();
        await Task.Yield();
        await Task.Yield();
        await RenderCurrentAsync();
    }

    private async Task RenderCurrentAsync()
    {
        if (_rendering) return;
        _rendering = true;
        var version = ++_renderVersion;
        LoadingLayer.Visibility = Visibility.Visible;
        try
        {
            var viewportWidth = Math.Max(320, CanvasArea.ActualWidth - 56);
            var viewportHeight = Math.Max(320, CanvasArea.ActualHeight - 56);
            var rotated = _rotation % 180 != 0;
            var (baseWidth, baseHeight) = PageSize(_pageIndex);
            var pageWidth = rotated ? baseHeight : baseWidth;
            var pageHeight = rotated ? baseWidth : baseHeight;
            double displayWidth = _fitMode switch
            {
                FitMode.Width => viewportWidth,
                FitMode.Page => Math.Min(viewportWidth, viewportHeight * pageWidth / pageHeight),
                _ => viewportWidth * _zoom,
            };
            displayWidth = Math.Clamp(displayWidth, 220, 3600);
            var displayHeight = displayWidth * pageHeight / pageWidth;
            var rasterScale = Math.Clamp((XamlRoot?.RasterizationScale ?? 1.0) * 1.25, 1.0, 2.5);
            var pixelWidth = (int)Math.Round(displayWidth * rasterScale);
            var pixelHeight = (int)Math.Round(displayHeight * rasterScale);
            var page = await Task.Run(() => Engine.Render(_pdfPath, _pageIndex, pixelWidth, pixelHeight, _rotation));
            if (version != _renderVersion || _closing) return;
            var bitmap = new WriteableBitmap(page.Width, page.Height);
            using (var stream = bitmap.PixelBuffer.AsStream())
            {
                var bgra = new byte[page.Width * page.Height * 4];
                var sourceStride = page.Stride;
                for (var y = 0; y < page.Height; y++)
                {
                    var source = y * sourceStride;
                    var target = y * page.Width * 4;
                    for (var x = 0; x < page.Width; x++)
                    {
                        bgra[target + x * 4] = page.Bgra[source + x * 4 + 2];
                        bgra[target + x * 4 + 1] = page.Bgra[source + x * 4 + 1];
                        bgra[target + x * 4 + 2] = page.Bgra[source + x * 4];
                        bgra[target + x * 4 + 3] = 255;
                    }
                }
                stream.Write(bgra, 0, bgra.Length);
            }
            bitmap.Invalidate();
            PageImage.Source = bitmap;
            PageImage.Width = displayWidth;
            PageImage.Height = displayHeight;
            _displayWidth = displayWidth;
            StatusZoom.Text = $"{Math.Round(displayWidth / Math.Max(1, viewportWidth) * 100)}%";
            StatusMode.Text = _fitMode switch
            {
                FitMode.Width => "适合宽度",
                FitMode.Page => "适合页面",
                _ => "自定义缩放",
            };
        }
        catch (Exception error)
        {
            StatusMode.Text = "渲染失败";
            await ShowErrorAsync("无法渲染页面", error.Message);
        }
        finally
        {
            if (version == _renderVersion) LoadingLayer.Visibility = Visibility.Collapsed;
            _rendering = false;
        }
    }

    private async void PageList_SelectionChanged(object sender, SelectionChangedEventArgs e)
    {
        if (PageList.SelectedIndex < 0 || PageList.SelectedIndex == _pageIndex) return;
        CancelTool_Click(this, new RoutedEventArgs());
        _pageIndex = PageList.SelectedIndex;
        UpdatePageStatus();
        await RenderCurrentAsync();
    }

    private async void CanvasScroll_SizeChanged(object sender, SizeChangedEventArgs e)
    {
        if (_fitMode != FitMode.Custom) await RenderCurrentAsync();
    }

    private void UpdatePageStatus()
    {
        StatusPage.Text = $"第 {_pageIndex + 1} / {Math.Max(1, _pageCount)} 页";
        if (PageList.SelectedIndex != _pageIndex) PageList.SelectedIndex = _pageIndex;
    }

    private void BuildPageList()
    {
        PageList.Items.Clear();
        for (var index = 0; index < Math.Max(1, _pageCount); index++)
        {
            var thumb = new Image
            {
                Width = 128,
                Stretch = Microsoft.UI.Xaml.Media.Stretch.Uniform,
                HorizontalAlignment = HorizontalAlignment.Center,
            };
            var number = new TextBlock
            {
                Text = $"第 {index + 1} 页",
                FontSize = 10,
                HorizontalAlignment = HorizontalAlignment.Center,
                Foreground = (Microsoft.UI.Xaml.Media.Brush)Application.Current.Resources["TextFillColorTertiaryBrush"],
            };
            var stack = new StackPanel { Spacing = 5, Padding = new Thickness(4) };
            stack.Children.Add(new Border
            {
                Background = new Microsoft.UI.Xaml.Media.SolidColorBrush(Microsoft.UI.Colors.White),
                BorderBrush = (Microsoft.UI.Xaml.Media.Brush)Application.Current.Resources["CardStrokeColorDefaultBrush"],
                BorderThickness = new Thickness(1),
                Child = thumb,
            });
            stack.Children.Add(number);
            var item = new ListViewItem { Content = stack, Tag = index };
            PageList.Items.Add(item);
            _ = RenderThumbnailAsync(thumb, index);
        }
        PageList.SelectedIndex = _pageIndex;
    }

    private async Task RenderThumbnailAsync(Image target, int index)
    {
        try
        {
            var (pageWidth, pageHeight) = PageSize(index);
            var pixelWidth = 128;
            var pixelHeight = Math.Max(1, (int)(pixelWidth * pageHeight / pageWidth));
            var page = await Task.Run(() => Engine.Render(_pdfPath, index, pixelWidth, pixelHeight, 0));
            var bitmap = new WriteableBitmap(page.Width, page.Height);
            using var stream = bitmap.PixelBuffer.AsStream();
            var bgra = new byte[page.Width * page.Height * 4];
            for (var y = 0; y < page.Height; y++)
            {
                var source = y * page.Stride;
                var dest = y * page.Width * 4;
                for (var x = 0; x < page.Width; x++)
                {
                    bgra[dest + x * 4] = page.Bgra[source + x * 4 + 2];
                    bgra[dest + x * 4 + 1] = page.Bgra[source + x * 4 + 1];
                    bgra[dest + x * 4 + 2] = page.Bgra[source + x * 4];
                    bgra[dest + x * 4 + 3] = 255;
                }
            }
            stream.Write(bgra, 0, bgra.Length);
            bitmap.Invalidate();
            target.Source = bitmap;
            target.Height = pixelHeight * (128.0 / pixelWidth);
        }
        catch { }
    }

    private async void FitWidth_Click(object sender, RoutedEventArgs e)
    {
        _fitMode = FitMode.Width;
        await RenderCurrentAsync();
    }

    private async void FitPage_Click(object sender, RoutedEventArgs e)
    {
        _fitMode = FitMode.Page;
        await RenderCurrentAsync();
    }

    private async void ZoomIn_Click(object sender, RoutedEventArgs e)
    {
        _fitMode = FitMode.Custom;
        _zoom = Math.Min(4, (_displayWidth > 0 ? _displayWidth / Math.Max(1, CanvasScroll.ViewportWidth - 56) : _zoom) + 0.1);
        await RenderCurrentAsync();
    }

    private async void ZoomOut_Click(object sender, RoutedEventArgs e)
    {
        _fitMode = FitMode.Custom;
        _zoom = Math.Max(0.2, (_displayWidth > 0 ? _displayWidth / Math.Max(1, CanvasScroll.ViewportWidth - 56) : _zoom) - 0.1);
        await RenderCurrentAsync();
    }

    private async void Rotate_Click(object sender, RoutedEventArgs e)
    {
        CancelTool_Click(this, new RoutedEventArgs());
        _rotation = (_rotation + 90) % 360;
        await RenderCurrentAsync();
    }

    private async void ReadMode_Click(object sender, RoutedEventArgs e)
    {
        _readMode = !_readMode;
        Ribbon.Visibility = _readMode ? Visibility.Collapsed : Visibility.Visible;
        SidePanel.Visibility = _readMode ? Visibility.Collapsed : Visibility.Visible;
        SidePanelColumn.Width = _readMode ? new GridLength(0) : new GridLength(220);
        Inspector.Visibility = _readMode ? Visibility.Collapsed : Visibility.Visible;
        InspectorColumn.Width = _readMode ? new GridLength(0) : new GridLength(252);
        if (_readMode) Focus(FocusState.Programmatic);
        await Task.Yield();
        await RenderCurrentAsync();
    }

    private async void FullScreen_Click(object sender, RoutedEventArgs e)
    {
        var appWindow = _window.AppWindow;
        if (appWindow.Presenter.Kind == Microsoft.UI.Windowing.AppWindowPresenterKind.FullScreen)
            appWindow.SetPresenter(Microsoft.UI.Windowing.AppWindowPresenterKind.Overlapped);
        else
            appWindow.SetPresenter(Microsoft.UI.Windowing.AppWindowPresenterKind.FullScreen);
        await Task.Yield();
    }

    private async void ToggleSidebar_Click(object sender, RoutedEventArgs e)
    {
        var visible = SidePanel.Visibility == Visibility.Visible;
        SidePanel.Visibility = visible ? Visibility.Collapsed : Visibility.Visible;
        SidePanelColumn.Width = visible ? new GridLength(0) : new GridLength(220);
        await Task.Yield();
    }

    private async void ToggleInspector_Click(object sender, RoutedEventArgs e)
    {
        var visible = Inspector.Visibility == Visibility.Visible;
        Inspector.Visibility = visible ? Visibility.Collapsed : Visibility.Visible;
        InspectorColumn.Width = visible ? new GridLength(0) : new GridLength(252);
        await Task.Yield();
    }

    private void RibbonTabs_SelectionChanged(SelectorBar sender, SelectorBarSelectionChangedEventArgs args)
    {
        var selected = sender.SelectedItem?.Text ?? "首页";
        PanelHome.Visibility = selected == "首页" ? Visibility.Visible : Visibility.Collapsed;
        PanelRead.Visibility = selected == "阅读" ? Visibility.Visible : Visibility.Collapsed;
        PanelAnnotate.Visibility = selected == "注释" ? Visibility.Visible : Visibility.Collapsed;
        PanelPage.Visibility = selected == "页面" ? Visibility.Visible : Visibility.Collapsed;
        PanelView.Visibility = selected == "视图" ? Visibility.Visible : Visibility.Collapsed;
        RibbonPlaceholder.Visibility = selected is "转换" or "保护" ? Visibility.Visible : Visibility.Collapsed;
    }

    private void Open_Click(object sender, RoutedEventArgs e) => OpenRequested?.Invoke(this, EventArgs.Empty);

    public bool HasUnsavedEdits => DirtyText.Visibility == Visibility.Visible;

    public async Task<bool> ConfirmCloseAsync()
    {
        if (!HasUnsavedEdits) return true;
        var dialog = new ContentDialog
        {
            Title = "未保存的编辑",
            Content = "关闭标签页会丢弃本次会话中的高亮、页面删除或旋转。请先用“保存副本”导出 PDF。",
            PrimaryButtonText = "仍然关闭",
            CloseButtonText = "取消",
            DefaultButton = ContentDialogButton.Close,
            XamlRoot = XamlRoot,
        };
        return await dialog.ShowAsync() == ContentDialogResult.Primary;
    }

    private async void Close_Click(object sender, RoutedEventArgs e)
    {
        if (!await ConfirmCloseAsync()) return;
        _closing = true;
        CloseRequested?.Invoke(this, EventArgs.Empty);
    }

    private async void Save_Click(object sender, RoutedEventArgs e)
    {
        try
        {
            var picker = new FileSavePicker
            {
                SuggestedFileName = Path.GetFileNameWithoutExtension(_info.Name) + ".pdf",
                SuggestedStartLocation = PickerLocationId.DocumentsLibrary,
            };
            picker.FileTypeChoices.Add("PDF 文档", new List<string> { ".pdf" });
            WinRT.Interop.InitializeWithWindow.Initialize(picker, WinRT.Interop.WindowNative.GetWindowHandle(_window));
            var target = await picker.PickSaveFileAsync();
            if (target is null) return;
            File.Copy(_pdfPath, target.Path, true);
            DirtyText.Visibility = Visibility.Collapsed;
            StatusMode.Text = "已另存为 PDF";
        }
        catch (Exception error)
        {
            await ShowErrorAsync("保存失败", error.Message);
        }
    }

    private async void Print_Click(object sender, RoutedEventArgs e)
    {
        try
        {
            var process = Process.Start(new ProcessStartInfo(_pdfPath)
            {
                UseShellExecute = true,
                Verb = "print",
            });
            if (process is null) throw new InvalidOperationException("系统没有可用的 PDF 打印程序。");
        }
        catch (Exception error)
        {
            await ShowErrorAsync("打印失败", error.Message);
        }
    }

    private async void Search_Click(object sender, RoutedEventArgs e)
    {
        var input = new TextBox { PlaceholderText = "输入要查找的文字", MinWidth = 320 };
        var dialog = new ContentDialog
        {
            Title = "查找",
            Content = input,
            PrimaryButtonText = "查找",
            CloseButtonText = "取消",
            DefaultButton = ContentDialogButton.Primary,
            XamlRoot = XamlRoot,
        };
        if (await dialog.ShowAsync() != ContentDialogResult.Primary) return;
        var query = input.Text.Trim();
        if (query.Length == 0) return;
        try
        {
            for (var index = 0; index < _pageCount; index++)
            {
                var text = await Task.Run(() => Engine.PageText(_pdfPath, index));
                if (!text.Contains(query, StringComparison.OrdinalIgnoreCase)) continue;
                _pageIndex = index;
                PageList.SelectedIndex = index;
                UpdatePageStatus();
                await RenderCurrentAsync();
                return;
            }
            await ShowErrorAsync("查找", $"没有找到“{query}”。");
        }
        catch (Exception error)
        {
            await ShowErrorAsync("查找失败", error.Message);
        }
    }

    private void HighlightTool_Click(object sender, RoutedEventArgs e)
    {
        if (_rotation % 360 != 0)
        {
            _ = ShowErrorAsync("请先恢复页面方向", "高亮坐标要求页面未旋转；请关闭旋转后重试。");
            return;
        }
        CancelTool_Click(this, new RoutedEventArgs());
        _annotationTool = true;
        CanvasScroll.IsHitTestVisible = false;
        StatusMode.Text = "高亮：在页面上拖拽区域";
    }

    private void CancelTool_Click(object sender, RoutedEventArgs e)
    {
        _annotationTool = false;
        CanvasScroll.IsHitTestVisible = true;
        RemoveDraft();
        StatusMode.Text = _fitMode switch
        {
            FitMode.Width => "适合宽度",
            FitMode.Page => "适合页面",
            _ => "自定义缩放",
        };
    }

    private void RemoveDraft()
    {
        if (_draft is null) return;
        RemoveDraft(_draft);
        _draft = null;
    }

    private static void RemoveDraft(Microsoft.UI.Xaml.Shapes.Rectangle draft)
    {
        if (draft.Parent is Panel parent) parent.Children.Remove(draft);
    }

    private void AddDraftToCanvas()
    {
        if (_draft is null) return;
        CanvasArea.Children.Add(_draft);
        _draft.HorizontalAlignment = HorizontalAlignment.Left;
        _draft.VerticalAlignment = VerticalAlignment.Top;
    }

    private void MarkDirty()
    {
        DirtyText.Visibility = Visibility.Visible;
    }

    private EditSnapshot Capture() =>
        new(_pdfPath, _pageCount, _pageSizes.ToList(), _pageIndex, _rotation);

    private void PushUndo(EditSnapshot snapshot)
    {
        _undo.Push(snapshot);
        _redo.Clear();
        UpdateEditMenu();
    }

    private void UpdateEditMenu()
    {
        UndoMenuItem.IsEnabled = _undo.Count > 0;
        RedoMenuItem.IsEnabled = _redo.Count > 0;
    }

    private async void Undo_Click(object sender, RoutedEventArgs e)
    {
        if (_undo.Count == 0) return;
        _redo.Push(Capture());
        await ApplySnapshotAsync(_undo.Pop());
        UpdateEditMenu();
        StatusMode.Text = "已撤销";
    }

    private async void Redo_Click(object sender, RoutedEventArgs e)
    {
        if (_redo.Count == 0) return;
        _undo.Push(Capture());
        await ApplySnapshotAsync(_redo.Pop());
        UpdateEditMenu();
        StatusMode.Text = "已重做";
    }

    private async Task ApplySnapshotAsync(EditSnapshot snapshot)
    {
        CancelTool_Click(this, new RoutedEventArgs());
        _pdfPath = snapshot.PdfPath;
        _pageCount = Math.Max(1, snapshot.PageCount);
        _pageSizes = snapshot.PageSizes.ToList();
        while (_pageSizes.Count < _pageCount) _pageSizes.Add((595.28, 841.89));
        _pageIndex = Math.Clamp(snapshot.PageIndex, 0, _pageCount - 1);
        _rotation = snapshot.Rotation;
        PagesText.Text = _pageCount.ToString(CultureInfo.InvariantCulture);
        UpdatePageStatus();
        BuildPageList();
        MarkDirty();
        await RenderCurrentAsync();
    }

    private async Task ApplyEditAsync(EditResult edit, int preferredPage, string status)
    {
        _pdfPath = edit.PdfPath;
        _pageCount = Math.Max(1, edit.Pages);
        _pageSizes = edit.PageSizes
            .Select(pair => pair.Length >= 2
                ? ((double)pair[0], (double)pair[1])
                : (595.28, 841.89))
            .Take(_pageCount)
            .ToList();
        while (_pageSizes.Count < _pageCount) _pageSizes.Add((595.28, 841.89));
        _pageIndex = Math.Clamp(preferredPage, 0, _pageCount - 1);
        PagesText.Text = _pageCount.ToString(CultureInfo.InvariantCulture);
        UpdatePageStatus();
        BuildPageList();
        MarkDirty();
        await RenderCurrentAsync();
        StatusMode.Text = status;
    }

    private async void RotateLeft_Click(object sender, RoutedEventArgs e) => await RotatePageAsync(270);

    private async void RotateRight_Click(object sender, RoutedEventArgs e) => await RotatePageAsync(90);

    private async Task RotatePageAsync(int degrees)
    {
        var before = Capture();
        try
        {
            CancelTool_Click(this, new RoutedEventArgs());
            var updated = await Task.Run(() => Engine.RotatePage(_pdfPath, _pageIndex, degrees));
            PushUndo(before);
            _rotation = 0;
            await ApplyEditAsync(updated, _pageIndex, $"已旋转第 {_pageIndex + 1} 页");
        }
        catch (Exception error)
        {
            await ShowErrorAsync("旋转页面失败", error.Message);
        }
    }

    private async void DeletePage_Click(object sender, RoutedEventArgs e)
    {
        if (_pageCount <= 1)
        {
            await ShowErrorAsync("删除页面", "文档至少需要保留一页。");
            return;
        }
        var dialog = new ContentDialog
        {
            Title = "删除页面",
            Content = $"确定删除第 {_pageIndex + 1} 页？此操作只修改本次阅读会话，保存副本后才会写入文件。",
            PrimaryButtonText = "删除",
            CloseButtonText = "取消",
            DefaultButton = ContentDialogButton.Close,
            XamlRoot = XamlRoot,
        };
        if (await dialog.ShowAsync() != ContentDialogResult.Primary) return;
        var before = Capture();
        try
        {
            CancelTool_Click(this, new RoutedEventArgs());
            var updated = await Task.Run(() => Engine.DeletePage(_pdfPath, _pageIndex));
            PushUndo(before);
            await ApplyEditAsync(updated, Math.Min(_pageIndex, updated.Pages - 1), $"已删除第 {_pageIndex + 1} 页");
        }
        catch (Exception error)
        {
            await ShowErrorAsync("删除页面失败", error.Message);
        }
    }

    private void AnnotationLayer_PointerPressed(object sender, PointerRoutedEventArgs e)
    {
        if (!_annotationTool) return;
        var point = e.GetCurrentPoint(CanvasArea).Position;
        var origin = PageImage.TransformToVisual(CanvasArea).TransformPoint(new Windows.Foundation.Point(0, 0));
        if (point.X < origin.X || point.Y < origin.Y ||
            point.X > origin.X + PageImage.Width || point.Y > origin.Y + PageImage.Height) return;
        _dragStart = point;
        _draft = new Microsoft.UI.Xaml.Shapes.Rectangle
        {
            Fill = new Microsoft.UI.Xaml.Media.SolidColorBrush(Windows.UI.Color.FromArgb(90, 15, 108, 189)),
            Stroke = new Microsoft.UI.Xaml.Media.SolidColorBrush(Windows.UI.Color.FromArgb(255, 15, 108, 189)),
            StrokeThickness = 1,
            IsHitTestVisible = false,
            Width = 0,
            Height = 0,
        };
        _draft.Margin = new Thickness(point.X, point.Y, 0, 0);
        AddDraftToCanvas();
        CanvasArea.CapturePointer(e.Pointer);
        e.Handled = true;
    }

    private void AnnotationLayer_PointerMoved(object sender, PointerRoutedEventArgs e)
    {
        if (_draft is null || !_annotationTool) return;
        var point = e.GetCurrentPoint(CanvasArea).Position;
        var left = Math.Min(_dragStart.X, point.X);
        var top = Math.Min(_dragStart.Y, point.Y);
        var width = Math.Abs(point.X - _dragStart.X);
        var height = Math.Abs(point.Y - _dragStart.Y);
        _draft.Margin = new Thickness(left, top, 0, 0);
        _draft.Width = width;
        _draft.Height = height;
        e.Handled = true;
    }

    private async void AnnotationLayer_PointerReleased(object sender, PointerRoutedEventArgs e)
    {
        if (_draft is null || !_annotationTool) return;
        var draft = _draft;
        _draft = null;
        CanvasArea.ReleasePointerCapture(e.Pointer);
        var width = draft.Width;
        var height = draft.Height;
        if (!double.IsFinite(width) || !double.IsFinite(height) || width < 4 || height < 4)
        {
            RemoveDraft(draft);
            return;
        }
        var origin = PageImage.TransformToVisual(CanvasArea).TransformPoint(new Windows.Foundation.Point(0, 0));
        var left = draft.Margin.Left - origin.X;
        var top = draft.Margin.Top - origin.Y;
        var x1 = Math.Clamp(left / Math.Max(1, PageImage.Width), 0, 1);
        var x2 = Math.Clamp((left + width) / Math.Max(1, PageImage.Width), 0, 1);
        var y1 = Math.Clamp(top / Math.Max(1, PageImage.Height), 0, 1);
        var y2 = Math.Clamp((top + height) / Math.Max(1, PageImage.Height), 0, 1);
        RemoveDraft(draft);
        var before = Capture();
        try
        {
            var updated = await Task.Run(() => Engine.AddHighlight(_pdfPath, _pageIndex, x1, y1, x2, y2));
            _annotationTool = false;
            CanvasScroll.IsHitTestVisible = true;
            PushUndo(before);
            await ApplyEditAsync(updated, _pageIndex, "已添加高亮");
        }
        catch (Exception error)
        {
            _annotationTool = false;
            CanvasScroll.IsHitTestVisible = true;
            await ShowErrorAsync("添加高亮失败", error.Message);
        }
        e.Handled = true;
    }

    private void AnnotationLayer_PointerCaptureLost(object sender, PointerRoutedEventArgs e)
    {
        RemoveDraft();
    }

    private async void Root_KeyDown(object sender, KeyRoutedEventArgs e)
    {
        if (e.Key == Windows.System.VirtualKey.Escape && _annotationTool)
        {
            CancelTool_Click(this, new RoutedEventArgs());
            e.Handled = true;
        }
        else if (e.Key == Windows.System.VirtualKey.Escape && _readMode)
        {
            ReadMode_Click(this, new RoutedEventArgs());
            e.Handled = true;
        }
        else if (e.Key == Windows.System.VirtualKey.PageDown)
        {
            _pageIndex = Math.Min(_pageCount - 1, _pageIndex + 1);
            UpdatePageStatus();
            await RenderCurrentAsync();
            e.Handled = true;
        }
        else if (e.Key == Windows.System.VirtualKey.PageUp)
        {
            _pageIndex = Math.Max(0, _pageIndex - 1);
            UpdatePageStatus();
            await RenderCurrentAsync();
            e.Handled = true;
        }
    }

    private async Task ShowErrorAsync(string title, string message)
    {
        var dialog = new ContentDialog
        {
            Title = title,
            Content = message,
            CloseButtonText = "知道了",
            XamlRoot = XamlRoot,
        };
        await dialog.ShowAsync();
    }

    private static string FormatSize(long size) => size switch
    {
        < 1024 => $"{size} B",
        < 1024 * 1024 => $"{size / 1024.0:F1} KB",
        _ => $"{size / (1024.0 * 1024.0):F1} MB",
    };
}
