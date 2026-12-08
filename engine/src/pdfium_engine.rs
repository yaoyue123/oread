use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use pdfium_render::prelude::*;

static PDFIUM: OnceLock<Pdfium> = OnceLock::new();

fn library_path() -> Result<PathBuf, String> {
    if let Ok(path) = std::env::var("OREAD_PDFIUM") {
        let path = PathBuf::from(path);
        if path.is_file() {
            return Ok(path);
        }
    }
    let mut candidates = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            candidates.push(dir.join("pdfium.dll"));
        }
    }
    candidates.push(PathBuf::from("pdfium.dll"));
    candidates.push(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("vendor")
            .join("pdfium")
            .join("bin")
            .join("pdfium.dll"),
    );
    candidates
        .into_iter()
        .find(|path| path.is_file())
        .ok_or_else(|| "找不到 pdfium.dll".to_string())
}

fn pdfium() -> Result<&'static Pdfium, String> {
    if let Some(pdfium) = PDFIUM.get() {
        return Ok(pdfium);
    }
    let path = library_path()?;
    let bindings =
        Pdfium::bind_to_library(&path).map_err(|error| format!("加载 pdfium 失败：{error}"))?;
    let pdfium = Pdfium::new(bindings);
    let _ = PDFIUM.set(pdfium);
    PDFIUM.get().ok_or_else(|| "初始化 pdfium 失败".to_string())
}

pub fn page_sizes(pdf_path: &Path) -> Result<Vec<(f32, f32)>, String> {
    let pdfium = pdfium()?;
    let document = pdfium
        .load_pdf_from_file(pdf_path, None)
        .map_err(|error| format!("打开 PDF 失败：{error}"))?;
    let mut sizes = Vec::with_capacity(document.pages().len() as usize);
    for page in document.pages().iter() {
        sizes.push((page.width().value, page.height().value));
    }
    Ok(sizes)
}

pub struct RenderedPage {
    pub width: u32,
    pub height: u32,
    pub stride: u32,
    pub rgba: Vec<u8>,
}

pub fn render_page(
    pdf_path: &Path,
    page_index: u32,
    target_width: u32,
    target_height: u32,
    rotation: u32,
) -> Result<RenderedPage, String> {
    let pdfium = pdfium()?;
    let document = pdfium
        .load_pdf_from_file(pdf_path, None)
        .map_err(|error| format!("打开 PDF 失败：{error}"))?;
    let page = document
        .pages()
        .get(page_index as i32)
        .map_err(|error| format!("读取第 {} 页失败：{error}", page_index + 1))?;
    let rotation = match rotation % 360 {
        90 => PdfPageRenderRotation::Degrees90,
        180 => PdfPageRenderRotation::Degrees180,
        270 => PdfPageRenderRotation::Degrees270,
        _ => PdfPageRenderRotation::None,
    };
    let mut config = PdfRenderConfig::new()
        .set_target_width(target_width.max(1) as i32)
        .set_target_height(target_height.max(1) as i32);
    if rotation != PdfPageRenderRotation::None {
        config = config.rotate(rotation, true);
    }
    let bitmap = page
        .render_with_config(&config)
        .map_err(|error| format!("渲染第 {} 页失败：{error}", page_index + 1))?;
    let width = bitmap.width() as u32;
    let height = bitmap.height() as u32;
    Ok(RenderedPage {
        width,
        height,
        stride: width * 4,
        rgba: bitmap.as_rgba_bytes(),
    })
}

pub fn page_text(pdf_path: &Path, page_index: u32) -> Result<String, String> {
    let pdfium = pdfium()?;
    let document = pdfium
        .load_pdf_from_file(pdf_path, None)
        .map_err(|error| format!("打开 PDF 失败：{error}"))?;
    let page = document
        .pages()
        .get(page_index as i32)
        .map_err(|error| format!("读取第 {} 页失败：{error}", page_index + 1))?;
    let text = page.text().map_err(|error| error.to_string())?;
    Ok(text.all())
}

/// Adds a highlight using normalized page coordinates, with the origin at the
/// top-left of the displayed page and x/y in the range 0..1.
///
/// The highlight is a semi-transparent filled rectangle inserted into the page
/// content stream, so it renders in every PDF reader and in thumbnails. For now
/// pages with an intrinsic `/Rotate` value are rejected; mapping display corners
/// back through the page matrix is left for a later page-rotation pass.
pub fn add_highlight(
    pdf_path: &Path,
    page_index: u32,
    x1: f64,
    y1: f64,
    x2: f64,
    y2: f64,
) -> Result<Vec<u8>, String> {
    let pdfium = pdfium()?;
    let document = pdfium
        .load_pdf_from_file(pdf_path, None)
        .map_err(|error| format!("打开 PDF 失败：{error}"))?;
    let page_count = document.pages().len();
    if page_index >= page_count as u32 {
        return Err(format!("找不到第 {} 页", page_index + 1));
    }
    {
        let mut page = document
            .pages()
            .get(page_index as i32)
            .map_err(|error| format!("读取第 {} 页失败：{error}", page_index + 1))?;
        if !matches!(page.rotation(), Ok(PdfPageRenderRotation::None)) {
            return Err("该页面带有固有旋转，暂不支持区域高亮。".into());
        }
        let page_width = page.width().value as f64;
        let page_height = page.height().value as f64;
        let left = x1.clamp(0.0, 1.0) * page_width;
        let right = x2.clamp(0.0, 1.0) * page_width;
        let top = (1.0 - y1.clamp(0.0, 1.0)) * page_height;
        let bottom = (1.0 - y2.clamp(0.0, 1.0)) * page_height;
        if (right - left).abs() < 1.0 || (top - bottom).abs() < 1.0 {
            return Err("高亮区域太小。".into());
        }
        let objects = page.objects_mut();
        let mut highlight = objects
            .create_path_object_rect(
                PdfRect::new_from_values(bottom as f32, left as f32, top as f32, right as f32),
                None,
                None,
                Some(PdfColor::new(255, 214, 0, 90)),
            )
            .map_err(|error| format!("创建高亮区域失败：{error}"))?;
        highlight
            .set_blend_mode(PdfPageObjectBlendMode::Multiply)
            .map_err(|error| format!("设置高亮混合模式失败：{error}"))?;
        highlight
            .set_fill_color(PdfColor::new(255, 214, 0, 90))
            .map_err(|error| format!("设置高亮颜色失败：{error}"))?;
    }
    document
        .save_to_bytes()
        .map_err(|error| format!("写入编辑后的 PDF 失败：{error}"))
}

/// Deletes one page and returns the saved PDF bytes.
pub fn delete_page(pdf_path: &Path, page_index: u32) -> Result<Vec<u8>, String> {
    let pdfium = pdfium()?;
    let document = pdfium
        .load_pdf_from_file(pdf_path, None)
        .map_err(|error| format!("打开 PDF 失败：{error}"))?;
    let page_count = document.pages().len();
    if page_count <= 1 {
        return Err("文档至少需要保留一页。".into());
    }
    if page_index >= page_count as u32 {
        return Err(format!("找不到第 {} 页", page_index + 1));
    }
    document
        .pages()
        .get(page_index as i32)
        .map_err(|error| format!("读取第 {} 页失败：{error}", page_index + 1))?
        .delete()
        .map_err(|error| format!("删除第 {} 页失败：{error}", page_index + 1))?;
    document
        .save_to_bytes()
        .map_err(|error| format!("写入编辑后的 PDF 失败：{error}"))
}

#[cfg(test)]
mod edit_tests {
    use super::*;

    fn sample_pdf() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("testdata")
            .join("sample.pdf")
    }

    #[test]
    fn adds_highlight_and_renders_it() {
        let original = render_page(&sample_pdf(), 0, 400, 565, 0).unwrap();
        let bytes = add_highlight(&sample_pdf(), 0, 0.1, 0.2, 0.6, 0.4).unwrap();
        let temp = tempfile::NamedTempFile::new().unwrap();
        std::fs::write(temp.path(), &bytes).unwrap();
        let edited = render_page(temp.path(), 0, 400, 565, 0).unwrap();
        assert_ne!(original.rgba, edited.rgba);
        let x = (0.35 * edited.width as f32) as usize;
        let y = (0.30 * edited.height as f32) as usize;
        let index = (y * edited.width as usize + x) * 4;
        let pixel = &edited.rgba[index..index + 4];
        assert!(
            pixel[0] > 240 && pixel[1] > 200 && pixel[2] < 220,
            "pixel={pixel:?}"
        );
    }

    #[test]
    fn rotates_page_and_updates_geometry() {
        let bytes = rotate_page(&sample_pdf(), 0, 90).unwrap();
        let temp = tempfile::NamedTempFile::new().unwrap();
        std::fs::write(temp.path(), &bytes).unwrap();
        let pdfium = pdfium().unwrap();
        let document = pdfium.load_pdf_from_file(temp.path(), None).unwrap();
        let page = document.pages().get(0).unwrap();
        assert_eq!(page.rotation().unwrap(), PdfPageRenderRotation::Degrees90);
        assert!(page.width().value > page.height().value);
    }

    #[test]
    fn deletes_one_page_and_keeps_remaining() {
        let pdfium = pdfium().unwrap();
        let mut document = pdfium.create_new_pdf().unwrap();
        document
            .pages_mut()
            .create_page_at_end(PdfPagePaperSize::a4())
            .unwrap();
        document
            .pages_mut()
            .create_page_at_end(PdfPagePaperSize::a4())
            .unwrap();
        let source = tempfile::NamedTempFile::new().unwrap();
        document.save_to_file(source.path()).unwrap();
        let bytes = delete_page(source.path(), 0).unwrap();
        let target = tempfile::NamedTempFile::new().unwrap();
        std::fs::write(target.path(), &bytes).unwrap();
        let check = pdfium.load_pdf_from_file(target.path(), None).unwrap();
        assert_eq!(check.pages().len(), 1);
        assert!(delete_page(target.path(), 0).unwrap_err().contains("至少"));
    }

    #[test]
    fn rejects_highlight_on_rotated_page() {
        let pdfium = pdfium().unwrap();
        let document = pdfium.load_pdf_from_file(&sample_pdf(), None).unwrap();
        document
            .pages()
            .get(0)
            .unwrap()
            .set_rotation(PdfPageRenderRotation::Degrees90);
        let temp = tempfile::NamedTempFile::new().unwrap();
        document.save_to_file(temp.path()).unwrap();
        let error = add_highlight(temp.path(), 0, 0.1, 0.2, 0.6, 0.4).unwrap_err();
        assert!(error.contains("固有旋转"));
    }
}

/// Rotates one page by the given number of degrees and returns the saved PDF.
pub fn rotate_page(pdf_path: &Path, page_index: u32, degrees: i32) -> Result<Vec<u8>, String> {
    let pdfium = pdfium()?;
    let document = pdfium
        .load_pdf_from_file(pdf_path, None)
        .map_err(|error| format!("打开 PDF 失败：{error}"))?;
    if page_index >= document.pages().len() as u32 {
        return Err(format!("找不到第 {} 页", page_index + 1));
    }
    {
        let mut page = document
            .pages()
            .get(page_index as i32)
            .map_err(|error| format!("读取第 {} 页失败：{error}", page_index + 1))?;
        let current = page.rotation().map_err(|error| error.to_string())?;
        let next = (current.as_degrees() as i32 + degrees).rem_euclid(360);
        let rotation = match next {
            90 => PdfPageRenderRotation::Degrees90,
            180 => PdfPageRenderRotation::Degrees180,
            270 => PdfPageRenderRotation::Degrees270,
            _ => PdfPageRenderRotation::None,
        };
        page.set_rotation(rotation);
    }
    document
        .save_to_bytes()
        .map_err(|error| format!("写入编辑后的 PDF 失败：{error}"))
}
