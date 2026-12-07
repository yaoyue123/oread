# 第三方组件

开阅使用以下开源组件。各组件保留其原始许可证与版权声明。

## 运行时与界面

| 组件 | 用途 | 许可证 |
| --- | --- | --- |
| [Tauri](https://tauri.app/) | 桌面窗口、IPC、打包 | MIT / Apache-2.0 |
| [React](https://react.dev/) | 界面 | MIT |
| [PDF.js](https://mozilla.github.io/pdf.js/) | PDF 渲染、文本层、大纲、搜索 | Apache-2.0 |
| [Vite](https://vite.dev/) | 前端构建 | MIT |
| [TypeScript](https://www.typescriptlang.org/) | 前端类型系统 | Apache-2.0 |

## Rust 依赖

| 组件 | 用途 | 许可证 |
| --- | --- | --- |
| [printpdf](https://crates.io/crates/printpdf) | OFD → PDF 输出 | MIT |
| [zip](https://crates.io/crates/zip) | OFD 包解压 | MIT |
| [roxmltree](https://crates.io/crates/roxmltree) | OFD XML 解析 | MIT / Apache-2.0 |
| [encoding_rs](https://crates.io/crates/encoding_rs) | GBK/GB18030 解码 | Apache-2.0 / MIT |
| [image](https://crates.io/crates/image) | JPEG/PNG/GIF 解码 | MIT / Apache-2.0 |
| [pdfluent-jbig2](https://crates.io/crates/pdfluent-jbig2) | JBIG2 解码 | Apache-2.0 / MIT |
| [serde](https://crates.io/crates/serde) / [serde_json](https://crates.io/crates/serde_json) | 数据序列化 | MIT / Apache-2.0 |
| [tauri-plugin-dialog](https://crates.io/crates/tauri-plugin-dialog) | 打开/保存对话框 | MIT / Apache-2.0 |
| [tauri-plugin-opener](https://crates.io/crates/tauri-plugin-opener) | 文件定位 | MIT / Apache-2.0 |

## 字体

开阅不随应用分发中文字体。OFD → PDF 转换会读取系统字体（Windows 常见为 `simhei.ttf`、`msyh.ttc`），也可以通过环境变量 `OREAD_FONT` 指定字体文件。字体本身仍受其原始许可证约束。

## 格式说明

- OFD 实现依据 GB/T 33190-2016 公开标准独立编写。
- CAJ/KDH 实现为 clean-room 实现，不包含 GPL 代码。
- PDF.js 的 CMaps、标准字体与 WASM 资源在构建时从 `pdfjs-dist` 复制到 `public/pdfjs/`。
