# 开阅 oread

**Windows 原生的 OFD / CAJ / PDF 文档工作台。** 阅读、标注、页面编辑与转换，全部在本机完成。

开阅使用 **WinUI 3 + Rust + PDFium** 构建，不使用 WebView，不登录，不上传文件。

![开阅首页](docs/screenshot-home.png)

![开阅阅读器](docs/screenshot-reader.png)

![开阅高亮与页面编辑](docs/screenshot-editor.png)

## 和 WPS / Adobe Acrobat 的区别

| 维度 | WPS PDF | Adobe Acrobat | 开阅 oread |
| --- | --- | --- | --- |
| 授权 | 订阅/会员 | 订阅 | MIT 开源 |
| 数据 | 账号/云端能力 | 账号/云/AI | 完全本地，无账号，无遥测 |
| 格式 | PDF/OFD/Office | PDF 为主 | **OFD、CAJ/KDH 一等公民** |
| 自动化 | 有限 | 有限 | 可脚本化、批量转换、开放核心 |
| 扩展 | 封闭 | 封闭 | 开源，可二次开发 |
| 编辑 | 内容编辑/转换 | 全量 PDF 编辑 | 高亮、页面删除/旋转；不做虚假的“全量文本重排” |

我们不做 Word/Excel/PPT 转换、云端 AI、CAJ 原生编辑或 Acrobat 级任意文本重排。
我们把 **中文版式文档（OFD/CAJ）的本地阅读、标注、页面操作和转换**做好。

## 当前进度

**M1：Windows 原生阅读器骨架 + PDFium 渲染（已完成）**

- WinUI 3 原生窗口：原生标题栏、Mica、Win10/11 Fluent 控件。
- 首页工作区：最近文件、快速开始、转换入口；不是网页营销页。
- 多文档标签：打开、切换、关闭、拖放打开、启动参数打开。
- OFD/CAJ/KDH/NH/TEB/PDF 打开；OFD/CAJ 归一化为 PDF 后用 PDFium 渲。
- 连续页面查看、缩略图、页码跳转、缩放、适合宽度/页面、旋转。
- 全文查找（逐页扫描并跳转）。
- 保存 PDF、调用系统默认 PDF 程序打印。
- OFD → PDF、CAJ/KDH → PDF 导出。
- 浅色/深色切换、最近文件记录、原生文件对话框。

**M2：编辑基础（已完成）**

- 区域高亮：拖拽选区，写入归一化 PDF 页面内容，缩略图与保存副本同步可见。
- 页面删除：确认后修改当前工作副本，保留至少一页。
- 页面旋转：90° 步进写入 PDF `/Rotate`，保存副本后保持方向。
- 撤销/重做：高亮、删除页、旋转页均可回退；`Ctrl+Z` / `Ctrl+Y` 在文档视图内可用。
- 保存副本：所有编辑写入 `%TEMP%` 工作副本，另存后生成新 PDF；原文件不被修改；关闭有未保存编辑的标签页会确认。

**M2.1：继续编辑**

- 下划线/删除线/便签/文本框/墨迹/图章/签名。
- 页面插入/移动/提取/拆分/合并/裁剪。
- 表单填写、水印、页眉页脚、页码。
- 高亮在带固有旋转的页面上暂不可用，需要下一轮坐标映射。

**M3：转换器与交付**

- 批量转换队列、输出预设、失败重试。
- PDF → PNG/JPEG/文本。
- 安装包、文件关联、无障碍与回归测试。

## 架构

```text
WinUI 3 (C#)                     Rust oread-core (cdylib)
  ├─ 首页 / 多文档标签             ├─ OFD 解析 + printpdf
  ├─ Ribbon / 侧栏 / 检查器        ├─ CAJ/KDH 检测、解密、PDF 提取
  ├─ 页面虚拟化画布                ├─ PDFium 封装
  └─ 原生文件对话框 / 打印          ├─ 页面渲染 / 文本 / 缩略图
        │                          └─ C ABI
        └──────── P/Invoke ────────┘
```

- **没有 WebView**。桌面控件全部由 WinUI 绘制。
- **PDFium** 负责页面渲染、文本与页面编辑；OFD/CAJ 先归一化为 PDF。
- Rust 核心通过 `oread_core.dll` 暴露很小的 C ABI，C# 用 `LibraryImport` 调用。
- PDF 临时工作副本位于 `%TEMP%\oread\documents`，应用退出后可清理。

## 构建

### 依赖

- Windows 10 1809+ / Windows 11
- .NET 8 SDK
- Rust 1.92+
- Windows App SDK（NuGet 自动还原）
- 本仓库已包含 `pdfium.dll`（BSD-3-Clause）

### 开发构建

```powershell
# Rust 核心
cargo build --manifest-path engine/Cargo.toml

# WinUI 应用
dotnet build app/Oread/Oread.csproj -p:Platform=x64

# 运行
app/Oread/bin/x64/Debug/net8.0-windows10.0.19041.0/Oread.exe
```

### 发布构建

```powershell
./scripts/build.ps1
# 产物：artifacts/oread/Oread.exe
```

### 测试

```powershell
cargo test --manifest-path engine/Cargo.toml
dotnet build app/Oread/Oread.csproj -p:Platform=x64
```

## 目录

```text
app/Oread/                 WinUI 3 桌面应用
  Views/                   首页、文档工作区
  Interop/                 Rust C ABI
  Models/                  文档/最近文件
engine/                    Rust oread-core（OFD/CAJ/PDFium）
  src/caj.rs               CAJ/KDH 检测与解密
  src/ofd/                 OFD 解析与 PDF 转换
  src/pdfium_engine.rs     PDFium 渲染/文本
  src/lib.rs               C ABI
  vendor/pdfium/           PDFium 运行时与许可证
testdata/                  合成 OFD/CAJ 样本
docs/                      架构、格式、开发、设计
```

## 已知限制（M2）

- 高亮写入页面内容，不是可单独删除的 PDF annotation；撤销/重做在本次会话内有效。
- 页面插入、移动、提取、拆分、合并、裁剪，以及表单、水印、签名尚未接入。
- 带固有旋转的页面暂不支持高亮；旋转页面后如需高亮，请先撤销旋转。
- 批量转换队列尚未接入（M3）。
- OFD/CAJ 的编辑作用于归一化 PDF 工作副本；原生 OFD 标注写回在后续版本。
- 纯 CAJ 私有编码（无内嵌 PDF）会明确报错。
- 加密 PDF 暂未提供密码输入框。
- 复杂 OFD CTM/裁剪/渐变仍有版式误差。

## 许可证

MIT。PDFium（BSD-3-Clause）、WinUI/Windows App SDK、.NET 等第三方许可见 [THIRD_PARTY.md](THIRD_PARTY.md)。
