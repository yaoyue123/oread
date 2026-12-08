# 第三方组件

| 组件 | 用途 | 许可证 |
| --- | --- | --- |
| [PDFium](https://pdfium.googlesource.com/pdfium/) | PDF 渲染、文本、后续批注/页面编辑 | BSD-3-Clause |
| [pdfium-render](https://crates.io/crates/pdfium-render) | Rust PDFium 绑定 | MIT / Apache-2.0 |
| [WinUI 3 / Windows App SDK](https://learn.microsoft.com/windows/apps/winui/) | Windows 原生 UI | MIT |
| [.NET 8](https://dotnet.microsoft.com/) | C# 运行时/SDK | MIT |
| [printpdf](https://crates.io/crates/printpdf) | OFD → PDF 输出 | MIT |
| [zip](https://crates.io/crates/zip) | OFD 包解压 | MIT |
| [roxmltree](https://crates.io/crates/roxmltree) | OFD XML 解析 | MIT / Apache-2.0 |
| [encoding_rs](https://crates.io/crates/encoding_rs) | GBK/GB18030 解码 | Apache-2.0 / MIT |
| [image](https://crates.io/crates/image) | JPEG/PNG/GIF 解码 | MIT / Apache-2.0 |
| [pdfluent-jbig2](https://crates.io/crates/pdfluent-jbig2) | JBIG2 解码 | Apache-2.0 / MIT |
| [serde](https://crates.io/crates/serde) / [serde_json](https://crates.io/crates/serde_json) | 数据序列化 | MIT / Apache-2.0 |

## PDFium

`engine/vendor/pdfium/bin/pdfium.dll` 来自 [bblanchon/pdfium-binaries](https://github.com/bblanchon/pdfium-binaries)，版本 `chromium/8193`。许可证见 `engine/vendor/pdfium/LICENSE`，应用发布时复制为 `PDFIUM-LICENSE.txt`。

## 字体

开阅不随应用分发中文字体。OFD → PDF 转换读取系统字体（Windows 通常为 `simhei.ttf`、`msyh.ttc`），也可用环境变量 `OREAD_FONT` 指定。
