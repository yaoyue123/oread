using Microsoft.UI.Xaml;
namespace Oread;
public partial class App : Application
{
    private Window? _window;
    public App()
    {
        InitializeComponent();
        UnhandledException += (_, args) =>
        {
            try
            {
                File.WriteAllText(
                    System.IO.Path.Combine(System.IO.Path.GetTempPath(), "oread-ui-error.txt"),
                    args.Exception?.ToString() ?? "unknown UI error");
            }
            catch { }
        };
        AppDomain.CurrentDomain.UnhandledException += (_, args) =>
        {
            try
            {
                File.WriteAllText(
                    System.IO.Path.Combine(System.IO.Path.GetTempPath(), "oread-ui-error.txt"),
                    args.ExceptionObject?.ToString() ?? "unknown error");
            }
            catch { }
        };
    }
    protected override void OnLaunched(LaunchActivatedEventArgs args)
    {
        var window = new MainWindow();
        _window = window;
        window.Activate();
        var commandLine = Environment.GetCommandLineArgs();
        if (commandLine.Length > 1 && File.Exists(commandLine[1]))
            _ = window.OpenPathAsync(commandLine[1]);
    }
}
