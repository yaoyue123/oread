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
	root, err := findFile(zr, "OFD.xml")
	if err != nil {
		return nil, err
	}
	rootData, err := readZipFile(root)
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
	docFile, err := findFile(zr, docRoot)
	if err != nil {
		return nil, err
	}
	docData, err := readZipFile(docFile)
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

	for _, p := range d.Pages.Page {
		if p.BaseLoc == "" {
			continue
		}
		contentPath := path.Join(baseDir, strings.TrimPrefix(p.BaseLoc, "/"))
		cf, err := findFile(zr, contentPath)
		if err != nil {
			// 有些 OFD 的 BaseLoc 是绝对路径；再试一次不带 baseDir。
			cf, err = findFile(zr, strings.TrimPrefix(p.BaseLoc, "/"))
			if err != nil {
				return nil, fmt.Errorf("page %s: %w", p.ID, err)
			}
		}
		data, err := readZipFile(cf)
		if err != nil {
			return nil, err
		}
		var page ofdPage
		if err := xml.Unmarshal(data, &page); err != nil {
			return nil, fmt.Errorf("parse %s: %w", contentPath, err)
		}
		box := parseRect(page.Area.PhysicalBox)
		if box.W == 0 || box.H == 0 {
			box = pageBox
		}
		if box.W == 0 || box.H == 0 {
			box = Rect{0, 0, 210, 297}
		}
		pg := Page{ID: p.ID, PhysicalBox: box}
		for _, layer := range page.Layer {
			for _, t := range layer.Text {
				boundary := parseRect(t.Boundary)
				pg.Objects = append(pg.Objects, TextObject{
					Boundary:      boundary,
					Text:          strings.TrimSpace(t.TextCode),
					Font:          t.Font,
					Size:          parseFloat(t.Size, 3.5),
					FillColor:     t.FillColor,
					StrokeColor:   t.StrokeColor,
					LineWidth:     parseFloat(t.LineWidth, 0),
					Weight:        parseFloat(t.Weight, 400),
					LetterSpacing: parseFloat(t.LetterSpacing, 0),
					Stroke:        parseBool(t.Stroke),
				})
				pg.Text += t.TextCode
			}
			for _, pth := range layer.Path {
				pg.Objects = append(pg.Objects, PathObject{
					Boundary:    parseRect(pth.Boundary),
					Data:        pth.AbbreviatedData,
					LineWidth:   parseFloat(pth.LineWidth, 0.5),
					StrokeColor: pth.StrokeColor,
					FillColor:   pth.FillColor,
					Stroke:      parseBoolDefault(pth.Stroke, true),
					Fill:        parseBool(pth.Fill),
				})
			}
			for _, im := range layer.Image {
				obj := ImageObject{
					Boundary:   parseRect(im.Boundary),
					ResourceID: im.ResourceID,
				}
				if zf, ok := res[normalizeResID(im.ResourceID)]; ok {
					if raw, err := readZipFile(zf); err == nil {
						if cfg, format, err := image.DecodeConfig(bytes.NewReader(raw)); err == nil {
							obj.Data = raw
							obj.Format = format
							obj.Name = fmt.Sprintf("img_%d_%d", len(pg.Objects), cfg.Width)
						}
					}
				}
				pg.Objects = append(pg.Objects, obj)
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

func findFile(zr *zip.Reader, name string) (*zip.File, error) {
	name = strings.TrimPrefix(strings.ReplaceAll(name, "\\", "/"), "/")
	for _, f := range zr.File {
		if strings.EqualFold(f.Name, name) {
			return f, nil
		}
	}
	// 只有文件名匹配的兜底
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
	// 1) 目录里的图片：Image_0.png / 8.png 等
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
	// 2) Res.xml：ID -> BaseLoc/ResFile
	for _, f := range zr.File {
		name := strings.ReplaceAll(f.Name, "\\", "/")
		if !strings.HasSuffix(strings.ToLower(name), "/res.xml") && !strings.EqualFold(name, "Res.xml") {
			continue
		}
		raw, err := readZipFile(f)
		if err != nil {
			continue
		}
		var rx resXML
		if err := xml.Unmarshal(raw, &rx); err != nil {
			continue
		}
		dir := path.Dir(name)
		for _, r := range rx.Res {
			file := firstNonEmpty(r.BaseLoc, r.ResFile)
			if file == "" {
				continue
			}
			file = strings.TrimPrefix(file, "/")
			candidate := path.Join(dir, file)
			for _, zf := range zr.File {
				if strings.EqualFold(zf.Name, candidate) {
					res[normalizeResID(r.ID)] = zf
					break
				}
			}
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
