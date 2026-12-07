package ofd

// 这些结构只覆盖 v0.1 需要的字段；命名空间由 encoding/xml 按本地名匹配。

type ofdRoot struct {
	DocBody []struct {
		DocRoot string `xml:"DocRoot"`
	} `xml:"DocBody"`
}

type ofdDocument struct {
	CommonData struct {
		Title        string `xml:"Title"`
		Author       string `xml:"Author"`
		TemplatePage struct {
			ID      string `xml:"ID,attr"`
			BaseLoc string `xml:"BaseLoc,attr"`
		} `xml:"TemplatePage"`
		PageArea struct {
			PhysicalBox string `xml:"PhysicalBox"`
		} `xml:"PageArea"`
		DocumentRes string `xml:"DocumentRes"`
		PublicRes   string `xml:"PublicRes"`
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
	// 新式：<Page><Content><Layer>...</Layer></Content></Page>
	Content struct {
		Layer []ofdLayer `xml:"Layer"`
	} `xml:"Content"`
	// 旧式/部分厂商：<Page><Layer>...</Layer></Page>
	Layer []ofdLayer `xml:"Layer"`
	// 页面引用的模板：<Template TemplateID="2" ZOrder="Background"/>
	Template struct {
		TemplateID string `xml:"TemplateID,attr"`
		ZOrder     string `xml:"ZOrder,attr"`
	} `xml:"Template"`
}

type ofdLayer struct {
	Text  []ofdText  `xml:"TextObject"`
	Path  []ofdPath  `xml:"PathObject"`
	Image []ofdImage `xml:"ImageObject"`
}

type ofdColor struct {
	Value string `xml:"Value,attr"`
}

type ofdText struct {
	Boundary      string `xml:"Boundary,attr"`
	Font          string `xml:"Font,attr"`
	Size          string `xml:"Size,attr"`
	FillColorAttr string `xml:"FillColor,attr"`
	StrokeAttr    string `xml:"StrokeColor,attr"`
	LineWidth     string `xml:"LineWidth,attr"`
	Weight        string `xml:"Weight,attr"`
	LetterSpacing string `xml:"LetterSpacing,attr"`
	Stroke        string `xml:"Stroke,attr"`
	// 元素形式：<ofd:FillColor Value="156 82 35"/>
	FillColor   ofdColor `xml:"FillColor"`
	StrokeColor ofdColor `xml:"StrokeColor"`
	TextCode    string   `xml:"TextCode"`
}

type ofdPath struct {
	Boundary        string `xml:"Boundary,attr"`
	LineWidth       string `xml:"LineWidth,attr"`
	StrokeAttr      string `xml:"StrokeColor,attr"`
	FillAttr        string `xml:"FillColor,attr"`
	Stroke          string `xml:"Stroke,attr"`
	Fill            string `xml:"Fill,attr"`
	FillColorEl     ofdColor `xml:"FillColor"`
	StrokeColorEl   ofdColor `xml:"StrokeColor"`
	AbbreviatedData string   `xml:"AbbreviatedData"`
}

type ofdImage struct {
	Boundary   string `xml:"Boundary,attr"`
	ResourceID string `xml:"ResourceID,attr"`
	CTM        string `xml:"CTM,attr"`
}

// 资源文件：DocumentRes.xml / PublicRes.xml / Res.xml
type resXML struct {
	BaseLoc string `xml:"BaseLoc,attr"`
	Res     []struct {
		ID      string `xml:"ID,attr"`
		BaseLoc string `xml:"BaseLoc,attr"`
		ResFile string `xml:"ResFile"`
	} `xml:"Res"`
	MultiMedias struct {
		MultiMedia []struct {
			ID        string `xml:"ID,attr"`
			Type      string `xml:"Type,attr"`
			Format    string `xml:"Format,attr"`
			MediaFile string `xml:"MediaFile"`
		} `xml:"MultiMedia"`
	} `xml:"MultiMedias"`
}
