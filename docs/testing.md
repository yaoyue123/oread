# 测试

## 合成样本

- `internal/ofd/parse_test.go`：用 `archive/zip` 生成最小 OFD（`OFD.xml` + `Document.xml` + `Content.xml`），验证页数/文本/尺寸。
- `internal/ofd/pdf_test.go`：转换合成 OFD，验证输出 `%PDF` 头、页数。
- `internal/caj/extract_test.go`：构造带前缀的 `%PDF` 数据，验证提取。

## 真实样本

- 电子发票（OFD）：版式简单、文本多、印章图片；最适合第一轮回归。
- 政务 OFD：可能含 JBIG2、复杂路径、签章。
- 知网 CAJ：先测“内嵌 PDF”类型；非内嵌记录变体/失败原因。

> 真实样本不入库；只记录哈希/来源/结果，避免版权问题。

## 回归清单

- [ ] A4 单页文本
- [ ] 多页
- [ ] 中文/英文混排
- [ ] 图片/印章
- [ ] 路径/线条/表格
- [ ] 旋转/CTM（预期部分失败）
- [ ] JBIG2（预期失败 + 明确提示）
- [ ] CAJ 内嵌 PDF
- [ ] CAJ 非内嵌（预期明确报错）
- [ ] 损坏 zip / zip bomb（应拒绝）

## 模糊测试

- `go test -fuzz=FuzzParseOFD`（后续）：随机 zip/XML，保证不 panic、不 OOM。
- 限制：单文件 50MB、总解压 500MB、XML 深度/实体。
