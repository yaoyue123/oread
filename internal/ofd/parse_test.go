package ofd

import (
	"archive/zip"
	"os"
	"path/filepath"
	"strings"
	"testing"
)

func writeTestOFD(t *testing.T) string {
	t.Helper()
	dir := t.TempDir()
	path := filepath.Join(dir, "test.ofd")
	f, err := os.Create(path)
	if err != nil {
		t.Fatal(err)
	}
	zw := zip.NewWriter(f)
	add := func(name, body string) {
		w, err := zw.Create(name)
		if err != nil {
			t.Fatal(err)
		}
		if _, err := w.Write([]byte(body)); err != nil {
			t.Fatal(err)
		}
	}
	add("OFD.xml", `<?xml version="1.0" encoding="UTF-8"?>
<OFD><DocBody><DocRoot>Doc_0/Document.xml</DocRoot></DocBody></OFD>`)
	add("Doc_0/Document.xml", `<?xml version="1.0" encoding="UTF-8"?>
<Document><CommonData><Title>测试文档</Title><PageArea><PhysicalBox>0 0 210 297</PhysicalBox></PageArea></CommonData>
<Pages><Page ID="1" BaseLoc="Pages/Page_0/Content.xml"/></Pages></Document>`)
	add("Doc_0/Pages/Page_0/Content.xml", `<?xml version="1.0" encoding="UTF-8"?>
<Page><Area><PhysicalBox>0 0 210 297</PhysicalBox></Area><Layer>
<TextObject Boundary="20 20 100 10" Size="5" FillColor="#000000"><TextCode>Hello 开阅</TextCode></TextObject>
<PathObject Boundary="20 40 50 20" LineWidth="0.5" Stroke="true" Fill="false" StrokeColor="#FF0000"><AbbreviatedData>M 20 40 L 70 40 L 70 60 Z</AbbreviatedData></PathObject>
</Layer></Page>`)
	if err := zw.Close(); err != nil {
		t.Fatal(err)
	}
	if err := f.Close(); err != nil {
		t.Fatal(err)
	}
	return path
}

func TestOpen(t *testing.T) {
	path := writeTestOFD(t)
	doc, err := Open(path)
	if err != nil {
		t.Fatal(err)
	}
	if len(doc.Pages) != 1 {
		t.Fatalf("pages = %d, want 1", len(doc.Pages))
	}
	if doc.Title != "测试文档" {
		t.Fatalf("title = %q", doc.Title)
	}
	if !strings.Contains(doc.Text, "开阅") {
		t.Fatalf("text = %q", doc.Text)
	}
	p := doc.Pages[0]
	if p.PhysicalBox.W != 210 || p.PhysicalBox.H != 297 {
		t.Fatalf("page box = %+v", p.PhysicalBox)
	}
	if len(p.Objects) != 2 {
		t.Fatalf("objects = %d, want 2", len(p.Objects))
	}
}

func TestConvertPDF(t *testing.T) {
	path := writeTestOFD(t)
	doc, err := Open(path)
	if err != nil {
		t.Fatal(err)
	}
	out := filepath.Join(t.TempDir(), "out.pdf")
	if err := Convert(doc, out, ""); err != nil {
		t.Skipf("convert needs a CJK TTF font: %v", err)
	}
	data, err := os.ReadFile(out)
	if err != nil {
		t.Fatal(err)
	}
	if !strings.HasPrefix(string(data), "%PDF") {
		t.Fatalf("output is not a PDF: %q", string(data[:min(20, len(data))]))
	}
}

func min(a, b int) int {
	if a < b {
		return a
	}
	return b
}
