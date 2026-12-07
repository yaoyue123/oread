# 开发

## 环境

- Node.js 20+（CI 使用 24）
- Rust 1.92+
- Windows：WebView2；MSVC 或 MinGW-w64 链接器
- macOS：Xcode Command Line Tools
- Linux：`libwebkit2gtk-4.1-dev`、`libappindicator3-dev`、`librsvg2-dev`、`patchelf`

## 命令

```bash
npm install
npm run tauri dev
npm run build
cargo test --manifest-path src-tauri/Cargo.toml
cargo clippy --manifest-path src-tauri/Cargo.toml -- -D warnings
npm run tauri build
```

只生成本地可执行文件：

```bash
npm run tauri build -- --no-bundle
```

## 前端资源

`public/pdfjs/` 由 `scripts/copy-pdfjs.mjs` 从 `node_modules/pdfjs-dist` 复制，包含：

- `cmaps/`：中日韩 CMap
- `standard_fonts/`：PDF 标准字体
- `wasm/`：JPEG 2000 / ICC 解码器
- `LICENSE`

`predev` / `prebuild` 会自动执行复制，因此该目录不提交。

## 测试策略

- Rust 单测覆盖格式解析和转换路径，使用合成样本。
- 前端类型检查由 `tsc --noEmit` 完成。
- 提交前至少运行：`npm run build`、`cargo test`。
- 真实文档回归使用本地 `testdata/real/`，不要提交到仓库。

## 发布清单

1. 更新 `package.json`、`src-tauri/Cargo.toml`、`src-tauri/tauri.conf.json` 的版本号。
2. 运行测试与 Clippy。
3. `npm run tauri build`。
4. 在 Windows 10 与 Windows 11 上分别打开 OFD、CAJ、PDF 样本，验证拖放、搜索、打印和导出。
5. 检查安装包体积与杀毒软件误报。
