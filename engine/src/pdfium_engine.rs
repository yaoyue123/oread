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
