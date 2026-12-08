using System.Text.Json.Serialization;

namespace Oread.Models;

public sealed class RecentEntry
{
    [JsonPropertyName("path")] public string Path { get; init; } = string.Empty;
    [JsonPropertyName("name")] public string Name { get; init; } = string.Empty;
    [JsonPropertyName("format")] public string Format { get; init; } = string.Empty;
    [JsonPropertyName("openedAt")] public long OpenedAt { get; init; }
}

public static class RecentStore
{
    private static string StorePath
    {
        get
        {
            var dir = System.IO.Path.Combine(
                Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), "oread");
            return System.IO.Path.Combine(dir, "recent.json");
        }
    }

    public static IReadOnlyList<RecentEntry> Load()
    {
        try
        {
            if (!File.Exists(StorePath)) return Array.Empty<RecentEntry>();
            var entries = System.Text.Json.JsonSerializer.Deserialize<List<RecentEntry>>(File.ReadAllText(StorePath));
            return (entries ?? new List<RecentEntry>())
                .Where(entry => File.Exists(entry.Path))
                .Take(10)
                .ToList();
        }
        catch { return Array.Empty<RecentEntry>(); }
    }

    public static void Record(DocumentInfo info)
    {
        try
        {
            var entries = Load().Where(entry => !string.Equals(entry.Path, info.Path, StringComparison.OrdinalIgnoreCase)).ToList();
            entries.Insert(0, new RecentEntry
            {
                Path = info.Path,
                Name = info.Name,
                Format = info.Format,
                OpenedAt = DateTimeOffset.UtcNow.ToUnixTimeSeconds(),
            });
            entries = entries.Take(10).ToList();
            Directory.CreateDirectory(System.IO.Path.GetDirectoryName(StorePath)!);
            File.WriteAllText(StorePath, System.Text.Json.JsonSerializer.Serialize(entries));
        }
        catch { }
    }
}
