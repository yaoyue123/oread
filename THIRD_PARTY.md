# 第三方

## 代码依赖

- [github.com/jung-kurt/gofpdf](https://github.com/jung-kurt/gofpdf) — MIT License。
  仅用于 PDF 生成。若后续替换为自研 PDF writer，会同步移除。
- [github.com/wailsapp/wails/v2](https://github.com/wailsapp/wails) — MIT License。
  用于原生窗口与 Go↔前端绑定。
- [golang.org/x/text](https://pkg.go.dev/golang.org/x/text) — BSD-3-Clause。
  用于 GB18030/GBK 转码。

## 格式标准

- OFD：GB/T 33190-2016《电子文件存储与交换格式 版式文档》，公开国家标准。
- CAJ：知网私有格式；本项目为 clean-room 反向工程，不复制 `caj2pdf`（其许可证为 NOASSERTION）或 `caj2pdf-qt`（GPL-3.0）的代码。

## 字体

- 不随仓库分发字体。
- 运行时使用用户系统字体（Windows: simhei/simkai/simfang；macOS/Linux: 由用户指定或后续内置 Noto Sans SC 子集）。
- 后续若内置 Noto Sans SC，将附带 SIL Open Font License 文本。

## 样本

- `testdata/sample.ofd`、`testdata/sample.caj` 为程序生成的合成样本，不含任何真实文档内容。
