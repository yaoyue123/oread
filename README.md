# 开阅 KaiYue

**开源的 OFD / CAJ 阅读器 + 转换器。** 本地、离线、无运行时、MIT。

> 电子发票、政务文件、知网论文，双击就能看；需要 PDF 时，一键转换。

![开阅截图](docs/screenshot.png)

---

## 为什么做

- **OFD** 是国标版式文档（GB/T 33190-2016），电子发票、政务、档案大量使用；但好用的阅读器/转换器基本是收费软件或在线工具（要上传）。
- **CAJ** 是知网格式，学生/研究者天天遇到；现有 `caj2pdf` 是 Python，`caj2pdf-qt` 是 GPL/Qt，Windows 上还要折腾。
- 现有开源实现：
  - `ofdrw`（Java，MIT，1.9k★）：强，但要 JVM。
  - `caj2pdf`（Python，3.2k★）：能用，但要 Python；部分变体不支持。
  - `caj2pdf-qt`（C++/Qt，GPL，1.8k★）：GUI，但 GPL + Qt。
- **开阅**：Go 单二进制，10MB 级，MIT，Windows/macOS/Linux，本地 Web UI + CLI，后续原生窗口。

## 当前状态（v0.1）

- Windows 实测：`go build -trimpath -ldflags "-s -w"` → **5.8MB** 单文件（不含字体）。
- 合成 OFD：文本/路径/颜色/页面尺寸 → PDF，渲染正常（见截图）。
- 合成 CAJ（内嵌 PDF）：识别 + 提取 + PDF。
- 本地 Web UI：拖入 → 预览 → 下载。
- 真实电子发票/政务 OFD 还需要样本回归（见 `docs/testing.md`）。

## 功能（v0.1）

- OFD
  - 打开 `.ofd`，解析页数、页面尺寸、文本。
  - 导出 PDF（文本/路径/图片，基础版式）。
  - 导出单页 PNG（计划）。
  - 提取文本（`kaiyue text`）。
- CAJ
  - 识别 CAJ/KDH/NH/TEB/PDF 变体。
  - 提取内嵌 PDF（大量知网 CAJ 属于这种）。
  - 非内嵌 CAJ：v0.1 明确报“暂不支持”，不假装成功。
- 本地 Web UI
  - 拖入 OFD/CAJ → 浏览器里看 PDF → 下载。
  - 只监听 `127.0.0.1`，不上传、不联网。
- CLI
  - `kaiyue info <file>`
  - `kaiyue text <file>`
  - `kaiyue pdf <file> -o out.pdf`
  - `kaiyue serve`

## 非目标（先写清楚）

- 不做 OFD 编辑/签章验证（v0.3 以后再考虑）。
- 不做 CAJ 全变体（TEB 等）的完整重建；先做“内嵌 PDF”这条最稳的路。
- 不做 OCR（扫描件文字识别）——后续可接本地 OCR。
- 不做 DRM 破解；只转换你有权访问的文档。
- 不追求 100% 版式还原；目标是 70–80% 的“能看、能打印、能转 PDF”。

## 已知问题

- **PDF 文本层**：gofpdf 的 CJK ToUnicode 映射不完整，复制/搜索可能是乱码；**视觉渲染正常**。v0.2 换自研 PDF writer 或修 CMap。
- **JBIG2 图片**：v0.1 跳过；扫描件可能缺图。
- **CAJ 非内嵌变体**：v0.1 明确报错，不假装成功（v0.3+ 再做）。
- **复杂 CTM/旋转/裁剪/渐变**：部分版式可能偏移；目标 70–80%。
- **TTC 字体**：gofpdf 不支持；请用 TTF（Windows `simhei.ttf` / `simkai.ttf` / `simfang.ttf`）。

## 构建

```bash
cd kaiyue
go build -trimpath -ldflags "-s -w" -o kaiyue.exe ./cmd/kaiyue
```

体积目标：Windows 8–12MB（不含字体）。默认使用系统 CJK 字体（Windows: `C:\Windows\Fonts\simhei.ttf`），可用 `--font` 指定。

## 使用

```bash
# 信息
kaiyue info 发票.ofd
kaiyue info 论文.caj

# 文本
kaiyue text 文件.ofd

# 转 PDF
kaiyue pdf 文件.ofd -o 文件.pdf
kaiyue pdf 论文.caj -o 论文.pdf

# 本地阅读器（自动打开浏览器）
kaiyue serve
```

## 目录

```
cmd/kaiyue/         CLI 入口（console UTF-8 / 命令）
internal/ofd/       OFD zip/XML 解析、文本、PDF
internal/caj/       CAJ 识别、内嵌 PDF 提取
internal/font/      系统 CJK 字体发现
internal/server/    本地 Web UI（只监听 127.0.0.1）
tools/mkfixture/    生成合成 OFD 测试样本
docs/               架构/格式/路线/测试/风险
testdata/           合成样本（无版权内容）
```

## 开发

```bash
go test ./...
go vet ./...
go run ./cmd/kaiyue info testdata/sample.ofd
go run ./cmd/kaiyue serve
go run ./tools/mkfixture   # 重新生成 testdata/sample.ofd
```

真实 OFD/CAJ 回归样本请不要提交到仓库；在 issue 里描述来源/哈希/结果即可。

## 体积

- Go 单二进制，无 JVM/Python/Qt/Electron。
- `-trimpath -ldflags "-s -w"`，Windows 实测 **5.8MB**（不含字体）。
- 字体不打包，默认用系统字体；后续可内置 Noto Sans SC 子集。

## 路线图

- v0.1：OFD 解析/文本/PDF；CAJ 内嵌 PDF；CLI + 本地 Web UI。
- v0.2：OFD 图片资源/JBIG2、PNG 导出、批量转换、拖拽目录。
- v0.3：原生窗口（Wails/Tauri）、最近文件、打印、页面缩略图。
- v0.4：OFD 签章显示/验签（SM2/SM3，可选）、PDF→OFD（基础）。
- v0.5：CAJ 非内嵌变体重建、OCR（本地）。

## 许可证

MIT。OFD 部分按 GB/T 33190-2016 公开标准实现；CAJ 部分为 clean-room 反向工程，不复制 GPL 代码。详见 `docs/`。

## 免责声明

本项目只做格式解析/转换，不提供任何受版权保护的内容，不绕过 DRM/付费墙。请只转换你有权访问的文档。
