package ofd

import (
	"archive/zip"
	"bytes"
	"encoding/xml"
	"fmt"
	"image"
	_ "image/gif"
	_ "image/jpeg"
	_ "image/png"
	"io"
	"path"
	"strconv"
	"strings"
	"unicode/utf8"

	"golang.org/x/text/encoding/simplifiedchinese"
	"golang.org/x/text/transform"
)

// Open 打开并解析一个 OFD 文件。
func Open(filename string) (*Document, error) {
	zr, err := zip.OpenReader(filename)
	if err != nil {
		return nil, fmt.Errorf("open zip: %w", err)
	}
	defer zr.Close()
	return parseZip(&zr.Reader)
}

func parseZip(zr *zip.Reader) (*Document, error) {
	rootData, err := readXMLFile(zr, "OFD.xml")
	if err != nil {
		return nil, err
	}
	var r ofdRoot
	if err := xml.Unmarshal(rootData, &r); err != nil {
		return nil, fmt.Errorf("parse OFD.xml: %w", err)
	}
	docRoot := ""
	for _, b := range r.DocBody {
		if b.DocRoot != "" {
			docRoot = strings.TrimPrefix(b.DocRoot, "/")
			break
		}
	}
	if docRoot == "" {
		return nil, fmt.Errorf("OFD.xml: no DocRoot")
	}
	docData, err := readXMLFile(zr, docRoot)
	if err != nil {
		return nil, err
	}
	var d ofdDocument
	if err := xml.Unmarshal(docData, &d); err != nil {
		return nil, fmt.Errorf("parse Document.xml: %w", err)
	}
	baseDir := path.Dir(docRoot)
	pageBox := parseRect(d.CommonData.PageArea.PhysicalBox)

	doc := &Document{
		Title:  firstNonEmpty(d.CommonData.Title, d.Meta.Title),
		Author: firstNonEmpty(d.CommonData.Author, d.Meta.Author),
	}
	res := buildResourceMap(zr, baseDir)

	// 模板（发票的红头/背景/线条常在模板里）
	var templateObjects []Object
	if d.CommonData.TemplatePage.BaseLoc != "" {
		tplPath := path.Join(baseDir, strings.TrimPrefix(d.CommonData.TemplatePage.BaseLoc, "/"))
		templateObjects, _ = parseContentObjects(zr, tplPath)
	}

	for _, p := range d.Pages.Page {
		if p.BaseLoc == "" {
			continue
		}
		contentPath := path.Join(baseDir, strings.TrimPrefix(p.BaseLoc, "/"))
		page, err := parsePage(zr, contentPath)
		if err != nil {
			// 有些 OFD 的 BaseLoc 是绝对路径；再试一次不带 baseDir。
			page, err = parsePage(zr, strings.TrimPrefix(p.BaseLoc, "/"))
			if err != nil {
				return nil, fmt.Errorf("page %s: %w", p.ID, err)
			}
		}
		box := page.box
		if box.W == 0 || box.H == 0 {
			box = pageBox
		}
		if box.W == 0 || box.H == 0 {
			box = Rect{0, 0, 210, 297}
		}
		// 模板在前，页面内容在后。
		pg := Page{ID: p.ID, PhysicalBox: box}
		pg.Objects = append(pg.Objects, templateObjects...)
		pg.Objects = append(pg.Objects, page.objects...)

		for i := range pg.Objects {
			switch o := pg.Objects[i].(type) {
			case TextObject:
				pg.Text += o.Text
			case ImageObject:
				if zf, ok := res[normalizeResID(o.ResourceID)]; ok {
					if raw, err := readZipFile(zf); err == nil {
						if cfg, format, err := image.DecodeConfig(bytes.NewReader(raw)); err == nil {
							o.Data = raw
							o.Format = format
							o.Name = fmt.Sprintf("img_%d_%d", i, cfg.Width)
							pg.Objects[i] = o
						}
					}
				}
			}
		}
		doc.Text += pg.Text
		doc.Pages = append(doc.Pages, pg)
	}
	if len(doc.Pages) == 0 {
		return nil, fmt.Errorf("no pages found")
	}
	return doc, nil
}

type parsedPage struct {
	box     Rect
	objects []Object
}

func parsePage(zr *zip.Reader, name string) (*parsedPage, error) {
	data, err := readXMLFile(zr, name)
	if err != nil {
		return nil, err
	}
	var page ofdPage
	if err := xml.Unmarshal(data, &page); err != nil {
		return nil, fmt.Errorf("parse %s: %w", name, err)
	}
	layers := page.Content.Layer
	if len(layers) == 0 {
		layers = page.Layer
	}
	return &parsedPage{
		box:     parseRect(page.Area.PhysicalBox),
		objects: objectsFromLayers(layers),
	}, nil
}

func parseContentObjects(zr *zip.Reader, name string) ([]Object, error) {
	p, err := parsePage(zr, name)
	if err != nil {
		return nil, err
	}
	return p.objects, nil
}

func objectsFromLayers(layers []ofdLayer) []Object {
	var objects []Object
	for _, layer := range layers {
		for _, t := range layer.Text {
			objects = append(objects, TextObject{
				Boundary:      parseRect(t.Boundary),
				Text:          strings.TrimSpace(t.TextCode),
				Font:          t.Font,
				Size:          parseFloat(t.Size, 3.5),
				FillColor:     firstNonEmpty(t.FillColor.Value, t.FillColorAttr),
				StrokeColor:   firstNonEmpty(t.StrokeColor.Value, t.StrokeAttr),
				LineWidth:     parseFloat(t.LineWidth, 0),
				Weight:        parseFloat(t.Weight, 400),
				LetterSpacing: parseFloat(t.LetterSpacing, 0),
				Stroke:        parseBool(t.Stroke),
			})
		}
		for _, pth := range layer.Path {
			strokeColor := firstNonEmpty(pth.StrokeColorEl.Value, pth.StrokeAttr)
			fillColor := firstNonEmpty(pth.FillColorEl.Value, pth.FillAttr)
			objects = append(objects, PathObject{
				Boundary:    parseRect(pth.Boundary),
				Data:        pth.AbbreviatedData,
				LineWidth:   parseFloat(pth.LineWidth, 0.5),
				StrokeColor: strokeColor,
				FillColor:   fillColor,
				Stroke:      parseBoolDefault(pth.Stroke, true),
				Fill:        parseBool(pth.Fill),
			})
		}
		for _, im := range layer.Image {
			objects = append(objects, ImageObject{
				Boundary:   parseRect(im.Boundary),
				ResourceID: im.ResourceID,
			})
		}
	}
	return objects
}

func readXMLFile(zr *zip.Reader, name string) ([]byte, error) {
	f, err := findFile(zr, name)
	if err != nil {
		return nil, err
	}
	raw, err := readZipFile(f)
	if err != nil {
		return nil, err
	}
	return normalizeXML(raw), nil
}

// normalizeXML 处理国内 OFD 常见的“声明 UTF-8、实际 GBK”问题。
func normalizeXML(data []byte) []byte {
	if !utf8.Valid(data) {
		if out, _, err := transform.Bytes(simplifiedchinese.GB18030.NewDecoder(), data); err == nil {
			data = out
		}
	}
	for _, enc := range []string{"GBK", "gbk", "GB2312", "gb2312", "GB18030", "gb18030"} {
		data = bytes.ReplaceAll(data, []byte(`encoding="`+enc+`"`), []byte(`encoding="UTF-8"`))
	}
	return data
}

func findFile(zr *zip.Reader, name string) (*zip.File, error) {
	name = strings.TrimPrefix(strings.ReplaceAll(name, "\\", "/"), "/")
	for _, f := range zr.File {
		if strings.EqualFold(f.Name, name) {
			return f, nil
		}
	}
	base := path.Base(name)
	for _, f := range zr.File {
		if strings.EqualFold(path.Base(f.Name), base) {
			return f, nil
		}
	}
	return nil, fmt.Errorf("file %q not found in OFD", name)
}

func readZipFile(f *zip.File) ([]byte, error) {
	rc, err := f.Open()
	if err != nil {
		return nil, fmt.Errorf("open %s: %w", f.Name, err)
	}
	defer rc.Close()
	data, err := io.ReadAll(io.LimitReader(rc, 200<<20))
	if err != nil {
		return nil, fmt.Errorf("read %s: %w", f.Name, err)
	}
	return data, nil
}

func buildResourceMap(zr *zip.Reader, baseDir string) map[string]*zip.File {
	res := map[string]*zip.File{}

	addCandidate := func(dir, base, id, file string) {
		file = strings.TrimPrefix(file, "/")
		if file == "" {
			return
		}
		candidate := path.Join(dir, base, file)
		for _, zf := range zr.File {
			if strings.EqualFold(zf.Name, candidate) {
				res[normalizeResID(id)] = zf
				return
			}
		}
	}

	// DocumentRes.xml / PublicRes.xml / Res.xml
	for _, f := range zr.File {
		name := strings.ReplaceAll(f.Name, "\\", "/")
		if !strings.HasSuffix(strings.ToLower(name), "res.xml") {
			continue
		}
		raw, err := readZipFile(f)
		if err != nil {
			continue
		}
		raw = normalizeXML(raw)
		var rx resXML
		if err := xml.Unmarshal(raw, &rx); err != nil {
			continue
		}
		dir := path.Dir(name)
		for _, r := range rx.Res {
			addCandidate(dir, rx.BaseLoc, r.ID, firstNonEmpty(r.BaseLoc, r.ResFile))
		}
		for _, m := range rx.MultiMedias.MultiMedia {
			addCandidate(dir, rx.BaseLoc, m.ID, m.MediaFile)
		}
	}

	// 兜底：Res/ 下的图片按文件名映射
	for _, f := range zr.File {
		name := strings.ReplaceAll(f.Name, "\\", "/")
		if !strings.Contains(name, "/Res/") && !strings.HasPrefix(name, "Res/") {
			continue
		}
		ext := strings.ToLower(path.Ext(name))
		if ext != ".png" && ext != ".jpg" && ext != ".jpeg" && ext != ".gif" {
			continue
		}
		stem := strings.TrimSuffix(path.Base(name), path.Ext(name))
		res[normalizeResID(stem)] = f
		if i := strings.LastIndex(stem, "_"); i >= 0 {
			res[normalizeResID(stem[i+1:])] = f
		}
	}
	return res
}

func normalizeResID(s string) string {
	s = strings.TrimSpace(s)
	s = strings.TrimPrefix(s, "#")
	return strings.ToLower(s)
}

func parseFloat(s string, def float64) float64 {
	if s == "" {
		return def
	}
	v, err := strconv.ParseFloat(strings.TrimSpace(s), 64)
	if err != nil {
		return def
	}
	return v
}

func parseBool(s string) bool {
	return strings.EqualFold(strings.TrimSpace(s), "true") || strings.TrimSpace(s) == "1"
}

func parseBoolDefault(s string, def bool) bool {
	if strings.TrimSpace(s) == "" {
		return def
	}
	return parseBool(s)
}

func parseRect(s string) Rect {
	parts := strings.Fields(s)
	if len(parts) < 4 {
		return Rect{}
	}
	return Rect{
		X: parseFloat(parts[0], 0),
		Y: parseFloat(parts[1], 0),
		W: parseFloat(parts[2], 0),
		H: parseFloat(parts[3], 0),
	}
}

func firstNonEmpty(vals ...string) string {
	for _, v := range vals {
		if strings.TrimSpace(v) != "" {
			return strings.TrimSpace(v)
		}
	}
	return ""
}
