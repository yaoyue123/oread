# 格式支持

## OFD

实现范围：

- `OFD.xml` → `Document.xml` → 页面 `Content.xml`。
- `CommonData` 标题、作者、页面尺寸、默认模板。
- `TextObject`：`TextCode` 的 `X`/`Y`、`DeltaX`、`DeltaY`、字号、颜色、字重。
- `PathObject`：`M/L/C/Q/A/Z`，包含相对命令、贝塞尔曲线、填充与描边。
- `ImageObject`：`Res`/`MultiMedia` 资源映射，JPEG/PNG/GIF/JBIG2。
- 编码：UTF-8、GBK、GB2312、GB18030。
- 模板：`CommonData/TemplatePage` 背景对象。

已知限制：

- `CTM` 只保留边界框，不做完整矩阵变换。
- 裁剪路径、渐变、字符变形（Glyphs）尚未完整实现。
- 圆弧 `A` 以端点近似。
- 依靠 `Boundary` 裁剪的极少数文件可能显示多余笔画。

## CAJ / KDH / NH / TEB

- 通过魔数与扩展名识别。
- KDH 2.00：跳过 254 字节头，按固定密钥循环异或，截断到 `%%EOF`。
- 其他变体：查找 `%PDF-` 到最后一个 `%%EOF`，提取内嵌 PDF。
- 纯 CAJ 私有编码（没有内嵌 PDF）明确报错，不假装成功。

## PDF

- 文本层、缩略图、大纲、搜索都由 PDF.js 处理。
- 加密 PDF：PDF.js 会报告需要密码；当前版本尚未提供密码输入框。
- 字体：随应用打包 CMaps、标准字体与 WASM 解码器，离线可用。

## 测试样本

`testdata/sample.ofd` 与 `testdata/sample.caj` 是合成样本，不包含真实发票或论文内容。真实回归样本放在 `testdata/real/`，已被 `.gitignore` 排除。
