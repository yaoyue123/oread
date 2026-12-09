<p align="center">
  <img src="app/Oread/Assets/oread.png" width="96" alt="开阅 oread 图标">
</p>

<h1 align="center">开阅 oread</h1>

<p align="center">
  <b>Windows 上真正好用的 OFD / CAJ / PDF 阅读器。</b><br>
  原生、离线、开源。打开电子发票、知网论文和政务文档，不再上传文件。
</p>

<p align="center">
  <a href="https://github.com/yaoyue123/oread/actions/workflows/ci.yml">
    <img src="https://github.com/yaoyue123/oread/actions/workflows/ci.yml/badge.svg?branch=master" alt="CI">
  </a>
  <a href="https://github.com/yaoyue123/oread/releases">
    <img src="https://img.shields.io/github/v/release/yaoyue123/oread?display_name=tag&sort=semver" alt="Latest release">
  </a>
  <a href="https://github.com/yaoyue123/oread/releases">
    <img src="https://img.shields.io/github/downloads/yaoyue123/oread/total" alt="Downloads">
  </a>
  <a href="LICENSE">
    <img src="https://img.shields.io/github/license/yaoyue123/oread" alt="MIT License">
  </a>
  <img src="https://img.shields.io/badge/platform-Windows%2010%2F11-0078D4" alt="Windows 10/11">
  <a href="https://github.com/yaoyue123/oread/stargazers">
    <img src="https://img.shields.io/github/stars/yaoyue123/oread?style=social" alt="GitHub stars">
  </a>
</p>

<p align="center">
  <a href="https://github.com/yaoyue123/oread/releases/latest/download/oread-windows-x64.zip"><b>下载 Windows 版</b></a>
  &nbsp;·&nbsp;
  <a href="#快速开始">快速开始</a>
  &nbsp;·&nbsp;
  <a href="#功能">功能</a>
  &nbsp;·&nbsp;
  <a href="#常见问题">常见问题</a>
  &nbsp;·&nbsp;
  <a href="#参与贡献">参与贡献</a>
</p>

> **开阅是什么？** 一个把 **OFD、CAJ/KDH 和 PDF** 当作一等公民的 Windows 桌面阅读器。
> 不用 CAJViewer，不用在线转换网站，不登录账号；文件只在本机打开。

<p align="center">
  <img src="docs/demo.gif" alt="开阅 oread 演示：从最近文件打开 OFD，阅读并拖拽高亮" width="900">
</p>
<p align="center"><sub>首页 → 打开 OFD → 阅读 → 拖拽高亮，全程本地。</sub></p>

## 为什么做开阅

中文世界有大量重要文档，被困在两种格式里：

- **OFD** 是电子发票、政务文件和电子档案的国标版式格式。好用的阅读器往往是商业软件，或者需要把文件上传到在线工具。
- **CAJ** 是知网论文的格式。很多学生和研究者只能装 CAJViewer；换一台 Mac、Linux 或没有管理员权限的电脑，文献就打不开。
- **PDF 工具很多，但大多不是为中文版式文档设计的**。转换、批注和隐私，经常要做出妥协。

开阅选择的路线很直接：

> **原生 Windows 应用 + Rust 文档内核 + PDFium 渲染。**
> 不套 WebView，不做账号体系，不把文件传到云端。

我们把精力放在三件事上：**打得开、看得清、转得对**。
开阅不是为了替代 Acrobat 的全部功能，而是把 OFD / CAJ 的本地阅读、基础编辑和 PDF 转换做好。

## 功能

| 能力 | 说明 |
| --- | --- |
| **OFD 阅读** | 电子发票、政务文件、版式文档；文本、路径、图片、模板背景。 |
| **CAJ / KDH 阅读** | 知网 CAJ；支持 KDH 2.00 解密和内嵌 PDF 提取。 |
| **PDF 阅读** | PDFium 渲染；缩略图、页码跳转、缩放、适合宽度/页面、视图旋转。 |
| **多文档** | 多标签、拖放打开、最近文件、启动参数打开。 |
| **全文查找** | 逐页扫描文本并跳转；支持中文 PDF 文本层。 |
| **区域高亮** | 拖拽选区，高亮写入 PDF 页面内容；缩略图和保存副本同步。 |
| **页面操作** | 删除页、旋转页（写入 `/Rotate`），保存副本后保持。 |
| **撤销 / 重做** | 高亮、删页、旋转均可回退；文档视图内支持 `Ctrl+Z` / `Ctrl+Y`。 |
| **转换** | OFD → PDF、CAJ/KDH → PDF；转换在本地完成。 |
| **原生体验** | WinUI 3、Mica、浅色/深色主题、系统文件对话框、系统打印。 |
| **隐私** | 无账号、无遥测、无上传；临时工作副本位于本地，退出时清理。 |

### 能打开什么？

| 输入格式 | 阅读 | 转 PDF | 编辑 |
| --- | :---: | :---: | --- |
| **OFD** | ✅ | ✅ | 归一化 PDF 后高亮、删页、旋转 |
| **CAJ** | ✅ | ✅ | 归一化 PDF 后高亮、删页、旋转 |
| **KDH 2.00** | ✅ | ✅ | 归一化 PDF 后高亮、删页、旋转 |
| **NH / TEB** | ✅* | ✅* | 归一化 PDF 后 |
| **PDF** | ✅ | — | 高亮、删页、旋转 |

\* 取决于文件内部是否存在可提取的 PDF 数据；纯 CAJ 私有编码会明确报错，不会假装成功。

<p align="center">
  <img src="docs/screenshot-editor.png" alt="开阅 oread 高亮标注与页面编辑" width="900">
</p>
<p align="center"><sub>区域高亮、页面删除/旋转、撤销/重做与保存副本。</sub></p>

<p align="center">
  <img src="docs/screenshot-reader.png" alt="开阅 oread 多页 PDF 阅读、缩略图与文档检查器" width="900">
</p>
<p align="center"><sub>多页阅读、缩略图、文档信息和原生窗口。</sub></p>

## 为什么是原生应用

很多“桌面 PDF 阅读器”其实是浏览器套壳。开阅不是。

```text
WinUI 3 (C#)                          Rust oread-core (cdylib)
  ├─ 原生窗口 / Mica / 主题              ├─ OFD 解析 + PDF 生成
  ├─ 多标签 / 缩略图 / Ribbon            ├─ CAJ/KDH 检测、解密、提取
  ├─ 页面画布 / 高亮 / 撤销栈             ├─ PDFium 渲染 / 文本 / 页面编辑
  └─ 系统文件对话框 / 打印                └─ 小尺寸 C ABI
        │
        └──────────── P/Invoke ────────────┘
```

- **没有 WebView**：UI 由 WinUI 3 控件绘制，输入法、文件对话框、打印、主题都走 Windows 原生能力。
- **PDFium 渲染**：OFD/CAJ 先归一化为 PDF，再走同一条渲染管线；页面和缩略图一致。
- **Rust 内核**：解析、解密、转换和 PDF 编辑在后台执行，C ABI 只暴露必要接口。
- **本地优先**：没有账号、遥测或云端上传；PDF 工作副本位于 `%TEMP%\oread\documents`，退出时清理。
- **可验证**：MIT 许可；Rust 单元测试覆盖解析、解密、渲染、高亮、旋转和删页；CI 在 Windows 上构建完整桌面端。

## 快速开始

### 下载

1. 打开 [Releases](https://github.com/yaoyue123/oread/releases/latest)。
2. 下载 **`oread-windows-x64.zip`**。
3. 解压到任意目录，双击 `Oread.exe`。

这是免安装的 portable 构建：不需要管理员权限，不需要额外安装 .NET 或 Rust。
首次运行 Windows SmartScreen 可能提示“未知发布者”，因为当前版本尚未代码签名；可以核对 Release 中的 SHA-256，或从源码构建。

**系统要求**：Windows 10 1809+ / Windows 11，x64。

### 从源码构建

需要 **.NET 8 SDK**、**Rust stable**、Windows SDK / Windows App SDK 和 `pdfium.dll`（仓库已包含）。

```powershell
git clone https://github.com/yaoyue123/oread.git
cd oread

cargo build --manifest-path engine/Cargo.toml --release
dotnet build app/Oread/Oread.csproj -c Release -p:Platform=x64

# 运行
app/Oread/bin/x64/Release/net8.0-windows10.0.19041.0/win-x64/Oread.exe
```

一条命令构建可分发目录：

```powershell
./scripts/build.ps1
# 产物：artifacts/oread/Oread.exe
```

测试：

```powershell
cargo test --manifest-path engine/Cargo.toml
```

更多构建、调试和临时文件说明见 [docs/development.md](docs/development.md)。

## 和商业阅读器的区别

| 维度 | WPS PDF | Adobe Acrobat | 开阅 oread |
| --- | --- | --- | --- |
| 授权 | 订阅 / 会员 | 订阅 | **MIT 开源** |
| 数据 | 账号 / 云端能力 | 账号 / 云 / AI | **完全本地，不上传** |
| 格式 | PDF / OFD / Office | PDF 为主 | **OFD、CAJ/KDH 一等公民** |
| 编辑 | 内容编辑 / 转换 | 全量 PDF 编辑 | 高亮、删页、旋转；不承诺全量文本重排 |
| 扩展 | 封闭 | 封闭 | **开源，可二次开发** |
| 平台 | Windows / 移动端 | Windows / macOS | Windows（当前） |

开阅不做 Word/Excel/PPT 转换、云端 AI、CAJ 原生编辑或 Acrobat 级任意文本重排。
我们把 **中文版式文档的打开、阅读、基础编辑和 PDF 转换**做好。

## 路线图

- [x] **M1**：WinUI 3 原生阅读器、OFD/CAJ/KDH/PDF、缩略图、查找、保存/打印、最近文件。
- [x] **M2**：区域高亮、删除页、旋转页、撤销/重做、保存副本、未保存关闭确认。
- [ ] **M2.1**：下划线/删除线/便签/墨迹、页面插入/移动/提取/合并、表单、水印。
- [ ] **M3**：批量转换队列、PDF → PNG/JPEG/文本、安装包、文件关联、无障碍回归。
- [ ] **M4**：OFD 签章验签、加密 PDF 密码输入、OCR。

路线图不是承诺日期；优先处理真实文档的兼容性和数据安全问题。

## 已知限制

- 高亮写入页面内容，不是可单独选中的 PDF annotation；撤销/重做只在当前会话内有效。
- 带固有旋转的页面暂不支持高亮；旋转页面后如需继续高亮，请先撤销旋转。
- 尚未实现页面插入/移动/提取/合并、下划线/便签/表单、批量转换队列和安装包。
- 纯 CAJ 私有编码（没有内嵌 PDF）会明确报错；加密 PDF 暂不弹出密码输入框。
- 复杂 OFD 的 CTM、裁剪、渐变仍可能有版式误差；遇到问题请提供可公开的最小样本。

## 常见问题

### 开阅能打开知网 CAJ 吗？

可以打开包含内嵌 PDF 的 CAJ，以及 KDH 2.00。纯 CAJ 私有编码、没有内嵌 PDF 的文件会明确提示不支持，不会输出损坏文件。遇到新变体，欢迎提供**可公开的**样本或在 Issue 描述文件结构/哈希。

### CAJ 转 PDF 会上传文件吗？

不会。转换在本地完成，输出 PDF 不经过任何服务器。知网文献的版权和访问权限仍由你自行负责。

### OFD 电子发票能直接看吗？

可以。开阅会解析 OFD 的 XML、文本、路径、图片和模板背景，并归一化为 PDF 渲染。电子发票的红头、线条和文字会保留。

### 为什么 Windows 提示“未知发布者”？

当前发布包没有代码签名证书。你可以从源码构建，或在 Release 页面核对 SHA-256。后续会提供签名安装包。

### 支持 macOS / Linux 吗？

当前桌面端是 WinUI 3，只支持 Windows 10/11。Rust 内核本身跨平台；其他平台需要新的原生外壳，暂未实现。

### 和 WPS / Acrobat 相比怎么样？

开阅不是 Acrobat 的替代品。它专注于 **OFD / CAJ 的本地阅读和基础编辑**，以及把它们转换为 PDF；如果你需要全量 PDF 内容编辑、云端协作或 Office 转换，商业软件仍然更合适。

### 开阅收费吗？

不收费。代码使用 MIT 许可；PDFium、WinUI、.NET 等第三方组件许可见 [THIRD_PARTY.md](THIRD_PARTY.md)。如果你在商业场景使用，仍需遵守各自许可证。

## 参与贡献

这个项目最需要的不是“再加一个按钮”，而是真实格式的兼容性反馈。

- **报告问题**：请附上操作系统、版本、复现步骤和错误信息；不要上传含个人信息的发票、论文或政务文件。
- **提供格式样本**：可以描述来源、页面数、文件哈希和解析结果；只提交你有权公开的样本。
- **改进代码**：Rust 内核测试在 `engine/`，WinUI 代码在 `app/`。提交前请运行 `cargo fmt`、`cargo clippy -- -D warnings`、`cargo test` 和 `dotnet build`。
- **改文档 / 截图 / 翻译**：同样欢迎。

详细规范见 [CONTRIBUTING.md](CONTRIBUTING.md)。安全问题请按 [SECURITY.md](SECURITY.md) 私下报告，不要开公开 Issue。

## 支持开阅

如果开阅帮你打开了那份 OFD 发票，或让你不再为了看一篇知网论文装 CAJViewer：

- ⭐ **Star** 这个项目，让更多需要的人找到它。
- 🐛 提交一个可复现的兼容性问题。
- 📄 把 Release 分享给正在被 CAJ/OFD 格式困住的人。

Star 不会改变你的文件，也不会把文件上传到任何地方；它只会让这个项目继续被维护。

<p align="center">
  <a href="https://github.com/yaoyue123/oread/stargazers"><b>⭐ Star 开阅 oread</b></a>
</p>

## English

**Oread** is a native Windows reader and converter for **OFD, CAJ/KDH and PDF**.
It is built with WinUI 3, Rust and PDFium — no WebView, no account, no telemetry, no uploads.

- Open Chinese OFD invoices/government documents, CNKI CAJ papers, KDH 2.00 files and PDFs.
- Render pages and thumbnails through PDFium; OFD/CAJ are normalized to PDF locally.
- Highlight, delete pages, rotate pages, undo/redo and save a copy — without modifying the source file.
- Convert OFD and CAJ/KDH to PDF on the local machine.
- Portable Windows build; MIT licensed.

Download the latest portable build from [Releases](https://github.com/yaoyue123/oread/releases/latest).
Build instructions are in [docs/development.md](docs/development.md).

## 许可证

MIT。PDFium（BSD-3-Clause）、WinUI / Windows App SDK、.NET 等第三方许可见 [THIRD_PARTY.md](THIRD_PARTY.md)。

开阅只做格式解析、阅读和转换，不提供受版权保护的内容，也不绕过 DRM / 付费墙。请只处理你有权访问的文档。
