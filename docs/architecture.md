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
  ├─ PDF 编辑：高亮、页面删除、页面旋转
  └─ C ABI：open / render / text / edit / last_error / free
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
- **临时文件**：每次打开产生一个 PDF 工作副本；高亮/删除/旋转由 Rust 写入新的工作副本，撤销栈保存旧副本路径。
- **C ABI**：所有入口捕获 panic，错误通过 `oread_last_error` 返回，避免跨语言异常。
- **无 WebView**：没有 HTML/CSS/JS 运行时；UI 是 WinUI 原生控件。

## 为什么不使用 GPUI/Qt/Slint

- **GPUI**：Windows 支持较新，构建链依赖 MSVC/Windows SDK，API 与 Zed 强绑定；适合编辑器，不适合需要原生无障碍/打印/文档控件的生产力应用。
- **Slint**：自绘控件，且非 MIT 的署名授权条款不适合本项目的 MIT 交付预期。
- **Qt**：原生控件成熟，但 LGPL/运行时体积/C++/Rust FFI 成本高。
- **WinUI 3**：Windows 10/11 真原生、Fluent、UI Automation、IME、文件对话框、打印，最符合目标。

## 编辑模型

- 所有写操作都先复制到 `%TEMP%\oread\documents\edit-*.pdf`，从不修改源文件。
- C# 为每个标签维护 `(pdf_path, pages, page_sizes, page_index, rotation)` 快照；撤销/重做只切换快照。
- 高亮是写入页面内容流的半透明矩形，跨 PDF 阅读器可见；不是可单独选中的 annotation 对象。
- 页面旋转写入 PDF `/Rotate`；页面删除使用 PDFium 页面树操作。
- 带固有旋转的页面暂不映射高亮坐标，直接给出明确错误。

## 后续

- M2.1：下划线、便签、页面插入/移动/提取/合并、表单。
- M3：批量转换队列、安装包、文件关联。
