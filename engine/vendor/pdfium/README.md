# PDFium runtime

- Source: https://github.com/bblanchon/pdfium-binaries
- Release: `chromium/8193`
- Binary: `pdfium-win-x64.tgz` → `bin/pdfium.dll`
- PDFium license: BSD-3-Clause (see `LICENSE`)
- Chromium build metadata: see `VERSION`

开阅通过 `pdfium-render` 动态加载 `pdfium.dll`。应用发布时必须把 `pdfium.dll` 与程序放在同一目录。
