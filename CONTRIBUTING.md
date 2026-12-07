# 贡献指南

感谢你愿意改进开阅。

## 开发流程

1. Fork 仓库并创建分支。
2. 安装依赖：`npm install`。
3. 开发：`npm run tauri dev`。
4. 提交前运行：
   ```bash
   npm run build
   cargo test --manifest-path src-tauri/Cargo.toml
   cargo clippy --manifest-path src-tauri/Cargo.toml -- -D warnings
   ```
5. 发起 Pull Request，说明改动、验证方式和相关 issue。

## 代码约定

- Rust：`cargo fmt`；错误消息面向用户，使用中文；内部不要 `unwrap` 用户输入。
- TypeScript：严格模式；组件保持单一职责；不要引入第二套图标或样式约定。
- UI：遵循 Fluent 2 令牌与 `docs/design.md`；所有交互控件必须有可访问名称。
- 新格式支持必须附带合成测试样本或可复现的最小 fixture。

## 禁止提交

- 真实发票、论文、个人信息或受版权保护的文档。
- 从 GPL 项目复制的代码。
- 任何 DRM 绕过、密码破解或付费墙规避实现。

## 报告问题

请提供：

- 操作系统版本与开阅版本。
- 文件格式与页数（不要上传敏感文件）。
- 复现步骤、预期结果与实际结果。
- 相关日志或截图（先脱敏）。

安全相关问题请见 [SECURITY.md](SECURITY.md)。
