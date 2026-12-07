# 开阅 oread

**本地优先的 OFD / CAJ / PDF 阅读器。** 文件不离开你的电脑，解析、转换、搜索和打印都在本机完成。

开阅使用 Rust + Tauri 2 + React + PDF.js 构建，面向 Windows 10/11 的 Fluent 风格桌面体验。

![开阅首页](docs/screenshot-start.png)

![开阅阅读器](docs/screenshot-reader.png)

![深色模式](docs/screenshot-dark.png)

## 为什么

- **OFD** 是国标版式文档（GB/T 33190-2016），电子发票、政务文件、档案大量使用。好用的 OFD 阅读器往往收费或要求联网上传。
- **CAJ / KDH** 是知网格式，学生和研究者经常遇到；跨平台、无 Java 环境的阅读工具很少。
- **PDF** 是最常见的交换格式，但仍然需要一个安静、快速、支持全文搜索和打印的本地阅读器。

开阅把这三类文档放进同一个阅读空间：打开、翻页、缩放、搜索、打印、另存为 PDF。

## 功能

- 打开 `.ofd`、`.caj`、`.kdh`、`.nh`、`.teb`、`.pdf`。
- 连续滚动阅读、页面缩略图、大纲、文档信息。
- 缩放（20%–500%）、适合宽度、适合页面、100%、旋转。
- 全文搜索，显示结果页码与上下文，并高亮当前页。
- 文本选择与复制（PDF.js 文本层）。
- 保存为 PDF；调用系统默认 PDF 程序打印。
- 最近打开记录，支持文件夹定位。
- 浅色 / 深色 / 跟随系统主题，支持 `prefers-reduced-motion`（`Ctrl+Shift+D` 快速切换）。
- 键盘快捷键、拖放打开、启动参数打开。
- 所有处理本地完成，不上传、不联网。

## 格式支持

| 格式 | 阅读 | 说明 |
| --- | --- | --- |
| OFD | ✅ | 解析 zip/XML、模板、文本、矢量路径、JPEG/PNG/GIF/JBIG2、GBK/GB18030；转换为矢量 PDF 供阅读与导出。 |
| PDF | ✅ | 由 PDF.js 渲染；支持文本层、缩略图、大纲、搜索。 |
| CAJ / KDH / NH / TEB | 部分 | 内嵌 PDF 可无损提取；KDH 2.00 按格式规则解密；纯 CAJ 变体暂不支持。 |

已知限制：

- OFD 的复杂裁剪、渐变、字符变形与部分 CTM 尚未完全还原。
- OFD 圆弧路径会以端点近似；发票、公文中的常见直线、矩形、文本和图片不受影响。
- 不内置 OCR；扫描件没有文本层时无法搜索。
- 加密 PDF 会由 PDF.js 拒绝；开阅不会尝试绕过密码。
- 不提供 DRM/付费墙绕过。

## 构建

### 依赖

- Node.js 20+ 与 npm
- Rust 1.92+
- Windows：WebView2（Windows 10/11 自带）、Tauri 所需链接器
  - 推荐安装 Visual Studio Build Tools 的「使用 C++ 的桌面开发」
  - 也可使用 `x86_64-pc-windows-gnu` + MinGW-w64
- macOS：Xcode Command Line Tools
- Linux：WebKitGTK 4.1 及 Tauri 系统依赖

### 开发

```bash
npm install
npm run tauri dev
```

> Windows 使用 GNU 工具链构建时，请使用较新的 MinGW-w64（GCC 13+），否则 Rust 1.92+ 的运行时可能缺少符号。MSVC 工具链没有这个限制。

### 打包

```bash
npm run tauri build
```

只构建可执行文件、不生成安装包：

```bash
npm run tauri build -- --no-bundle
```

产物位于 `src-tauri/target/release/`。

### 测试

```bash
npm run build
cargo test --manifest-path src-tauri/Cargo.toml
cargo clippy --manifest-path src-tauri/Cargo.toml -- -D warnings
```

Rust 单元测试覆盖 CAJ/KDH 提取、OFD 解析与 PDF 生成。`testdata/sample.ofd` 与 `testdata/sample.caj` 为合成样本，可随仓库分发；真实文档样本因为版权原因不入库。

## 使用

1. 启动开阅，点击「打开文档」或把文件拖进窗口。
2. 使用左侧缩略图、大纲或顶部页码导航。
3. `Ctrl+F` 搜索全文；`Ctrl+S` 保存 PDF；`Ctrl+P` 打印。

完整快捷键可以在应用内「更多 → 键盘快捷键」查看。

## 项目结构

```text
src/                     React + TypeScript 界面
  components/            标题栏、命令栏、阅读器、侧栏、查找、弹层
  lib/                   Tauri 调用、PDF.js 封装、主题与格式化
src-tauri/               Rust 桌面后端
  src/ofd/               OFD 解析与 PDF 转换
  src/caj.rs             CAJ/KDH 检测与 PDF 提取
  src/document.rs        文档打开流程
  src/recent.rs          最近文件
  src/lib.rs             Tauri 命令、状态与打印
public/pdfjs/            构建时从 npm 复制的 PDF.js 运行时资源
testdata/                合成测试样本
docs/                    架构、格式、开发与设计文档
```

## 快捷键

| 操作 | 快捷键 |
| --- | --- |
| 打开 / 保存 / 打印 | `Ctrl O` / `Ctrl S` / `Ctrl P` |
| 查找 | `Ctrl F` |
| 放大 / 缩小 / 100% | `Ctrl +` / `Ctrl -` / `Ctrl 1` |
| 适合页面 / 适合宽度 | `Ctrl 0` / `Ctrl 2` |
| 上一页 / 下一页 | `Alt ←` / `Alt →` |
| 首页 / 末页 | `Home` / `End` |
| 旋转 | `R` |
| 切换深色 / 浅色 | `Ctrl Shift D` |
| 全屏 | `F11` |
| 关闭当前文档 | `Ctrl W` |

## 设计

界面使用 Fluent 2 语汇：Segoe UI Variable 字体、8px 圆角、分层表面、克制的阴影、清晰的键盘焦点。阅读区域保持中性色，让文档本身成为视觉中心。详细设计说明见 [docs/design.md](docs/design.md)。

## 路线图

- OFD 更完整的路径/CTM/裁剪支持。
- PDF 加密文档的密码输入。
- 打印对话框与页面范围选择。
- 更细的最近文件管理（固定、分组）。
- 本地 OCR（可选插件）。

## 贡献

提交前请运行 `npm run build` 与 `cargo test`。请勿提交真实发票、论文或其他受版权/隐私保护的文档。详见 [CONTRIBUTING.md](CONTRIBUTING.md)。

## 许可证

MIT。第三方组件与许可证见 [THIRD_PARTY.md](THIRD_PARTY.md)。

## 免责声明

开阅只做格式解析与转换，不提供受版权保护的内容，不绕过 DRM、密码或付费墙。请只转换你有权访问的文档。
