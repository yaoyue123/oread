# 路线图

## v0.1（当前）

- [x] Go 项目骨架 / CLI / 本地 Web UI
- [x] OFD：zip/XML 解析、页面、文本、路径、图片（JPEG/PNG/GIF）
- [x] OFD → PDF（gofpdf，系统 CJK 字体）
- [x] CAJ：变体识别、内嵌 PDF 提取
- [x] 合成样本测试
- [ ] 真实电子发票/政务 OFD 回归（需要样本）
- [ ] Windows 构建/体积报告

## v0.2

- [ ] OFD 图片资源完整解析（Res.xml / 多级路径）
- [ ] JBIG2 解码（可选，走 pdfium/外部）
- [ ] PNG/JPEG 单页导出
- [ ] 批量转换（目录/多选）
- [ ] 页面缩略图、目录/大纲
- [ ] 字体子集/内置 Noto Sans SC（OFL）

## v0.3

- [ ] 原生窗口（Wails 或 Tauri），不再依赖浏览器
- [ ] 最近文件、拖拽、打印
- [ ] CAJ 非内嵌变体重建（先 KDH/NH）
- [ ] OFD 签章显示（图片）；验签（SM2/SM3）可选

## v0.4

- [ ] PDF → OFD（基础：页面图片/文本）
- [ ] OFD 合并/拆分
- [ ] 命令行管道/JSON 输出
- [ ] 插件/脚本接口

## v0.5

- [ ] 本地 OCR（扫描件）
- [ ] TEB/更多 CAJ 变体
- [ ] 自动更新（可选，默认关闭）

## 非目标

- OFD 编辑器、OFD 签章制作、DRM 破解、在线转换服务。
