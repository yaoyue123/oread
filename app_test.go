package main

import (
	"bytes"
	"encoding/base64"
	"os"
	"testing"
)

func TestAppInfoConvertOFD(t *testing.T) {
	data, err := os.ReadFile("testdata/sample.ofd")
	if err != nil {
		t.Fatal(err)
	}
	app := NewApp()
	b64 := base64.StdEncoding.EncodeToString(data)

	info, err := app.Info("sample.ofd", b64)
	if err != nil {
		t.Fatal(err)
	}
	if info.Kind != "ofd" || info.Pages != 1 {
		t.Fatalf("info = %+v", info)
	}
	if info.Title == "" || info.Text == "" {
		t.Fatalf("missing title/text: %+v", info)
	}

	out, err := app.Convert("sample.ofd", b64)
	if err != nil {
		t.Fatal(err)
	}
	pdf, err := base64.StdEncoding.DecodeString(out)
	if err != nil {
		t.Fatal(err)
	}
	if !bytes.HasPrefix(pdf, []byte("%PDF")) {
		t.Fatalf("not a PDF: %q", pdf[:min(16, len(pdf))])
	}
}

func TestAppInfoCAJ(t *testing.T) {
	data, err := os.ReadFile("testdata/sample.caj")
	if err != nil {
		t.Fatal(err)
	}
	app := NewApp()
	info, err := app.Info("sample.caj", base64.StdEncoding.EncodeToString(data))
	if err != nil {
		t.Fatal(err)
	}
	if info.Kind != "caj" || !info.HasPDF {
		t.Fatalf("info = %+v", info)
	}
}

func min(a, b int) int {
	if a < b {
		return a
	}
	return b
}
