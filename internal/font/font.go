package font

import (
	"fmt"
	"os"
	"path/filepath"
	"runtime"
	"unicode"
)

// FindCJK 找一个可用于 gofpdf 的 TTF 中文字体。
// 注意：gofpdf 不支持 TTC，所以优先 TTF。
func FindCJK() (string, error) {
	if p := os.Getenv("KAIYUE_FONT"); p != "" {
		if fileExists(p) {
			return p, nil
		}
	}
	candidates := []string{}
	switch runtime.GOOS {
	case "windows":
		windir := os.Getenv("WINDIR")
		if windir == "" {
			windir = `C:\Windows`
		}
		fonts := filepath.Join(windir, "Fonts")
		candidates = append(candidates,
			filepath.Join(fonts, "simhei.ttf"),
			filepath.Join(fonts, "simkai.ttf"),
			filepath.Join(fonts, "simfang.ttf"),
			filepath.Join(fonts, "msyh.ttf"),
			filepath.Join(fonts, "simsun.ttf"),
		)
	case "darwin":
		candidates = append(candidates,
			"/System/Library/Fonts/Supplemental/Songti.ttc",
			"/System/Library/Fonts/PingFang.ttc",
			"/Library/Fonts/Arial Unicode.ttf",
		)
	default:
		candidates = append(candidates,
			"/usr/share/fonts/truetype/noto/NotoSansCJK-Regular.ttc",
			"/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
			"/usr/share/fonts/truetype/wqy/wqy-zenhei.ttc",
			"/usr/share/fonts/truetype/arphic/uming.ttc",
		)
	}
	for _, p := range candidates {
		if fileExists(p) {
			// gofpdf 对 TTC 支持不好；只返回 TTF。
			if filepath.Ext(p) == ".ttf" {
				return p, nil
			}
		}
	}
	// 退而求其次：返回第一个存在的字体，让 gofpdf 自己报错（用户可用 --font 指定）。
	for _, p := range candidates {
		if fileExists(p) {
			return p, nil
		}
	}
	return "", fmt.Errorf("no CJK font found; use --font path/to/font.ttf or set KAIYUE_FONT")
}

// HasCJK 判断文本里是否有非 ASCII 字符。
func HasCJK(s string) bool {
	for _, r := range s {
		if r > unicode.MaxASCII {
			return true
		}
	}
	return false
}

func fileExists(p string) bool {
	st, err := os.Stat(p)
	return err == nil && !st.IsDir()
}
