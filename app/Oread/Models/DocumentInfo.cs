using System.Text.Json.Serialization;

namespace Oread.Models;

public sealed class DocumentInfo
{
    [JsonPropertyName("name")] public string Name { get; init; } = string.Empty;
    [JsonPropertyName("path")] public string Path { get; init; } = string.Empty;
    [JsonPropertyName("format")] public string Format { get; init; } = string.Empty;
    [JsonPropertyName("variant")] public string Variant { get; init; } = string.Empty;
    [JsonPropertyName("pages")] public int Pages { get; init; }
    [JsonPropertyName("title")] public string Title { get; init; } = string.Empty;
    [JsonPropertyName("author")] public string Author { get; init; } = string.Empty;
    [JsonPropertyName("size")] public long Size { get; init; }
    [JsonPropertyName("note")] public string Note { get; init; } = string.Empty;
    [JsonPropertyName("pdf_path")] public string PdfPath { get; init; } = string.Empty;
    [JsonPropertyName("page_sizes")] public float[][] PageSizes { get; init; } = Array.Empty<float[]>();

    public string DisplayTitle =>
        !string.IsNullOrWhiteSpace(Title) ? Title : Name;
    public float PageWidth => PageSizes.Length > 0 && PageSizes[0].Length > 0 ? PageSizes[0][0] : 595.28f;
    public float PageHeight => PageSizes.Length > 0 && PageSizes[0].Length > 1 ? PageSizes[0][1] : 841.89f;
}
