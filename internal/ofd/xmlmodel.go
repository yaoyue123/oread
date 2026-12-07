package ofd

// 这些结构只覆盖 v0.1 需要的字段；命名空间由 encoding/xml 按本地名匹配。

type ofdRoot struct {
	DocBody []struct {
		DocRoot string `xml:"DocRoot"`
	} `xml:"DocBody"`
}

type ofdDocument struct {
	CommonData struct {
		Title    string `xml:"Title"`
		Author   string `xml:"Author"`
		PageArea struct {
			PhysicalBox string `xml:"PhysicalBox"`
		} `xml:"PageArea"`
	} `xml:"CommonData"`
	Meta struct {
		Title  string `xml:"Title"`
		Author string `xml:"Author"`
	} `xml:"Meta"`
	Pages struct {
		Page []struct {
			ID      string `xml:"ID,attr"`
			BaseLoc string `xml:"BaseLoc,attr"`
		} `xml:"Page"`
	} `xml:"Pages"`
}

type ofdPage struct {
	Area struct {
		PhysicalBox string `xml:"PhysicalBox"`
	} `xml:"Area"`
	Layer []ofdLayer `xml:"Layer"`
}

type ofdLayer struct {
	Text  []ofdText  `xml:"TextObject"`
	Path  []ofdPath  `xml:"PathObject"`
	Image []ofdImage `xml:"ImageObject"`
}

type ofdText struct {
	Boundary      string `xml:"Boundary,attr"`
	Font          string `xml:"Font,attr"`
	Size          string `xml:"Size,attr"`
	FillColor     string `xml:"FillColor,attr"`
	StrokeColor   string `xml:"StrokeColor,attr"`
	LineWidth     string `xml:"LineWidth,attr"`
	Weight        string `xml:"Weight,attr"`
	LetterSpacing string `xml:"LetterSpacing,attr"`
	Stroke        string `xml:"Stroke,attr"`
	TextCode      string `xml:"TextCode"`
}

type ofdPath struct {
	Boundary        string `xml:"Boundary,attr"`
	LineWidth       string `xml:"LineWidth,attr"`
	StrokeColor     string `xml:"StrokeColor,attr"`
	FillColor       string `xml:"FillColor,attr"`
	Stroke          string `xml:"Stroke,attr"`
	Fill            string `xml:"Fill,attr"`
	AbbreviatedData string `xml:"AbbreviatedData"`
}

type ofdImage struct {
	Boundary   string `xml:"Boundary,attr"`
	ResourceID string `xml:"ResourceID,attr"`
	CTM        string `xml:"CTM,attr"`
}

type resXML struct {
	Res []struct {
		ID      string `xml:"ID,attr"`
		BaseLoc string `xml:"BaseLoc,attr"`
		ResFile string `xml:"ResFile"`
	} `xml:"Res"`
}
