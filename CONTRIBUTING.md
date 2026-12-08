# 贡献指南

1. Fork 并创建分支。
2. 安装 .NET 8 SDK 与 Rust 1.92+。
3. 开发：
   ```powershell
   cargo build --manifest-path engine/Cargo.toml
   dotnet build app/Oread/Oread.csproj -p:Platform=x64
   ```
4. 提交前：
   ```powershell
   cargo test --manifest-path engine/Cargo.toml
   cargo clippy --manifest-path engine/Cargo.toml -- -D warnings
   dotnet build app/Oread/Oread.csproj -p:Platform=x64
   ```
5. 发起 PR，说明改动和验证方式。

## 约定

- Rust：用户可见错误用中文；FFI 入口必须捕获 panic。
- C#：WinUI 原生控件优先；不要引入 WebView；不要重复造第二套设计系统。
- 不提交真实发票、论文、个人信息或受版权保护的文档。
- 不提交 GPL 代码、DRM 绕过或密码破解实现。
