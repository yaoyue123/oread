//! Native document engine for the 开阅 (oread) WinUI shell.
//!
//! The C ABI is deliberately small: the C# shell asks the engine to open a
//! document, then renders pages as RGBA buffers. OFD/CAJ are normalized to a
//! temporary PDF and rendered through PDFium, so reader/editor behaviour is the
//! same for every supported input format.

mod caj;
mod document;
mod ofd;
mod pdfium_engine;

use std::ffi::{CStr, CString};
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::Serialize;
use serde_json::json;

static LAST_ERROR: Mutex<String> = Mutex::new(String::new());

#[repr(C)]
pub struct OreadImage {
    pub data: *mut u8,
    pub length: usize,
    pub width: u32,
    pub height: u32,
    pub stride: u32,
}

#[derive(Serialize)]
struct OpenedInfo {
    name: String,
    path: String,
    format: String,
    variant: String,
    pages: usize,
    title: String,
    author: String,
    size: u64,
    note: String,
    pdf_path: String,
    page_sizes: Vec<(f32, f32)>,
}

fn set_error(message: impl Into<String>) {
    if let Ok(mut guard) = LAST_ERROR.lock() {
        *guard = message.into();
    }
}

fn to_c_string(value: String) -> *mut std::os::raw::c_char {
    match CString::new(value) {
        Ok(value) => value.into_raw(),
        Err(_) => CString::new("{\"error\":\"invalid string\"}")
            .map(|value| value.into_raw())
            .unwrap_or(std::ptr::null_mut()),
    }
}

fn read_c_path(path: *const std::os::raw::c_char) -> Result<PathBuf, String> {
    if path.is_null() {
        return Err("路径为空".into());
    }
    let path = unsafe { CStr::from_ptr(path) }
        .to_str()
        .map_err(|error| format!("路径不是有效 UTF-8：{error}"))?;
    Ok(PathBuf::from(path))
}

fn write_pdf_cache(bytes: &[u8]) -> Result<PathBuf, String> {
    let dir = std::env::temp_dir().join("oread").join("documents");
    std::fs::create_dir_all(&dir).map_err(|error| format!("创建临时目录失败：{error}"))?;
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|value| value.as_nanos())
        .unwrap_or_default();
    let path = dir.join(format!("doc-{stamp}-{}.pdf", std::process::id()));
    std::fs::write(&path, bytes).map_err(|error| format!("写入临时 PDF 失败：{error}"))?;
    Ok(path)
}

/// Opens an OFD/CAJ/PDF and returns a JSON description, including the
/// normalized PDF cache path used by subsequent render calls.
#[no_mangle]
pub extern "C" fn oread_open_document(
    path: *const std::os::raw::c_char,
) -> *mut std::os::raw::c_char {
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(
        || -> Result<String, String> {
            let source = read_c_path(path)?;
            let opened = document::open(source.to_string_lossy().as_ref())?;
            let pdf_path = write_pdf_cache(&opened.pdf)?;
            let sizes = pdfium_engine::page_sizes(&pdf_path).unwrap_or_default();
            let info = OpenedInfo {
                name: opened.name,
                path: opened.path,
                format: opened.format,
                variant: opened.variant,
                pages: opened.pages,
                title: opened.title,
                author: opened.author,
                size: opened.size,
                note: opened.note,
                pdf_path: pdf_path.to_string_lossy().into_owned(),
                page_sizes: sizes,
            };
            serde_json::to_string(&info).map_err(|error| error.to_string())
        },
    ));

    match result {
        Ok(Ok(json)) => to_c_string(json),
        Ok(Err(error)) => {
            set_error(error.clone());
            to_c_string(json!({ "error": error }).to_string())
        }
        Err(_) => {
            set_error("文档引擎发生内部错误");
            to_c_string(json!({ "error": "文档引擎发生内部错误" }).to_string())
        }
    }
}

/// Renders one page as RGBA. The caller owns the returned buffer and frees it
/// with `oread_free_image`.
///
/// # Safety
/// `out` must be a valid writable pointer to an `OreadImage`.
#[no_mangle]
pub unsafe extern "C" fn oread_render_page(
    pdf_path: *const std::os::raw::c_char,
    page_index: u32,
    width: u32,
    height: u32,
    rotation: u32,
    out: *mut OreadImage,
) -> i32 {
    if out.is_null() {
        set_error("输出参数为空");
        return 1;
    }
    let result =
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| -> Result<(), String> {
            let path = read_c_path(pdf_path)?;
            let rendered = pdfium_engine::render_page(&path, page_index, width, height, rotation)?;
            let mut data = rendered.rgba.into_boxed_slice();
            let length = data.len();
            let ptr = data.as_mut_ptr();
            std::mem::forget(data);
            unsafe {
                *out = OreadImage {
                    data: ptr,
                    length,
                    width: rendered.width,
                    height: rendered.height,
                    stride: rendered.stride,
                };
            }
            Ok(())
        }));

    match result {
        Ok(Ok(())) => 0,
        Ok(Err(error)) => {
            set_error(error);
            1
        }
        Err(_) => {
            set_error("渲染页面时发生内部错误");
            1
        }
    }
}

/// # Safety
/// `data` must come from `oread_render_page` and `length` must be the same value.
#[no_mangle]
pub unsafe extern "C" fn oread_free_image(data: *mut u8, length: usize) {
    if data.is_null() || length == 0 {
        return;
    }
    unsafe {
        let raw = std::slice::from_raw_parts_mut(data, length);
        let _ = Box::from_raw(raw as *mut [u8]);
    }
}

fn save_edited_pdf(document: &mut lopdf::Document) -> Result<PathBuf, String> {
    let dir = std::env::temp_dir().join("oread").join("documents");
    std::fs::create_dir_all(&dir).map_err(|error| format!("创建临时目录失败：{error}"))?;
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|value| value.as_nanos())
        .unwrap_or_default();
    let path = dir.join(format!("edit-{stamp}-{}.pdf", std::process::id()));
    document
        .save(&path)
        .map_err(|error| format!("写入编辑后的 PDF 失败：{error}"))?;
    Ok(path)
}

fn annotation_rect(x1: f64, y1: f64, x2: f64, y2: f64) -> (f64, f64, f64, f64) {
    (x1.min(x2), y1.min(y2), x1.max(x2), y1.max(y2))
}

/// # Safety
/// `pdf_path` must be a valid NUL-terminated UTF-8 C string.
#[no_mangle]
pub unsafe extern "C" fn oread_add_highlight(
    pdf_path: *const std::os::raw::c_char,
    page_index: u32,
    x1: f64,
    y1: f64,
    x2: f64,
    y2: f64,
    red: u8,
    green: u8,
    blue: u8,
) -> *mut std::os::raw::c_char {
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(
        || -> Result<String, String> {
            let path = read_c_path(pdf_path)?;
            let mut document =
                lopdf::Document::load(&path).map_err(|error| format!("打开 PDF 失败：{error}"))?;
            let pages = document.get_pages();
            let page_id = *pages
                .get(&(page_index + 1))
                .ok_or_else(|| format!("找不到第 {} 页", page_index + 1))?;
            let (left, bottom, right, top) = annotation_rect(x1, y1, x2, y2);
            let mut annotation = lopdf::Dictionary::new();
            annotation.set("Type", "Annot");
            annotation.set("Subtype", "Highlight");
            annotation.set(
                "Rect",
                lopdf::Object::Array(vec![
                    lopdf::Object::Real(left as f32),
                    lopdf::Object::Real(bottom as f32),
                    lopdf::Object::Real(right as f32),
                    lopdf::Object::Real(top as f32),
                ]),
            );
            annotation.set(
                "QuadPoints",
                lopdf::Object::Array(vec![
                    lopdf::Object::Real(left as f32),
                    lopdf::Object::Real(top as f32),
                    lopdf::Object::Real(right as f32),
                    lopdf::Object::Real(top as f32),
                    lopdf::Object::Real(left as f32),
                    lopdf::Object::Real(bottom as f32),
                    lopdf::Object::Real(right as f32),
                    lopdf::Object::Real(bottom as f32),
                ]),
            );
            annotation.set(
                "C",
                lopdf::Object::Array(vec![
                    lopdf::Object::Real(red as f32 / 255.0),
                    lopdf::Object::Real(green as f32 / 255.0),
                    lopdf::Object::Real(blue as f32 / 255.0),
                ]),
            );
            annotation.set("CA", lopdf::Object::Real(0.35));
            annotation.set("F", lopdf::Object::Integer(4));
            annotation.set("Contents", lopdf::Object::string_literal("开阅高亮"));
            let annotation_id = document.add_object(lopdf::Object::Dictionary(annotation));
            let page = document
                .get_object_mut(page_id)
                .map_err(|error| error.to_string())?
                .as_dict_mut()
                .map_err(|error| error.to_string())?;
            match page.get_mut(b"Annots") {
                Ok(lopdf::Object::Array(items)) => {
                    items.push(lopdf::Object::Reference(annotation_id))
                }
                _ => {
                    page.set(
                        "Annots",
                        lopdf::Object::Array(vec![lopdf::Object::Reference(annotation_id)]),
                    );
                }
            }
            let output = save_edited_pdf(&mut document)?;
            Ok(json!({ "pdf_path": output.to_string_lossy() }).to_string())
        },
    ));

    match result {
        Ok(Ok(json)) => to_c_string(json),
        Ok(Err(error)) => {
            set_error(error.clone());
            to_c_string(json!({ "error": error }).to_string())
        }
        Err(_) => {
            set_error("添加高亮时发生内部错误");
            to_c_string(json!({ "error": "添加高亮时发生内部错误" }).to_string())
        }
    }
}

/// # Safety
/// `pdf_path` must be a valid NUL-terminated UTF-8 C string.
#[no_mangle]
pub unsafe extern "C" fn oread_rotate_page(
    pdf_path: *const std::os::raw::c_char,
    page_index: u32,
    degrees: i32,
) -> *mut std::os::raw::c_char {
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(
        || -> Result<String, String> {
            let path = read_c_path(pdf_path)?;
            let mut document =
                lopdf::Document::load(&path).map_err(|error| format!("打开 PDF 失败：{error}"))?;
            let pages = document.get_pages();
            let page_id = *pages
                .get(&(page_index + 1))
                .ok_or_else(|| format!("找不到第 {} 页", page_index + 1))?;
            let normalized = degrees.rem_euclid(360);
            let page = document
                .get_object_mut(page_id)
                .map_err(|error| error.to_string())?
                .as_dict_mut()
                .map_err(|error| error.to_string())?;
            page.set("Rotate", lopdf::Object::Integer(normalized as i64));
            let output = save_edited_pdf(&mut document)?;
            Ok(json!({ "pdf_path": output.to_string_lossy() }).to_string())
        },
    ));

    match result {
        Ok(Ok(json)) => to_c_string(json),
        Ok(Err(error)) => {
            set_error(error.clone());
            to_c_string(json!({ "error": error }).to_string())
        }
        Err(_) => {
            set_error("旋转页面时发生内部错误");
            to_c_string(json!({ "error": "旋转页面时发生内部错误" }).to_string())
        }
    }
}

/// # Safety
/// `pdf_path` must be a valid NUL-terminated UTF-8 C string.
#[no_mangle]
pub unsafe extern "C" fn oread_page_text(
    pdf_path: *const std::os::raw::c_char,
    page_index: u32,
) -> *mut std::os::raw::c_char {
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(
        || -> Result<String, String> {
            let path = read_c_path(pdf_path)?;
            pdfium_engine::page_text(&path, page_index)
        },
    ));
    match result {
        Ok(Ok(text)) => to_c_string(text),
        Ok(Err(error)) => {
            set_error(error.clone());
            to_c_string(json!({ "error": error }).to_string())
        }
        Err(_) => {
            set_error("读取文本时发生内部错误");
            to_c_string("{}".into())
        }
    }
}

#[no_mangle]
pub extern "C" fn oread_last_error() -> *mut std::os::raw::c_char {
    let message = LAST_ERROR
        .lock()
        .map(|guard| guard.clone())
        .unwrap_or_default();
    to_c_string(message)
}

/// # Safety
/// `value` must be a pointer returned by this library and not freed before.
#[no_mangle]
pub unsafe extern "C" fn oread_free_string(value: *mut std::os::raw::c_char) {
    if value.is_null() {
        return;
    }
    unsafe {
        let _ = CString::from_raw(value);
    }
}

#[no_mangle]
pub extern "C" fn oread_version() -> *mut std::os::raw::c_char {
    to_c_string(env!("CARGO_PKG_VERSION").to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn opens_sample_ofd() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("testdata")
            .join("sample.ofd");
        let c = CString::new(path.to_string_lossy().as_ref()).unwrap();
        let raw = oread_open_document(c.as_ptr());
        let value = unsafe { CStr::from_ptr(raw) }.to_str().unwrap().to_string();
        unsafe { oread_free_string(raw) };
        let parsed: serde_json::Value = serde_json::from_str(&value).unwrap();
        assert_eq!(parsed["format"], "OFD");
        assert!(parsed["pdf_path"].as_str().unwrap().ends_with(".pdf"));
    }

    #[test]
    fn renders_sample_page() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("testdata")
            .join("sample.ofd");
        let opened = document::open(path.to_string_lossy().as_ref()).unwrap();
        let temp = tempfile::NamedTempFile::new().unwrap();
        std::fs::write(temp.path(), &opened.pdf).unwrap();
        let rendered = pdfium_engine::render_page(temp.path(), 0, 400, 565, 0).unwrap();
        assert_eq!(rendered.width, 400);
        assert!(rendered.height > 400);
        assert_eq!(
            rendered.rgba.len(),
            rendered.width as usize * rendered.height as usize * 4
        );
    }
}
