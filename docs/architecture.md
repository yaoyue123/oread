# 架构

开阅由两个进程边界清晰的部分组成：Tauri/Rust 桌面后端与 React/PDF.js 前端。

```text
文件系统 ──► Rust document::open ──► 归一化 PDF 字节 ──► IPC ──► PDF.js
                    │                                                │
                    └─ OFD: 解析 + printpdf                          ├─ 缩略图
                    └─ CAJ: 检测 + 提取/解密                          ├─ 文本层/搜索
                                                                     └─ 大纲
```

## 后端（`src-tauri/`）

- `document.rs`：识别格式，读取文件，生成可渲染 PDF。OFD 走解析 + 转换；CAJ 家族走提取；PDF 原样使用。
- `ofd/mod.rs`：OFD zip/XML 解析，处理 GBK/GB18030、模板、文本 DeltaX/DeltaY、路径、资源映射和图片解码。
- `ofd/pdf.rs`：把 OFD 模型写成 PDF。文本保留为真实文本（不是路径），因此 PDF.js 可以搜索与选择。
- `caj.rs`：CAJ/KDH/NH/TEB 检测；KDH 2.00 解密；内嵌 PDF 截取。
- `recent.rs`：最近文件 JSON，位于应用配置目录；兼容旧版 PageDock 记录。
- `lib.rs`：Tauri 命令、运行时状态、PDF 字节传输、打印、启动参数。

## 数据流

1. 前端通过对话框、拖放、最近记录或启动参数得到文件路径。
2. `open_document` 在阻塞线程中解析文档，生成 PDF 字节。
3. PDF 字节保存在 Rust 运行时状态中，不落地额外缓存文件。
4. 前端通过 `pdf_data` 命令取得 base64，解码为 `Uint8Array` 后交给 PDF.js（`getDocument({ data })`）。
5. PDF.js 提供页面、文本内容、缩略图渲染和大纲；React 负责阅读器状态与界面。

## 安全与隐私

- 没有网络请求；PDF.js 的 CMaps、字体与 WASM 资源都随应用打包。
- 不启用 asset 协议，不把任意路径暴露给 WebView。
- 文档内容只通过已注册的 Tauri 命令按需传输。
- 读取上限 1 GB；超过上限直接拒绝。
- 不实现密码破解或 DRM 绕过。
- 真实文档不会进入仓库或日志。

## 为什么用 PDF.js

OFD 与 CAJ 最终都归一化为 PDF：

- 一个渲染器处理所有格式，缩略图、搜索、文本层、大纲、打印行为一致。
- PDF.js 是成熟、社区验证过的解析器，避免自绘阅读器在字体、编码和异常文档上的长期维护成本。
- 导出的 PDF 与阅读时看到的页面来自同一份数据，不会出现“预览和保存不一样”。
