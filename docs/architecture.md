# 架构

## 两个进程内层

```text
WinUI 3 / C# 桌面壳
  ├─ 原生标题栏、TabView、NavigationView、Ribbon、侧栏、检查器
  ├─ 页面画布（Image + WriteableBitmap）
  ├─ 文件对话框、打印、主题、最近文件
  └─ P/Invoke
        │
Rust oread-core (cdylib)
  ├─ document::open：格式识别与归一化
  ├─ OFD：zip/XML、模板、文本、路径、图片、JBIG2、GBK/GB18030
  ├─ CAJ/KDH：检测、KDH 2.00 解密、内嵌 PDF 提取
  ├─ PDFium：页面渲染、页面尺寸、文本
  └─ C ABI：open / render / text / last_error / free
```

## 打开流程

1. WinUI 文件选择器或拖放得到路径。
2. `Engine.Open` → `oread_open_document`。
3. Rust 解析输入；OFD/CAJ 转成 PDF，写入 `%TEMP%\oread\documents`。
4. Rust 返回 JSON：文档信息、页大小、PDF 工作副本路径。
5. WinUI 打开文档标签，调用 `oread_render_page` 获取 RGBA 页面。
6. C# 转成 `WriteableBitmap`，在画布上显示；缩略图使用同一渲染接口的小尺寸版本。

## 关键边界

- **线程**：`pdfium-render` 启用 `thread_safe`；页面/缩略图渲染在后台线程串行进入 PDFium。
- **内存**：页面以 RGBA 返回，C# 复制后立即释放 Rust 缓冲区；后续可切换共享内存优化。
- **临时文件**：每次打开产生一个 PDF 工作副本；编辑保存时由 Rust 写回新工作副本。
- **C ABI**：所有入口捕获 panic，错误通过 `oread_last_error` 返回，避免跨语言异常。
- **无 WebView**：没有 HTML/CSS/JS 运行时；UI 是 WinUI 原生控件。

## 为什么不使用 GPUI/Qt/Slint

- **GPUI**：Windows 支持较新，构建链依赖 MSVC/Windows SDK，API 与 Zed 强绑定；适合编辑器，不适合需要原生无障碍/打印/文档控件的生产力应用。
- **Slint**：自绘控件，且非 MIT 的署名授权条款不适合本项目的 MIT 交付预期。
- **Qt**：原生控件成熟，但 LGPL/运行时体积/C++/Rust FFI 成本高。
- **WinUI 3**：Windows 10/11 真原生、Fluent、UI Automation、IME、文件对话框、打印，最符合目标。

## 后续

- M2 将扩展 Rust 核心的 PDFium 写操作：批注、页面操作、表单，并在 C# 中实现工具层与撤销栈。
- M3 增加批量转换队列、安装包与文件关联。
