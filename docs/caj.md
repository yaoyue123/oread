# CAJ 格式笔记

> CAJ 是知网（CNKI）的私有格式；本项目的 CAJ 部分是 clean-room 反向工程，不复制 `caj2pdf`（GPL）代码。

## 常见变体

| 变体 | 特征 | v0.1 |
|---|---|---|
| PDF 内嵌 | 文件里包含完整 `%PDF-...%%EOF` | ✅ 提取 |
| CAJ | 头部 `CAJ` / `CAJ\0` | ⚠️ 识别，暂不重建 |
| KDH | 头部 `KDH` | ⚠️ 识别，暂不重建 |
| NH | 头部 `NH` | ⚠️ 识别，暂不重建 |
| TEB | 头部 `TEB` | ⚠️ 识别，暂不重建 |

大量知网下载的 CAJ 实际上是把 PDF 包了一层；找到 `%PDF-` 到最后一个 `%%EOF` 即可无损提取。这是 v0.1 最稳、最安全的路。

## 检测

```go
func Detect(data []byte) Variant {
    if bytes.HasPrefix(data, []byte("%PDF-")) { return PDF }
    for _, m := range [][]byte{[]byte("CAJ"), []byte("KDH"), []byte("NH"), []byte("TEB")} {
        if bytes.HasPrefix(data, m) { ... }
    }
    if i := bytes.Index(data, []byte("%PDF-")); i >= 0 { return EmbeddedPDF }
    return Unknown
}
```

## 提取

- 找第一个 `%PDF-`；
- 找最后一个 `%%EOF`；
- 截取 `[start, eof+5]`；
- 校验 `%PDF` 头 + `%%EOF` 尾；
- 写出 `.pdf`。

## 非内嵌 CAJ（后续）

需要解析页面记录（图片、文本、字体、坐标），再重建 PDF。工作量大、变体多；v0.3+ 再做，且必须用真实样本回归。

## 法律/合规

- 只转换用户有权访问的文档；
- 不绕过 DRM/付费墙；
- 不内置任何知网内容；
- 不做批量爬取。
