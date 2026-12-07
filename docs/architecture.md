# 架构

```
kaiyue/
  cmd/kaiyue/          CLI 入口
  internal/ofd/        OFD 解析 / 文本 / PDF
  internal/caj/        CAJ 识别 / 内嵌 PDF 提取
  internal/font/       系统 CJK 字体发现
  internal/server/     本地 Web UI（只监听 127.0.0.1）
  web/                 前端（embed）
  docs/                格式/路线/测试/风险
```

## 为什么 Go

- 单二进制、无 JVM/Python/Qt/Electron；Windows 8–12MB。
- `archive/zip`、`encoding/xml`、`image/*` 标准库足够解析 OFD。
- `gofpdf` 生成 PDF；`AddUTF8Font` 支持中文。
- 纯 Go、无 cgo；交叉编译简单。
- 后续可用 Wails/Tauri 套原生窗口，核心不变。

## 数据流

### OFD

```
.ofd (zip)
  ├─ OFD.xml                     → DocRoot
  ├─ Doc_0/Document.xml          → 页面列表 / 页面尺寸
  ├─ Doc_0/Pages/Page_0/Content.xml → 文本/路径/图片对象
  └─ Doc_0/Res/*                 → 图片/字体资源
        ↓
   model.Document{Pages,Objects}
        ↓
   PDF writer (gofpdf) / text extractor / PNG renderer
```

### CAJ

```
.caj/.kdh/.nh/.teb
        ↓
   detect magic
        ↓
   has embedded %PDF ? ── yes → extract → .pdf
        │
        no
        ↓
   v0.1: ErrUnsupported（明确提示；不假装成功）
   v0.3+: 解析页面记录、图片、文本，重建 PDF
```

## 线程/安全

- Web UI 只绑定 `127.0.0.1`，随机端口；不监听 `0.0.0.0`。
- 上传限制 200MB；临时文件用完即删；不记录内容。
- 不联网、不上传、无遥测。
- 解析 zip 时限制单文件/总解压大小，防 zip bomb。

## 字体

- 默认使用系统 CJK 字体：
  - Windows：`C:\Windows\Fonts\simhei.ttf` / `simkai.ttf` / `simfang.ttf`
  - macOS：`/System/Library/Fonts/PingFang.ttc`（TTC 暂不支持，后续换 TTF/Noto）
  - Linux：`/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc`（同上）
- `--font` 或 `KAIYUE_FONT` 可指定 TTF。
- 后续内置 Noto Sans SC 子集（OFL），做到“开箱即用 + 小体积”。

## 体积预算

| 部分 | 估算 |
|---|---|
| Go runtime + stdlib | 2–3MB |
| zip/xml/image | 1–2MB |
| gofpdf | 1–2MB |
| 业务代码 | 1–2MB |
| **合计** | **5.8MB（Windows 实测，无字体）** |
| 内置字体（可选） | +2–4MB（子集） |

不使用 cgo、不打包 Qt/Electron/JVM/Python。
