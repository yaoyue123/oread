# 路线图

## v0.1（当前，已完成）

- [x] Go 项目骨架 / CLI / 本地 Web UI
- [x] Wails v2 原生窗口（拖入/选择文件 → 预览 → 下载）
- [x] OFD：zip/XML 解析、页面、文本、路径、颜色、图片（JPEG/PNG/GIF）、模板、GBK/GB18030
- [x] OFD → PDF（gofpdf，系统 CJK 字体）
- [x] CAJ：变体识别、内嵌 PDF 提取
- [x] 合成样本测试 + 真实 OFD 回归（14 个开源样本）
- [ ] 真实电子发票/政务 OFD 的 JBIG2 印章/背景
- [ ] Windows 构建/体积报告（CLI 5.8MB / Wails 12.8MB 已测）

## v0.2

- [ ] OFD 图片资源完整解析（DocumentRes/PublicRes/MultiMedia）
- [ ] JBIG2 解码（可选，走 pdfium/外部）
- [ ] PNG/JPEG 单页导出
- [ ] 批量转换（目录/多选）
- [ ] 页面缩略图、目录/大纲
- [ ] 字体子集/内置 Noto Sans SC（OFL）
- [ ] PDF 文本层 ToUnicode 修复

## v0.3

- [ ] 最近文件、打印、拖拽目录
- [ ] CAJ 非内嵌变体重建（先 KDH/NH）
- [ ] OFD 签章显示（图片）；验签（SM2/SM3）可选
- [ ] 批量/命令行 JSON 输出

## v0.4

- [ ] PDF → OFD（基础：页面图片/文本）
- [ ] OFD 合并/拆分
- [ ] 插件/脚本接口

## v0.5

- [ ] 本地 OCR（扫描件）
- [ ] TEB/更多 CAJ 变体
- [ ] 自动更新（可选，默认关闭）

## 非目标

- OFD 编辑器、OFD 签章制作、DRM 破解、在线转换服务。
