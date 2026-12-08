# 开发

## 环境

- Windows 10 1809+
- .NET 8 SDK
- Rust 1.92+
- PDFium DLL 已随仓库提供：`engine/vendor/pdfium/bin/pdfium.dll`

## 构建

```powershell
cargo build --manifest-path engine/Cargo.toml
dotnet build app/Oread/Oread.csproj -p:Platform=x64
```

运行：

```text
app/Oread/bin/x64/Debug/net8.0-windows10.0.19041.0/Oread.exe
```

发布：

```powershell
./scripts/build.ps1
```

脚本会构建 Rust 核心、发布 WinUI 自包含应用，并把 `pdfium.dll` 与许可证复制到 `artifacts/oread`。

## 测试

```powershell
cargo test --manifest-path engine/Cargo.toml
```

Rust 单测覆盖 OFD 解析、PDF 生成、CAJ/KDH 提取、PDFium 渲染、高亮写入、页面旋转与页面删除。UI 目前以构建 + 手工回归验证为主，后续增加 WinUI 自动化测试。

## 调试

- Rust 引擎错误通过 `oread_last_error` 返回；C# `Engine` 会抛出可读消息。
- PDFium 加载失败时，确认 `pdfium.dll` 与 `Oread.exe` 在同一目录，或设置 `OREAD_PDFIUM` 指向 DLL。
- 临时 PDF 位于 `%TEMP%\oread\documents`。
