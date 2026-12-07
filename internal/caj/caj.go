package caj

import (
	"bytes"
	"fmt"
	"os"
	"path/filepath"
)

// Variant 是 CAJ 文件的类型。
type Variant string

const (
	VariantPDF         Variant = "pdf"
	VariantEmbeddedPDF Variant = "embedded-pdf"
	VariantCAJ         Variant = "caj"
	VariantKDH         Variant = "kdh"
	VariantNH          Variant = "nh"
	VariantTEB         Variant = "teb"
	VariantUnknown     Variant = "unknown"
)

// Info 是 CAJ 文件的探测结果。
type Info struct {
	Path      string  `json:"path"`
	Size      int64   `json:"size"`
	Variant   Variant `json:"variant"`
	HasPDF    bool    `json:"has_pdf"`
	PDFOffset int     `json:"pdf_offset"`
	PDFSize   int     `json:"pdf_size"`
}

var pdfMagic = []byte("%PDF-")
var pdfEOF = []byte("%%EOF")

// Detect 识别 CAJ/KDH/NH/TEB/PDF，以及是否内嵌 PDF。
func Detect(data []byte) Variant {
	if bytes.HasPrefix(bytes.TrimLeft(data, "\xef\xbb\xbf\x00\t\r\n "), pdfMagic) {
		return VariantPDF
	}
	for _, m := range []struct {
		magic []byte
		v     Variant
	}{
		{[]byte("CAJ"), VariantCAJ},
		{[]byte("KDH"), VariantKDH},
		{[]byte("NH"), VariantNH},
		{[]byte("TEB"), VariantTEB},
	} {
		if bytes.HasPrefix(data, m.magic) {
			if bytes.Contains(data, pdfMagic) {
				return VariantEmbeddedPDF
			}
			return m.v
		}
	}
	if bytes.Contains(data, pdfMagic) {
		return VariantEmbeddedPDF
	}
	return VariantUnknown
}

// ExtractPDF 从 CAJ/KDH/NH/TEB/PDF 中提取 PDF 字节。
func ExtractPDF(data []byte) ([]byte, error) {
	start := bytes.Index(data, pdfMagic)
	if start < 0 {
		return nil, fmt.Errorf("no embedded PDF found (CAJ variant may need v0.3+ support)")
	}
	end := bytes.LastIndex(data, pdfEOF)
	if end < start {
		return nil, fmt.Errorf("embedded PDF has no %%EOF")
	}
	end += len(pdfEOF)
	if end > len(data) {
		end = len(data)
	}
	out := data[start:end]
	if len(out) < 64 {
		return nil, fmt.Errorf("embedded PDF too small")
	}
	return out, nil
}

// Open 读取文件并探测。
func Open(path string) (*Info, error) {
	data, err := os.ReadFile(path)
	if err != nil {
		return nil, err
	}
	v := Detect(data)
	info := &Info{Path: path, Size: int64(len(data)), Variant: v}
	if start := bytes.Index(data, pdfMagic); start >= 0 {
		if end := bytes.LastIndex(data, pdfEOF); end >= start {
			info.HasPDF = true
			info.PDFOffset = start
			info.PDFSize = end + len(pdfEOF) - start
		}
	}
	return info, nil
}

// ConvertFile 提取内嵌 PDF 并写出。
func ConvertFile(path, out string) error {
	data, err := os.ReadFile(path)
	if err != nil {
		return err
	}
	pdf, err := ExtractPDF(data)
	if err != nil {
		return err
	}
	if dir := filepath.Dir(out); dir != "" && dir != "." {
		_ = os.MkdirAll(dir, 0o755)
	}
	return os.WriteFile(out, pdf, 0o644)
}
