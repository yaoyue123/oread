using System.Runtime.InteropServices;
using System.Text.Json;
using System.Text.Json.Serialization;
using Oread.Models;

namespace Oread.Interop;

internal static partial class Engine
{
    private const string Library = "oread_core";

    [LibraryImport(Library, StringMarshalling = StringMarshalling.Utf8)]
    private static partial IntPtr oread_open_document(string path);

    [LibraryImport(Library, StringMarshalling = StringMarshalling.Utf8)]
    private static partial int oread_render_page(
        string pdfPath, uint pageIndex, uint width, uint height, uint rotation, out OreadImage image);

    [LibraryImport(Library)]
    private static partial void oread_free_image(IntPtr data, nuint length);

    [LibraryImport(Library)]
    private static partial void oread_free_string(IntPtr value);

    [LibraryImport(Library)]
    private static partial IntPtr oread_last_error();

    [LibraryImport(Library, StringMarshalling = StringMarshalling.Utf8)]
    private static partial IntPtr oread_page_text(string pdfPath, uint pageIndex);

    [LibraryImport(Library, StringMarshalling = StringMarshalling.Utf8)]
    private static partial IntPtr oread_add_highlight(
        string pdfPath, uint pageIndex, double x1, double y1, double x2, double y2);

    [LibraryImport(Library, StringMarshalling = StringMarshalling.Utf8)]
    private static partial IntPtr oread_delete_page(string pdfPath, uint pageIndex);

    [LibraryImport(Library, StringMarshalling = StringMarshalling.Utf8)]
    private static partial IntPtr oread_rotate_page(string pdfPath, uint pageIndex, int degrees);

    [LibraryImport(Library)]
    private static partial IntPtr oread_version();

    [StructLayout(LayoutKind.Sequential)]
    private struct OreadImage
    {
        public IntPtr Data;
        public nuint Length;
        public uint Width;
        public uint Height;
        public uint Stride;
    }

    public static DocumentInfo Open(string path)
    {
        var pointer = oread_open_document(path);
        if (pointer == IntPtr.Zero)
            throw new InvalidOperationException("文档引擎没有返回结果");
        try
        {
            var json = Marshal.PtrToStringUTF8(pointer) ?? string.Empty;
            var error = JsonSerializer.Deserialize<ErrorPayload>(json);
            if (!string.IsNullOrWhiteSpace(error?.Error))
                throw new InvalidOperationException(error.Error);
            var info = JsonSerializer.Deserialize<DocumentInfo>(json);
            return info ?? throw new InvalidOperationException("文档信息为空");
        }
        finally
        {
            oread_free_string(pointer);
        }
    }

    public static RenderedPage Render(string pdfPath, int pageIndex, int width, int height, int rotation)
    {
        var result = oread_render_page(
            pdfPath,
            (uint)pageIndex,
            (uint)Math.Max(1, width),
            (uint)Math.Max(1, height),
            (uint)((rotation % 360 + 360) % 360),
            out var image);
        if (result != 0)
            throw new InvalidOperationException(LastError() ?? "渲染页面失败");
        try
        {
            var length = checked((int)image.Length);
            var bytes = new byte[length];
            Marshal.Copy(image.Data, bytes, 0, length);
            return new RenderedPage((int)image.Width, (int)image.Height, (int)image.Stride, bytes);
        }
        finally
        {
            oread_free_image(image.Data, image.Length);
        }
    }

    public static EditResult AddHighlight(string pdfPath, int pageIndex, double x1, double y1, double x2, double y2)
    {
        var pointer = oread_add_highlight(pdfPath, (uint)pageIndex, x1, y1, x2, y2);
        return ReadEditResult(pointer);
    }

    public static EditResult DeletePage(string pdfPath, int pageIndex)
    {
        var pointer = oread_delete_page(pdfPath, (uint)pageIndex);
        return ReadEditResult(pointer);
    }

    public static EditResult RotatePage(string pdfPath, int pageIndex, int degrees)
    {
        var pointer = oread_rotate_page(pdfPath, (uint)pageIndex, degrees);
        return ReadEditResult(pointer);
    }

    public static string PageText(string pdfPath, int pageIndex)
    {
        var pointer = oread_page_text(pdfPath, (uint)pageIndex);
        if (pointer == IntPtr.Zero) return string.Empty;
        try
        {
            return Marshal.PtrToStringUTF8(pointer) ?? string.Empty;
        }
        finally
        {
            oread_free_string(pointer);
        }
    }

    public static string Version()
    {
        var pointer = oread_version();
        if (pointer == IntPtr.Zero) return "0.0.0";
        try { return Marshal.PtrToStringUTF8(pointer) ?? "0.0.0"; }
        finally { oread_free_string(pointer); }
    }

    private static EditResult ReadEditResult(IntPtr pointer)
    {
        if (pointer == IntPtr.Zero) throw new InvalidOperationException("文档引擎没有返回结果");
        try
        {
            var json = Marshal.PtrToStringUTF8(pointer) ?? string.Empty;
            var error = JsonSerializer.Deserialize<ErrorPayload>(json);
            if (!string.IsNullOrWhiteSpace(error?.Error)) throw new InvalidOperationException(error.Error);
            var payload = JsonSerializer.Deserialize<EditResult>(json);
            return payload ?? throw new InvalidOperationException("编辑结果为空");
        }
        finally
        {
            oread_free_string(pointer);
        }
    }

    private sealed record ErrorPayload(
        [property: JsonPropertyName("error")] string? Error);

    private static string? LastError()
    {
        var pointer = oread_last_error();
        if (pointer == IntPtr.Zero) return null;
        try { return Marshal.PtrToStringUTF8(pointer); }
        finally { oread_free_string(pointer); }
    }
}

internal sealed record RenderedPage(int Width, int Height, int Stride, byte[] Bgra);

internal sealed record EditResult(
    [property: JsonPropertyName("pdf_path")] string PdfPath,
    [property: JsonPropertyName("pages")] int Pages,
    [property: JsonPropertyName("page_sizes")] float[][] PageSizes);
