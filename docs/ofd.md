# OFD 格式笔记（GB/T 33190-2016）

> 只记录 v0.1 用到的部分；完整标准以官方文本为准。

## 容器

OFD 是一个 ZIP：

```
OFD.xml
Doc_0/
  Document.xml
  Pages/
    Page_0/
      Content.xml
      Res/
  Res/
  Signs/
```

- `OFD.xml`：根，`DocBody/DocRoot` 指向 `Doc_0/Document.xml`。
- `Document.xml`：`CommonData/PageArea/PhysicalBox`（页面物理尺寸，mm）、`Pages/Page`（`ID`、`BaseLoc`）。
- `Content.xml`：页面内容，`Area/PhysicalBox`、`Layer/*`。
- `Res/`：图片、字体等资源。

## 坐标

- 单位：毫米（mm）。
- `PhysicalBox`：`x y w h`，例如 `0 0 210 297`（A4）。
- 对象 `Boundary`：`x y w h`，页面坐标。
- `CTM`：变换矩阵（部分对象有）；v0.1 只处理简单平移/缩放。

## 对象

### TextObject

```xml
<ofd:TextObject ID="..." Boundary="20 20 100 10" Font="2" Size="3.5"
  FillColor="#000000" Stroke="false" Weight="400">
  <ofd:TextCode>测试文本</ofd:TextCode>
</ofd:TextObject>
```

- `Size` 单位 mm；转 PDF 点：`pt = mm * 72 / 25.4`。
- `TextCode` 是 Unicode 文本；可能含换行。
- `Font` 引用资源字体；v0.1 统一用系统 CJK 字体，忽略原字体（视觉 70–80%，文字可搜索）。
- `FillColor` / `StrokeColor`：`#RRGGBB` 或 `RRGGBB`。
- `Weight`、`LetterSpacing`：v0.1 基础支持。

### PathObject

```xml
<ofd:PathObject Boundary="..." LineWidth="0.5" Stroke="true" Fill="false"
  StrokeColor="#000000" FillColor="#FFFFFF">
  <ofd:AbbreviatedData>M 10 10 L 20 10 L 20 20 Z</ofd:AbbreviatedData>
</ofd:PathObject>
```

- 命令：`M/L/C/Q/A/Z`（v0.1 支持 M/L/Z；C/Q 以直线近似；A 暂不支持）。
- `DrawPath` 样式：描边 `D`、填充 `F`、描边+填充 `DF`。

### ImageObject

```xml
<ofd:ImageObject ID="..." ResourceID="8" Boundary="..." CTM="..."/>
```

- `ResourceID` 指向 `Res/` 里的图片资源。
- v0.1 支持 JPEG/PNG/GIF；JBIG2（扫描件常见）暂不支持，输出警告。
- 印章通常是图片对象，会一并绘制。

## v0.1 限制

- 不支持：JBIG2、复杂 CTM、裁剪、渐变、图案、部分字体、签章验证、注释。
- 文本按 `Boundary` 左上角绘制；复杂排版（字间距/旋转/竖排）可能偏移。
- 不做 100% 版式还原；目标是“能看、能打印、能转 PDF”。

## 测试样本

- 合成 OFD：测试里用 `archive/zip` 生成最小 `OFD.xml` + `Document.xml` + `Content.xml`。
- 真实样本：用户提供的电子发票/政务文件；不入库，只做本地回归。
