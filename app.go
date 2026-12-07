package main

import (
	"context"
	"encoding/base64"
	"fmt"
	"os"
	"path/filepath"
	"strings"

	"github.com/kaiyue-app/kaiyue/internal/caj"
	"github.com/kaiyue-app/kaiyue/internal/ofd"
	wruntime "github.com/wailsapp/wails/v2/pkg/runtime"
)

// App 是 Wails 绑定的应用对象。
type App struct {
	ctx context.Context
}

// NewApp 创建 App。
func NewApp() *App { return &App{} }

func (a *App) startup(ctx context.Context) { a.ctx = ctx }

// FileInfo 是前端展示的文件信息。
type FileInfo struct {
	Kind    string `json:"kind"`
	Name    string `json:"name"`
	Pages   int    `json:"pages"`
	Title   string `json:"title"`
	Author  string `json:"author"`
	Text    string `json:"text"`
	Variant string `json:"variant"`
	HasPDF  bool   `json:"has_pdf"`
	Size    int64  `json:"size"`
}

// PickFile 打开系统文件选择框，返回文件名 + base64 数据。
func (a *App) PickFile() (string, string, error) {
	path, err := wruntime.OpenFileDialog(a.ctx, wruntime.OpenDialogOptions{
		Title: "选择 OFD / CAJ 文件",
		Filters: []wruntime.FileFilter{
			{DisplayName: "OFD / CAJ", Pattern: "*.ofd;*.caj;*.kdh;*.nh;*.teb"},
			{DisplayName: "所有文件", Pattern: "*.*"},
		},
	})
	if err != nil {
		return "", "", err
	}
	if path == "" {
		return "", "", nil
	}
	data, err := os.ReadFile(path)
	if err != nil {
		return "", "", err
	}
	return filepath.Base(path), base64.StdEncoding.EncodeToString(data), nil
}

// Info 解析文件信息。data 为 base64。
func (a *App) Info(name, dataB64 string) (FileInfo, error) {
	data, err := base64.StdEncoding.DecodeString(dataB64)
	if err != nil {
		return FileInfo{}, fmt.Errorf("base64 解码失败: %w", err)
	}
	kind := kindOf(name, data)
	switch kind {
	case "ofd":
		path, cleanup, err := writeTemp(".ofd", data)
		if err != nil {
			return FileInfo{}, err
		}
		defer cleanup()
		doc, err := ofd.Open(path)
		if err != nil {
			return FileInfo{}, err
		}
		text := string([]rune(doc.Text))
		if len([]rune(text)) > 3000 {
			text = string([]rune(text)[:3000]) + "…"
		}
		return FileInfo{
			Kind:   "ofd",
			Name:   name,
			Pages:  len(doc.Pages),
			Title:  doc.Title,
			Author: doc.Author,
			Text:   text,
			Size:   int64(len(data)),
		}, nil
	case "caj":
		path, cleanup, err := writeTemp(".caj", data)
		if err != nil {
			return FileInfo{}, err
		}
		defer cleanup()
		info, err := caj.Open(path)
		if err != nil {
			return FileInfo{}, err
		}
		return FileInfo{
			Kind:    "caj",
			Name:    name,
			Variant: string(info.Variant),
			HasPDF:  info.HasPDF,
			Size:    info.Size,
		}, nil
	default:
		return FileInfo{}, fmt.Errorf("不支持的文件类型（只支持 .ofd / .caj / .kdh / .nh / .teb）")
	}
}

// Convert 转换文件，返回 base64 PDF。
func (a *App) Convert(name, dataB64 string) (string, error) {
	data, err := base64.StdEncoding.DecodeString(dataB64)
	if err != nil {
		return "", fmt.Errorf("base64 解码失败: %w", err)
	}
	kind := kindOf(name, data)
	out, err := os.CreateTemp("", "kaiyue-*.pdf")
	if err != nil {
		return "", err
	}
	outPath := out.Name()
	out.Close()
	defer os.Remove(outPath)

	switch kind {
	case "ofd":
		path, cleanup, err := writeTemp(".ofd", data)
		if err != nil {
			return "", err
		}
		defer cleanup()
		if err := ofd.ConvertFile(path, outPath, ""); err != nil {
			return "", err
		}
	case "caj":
		path, cleanup, err := writeTemp(".caj", data)
		if err != nil {
			return "", err
		}
		defer cleanup()
		if err := caj.ConvertFile(path, outPath); err != nil {
			return "", err
		}
	default:
		return "", fmt.Errorf("不支持的文件类型")
	}
	pdf, err := os.ReadFile(outPath)
	if err != nil {
		return "", err
	}
	return base64.StdEncoding.EncodeToString(pdf), nil
}

func writeTemp(ext string, data []byte) (string, func(), error) {
	f, err := os.CreateTemp("", "kaiyue-*"+ext)
	if err != nil {
		return "", func() {}, err
	}
	name := f.Name()
	if _, err := f.Write(data); err != nil {
		f.Close()
		os.Remove(name)
		return "", func() {}, err
	}
	if err := f.Close(); err != nil {
		os.Remove(name)
		return "", func() {}, err
	}
	return name, func() { os.Remove(name) }, nil
}

func kindOf(name string, data []byte) string {
	if len(data) >= 2 && data[0] == 'P' && data[1] == 'K' {
		return "ofd"
	}
	if strings.HasPrefix(string(data), "%PDF") {
		return "caj"
	}
	for _, m := range []string{"CAJ", "KDH", "NH", "TEB"} {
		if strings.HasPrefix(string(data), m) {
			return "caj"
		}
	}
	switch strings.ToLower(filepath.Ext(name)) {
	case ".ofd":
		return "ofd"
	case ".caj", ".kdh", ".nh", ".teb":
		return "caj"
	}
	return ""
}
