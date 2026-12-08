//! Convert the parsed OFD model into a PDF that PDFium can render.
//!
//! Text is positioned from OFD's TextCode coordinates and DeltaX/DeltaY
//! advances. The PDF contains real text (not paths), so selection and search
//! keep working in the reader and in exported files.

use std::fs;
use std::path::PathBuf;

use printpdf::{
    BuiltinFont, Color, Line, LinePoint, Mm, Op, PaintMode, ParsedFont, PdfDocument, PdfFontHandle,
    PdfPage, PdfSaveOptions, PdfWarnMsg, Point, Polygon, PolygonRing, Pt, RawImage, Rgb, TextItem,
    WindingOrder, XObjectTransform,
};

use super::{Document, ImageObject, Object, PathObject, Rect, TextObject};

const MM_TO_PT: f64 = 72.0 / 25.4;

pub fn write_pdf(document: &Document, title: &str) -> Result<Vec<u8>, String> {
    let mut warnings: Vec<PdfWarnMsg> = Vec::new();
    let mut font_warnings = Vec::new();
    let mut pdf = PdfDocument::new(if title.is_empty() {
        "开阅文档"
    } else {
        title
    });
    let font_id = if document_has_cjk(document) {
        let path = find_cjk_font().ok_or_else(|| {
            "文档包含中文，但系统里没有找到可用的 TTF/TTC 中文字体。\
             请安装中文字体，或用 OREAD_FONT 指定字体文件。"
                .to_string()
        })?;
        let bytes = fs::read(&path)
            .map_err(|error| format!("读取字体 {} 失败：{error}", path.display()))?;
        let parsed = ParsedFont::from_bytes(&bytes, 0, &mut font_warnings)
            .ok_or_else(|| format!("字体 {} 无法解析", path.display()))?;
        Some(pdf.add_font(&parsed))
    } else {
        None
    };

    for page in &document.pages {
        let width = if page.width > 0.0 { page.width } else { 210.0 };
        let height = if page.height > 0.0 {
            page.height
        } else {
            297.0
        };
        let mut ops = Vec::new();
        for object in &page.objects {
            match object {
                Object::Text(text) => append_text(&mut ops, text, width, height, font_id.clone()),
                Object::Path(path) => append_path(&mut ops, path, height),
                Object::Image(image) => {
                    append_image(&mut pdf, &mut ops, image, height, &mut warnings)
                }
            }
        }
        pdf.pages
            .push(PdfPage::new(Mm(width as f32), Mm(height as f32), ops));
    }

    let bytes = pdf.save(&PdfSaveOptions::default(), &mut warnings);
    if bytes.is_empty() {
        return Err("PDF 生成失败：输出为空".into());
    }
    Ok(bytes)
}

fn document_has_cjk(document: &Document) -> bool {
    document
        .pages
        .iter()
        .flat_map(|page| page.objects.iter())
        .any(|object| match object {
            Object::Text(text) => text.runs.iter().any(|run| !run.text.is_ascii()),
            _ => false,
        })
}

fn find_cjk_font() -> Option<PathBuf> {
    if let Ok(path) = std::env::var("OREAD_FONT") {
        let path = PathBuf::from(path);
        if path.is_file() {
            return Some(path);
        }
    }
    let windows = std::env::var("WINDIR").unwrap_or_else(|_| r"C:\Windows".to_string());
    let fonts = PathBuf::from(windows).join("Fonts");
    let candidates = [
        fonts.join("simhei.ttf"),
        fonts.join("msyh.ttc"),
        fonts.join("simkai.ttf"),
        fonts.join("simsun.ttc"),
        fonts.join("simfang.ttf"),
    ];
    if let Some(path) = candidates.iter().find(|path| path.is_file()) {
        return Some(path.clone());
    }
    [
        "/System/Library/Fonts/Supplemental/Songti.ttc",
        "/System/Library/Fonts/PingFang.ttc",
        "/usr/share/fonts/truetype/noto/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/truetype/wqy/wqy-zenhei.ttc",
    ]
    .iter()
    .map(PathBuf::from)
    .find(|path| path.is_file())
}

fn append_text(
    ops: &mut Vec<Op>,
    text: &TextObject,
    page_width: f64,
    page_height: f64,
    font_id: Option<printpdf::FontId>,
) {
    let font = match font_id {
        Some(id) => PdfFontHandle::External(id),
        None => PdfFontHandle::Builtin(BuiltinFont::Helvetica),
    };
    let size = if text.size > 0.0 { text.size } else { 3.5 };
    let size_pt = (size * MM_TO_PT) as f32;
    let color = Color::Rgb(Rgb::new(
        text.color[0] as f32 / 255.0,
        text.color[1] as f32 / 255.0,
        text.color[2] as f32 / 255.0,
        None,
    ));
    let _ = text.weight;

    for run in &text.runs {
        if run.text.is_empty() {
            continue;
        }
        let mut cursor_x = run.x;
        let mut cursor_y = run.y;
        let has_delta = !run.delta_x.is_empty() || !run.delta_y.is_empty();
        let chars: Vec<char> = run.text.chars().collect();

        ops.push(Op::StartTextSection);
        ops.push(Op::SetFillColor { col: color.clone() });
        ops.push(Op::SetFont {
            font: font.clone(),
            size: Pt(size_pt),
        });

        // `SetTextCursor` writes a relative `Td`; keep the absolute text
        // position in points and send the delta so glyphs land where OFD puts them.
        let mut last_x = 0.0f32;
        let mut last_y = 0.0f32;
        for (index, ch) in chars.iter().enumerate() {
            if *ch == '\n' {
                cursor_x = run.x;
                cursor_y += size * 1.2;
                continue;
            }
            let x = (cursor_x.clamp(-page_width, page_width * 2.0) * MM_TO_PT) as f32;
            let y =
                ((page_height - cursor_y).clamp(-page_height, page_height * 2.0) * MM_TO_PT) as f32;
            ops.push(Op::SetTextCursor {
                pos: Point {
                    x: Pt(x - last_x),
                    y: Pt(y - last_y),
                },
            });
            last_x = x;
            last_y = y;
            ops.push(Op::ShowText {
                items: vec![TextItem::Text(ch.to_string())],
            });

            if has_delta {
                if !run.delta_x.is_empty() && index + 1 < chars.len() {
                    cursor_x += run
                        .delta_x
                        .get(index)
                        .copied()
                        .unwrap_or_else(|| *run.delta_x.last().unwrap_or(&0.0));
                } else if run.delta_y.is_empty() && index + 1 < chars.len() {
                    cursor_x += default_advance(*ch, size);
                }
                if !run.delta_y.is_empty() {
                    cursor_y += run
                        .delta_y
                        .get(index)
                        .copied()
                        .unwrap_or_else(|| *run.delta_y.last().unwrap_or(&0.0));
                }
            } else if index + 1 < chars.len() {
                cursor_x += default_advance(*ch, size);
            }
        }
        ops.push(Op::EndTextSection);
    }
}

fn default_advance(ch: char, size: f64) -> f64 {
    if ch.is_ascii() {
        if ch == ' ' {
            size * 0.28
        } else {
            size * 0.53
        }
    } else {
        size
    }
}

fn append_path(ops: &mut Vec<Op>, path: &PathObject, page_height: f64) {
    if path.data.trim().is_empty() {
        return;
    }
    let subpaths = parse_path_data(&path.data, &path.boundary, page_height);
    if subpaths.is_empty() {
        return;
    }
    let stroke_color = Color::Rgb(Rgb::new(
        path.stroke_color[0] as f32 / 255.0,
        path.stroke_color[1] as f32 / 255.0,
        path.stroke_color[2] as f32 / 255.0,
        None,
    ));
    let fill_color = Color::Rgb(Rgb::new(
        path.fill_color[0] as f32 / 255.0,
        path.fill_color[1] as f32 / 255.0,
        path.fill_color[2] as f32 / 255.0,
        None,
    ));
    ops.push(Op::SetFillColor { col: fill_color });
    ops.push(Op::SetOutlineColor { col: stroke_color });
    ops.push(Op::SetOutlineThickness {
        pt: Pt((path.line_width.max(0.05) * MM_TO_PT) as f32),
    });

    if path.fill {
        let rings = subpaths
            .iter()
            .map(|subpath| PolygonRing {
                points: subpath.points.clone(),
            })
            .collect();
        ops.push(Op::DrawPolygon {
            polygon: Polygon {
                rings,
                mode: PaintMode::Fill,
                winding_order: WindingOrder::NonZero,
            },
        });
    }
    if path.stroke {
        for subpath in &subpaths {
            ops.push(Op::DrawLine {
                line: Line {
                    points: subpath.points.clone(),
                    is_closed: subpath.closed,
                },
            });
        }
    }
}

fn append_image(
    pdf: &mut PdfDocument,
    ops: &mut Vec<Op>,
    image: &ImageObject,
    page_height: f64,
    warnings: &mut Vec<PdfWarnMsg>,
) {
    if image.data.is_empty() || image.boundary.width <= 0.0 || image.boundary.height <= 0.0 {
        return;
    }
    let Ok(raw) = RawImage::decode_from_bytes(&image.data, warnings) else {
        return;
    };
    let width_pt = (image.boundary.width * MM_TO_PT) as f32;
    let height_pt = (image.boundary.height * MM_TO_PT) as f32;
    let scale_x = if image.pixel_width > 0 {
        width_pt / image.pixel_width as f32
    } else {
        1.0
    };
    let scale_y = if image.pixel_height > 0 {
        height_pt / image.pixel_height as f32
    } else {
        1.0
    };
    let id = pdf.add_image(&raw);
    ops.push(Op::UseXobject {
        id,
        transform: XObjectTransform {
            translate_x: Some(Pt((image.boundary.x * MM_TO_PT) as f32)),
            translate_y: Some(Pt(
                ((page_height - image.boundary.y - image.boundary.height) * MM_TO_PT) as f32,
            )),
            scale_x: Some(scale_x),
            scale_y: Some(scale_y),
            dpi: Some(72.0),
            ..Default::default()
        },
    });
}

struct SubPath {
    points: Vec<LinePoint>,
    closed: bool,
}

fn parse_path_data(data: &str, boundary: &Rect, page_height: f64) -> Vec<SubPath> {
    let tokens = tokenize(data);
    let mut subpaths = Vec::new();
    let mut current = SubPath {
        points: Vec::new(),
        closed: false,
    };
    let mut cursor = (0.0, 0.0);
    let mut start = (0.0, 0.0);
    let mut index = 0;

    let point = |x: f64, y: f64, bezier: bool| -> LinePoint {
        LinePoint {
            p: Point {
                x: Pt(((boundary.x + x) * MM_TO_PT) as f32),
                y: Pt(((page_height - boundary.y - y) * MM_TO_PT) as f32),
            },
            bezier,
        }
    };

    while index < tokens.len() {
        let Token::Command(command) = tokens[index] else {
            index += 1;
            continue;
        };
        index += 1;
        let relative = command.is_ascii_lowercase();
        let command = command.to_ascii_uppercase();
        match command {
            'M' | 'L' => {
                let mut first = true;
                while let Some(Token::Number(x)) = tokens.get(index) {
                    let Some(Token::Number(y)) = tokens.get(index + 1) else {
                        break;
                    };
                    let (x, y) = if relative {
                        (cursor.0 + *x, cursor.1 + *y)
                    } else {
                        (*x, *y)
                    };
                    if command == 'M' && first {
                        if !current.points.is_empty() {
                            subpaths.push(std::mem::replace(
                                &mut current,
                                SubPath {
                                    points: Vec::new(),
                                    closed: false,
                                },
                            ));
                        }
                        start = (x, y);
                        current.points.push(point(x, y, false));
                    } else {
                        current.points.push(point(x, y, false));
                    }
                    cursor = (x, y);
                    first = false;
                    index += 2;
                }
            }
            'C' => {
                while let (
                    Some(Token::Number(_)),
                    Some(Token::Number(_)),
                    Some(Token::Number(_)),
                    Some(Token::Number(_)),
                    Some(Token::Number(_)),
                    Some(Token::Number(_)),
                ) = (
                    tokens.get(index),
                    tokens.get(index + 1),
                    tokens.get(index + 2),
                    tokens.get(index + 3),
                    tokens.get(index + 4),
                    tokens.get(index + 5),
                ) {
                    let nums: Vec<f64> = tokens[index..index + 6]
                        .iter()
                        .filter_map(|token| match token {
                            Token::Number(value) => Some(*value),
                            _ => None,
                        })
                        .collect();
                    if nums.len() != 6 {
                        break;
                    }
                    let (mut x, mut y) = (nums[4], nums[5]);
                    if relative {
                        x += cursor.0;
                        y += cursor.1;
                    }
                    let control = |cx: f64, cy: f64| {
                        if relative {
                            point(cursor.0 + cx, cursor.1 + cy, true)
                        } else {
                            point(cx, cy, true)
                        }
                    };
                    current.points.push(control(nums[0], nums[1]));
                    current.points.push(control(nums[2], nums[3]));
                    current.points.push(point(x, y, false));
                    cursor = (x, y);
                    index += 6;
                }
            }
            'Q' => {
                while let (
                    Some(Token::Number(_)),
                    Some(Token::Number(_)),
                    Some(Token::Number(_)),
                    Some(Token::Number(_)),
                ) = (
                    tokens.get(index),
                    tokens.get(index + 1),
                    tokens.get(index + 2),
                    tokens.get(index + 3),
                ) {
                    let nums: Vec<f64> = tokens[index..index + 4]
                        .iter()
                        .filter_map(|token| match token {
                            Token::Number(value) => Some(*value),
                            _ => None,
                        })
                        .collect();
                    if nums.len() != 4 {
                        break;
                    }
                    let (mut x, mut y) = (nums[2], nums[3]);
                    let (mut qx, mut qy) = (nums[0], nums[1]);
                    if relative {
                        x += cursor.0;
                        y += cursor.1;
                        qx += cursor.0;
                        qy += cursor.1;
                    }
                    let c1 = (
                        cursor.0 + 2.0 / 3.0 * (qx - cursor.0),
                        cursor.1 + 2.0 / 3.0 * (qy - cursor.1),
                    );
                    let c2 = (x + 2.0 / 3.0 * (qx - x), y + 2.0 / 3.0 * (qy - y));
                    current.points.push(point(c1.0, c1.1, true));
                    current.points.push(point(c2.0, c2.1, true));
                    current.points.push(point(x, y, false));
                    cursor = (x, y);
                    index += 4;
                }
            }
            'A' => {
                while let (
                    Some(Token::Number(_)),
                    Some(Token::Number(_)),
                    Some(Token::Number(_)),
                    Some(Token::Number(_)),
                    Some(Token::Number(_)),
                    Some(Token::Number(_)),
                    Some(Token::Number(_)),
                ) = (
                    tokens.get(index),
                    tokens.get(index + 1),
                    tokens.get(index + 2),
                    tokens.get(index + 3),
                    tokens.get(index + 4),
                    tokens.get(index + 5),
                    tokens.get(index + 6),
                ) {
                    let nums: Vec<f64> = tokens[index..index + 7]
                        .iter()
                        .filter_map(|token| match token {
                            Token::Number(value) => Some(*value),
                            _ => None,
                        })
                        .collect();
                    if nums.len() != 7 {
                        break;
                    }
                    let (mut x, mut y) = (nums[5], nums[6]);
                    if relative {
                        x += cursor.0;
                        y += cursor.1;
                    }
                    // OFD arcs are rare in the documents this reader targets;
                    // flattening to the endpoint keeps geometry and paint order.
                    current.points.push(point(x, y, false));
                    cursor = (x, y);
                    index += 7;
                }
            }
            'Z' => {
                current.closed = true;
                if !current.points.is_empty() {
                    subpaths.push(std::mem::replace(
                        &mut current,
                        SubPath {
                            points: Vec::new(),
                            closed: false,
                        },
                    ));
                }
                cursor = start;
            }
            _ => {}
        }
    }
    if !current.points.is_empty() {
        subpaths.push(current);
    }
    subpaths
}

enum Token {
    Command(char),
    Number(f64),
}

fn tokenize(data: &str) -> Vec<Token> {
    let bytes = data.as_bytes();
    let mut tokens = Vec::new();
    let mut index = 0;
    while index < bytes.len() {
        let byte = bytes[index];
        if byte.is_ascii_whitespace() || byte == b',' {
            index += 1;
            continue;
        }
        if byte.is_ascii_alphabetic() {
            tokens.push(Token::Command(byte as char));
            index += 1;
            continue;
        }
        let start = index;
        if matches!(byte, b'-' | b'+') {
            index += 1;
        }
        while index < bytes.len()
            && (bytes[index].is_ascii_digit()
                || matches!(bytes[index], b'.' | b'e' | b'E' | b'-' | b'+'))
        {
            index += 1;
        }
        if let Ok(value) = data[start..index].parse::<f64>() {
            tokens.push(Token::Number(value));
        } else {
            index = start + 1;
        }
    }
    tokens
}
