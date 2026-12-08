namespace Oread;

internal static class SettingsStore
{
    private static string Folder =>
        System.IO.Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), "oread");

    public static string? Read(string key)
    {
        try
        {
            var path = System.IO.Path.Combine(Folder, key + ".txt");
            return File.Exists(path) ? File.ReadAllText(path).Trim() : null;
        }
        catch { return null; }
    }

    public static void Write(string key, string value)
    {
        try
        {
            Directory.CreateDirectory(Folder);
            File.WriteAllText(System.IO.Path.Combine(Folder, key + ".txt"), value);
        }
        catch { }
    }
}
