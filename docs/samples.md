# 真实样本回归（2026-12-07）

> 样本来自公开 GitHub 仓库的测试资源；仅本地测试，未提交到本仓库（版权/隐私）。

## OFD（14 个）

| 样本 | 来源 | 页数 | 文本字符 | 结果 |
|---|---|---|---|---|
| xilou_invoice.ofd | Chingliu/XilouReader `convertcases/ofd发票.ofd` | 1 | 567 | ✅ 电子发票渲染正确（红头/表格/文字/金额） |
| ofdrw_1.ofd | ofdrw/ofdrw `1.ofd` | 1 | 494 | ✅ |
| ofdrw_2024.ofd | ofdrw/ofdrw `20240531141733.ofd` | 1 | 313 | ✅ |
| ofdrw_jpeg.ofd | ofdrw/ofdrw `containsJPEG.ofd` | 2 | 0 | ✅ 图片渲染（JPEG） |
| ofdrw_ano.ofd | ofdrw/ofdrw `ano.ofd` | 3 | 6,415 | ✅ |
| ofdrw_v4.ofd | ofdrw/ofdrw `V4RideRight.ofd` | 5 | 0 | ✅（图片/无文本层） |
| viewer_doc1.ofd | ofdrw/ofdrw-viewer `doc1File.ofd` | 11 | 6,037 | ✅ |
| viewer_dense.ofd | ofdrw/ofdrw-viewer `dense-text-perf.ofd` | 2 | 30,516 | ✅ |
| viewer_showcase.ofd | ofdrw/ofdrw-viewer `ofd-viewer-ui-showcase.ofd` | 10 | 36,764 | ✅ |
| viewer_black.ofd | ofdrw/ofdrw-viewer `black-font-only.ofd` | 1 | 67 | ✅ |
| ofdjs_test.ofd | isee15/ofdjs `test.ofd` | 1 | 234 | ✅ |
| ofdjs_999.ofd | isee15/ofdjs `999.ofd` | 5 | 3,177 | ✅ |
| xilou_img.ofd | Chingliu/XilouReader `img2ofd.ofd` | 1 | 279 | ✅ |
| xilou_stroke.ofd | Chingliu/XilouReader `内嵌stroke字体.ofd` | 1 | 8 | ✅（文字少，路径为主） |

### 发现并修复的问题

1. 真实 OFD 的 `<Page><Content><Layer>` 嵌套——v0.1 初版只认直接 `<Layer>`，导致 0 对象；已修。
2. 颜色是 `<FillColor Value="156 82 35"/>` 元素，不是属性；已修（含 `rgb`/空格分隔/十六进制）。
3. 国内 OFD 常“声明 UTF-8、实际 GBK”——已加 GB18030 转码。
4. 路径坐标相对 `Boundary`，不是页面绝对坐标；已修。
5. 发票红头/线条在 `Tpls/Tpl_0/Content.xml` 模板里；已合并模板对象。
6. 图片资源在 `DocumentRes.xml` / `PublicRes.xml` 的 `MultiMedias/MultiMedia`；已解析。

### 已知失败/缺口

- `image_*.jb2`（JBIG2）图片未解码：部分发票的印章/背景可能缺失。v0.2 处理。
- PDF 文本层复制/搜索乱码（gofpdf CJK ToUnicode）；视觉正常，OFD 原文提取正常。

## CAJ（真实 KDH）

| 样本 | 来源 | 大小 | 识别 | 内嵌 PDF | 结果 |
|---|---|---|---|---|---|
| cnki.caj | 664235822/MultiShootGame `doc/参考文献/...caj` | 260,812 | KDH 2.00 | 否 | ⚠️ 识别成功，v0.1 不重建 |
| caj_1.caj | 同上 | 1,517,628 | KDH 2.00 | 否 | ⚠️ 同上 |
| sample.caj（合成） | 本仓库 | 8,099 | CAJ + 内嵌 PDF | 是 | ✅ 提取 PDF |

**结论**：v0.1 的 CAJ 能力是“内嵌 PDF 提取”；真实知网 KDH 多数不是内嵌 PDF，需要 v0.3 的页面重建。这个限制已在 README/CLI 中明确提示，不假装成功。

## 复现

```bash
# OFD
kaiyue info testdata/real/ofdrw_1.ofd
kaiyue pdf  testdata/real/ofdrw_1.ofd -o out.pdf

# CAJ
kaiyue info testdata/real/cnki.caj
kaiyue pdf  testdata/real/cnki.caj -o out.pdf   # 预期报错：v0.1 不支持非内嵌 KDH
```

> 不要提交真实发票/论文到仓库；只记录来源、哈希、结果。
