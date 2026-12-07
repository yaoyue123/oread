package ofd

// Rect 是页面/对象边界，单位毫米。
type Rect struct {
	X, Y, W, H float64
}

// Document 是解析后的 OFD 文档。
type Document struct {
	Pages  []Page
	Title  string
	Author string
	Text   string
}

// Page 是一页。
type Page struct {
	ID          string
	PhysicalBox Rect
	Objects     []Object
	Text        string
}

// Object 是页面上的一个绘制对象。
type Object interface {
	object()
}

// TextObject 文本对象。
type TextObject struct {
	Boundary      Rect
	Text          string
	Font          string
	Size          float64 // 毫米
	FillColor     string
	StrokeColor   string
	LineWidth     float64
	Weight        float64
	LetterSpacing float64
	Stroke        bool
}

func (TextObject) object() {}

// PathObject 路径对象。
type PathObject struct {
	Boundary    Rect
	Data        string
	LineWidth   float64
	StrokeColor string
	FillColor   string
	Stroke      bool
	Fill        bool
}

func (PathObject) object() {}

// ImageObject 图片对象（印章通常也是图片）。
type ImageObject struct {
	Boundary   Rect
	ResourceID string
	// 解析后的图片数据（JPEG/PNG/GIF），由 resolveImages 填充。
	Data   []byte
	Format string
	Name   string
}

func (ImageObject) object() {}
