use std::path::Path;

use crate::caj;
use crate::ofd;

#[derive(Debug, Clone)]
pub struct OpenedDocument {
    pub name: String,
    pub path: String,
    pub format: String,
    pub variant: String,
    pub pages: usize,
    pub title: String,
    pub author: String,
    pub size: u64,
    pub note: String,
    pub pdf: Vec<u8>,
}

pub fn open(path: &str) -> Result<OpenedDocument, String> {
    let path_buf = Path::new(path);
    let metadata = std::fs::metadata(path_buf).map_err(|error| format!("无法访问文件：{error}"))?;
    if !metadata.is_file() {
        return Err("请选择一个文件，而不是文件夹".into());
    }
    if metadata.len() > 1024 * 1024 * 1024 {
        return Err("文件超过 1 GB，开阅暂不支持打开这么大的文档".into());
    }
    let data = std::fs::read(path_buf).map_err(|error| format!("读取文件失败：{error}"))?;
    let name = path_buf
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or("document")
        .to_string();
    let extension = path_buf
        .extension()
        .and_then(|value| value.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    let trimmed = trim_prefix(&data);

    if trimmed.starts_with(b"%PDF-") || extension == "pdf" {
        let pages = caj::count_pdf_pages(&data);
        return Ok(OpenedDocument {
            name,
            path: path.to_string(),
            format: "PDF".into(),
            variant: "PDF".into(),
            pages,
            title: String::new(),
            author: String::new(),
            size: metadata.len(),
            note: String::new(),
            pdf: data,
        });
    }

    let caj_extension = matches!(extension.as_str(), "caj" | "kdh" | "nh" | "teb");
    let caj_magic = data.starts_with(b"CAJ")
        || data.starts_with(b"KDH")
        || data.starts_with(b"NH")
        || data.starts_with(b"TEB");
    if caj_extension || caj_magic {
        let variant = caj::detect(&data);
        let pdf = caj::extract_pdf(&data)?;
        let pages = caj::count_pdf_pages(&pdf);
        let note = match variant {
            caj::Variant::Kdh => "KDH 2.00 · 已解密并提取 PDF",
            caj::Variant::EmbeddedPdf => "内嵌 PDF · 已无损提取",
            caj::Variant::Pdf => "PDF 文档",
            _ => "CAJ 家族文档 · 已提取 PDF",
        };
        return Ok(OpenedDocument {
            name,
            path: path.to_string(),
            format: "CAJ".into(),
            variant: variant.as_str().into(),
            pages,
            title: String::new(),
            author: String::new(),
            size: metadata.len(),
            note: note.into(),
            pdf,
        });
    }

    if extension == "ofd" || data.starts_with(b"PK\x03\x04") {
        let document = ofd::parse(&data)?;
        let title = document.title.clone();
        let author = document.author.clone();
        let pages = document.pages.len();
        let pdf = ofd::write_pdf(&document, &title)?;
        return Ok(OpenedDocument {
            name,
            path: path.to_string(),
            format: "OFD".into(),
            variant: "OFD".into(),
            pages,
            title,
            author,
            size: metadata.len(),
            note: "版式已解析".into(),
            pdf,
        });
    }

    Err("不支持这个文件。开阅可以打开 .ofd、.caj、.kdh、.nh、.teb 和 .pdf。".into())
}

fn trim_prefix(data: &[u8]) -> &[u8] {
    let start = data
        .iter()
        .position(|byte| !matches!(byte, 0xEF | 0xBB | 0xBF | 0 | b'\t' | b'\r' | b'\n' | b' '))
        .unwrap_or(0);
    &data[start..]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opens_pdf() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("sample.pdf");
        std::fs::write(
            &path,
            b"%PDF-1.4\n1 0 obj<</Type/Catalog>>endobj\n2 0 obj<</Type/Page>>endobj\n%%EOF\n",
        )
        .unwrap();
        let opened = open(path.to_str().unwrap()).unwrap();
        assert_eq!(opened.format, "PDF");
        assert!(opened.pdf.starts_with(b"%PDF-"));
    }

    #[test]
    fn opens_sample_caj() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("testdata")
            .join("sample.caj");
        if !path.exists() {
            return;
        }
        let opened = open(path.to_str().unwrap()).unwrap();
        assert_eq!(opened.format, "CAJ");
        assert!(opened.pdf.starts_with(b"%PDF-"));
        assert!(opened.pages >= 1);
    }

    #[test]
    fn opens_sample_ofd() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("testdata")
            .join("sample.ofd");
        if !path.exists() {
            return;
        }
        let opened = open(path.to_str().unwrap()).unwrap();
        assert_eq!(opened.format, "OFD");
        assert_eq!(opened.pages, 1);
        assert!(opened.pdf.starts_with(b"%PDF-"));
    }
}
