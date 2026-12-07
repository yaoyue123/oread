//! CAJ-family container detection and PDF extraction.
//!
//! KDH 2.00 stores a PDF compressed with a fixed repeating XOR after a 254-byte
//! header. Other CAJ/KDH/NH/TEB variants in this project are handled only when a
//! complete PDF stream is present; unsupported variants fail explicitly.

use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Variant {
    Pdf,
    EmbeddedPdf,
    Caj,
    Kdh,
    Nh,
    Teb,
    Unknown,
}

impl Variant {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Pdf => "PDF",
            Self::EmbeddedPdf => "内嵌 PDF",
            Self::Caj => "CAJ",
            Self::Kdh => "KDH",
            Self::Nh => "NH",
            Self::Teb => "TEB",
            Self::Unknown => "未知",
        }
    }
}

impl fmt::Display for Variant {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

const PDF_MAGIC: &[u8] = b"%PDF-";
const PDF_EOF: &[u8] = b"%%EOF";
const KDH_KEY: &[u8] = b"FZHMEI";
const KDH_HEADER_LEN: usize = 254;

pub fn detect(data: &[u8]) -> Variant {
    let trimmed = data
        .iter()
        .position(|b| !matches!(b, 0xEF | 0xBB | 0xBF | 0 | b'\t' | b'\r' | b'\n' | b' '))
        .map(|index| &data[index..])
        .unwrap_or(data);
    if trimmed.starts_with(PDF_MAGIC) {
        return Variant::Pdf;
    }
    if data.starts_with(b"KDH") {
        return if decrypt_kdh(data).is_some() {
            Variant::Kdh
        } else if contains(data, PDF_MAGIC) {
            Variant::EmbeddedPdf
        } else {
            Variant::Kdh
        };
    }
    for (magic, variant) in [
        (b"CAJ".as_slice(), Variant::Caj),
        (b"NH".as_slice(), Variant::Nh),
        (b"TEB".as_slice(), Variant::Teb),
    ] {
        if data.starts_with(magic) {
            return if contains(data, PDF_MAGIC) {
                Variant::EmbeddedPdf
            } else {
                variant
            };
        }
    }
    if contains(data, PDF_MAGIC) {
        Variant::EmbeddedPdf
    } else {
        Variant::Unknown
    }
}

pub fn extract_pdf(data: &[u8]) -> Result<Vec<u8>, String> {
    if data.starts_with(b"KDH") {
        if let Some(pdf) = decrypt_kdh(data) {
            return Ok(pdf);
        }
        return Err("KDH 解密失败：文件头或密钥不匹配".into());
    }

    let start = find(data, PDF_MAGIC).ok_or_else(|| {
        "文件中没有找到可提取的 PDF。该 CAJ/KDH 变体暂不支持，或文件已损坏。".to_string()
    })?;
    let end = rfind(&data[start..], PDF_EOF)
        .map(|offset| start + offset + PDF_EOF.len())
        .ok_or_else(|| "内嵌 PDF 缺少 %%EOF，文件可能不完整".to_string())?;
    if end <= start || end - start < 64 {
        return Err("内嵌 PDF 数据过小，无法读取".into());
    }
    Ok(data[start..end].to_vec())
}

fn decrypt_kdh(data: &[u8]) -> Option<Vec<u8>> {
    if data.len() <= KDH_HEADER_LEN {
        return None;
    }
    let mut out = Vec::with_capacity(data.len() - KDH_HEADER_LEN);
    for (index, byte) in data[KDH_HEADER_LEN..].iter().enumerate() {
        out.push(byte ^ KDH_KEY[index % KDH_KEY.len()]);
    }
    if !out.starts_with(PDF_MAGIC) {
        return None;
    }
    if let Some(end) = rfind(&out, PDF_EOF) {
        out.truncate(end + PDF_EOF.len());
    }
    (out.len() > 64).then_some(out)
}

pub fn count_pdf_pages(pdf: &[u8]) -> usize {
    let needle = b"/Type";
    let mut count = 0;
    let mut from = 0;
    while let Some(offset) = find(&pdf[from..], needle) {
        let mut cursor = from + offset + needle.len();
        while cursor < pdf.len() && pdf[cursor].is_ascii_whitespace() {
            cursor += 1;
        }
        if pdf.get(cursor..cursor + 5) == Some(b"/Page") {
            let next = pdf.get(cursor + 5).copied().unwrap_or(b' ');
            if !next.is_ascii_alphanumeric() {
                count += 1;
            }
        }
        from += offset + needle.len();
    }
    count
}

fn contains(haystack: &[u8], needle: &[u8]) -> bool {
    find(haystack, needle).is_some()
}

fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() || haystack.len() < needle.len() {
        return None;
    }
    haystack
        .windows(needle.len())
        .position(|window| window == needle)
}

fn rfind(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() || haystack.len() < needle.len() {
        return None;
    }
    haystack
        .windows(needle.len())
        .rposition(|window| window == needle)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn synthetic_pdf() -> Vec<u8> {
        b"%PDF-1.6\n1 0 obj<</Type/Catalog/Pages 2 0 R>>endobj\n2 0 obj<</Type/Pages/Kids[3 0 R]/Count 1>>endobj\n3 0 obj<</Type/Page/Parent 2 0 R>>endobj\n%%EOF\n".to_vec()
    }

    #[test]
    fn detects_pdf() {
        assert_eq!(detect(&synthetic_pdf()), Variant::Pdf);
    }

    #[test]
    fn extracts_embedded_pdf() {
        let pdf = synthetic_pdf();
        let mut data = b"CAJ\x00\x01\x02".to_vec();
        data.extend_from_slice(&pdf);
        assert_eq!(detect(&data), Variant::EmbeddedPdf);
        let extracted = extract_pdf(&data).unwrap();
        assert!(extracted.starts_with(b"%PDF-"));
        assert!(extracted.ends_with(b"%%EOF"));
        assert_eq!(count_pdf_pages(&extracted), 1);
    }

    #[test]
    fn decrypts_kdh() {
        let pdf = synthetic_pdf();
        let mut data = vec![b' '; KDH_HEADER_LEN];
        data[..12].copy_from_slice(b"KDH 2.00 Cop");
        for (index, byte) in pdf.iter().enumerate() {
            data.push(byte ^ KDH_KEY[index % KDH_KEY.len()]);
        }
        assert_eq!(detect(&data), Variant::Kdh);
        let extracted = extract_pdf(&data).unwrap();
        assert!(extracted.starts_with(b"%PDF-1.6"));
        assert!(extracted.ends_with(b"%%EOF"));
        assert!(!extracted.windows(KDH_KEY.len()).any(|w| w == KDH_KEY));
    }

    #[test]
    fn rejects_unknown_caj() {
        let data = b"CAJ\x00\x00\x00binary without a pdf".to_vec();
        let error = extract_pdf(&data).unwrap_err();
        assert!(error.contains("没有找到"));
    }
}
