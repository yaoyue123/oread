package ofd

import (
	"bytes"
	"fmt"
	"os"
	"path/filepath"
	"strconv"
	"strings"

	"github.com/jung-kurt/gofpdf"
	"github.com/kaiyue-app/kaiyue/internal/font"
)

// ConvertFile 打开 OFD 并转换为 PDF。
func ConvertFile(filename, out, fontPath string) error {
	doc, err := Open(filename)
	if err != nil {
		return err
	}
	return Convert(doc, out, fontPath)
}

// Convert 把解析后的文档写成 PDF。
func Convert(doc *Document, out, fontPath string) error {
	pdf := gofpdf.New("P", "mm", "A4", "")
	pdf.SetMargins(0, 0, 0)
	pdf.SetAutoPageBreak(false, 0)
	pdf.SetCompression(true)

	useCJK := docHasCJK(doc)
	if fontPath == "" {
		if p, err := font.FindCJK(); err == nil {
			fontPath = p
		}
	}
	if fontPath != "" {
		pdf.AddUTF8Font("cjk", "", fontPath)
		if err := pdf.Error(); err != nil {
			return fmt.Errorf("load font %s: %w (gofpdf 只支持 TTF；TTC 请先转 TTF)", fontPath, err)
		}
	} else if useCJK {
		return fmt.Errorf("文档包含中文，但没找到 CJK 字体；请用 --font 指定 TTF")
	}

	for _, page := range doc.Pages {
		w, h := page.PhysicalBox.W, page.PhysicalBox.H
		if w <= 0 || h <= 0 {
			w, h = 210, 297
		}
		pdf.AddPageFormat("P", gofpdf.SizeType{Wd: w, Ht: h})
		pdf.SetXY(0, 0)
		for i, obj := range page.Objects {
			switch o := obj.(type) {
			case TextObject:
				drawText(pdf, o, w, fontPath != "")
			case PathObject:
				drawPath(pdf, o)
			case ImageObject:
				if err := drawImage(pdf, o, i); err != nil {
					// 单张图片失败不阻断整页；记录到 PDF 的不可见注释不现实，先忽略。
					continue
				}
			}
		}
	}
	if err := pdf.Error(); err != nil {
		return err
	}
	if dir := filepath.Dir(out); dir != "" && dir != "." {
		_ = os.MkdirAll(dir, 0o755)
	}
	return pdf.OutputFileAndClose(out)
}

func docHasCJK(doc *Document) bool {
	if font.HasCJK(doc.Text) {
		return true
	}
	for _, p := range doc.Pages {
		for _, obj := range p.Objects {
			if t, ok := obj.(TextObject); ok && font.HasCJK(t.Text) {
				return true
			}
		}
	}
	return false
}

func drawText(pdf *gofpdf.Fpdf, o TextObject, pageW float64, hasCJK bool) {
	if strings.TrimSpace(o.Text) == "" {
		return
	}
	size := o.Size
	if size <= 0 {
		size = 3.5
	}
	sizePt := size * 72.0 / 25.4
	if sizePt < 1 {
		sizePt = 1
	}
	family := "Helvetica"
	if hasCJK && font.HasCJK(o.Text) {
		family = "cjk"
	}
	pdf.SetFont(family, "", sizePt)

	r, g, b := parseColor(o.FillColor)
	pdf.SetTextColor(r, g, b)

	x, y := o.Boundary.X, o.Boundary.Y
	w := o.Boundary.W
	if w <= 0 || x+w > pageW {
		w = pageW - x
	}
	if w <= 0 {
		w = pageW
	}
	lineH := size * 1.3
	if lineH < 1 {
		lineH = 4
	}
	// gofpdf 没有 char spacing；v0.1 忽略 LetterSpacing（后续自绘文本时再支持）。
	pdf.SetXY(x, y)
	pdf.MultiCell(w, lineH, o.Text, "", "L", false)
}

func drawPath(pdf *gofpdf.Fpdf, o PathObject) {
	if strings.TrimSpace(o.Data) == "" {
		return
	}
	r, g, b := parseColor(o.StrokeColor)
	pdf.SetDrawColor(r, g, b)
	r, g, b = parseColor(o.FillColor)
	pdf.SetFillColor(r, g, b)
	lw := o.LineWidth
	if lw <= 0 {
		lw = 0.2
	}
	pdf.SetLineWidth(lw)

	style := "D"
	if o.Stroke && o.Fill {
		style = "DF"
	} else if o.Fill {
		style = "F"
	}
	drawPathData(pdf, o.Data, o.Boundary.X, o.Boundary.Y)
	pdf.DrawPath(style)
}

func drawPathData(pdf *gofpdf.Fpdf, data string, ox, oy float64) {
	tokens := strings.Fields(data)
	var cmd byte
	var nums []float64

	flush := func() {
		if cmd == 0 || len(nums) == 0 {
			return
		}
		switch cmd {
		case 'M':
			pdf.MoveTo(ox+nums[0], oy+nums[1])
			for i := 2; i+1 < len(nums); i += 2 {
				pdf.LineTo(ox+nums[i], oy+nums[i+1])
			}
		case 'L':
			for i := 0; i+1 < len(nums); i += 2 {
				pdf.LineTo(ox+nums[i], oy+nums[i+1])
			}
		case 'C':
			if len(nums) >= 6 {
				pdf.LineTo(ox+nums[4], oy+nums[5])
			}
		case 'Q':
			if len(nums) >= 4 {
				pdf.LineTo(ox+nums[2], oy+nums[3])
			}
		case 'A':
			if len(nums) >= 7 {
				pdf.LineTo(ox+nums[5], oy+nums[6])
			}
		case 'Z':
			pdf.ClosePath()
		}
		nums = nums[:0]
	}

	for _, tok := range tokens {
		if len(tok) == 1 {
			c := tok[0]
			if c == 'M' || c == 'm' || c == 'L' || c == 'l' || c == 'C' || c == 'c' ||
				c == 'Q' || c == 'q' || c == 'A' || c == 'a' || c == 'Z' || c == 'z' {
				flush()
				if c >= 'a' && c <= 'z' {
					c -= 32
				}
				cmd = c
				continue
			}
		}
		if v, err := strconv.ParseFloat(tok, 64); err == nil {
			nums = append(nums, v)
		}
	}
	flush()
}

func drawImage(pdf *gofpdf.Fpdf, o ImageObject, idx int) error {
	if len(o.Data) == 0 {
		return fmt.Errorf("no image data")
	}
	tp := o.Format
	if tp == "jpeg" {
		tp = "jpg"
	}
	name := fmt.Sprintf("kaiyue_img_%d", idx)
	pdf.RegisterImageOptionsReader(name, gofpdf.ImageOptions{ImageType: tp}, bytes.NewReader(o.Data))
	if err := pdf.Error(); err != nil {
		return err
	}
	w, h := o.Boundary.W, o.Boundary.H
	if w <= 0 || h <= 0 {
		return nil
	}
	pdf.ImageOptions(name, o.Boundary.X, o.Boundary.Y, w, h, false, gofpdf.ImageOptions{ImageType: tp}, 0, "")
	return pdf.Error()
}

func parseColor(s string) (int, int, int) {
	s = strings.TrimSpace(s)
	s = strings.TrimPrefix(s, "#")
	s = strings.TrimPrefix(s, "0x")
	if s == "" || strings.EqualFold(s, "none") || strings.EqualFold(s, "transparent") {
		return 0, 0, 0
	}
	if strings.Contains(s, ",") {
		parts := strings.Split(s, ",")
		if len(parts) >= 3 {
			r, _ := strconv.Atoi(strings.TrimSpace(parts[0]))
			g, _ := strconv.Atoi(strings.TrimSpace(parts[1]))
			b, _ := strconv.Atoi(strings.TrimSpace(parts[2]))
			return clamp255(r), clamp255(g), clamp255(b)
		}
	}
	if parts := strings.Fields(s); len(parts) == 3 {
		r, e1 := strconv.Atoi(parts[0])
		g, e2 := strconv.Atoi(parts[1])
		b, e3 := strconv.Atoi(parts[2])
		if e1 == nil && e2 == nil && e3 == nil {
			return clamp255(r), clamp255(g), clamp255(b)
		}
	}
	if len(s) == 3 {
		s = string([]byte{s[0], s[0], s[1], s[1], s[2], s[2]})
	}
	if len(s) >= 6 {
		r, _ := strconv.ParseInt(s[0:2], 16, 32)
		g, _ := strconv.ParseInt(s[2:4], 16, 32)
		b, _ := strconv.ParseInt(s[4:6], 16, 32)
		return int(r), int(g), int(b)
	}
	return 0, 0, 0
}

func clamp255(v int) int {
	if v < 0 {
		return 0
	}
	if v > 255 {
		return 255
	}
	return v
}
