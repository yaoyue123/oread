//! OFD (GB/T 33190-2016) parsing.
//!
//! The reader intentionally implements the parts needed for reading and PDF
//! export: pages, text with per-glyph advances, vector paths, images
//! (JPEG/PNG/GIF/JBIG2), resources and the document template.

mod pdf;

use std::collections::HashMap;
use std::io::{Cursor, Read};

use encoding_rs::GB18030;
use roxmltree::{Document as XmlDocument, Node};
use zip::ZipArchive;

pub use pdf::write_pdf;

#[derive(Debug, Clone, Default)]
pub struct Document {
    pub title: String,
    pub author: String,
    pub text: String,
    pub pages: Vec<Page>,
}

#[derive(Debug, Clone, Default)]
pub struct Page {
    pub width: f64,
    pub height: f64,
    pub objects: Vec<Object>,
    pub text: String,
}

#[derive(Debug, Clone)]
pub enum Object {
    Text(TextObject),
    Path(PathObject),
    Image(ImageObject),
}

#[derive(Debug, Clone, Default, Copy)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

#[derive(Debug, Clone, Default)]
pub struct TextObject {
    pub size: f64,
    pub color: [u8; 3],
    pub weight: f64,
    pub runs: Vec<TextRun>,
}

#[derive(Debug, Clone, Default)]
pub struct TextRun {
    pub x: f64,
    pub y: f64,
    pub text: String,
    pub delta_x: Vec<f64>,
    pub delta_y: Vec<f64>,
}

#[derive(Debug, Clone, Default)]
pub struct PathObject {
    pub boundary: Rect,
    pub data: String,
    pub line_width: f64,
    pub stroke_color: [u8; 3],
    pub fill_color: [u8; 3],
    pub stroke: bool,
    pub fill: bool,
}

#[derive(Debug, Clone, Default)]
pub struct ImageObject {
    pub boundary: Rect,
    pub resource_id: String,
    pub data: Vec<u8>,
    pub format: String,
    pub pixel_width: u32,
    pub pixel_height: u32,
}

/// Parse an OFD package from memory.
pub fn parse(data: &[u8]) -> Result<Document, String> {
    let mut archive = ZipArchive::new(Cursor::new(data))
        .map_err(|error| format!("无法读取 OFD 压缩包：{error}"))?;
    let names = archive_names(&mut archive);
    let root_xml = read_entry(&mut archive, &names, "OFD.xml")?;
    let root_text = decode_xml(&root_xml)?;
    let root = root_text.parse()?;
    let doc_root = find_descendant(root.root_element(), "DocRoot")
        .and_then(|node| node.text())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| "OFD.xml 缺少 DocRoot".to_string())?;
    let doc_root = normalize_path(doc_root);
    let base_dir = doc_root
        .rsplit_once('/')
        .map(|(dir, _)| dir.to_string())
        .unwrap_or_default();

    let document_xml = read_entry(&mut archive, &names, &doc_root)?;
    let document_text = decode_xml(&document_xml)?;
    let document = document_text.parse()?;
    let root_node = document.root_element();
    let common = child(root_node, "CommonData");
    let title = common
        .and_then(|node| child(node, "Title"))
        .and_then(|node| node.text())
        .unwrap_or_default()
        .trim()
        .to_string();
    let author = common
        .and_then(|node| child(node, "Author"))
        .map(|node| node.text().unwrap_or_default().trim().to_string())
        .unwrap_or_default();
    let page_area = common
        .and_then(|node| child(node, "PageArea"))
        .and_then(|node| child(node, "PhysicalBox"))
        .and_then(|node| node.text())
        .map(parse_rect)
        .unwrap_or(Rect {
            x: 0.0,
            y: 0.0,
            width: 210.0,
            height: 297.0,
        });

    let template_path = common
        .and_then(|node| child(node, "TemplatePage"))
        .and_then(|node| node.attribute("BaseLoc"))
        .map(|value| join_path(&base_dir, value));
    let template_objects = match template_path.as_deref() {
        Some(path) => match read_entry(&mut archive, &names, path) {
            Ok(xml) => decode_xml(&xml)
                .ok()
                .and_then(|text| text.parse().ok().map(|parsed| parse_page(&parsed).1))
                .unwrap_or_default(),
            Err(_) => Vec::new(),
        },
        None => Vec::new(),
    };

    let resources = build_resources(&mut archive, &names, &base_dir);
    let mut doc = Document {
        title,
        author,
        ..Default::default()
    };

    let pages_node =
        child(root_node, "Pages").ok_or_else(|| "Document.xml 缺少 Pages".to_string())?;
    for page_node in children(pages_node, "Page") {
        let base_loc = page_node.attribute("BaseLoc").unwrap_or_default();
        if base_loc.is_empty() {
            continue;
        }
        let path = join_path(&base_dir, base_loc);
        let xml = match read_entry(&mut archive, &names, &path) {
            Ok(value) => value,
            Err(_) => continue,
        };
        let page_text = decode_xml(&xml)?;
        let parsed = page_text.parse()?;
        let (box_rect, objects) = parse_page(&parsed);
        let mut page = Page {
            width: if box_rect.width > 0.0 {
                box_rect.width
            } else {
                page_area.width
            },
            height: if box_rect.height > 0.0 {
                box_rect.height
            } else {
                page_area.height
            },
            ..Default::default()
        };
        page.objects.extend(template_objects.clone());
        page.objects.extend(objects);
        resolve_images(&mut archive, &names, &resources, &mut page);
        for object in &page.objects {
            if let Object::Text(text) = object {
                for run in &text.runs {
                    page.text.push_str(&run.text);
                }
                if !text.runs.is_empty() {
                    page.text.push(' ');
                }
            }
        }
        doc.text.push_str(&page.text);
        doc.pages.push(page);
    }

    if doc.pages.is_empty() {
        return Err("OFD 文档没有可读取的页面".into());
    }
    Ok(doc)
}

fn parse_page(document: &XmlDocument) -> (Rect, Vec<Object>) {
    let root = document.root_element();
    let area = child(root, "Area")
        .and_then(|node| child(node, "PhysicalBox"))
        .and_then(|node| node.text())
        .map(parse_rect)
        .unwrap_or_default();
    let mut layers = Vec::new();
    if let Some(content) = child(root, "Content") {
        layers.extend(children(content, "Layer"));
    }
    layers.extend(children(root, "Layer"));

    let mut objects = Vec::new();
    for layer in layers {
        for node in layer.children().filter(Node::is_element) {
            match node.tag_name().name() {
                "TextObject" => objects.push(Object::Text(parse_text(node))),
                "PathObject" => objects.push(Object::Path(parse_path(node))),
                "ImageObject" => objects.push(Object::Image(parse_image(node))),
                _ => {}
            }
        }
    }
    (area, objects)
}

fn parse_text(node: Node) -> TextObject {
    let boundary = node
        .attribute("Boundary")
        .map(parse_rect)
        .unwrap_or_default();
    let size = node
        .attribute("Size")
        .and_then(|value| value.parse::<f64>().ok())
        .filter(|value| *value > 0.0)
        .unwrap_or(3.5);
    let color = node
        .attribute("FillColor")
        .map(parse_color)
        .or_else(|| {
            child(node, "FillColor")
                .and_then(|node| node.attribute("Value"))
                .map(parse_color)
        })
        .unwrap_or([0, 0, 0]);
    let weight = node
        .attribute("Weight")
        .and_then(|value| value.parse::<f64>().ok())
        .unwrap_or(400.0);

    let mut runs = Vec::new();
    for code in children(node, "TextCode") {
        let text = code
            .text()
            .unwrap_or_default()
            .trim_matches(|c| c == '\r' || c == '\n');
        if text.is_empty() {
            continue;
        }
        let offset_x = code
            .attribute("X")
            .and_then(|value| value.parse::<f64>().ok())
            .unwrap_or(0.0);
        let offset_y = code
            .attribute("Y")
            .and_then(|value| value.parse::<f64>().ok())
            .unwrap_or(size * 0.88);
        runs.push(TextRun {
            x: boundary.x + offset_x,
            y: boundary.y + offset_y,
            text: text.to_string(),
            delta_x: code
                .attribute("DeltaX")
                .map(parse_delta)
                .unwrap_or_default(),
            delta_y: code
                .attribute("DeltaY")
                .map(parse_delta)
                .unwrap_or_default(),
        });
    }
    if runs.is_empty() {
        let text = node.text().unwrap_or_default().trim();
        if !text.is_empty() {
            runs.push(TextRun {
                x: boundary.x,
                y: boundary.y + size * 0.88,
                text: text.to_string(),
                delta_x: Vec::new(),
                delta_y: Vec::new(),
            });
        }
    }

    TextObject {
        size,
        color,
        weight,
        runs,
    }
}

fn parse_path(node: Node) -> PathObject {
    let boundary = node
        .attribute("Boundary")
        .map(parse_rect)
        .unwrap_or_default();
    let stroke_color = node
        .attribute("StrokeColor")
        .map(parse_color)
        .or_else(|| {
            child(node, "StrokeColor")
                .and_then(|node| node.attribute("Value"))
                .map(parse_color)
        })
        .unwrap_or([0, 0, 0]);
    let fill_color = node
        .attribute("FillColor")
        .map(parse_color)
        .or_else(|| {
            child(node, "FillColor")
                .and_then(|node| node.attribute("Value"))
                .map(parse_color)
        })
        .unwrap_or([0, 0, 0]);
    let line_width = node
        .attribute("LineWidth")
        .and_then(|value| value.parse::<f64>().ok())
        .unwrap_or(0.25);
    let stroke = parse_bool(node.attribute("Stroke"), true);
    let fill = parse_bool(node.attribute("Fill"), false);
    let data = child(node, "AbbreviatedData")
        .and_then(|node| node.text())
        .unwrap_or_default()
        .trim()
        .to_string();
    PathObject {
        boundary,
        data,
        line_width,
        stroke_color,
        fill_color,
        stroke,
        fill,
    }
}

fn parse_image(node: Node) -> ImageObject {
    ImageObject {
        boundary: node
            .attribute("Boundary")
            .map(parse_rect)
            .unwrap_or_default(),
        resource_id: node.attribute("ResourceID").unwrap_or_default().to_string(),
        ..Default::default()
    }
}

fn build_resources(
    archive: &mut ZipArchive<Cursor<&[u8]>>,
    names: &[String],
    base_dir: &str,
) -> HashMap<String, String> {
    let mut resources = HashMap::new();
    for name in names {
        let lower = name.to_ascii_lowercase();
        if !lower.ends_with("res.xml") {
            continue;
        }
        let Ok(bytes) = read_entry(archive, names, name) else {
            continue;
        };
        let Ok(text) = decode_xml(&bytes) else {
            continue;
        };
        let Ok(xml) = text.parse() else {
            continue;
        };
        let root = xml.root_element();
        let res_base = root.attribute("BaseLoc").unwrap_or_default();
        let dir = name
            .rsplit_once('/')
            .map(|(dir, _)| dir.to_string())
            .unwrap_or_else(|| base_dir.to_string());
        for node in root.descendants().filter(Node::is_element) {
            match node.tag_name().name() {
                "Res" => {
                    let Some(id) = node.attribute("ID") else {
                        continue;
                    };
                    let loc = child(node, "ResFile")
                        .and_then(|child| child.text())
                        .or_else(|| node.attribute("BaseLoc"))
                        .map(str::trim)
                        .filter(|value| !value.is_empty());
                    if let Some(loc) = loc {
                        let path = join_path(&dir, &join_path(res_base, loc));
                        resources.insert(normalize_id(id), path);
                    }
                }
                "MultiMedia" => {
                    let Some(id) = node.attribute("ID") else {
                        continue;
                    };
                    let Some(loc) = child(node, "MediaFile").and_then(|child| child.text()) else {
                        continue;
                    };
                    let path = join_path(&dir, &join_path(res_base, loc.trim()));
                    resources.insert(normalize_id(id), path);
                }
                _ => {}
            }
        }
    }

    // Some generators omit the media table. Fall back to file names under Res/.
    for name in names {
        let normalized = name.replace('\\', "/");
        if !normalized.contains("/Res/") && !normalized.starts_with("Res/") {
            continue;
        }
        let lower = normalized.to_ascii_lowercase();
        if !(lower.ends_with(".png")
            || lower.ends_with(".jpg")
            || lower.ends_with(".jpeg")
            || lower.ends_with(".gif")
            || lower.ends_with(".jb2")
            || lower.ends_with(".jbig2"))
        {
            continue;
        }
        let stem = normalized
            .rsplit('/')
            .next()
            .unwrap_or_default()
            .rsplit_once('.')
            .map(|(stem, _)| stem)
            .unwrap_or_default();
        resources
            .entry(normalize_id(stem))
            .or_insert_with(|| normalized.clone());
        if let Some((_, suffix)) = stem.rsplit_once('_') {
            resources
                .entry(normalize_id(suffix))
                .or_insert_with(|| normalized.clone());
        }
    }
    resources
}

fn resolve_images(
    archive: &mut ZipArchive<Cursor<&[u8]>>,
    names: &[String],
    resources: &HashMap<String, String>,
    page: &mut Page,
) {
    for object in &mut page.objects {
        let Object::Image(image) = object else {
            continue;
        };
        let Some(path) = resources.get(&normalize_id(&image.resource_id)) else {
            continue;
        };
        let Ok(raw) = read_entry(archive, names, path) else {
            continue;
        };
        if let Some(decoded) = decode_image(&raw) {
            image.data = decoded.data;
            image.format = decoded.format;
            image.pixel_width = decoded.width;
            image.pixel_height = decoded.height;
        }
    }
}

fn decode_image(raw: &[u8]) -> Option<DecodedImage> {
    if let Ok(decoded) = image::load_from_memory(raw) {
        let format = image::guess_format(raw)
            .map(|format| match format {
                image::ImageFormat::Jpeg => "jpeg",
                image::ImageFormat::Gif => "gif",
                _ => "png",
            })
            .unwrap_or("png");
        return Some(DecodedImage {
            width: decoded.width(),
            height: decoded.height(),
            data: raw.to_vec(),
            format: format.to_string(),
        });
    }

    // OFD invoices commonly store the seal as a standalone JBIG2 file.
    let decoded = pdfluent_jbig2::decode(raw)
        .or_else(|_| pdfluent_jbig2::decode_embedded(raw, None))
        .ok()?;
    let width = decoded.width();
    let height = decoded.height();
    if width == 0 || height == 0 {
        return None;
    }
    let mut collector = BitmapCollector::new(width, height);
    decoded.decode(&mut collector).ok()?;
    let image = image::GrayImage::from_raw(width, height, collector.pixels)?;
    let mut png = Cursor::new(Vec::new());
    image.write_to(&mut png, image::ImageFormat::Png).ok()?;
    Some(DecodedImage {
        width,
        height,
        data: png.into_inner(),
        format: "png".to_string(),
    })
}

struct DecodedImage {
    width: u32,
    height: u32,
    data: Vec<u8>,
    format: String,
}

struct BitmapCollector {
    width: u32,
    height: u32,
    pixels: Vec<u8>,
    x: u32,
    y: u32,
}

impl BitmapCollector {
    fn new(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            pixels: vec![255; width as usize * height as usize],
            x: 0,
            y: 0,
        }
    }

    fn put(&mut self, black: bool) {
        if self.x < self.width && self.y < self.height {
            let index = self.y as usize * self.width as usize + self.x as usize;
            self.pixels[index] = if black { 0 } else { 255 };
        }
        self.x += 1;
    }
}

impl pdfluent_jbig2::Decoder for BitmapCollector {
    fn push_pixel(&mut self, black: bool) {
        self.put(black);
    }

    fn push_pixel_chunk(&mut self, black: bool, chunk_count: u32) {
        for _ in 0..chunk_count * 8 {
            self.put(black);
        }
    }

    fn next_line(&mut self) {
        self.x = 0;
        self.y += 1;
    }
}

fn parse_delta(value: &str) -> Vec<f64> {
    let mut tokens = value.split_whitespace().peekable();
    let mut result = Vec::new();
    while let Some(token) = tokens.next() {
        if token == "g" {
            let count = tokens
                .next()
                .and_then(|value| value.parse::<usize>().ok())
                .unwrap_or(0);
            let mut values = Vec::new();
            while let Some(next) = tokens.peek() {
                if *next == "g" {
                    break;
                }
                let Some(value) = tokens.next().and_then(|value| value.parse::<f64>().ok()) else {
                    break;
                };
                values.push(value);
            }
            if count == 0 || values.is_empty() {
                continue;
            }
            if values.len() == 1 {
                result.extend(std::iter::repeat_n(values[0], count));
            } else if values.len() >= count {
                result.extend(values.into_iter().take(count));
            } else {
                let head = count.saturating_sub(values.len() - 1);
                result.extend(std::iter::repeat_n(values[0], head));
                result.extend(values[1..].iter().copied());
            }
        } else if let Ok(value) = token.parse::<f64>() {
            result.push(value);
        }
    }
    result
}

fn parse_rect(value: &str) -> Rect {
    let mut parts = value
        .split_whitespace()
        .filter_map(|part| part.parse::<f64>().ok());
    Rect {
        x: parts.next().unwrap_or(0.0),
        y: parts.next().unwrap_or(0.0),
        width: parts.next().unwrap_or(0.0),
        height: parts.next().unwrap_or(0.0),
    }
}

fn parse_bool(value: Option<&str>, default: bool) -> bool {
    match value {
        Some(value) if !value.trim().is_empty() => {
            matches!(value.trim().to_ascii_lowercase().as_str(), "true" | "1")
        }
        _ => default,
    }
}

fn parse_color(value: &str) -> [u8; 3] {
    let value = value.trim();
    if value.is_empty()
        || value.eq_ignore_ascii_case("none")
        || value.eq_ignore_ascii_case("transparent")
    {
        return [0, 0, 0];
    }
    let hex = value
        .strip_prefix('#')
        .or_else(|| value.strip_prefix("0x"))
        .unwrap_or(value);
    if hex.len() == 6 && hex.chars().all(|c| c.is_ascii_hexdigit()) {
        return [
            u8::from_str_radix(&hex[0..2], 16).unwrap_or(0),
            u8::from_str_radix(&hex[2..4], 16).unwrap_or(0),
            u8::from_str_radix(&hex[4..6], 16).unwrap_or(0),
        ];
    }
    if hex.len() == 3 && hex.chars().all(|c| c.is_ascii_hexdigit()) {
        let expand = |c: char| u8::from_str_radix(&format!("{c}{c}"), 16).unwrap_or(0);
        let mut chars = hex.chars();
        return [
            expand(chars.next().unwrap_or('0')),
            expand(chars.next().unwrap_or('0')),
            expand(chars.next().unwrap_or('0')),
        ];
    }
    let parts: Vec<f64> = value
        .split(|c: char| c == ',' || c.is_ascii_whitespace())
        .filter(|part| !part.is_empty())
        .filter_map(|part| part.parse().ok())
        .collect();
    match parts.as_slice() {
        [gray] => {
            let value = gray.clamp(0.0, 255.0) as u8;
            [value, value, value]
        }
        [r, g, b] => [clamp_color(*r), clamp_color(*g), clamp_color(*b)],
        [c, m, y, k] => {
            let (c, m, y, k) = (
                c.clamp(0.0, 1.0),
                m.clamp(0.0, 1.0),
                y.clamp(0.0, 1.0),
                k.clamp(0.0, 1.0),
            );
            [
                ((1.0 - c) * (1.0 - k) * 255.0).round() as u8,
                ((1.0 - m) * (1.0 - k) * 255.0).round() as u8,
                ((1.0 - y) * (1.0 - k) * 255.0).round() as u8,
            ]
        }
        _ => [0, 0, 0],
    }
}

fn clamp_color(value: f64) -> u8 {
    if value <= 1.0 {
        (value * 255.0).round().clamp(0.0, 255.0) as u8
    } else {
        value.round().clamp(0.0, 255.0) as u8
    }
}

struct XmlText {
    text: String,
}

impl XmlText {
    fn parse(&self) -> Result<XmlDocument<'_>, String> {
        XmlDocument::parse(&self.text).map_err(|error| format!("XML 解析失败：{error}"))
    }
}

fn decode_xml(data: &[u8]) -> Result<XmlText, String> {
    let text = match std::str::from_utf8(data) {
        Ok(text) => text.to_string(),
        Err(_) => GB18030.decode(data).0.into_owned(),
    };
    let text = if text.starts_with("<?xml") {
        match text.find("?>") {
            Some(index) => format!(
                "<?xml version=\"1.0\" encoding=\"UTF-8\"?>{}",
                &text[index + 2..]
            ),
            None => text,
        }
    } else {
        text
    };
    Ok(XmlText { text })
}

fn archive_names(archive: &mut ZipArchive<Cursor<&[u8]>>) -> Vec<String> {
    let mut names = Vec::with_capacity(archive.len());
    for index in 0..archive.len() {
        if let Ok(file) = archive.by_index(index) {
            names.push(file.name().to_string());
        }
    }
    names
}

fn read_entry(
    archive: &mut ZipArchive<Cursor<&[u8]>>,
    names: &[String],
    wanted: &str,
) -> Result<Vec<u8>, String> {
    let wanted = normalize_path(wanted);
    let wanted_lower = wanted.to_ascii_lowercase();
    let index = names
        .iter()
        .position(|name| normalize_path(name).to_ascii_lowercase() == wanted_lower)
        .or_else(|| {
            let base = wanted
                .rsplit('/')
                .next()
                .unwrap_or(&wanted)
                .to_ascii_lowercase();
            names.iter().position(|name| {
                normalize_path(name)
                    .rsplit('/')
                    .next()
                    .unwrap_or_default()
                    .to_ascii_lowercase()
                    == base
            })
        })
        .ok_or_else(|| format!("OFD 包中缺少 {wanted}"))?;
    let mut file = archive
        .by_index(index)
        .map_err(|error| format!("读取 {wanted} 失败：{error}"))?;
    let mut out = Vec::with_capacity(file.size() as usize);
    file.read_to_end(&mut out)
        .map_err(|error| format!("读取 {wanted} 失败：{error}"))?;
    Ok(out)
}

fn normalize_path(value: &str) -> String {
    value.replace('\\', "/").trim_start_matches('/').to_string()
}

fn join_path(base: &str, value: &str) -> String {
    let value = normalize_path(value);
    if base.is_empty()
        || value
            .to_ascii_lowercase()
            .starts_with(&base.to_ascii_lowercase())
    {
        return value;
    }
    let base = normalize_path(base);
    if base.is_empty() {
        value
    } else {
        format!("{base}/{value}")
    }
}

fn normalize_id(value: &str) -> String {
    value.trim().trim_start_matches('#').to_ascii_lowercase()
}

fn child<'a, 'input>(node: Node<'a, 'input>, name: &str) -> Option<Node<'a, 'input>> {
    node.children()
        .find(|child| child.is_element() && child.tag_name().name() == name)
}

fn children<'a, 'input>(
    node: Node<'a, 'input>,
    name: &'a str,
) -> impl Iterator<Item = Node<'a, 'input>> + 'a {
    node.children()
        .filter(move |child| child.is_element() && child.tag_name().name() == name)
}

fn find_descendant<'a, 'input>(node: Node<'a, 'input>, name: &str) -> Option<Node<'a, 'input>> {
    node.descendants()
        .find(|child| child.is_element() && child.tag_name().name() == name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expands_delta_groups() {
        assert_eq!(parse_delta("g 3 2.5"), vec![2.5, 2.5, 2.5]);
        assert_eq!(parse_delta("1.5 2.5"), vec![1.5, 2.5]);
        assert_eq!(parse_delta("g 4 2.0 -10.0"), vec![2.0, 2.0, 2.0, -10.0]);
    }

    #[test]
    fn parses_sample_document() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("testdata")
            .join("sample.ofd");
        let data = std::fs::read(path).unwrap();
        let document = parse(&data).unwrap();
        assert_eq!(document.pages.len(), 1);
        assert!(document.text.contains("开阅"));
        assert!(!document.pages[0].objects.is_empty());
    }
}
