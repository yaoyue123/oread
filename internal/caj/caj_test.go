package caj

import (
	"bytes"
	"testing"
)

func TestDetectAndExtract(t *testing.T) {
	pdf := []byte("%PDF-1.4\n1 0 obj<</Type/Catalog>>endobj\ntrailer<</Root 1 0 R>>\n%%EOF\n")
	data := append([]byte("CAJ\x00\x01\x02"), pdf...)

	if got := Detect(data); got != VariantEmbeddedPDF {
		t.Fatalf("Detect = %v, want %v", got, VariantEmbeddedPDF)
	}
	out, err := ExtractPDF(data)
	if err != nil {
		t.Fatal(err)
	}
	if !bytes.HasPrefix(out, []byte("%PDF-")) {
		t.Fatalf("extracted PDF has wrong header: %q", out[:min(10, len(out))])
	}
	if !bytes.HasSuffix(out, []byte("%%EOF")) {
		t.Fatalf("extracted PDF has no EOF")
	}
	if !bytes.Equal(out, pdf[:len(pdf)-1]) && !bytes.Equal(out, pdf) {
		t.Fatalf("extracted PDF mismatch")
	}
}

func TestDetectVariants(t *testing.T) {
	cases := []struct {
		data []byte
		want Variant
	}{
		{[]byte("%PDF-1.4\n"), VariantPDF},
		{[]byte("CAJxxxx"), VariantCAJ},
		{[]byte("KDHxxxx"), VariantKDH},
		{[]byte("NHxxxx"), VariantNH},
		{[]byte("TEBxxxx"), VariantTEB},
		{[]byte("junk"), VariantUnknown},
	}
	for _, c := range cases {
		if got := Detect(c.data); got != c.want {
			t.Errorf("Detect(%q) = %v, want %v", c.data, got, c.want)
		}
	}
}

func min(a, b int) int {
	if a < b {
		return a
	}
	return b
}
