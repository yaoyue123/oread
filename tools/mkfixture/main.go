package main

import (
	"archive/zip"
	"os"
)

func main() {
	f, err := os.Create("testdata/sample.ofd")
	if err != nil {
		panic(err)
	}
	zw := zip.NewWriter(f)
	add := func(name, body string) {
		w, err := zw.Create(name)
		if err != nil {
			panic(err)
		}
		if _, err := w.Write([]byte(body)); err != nil {
			panic(err)
		}
	}
	add("OFD.xml", `<?xml version="1.0" encoding="UTF-8"?>
<OFD><DocBody><DocRoot>Doc_0/Document.xml</DocRoot></DocBody></OFD>`)
	add("Doc_0/Document.xml", `<?xml version="1.0" encoding="UTF-8"?>
<Document><CommonData><Title>开阅示例</Title><Author>KaiYue</Author><PageArea><PhysicalBox>0 0 210 297</PhysicalBox></PageArea></CommonData>
<Pages><Page ID="1" BaseLoc="Pages/Page_0/Content.xml"/></Pages></Document>`)
	add("Doc_0/Pages/Page_0/Content.xml", `<?xml version="1.0" encoding="UTF-8"?>
<Page><Area><PhysicalBox>0 0 210 297</PhysicalBox></Area><Layer>
<TextObject Boundary="20 20 170 15" Size="7" FillColor="#111111"><TextCode>开阅 KaiYue - OFD/CAJ 阅读器</TextCode></TextObject>
<TextObject Boundary="20 35 170 10" Size="4" FillColor="#444444"><TextCode>这是一个合成的 OFD 测试文件。Hello, OFD!</TextCode></TextObject>
<PathObject Boundary="20 55 170 0.5" LineWidth="0.6" Stroke="true" Fill="false" StrokeColor="#4f8cff"><AbbreviatedData>M 20 55 L 190 55</AbbreviatedData></PathObject>
<PathObject Boundary="20 70 40 25" LineWidth="0.8" Stroke="true" Fill="true" StrokeColor="#333333" FillColor="#dbe7ff"><AbbreviatedData>M 20 70 L 60 70 L 60 95 L 20 95 Z</AbbreviatedData></PathObject>
</Layer></Page>`)
	if err := zw.Close(); err != nil {
		panic(err)
	}
	if err := f.Close(); err != nil {
		panic(err)
	}
}
