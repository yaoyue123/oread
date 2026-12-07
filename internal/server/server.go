package server

import (
	"bytes"
	"embed"
	"encoding/json"
	"fmt"
	"io"
	"net"
	"net/http"
	"os"
	"os/exec"
	"path/filepath"
	"runtime"
	"strings"
	"time"

	"github.com/kaiyue-app/kaiyue/internal/caj"
	"github.com/kaiyue-app/kaiyue/internal/ofd"
)

//go:embed web/index.html
var webFS embed.FS

// Start 启动本地 Web UI。只监听 addr（默认 127.0.0.1:0）。
func Start(addr, fontPath string, open bool) error {
	index, err := webFS.ReadFile("web/index.html")
	if err != nil {
		return err
	}
	mux := http.NewServeMux()
	mux.HandleFunc("/", func(w http.ResponseWriter, r *http.Request) {
		if r.URL.Path != "/" {
			http.NotFound(w, r)
			return
		}
		w.Header().Set("Content-Type", "text/html; charset=utf-8")
		_, _ = w.Write(index)
	})
	mux.HandleFunc("/api/info", func(w http.ResponseWriter, r *http.Request) {
		handleInfo(w, r)
	})
	mux.HandleFunc("/api/convert", func(w http.ResponseWriter, r *http.Request) {
		handleConvert(w, r, fontPath)
	})

	ln, err := net.Listen("tcp", addr)
	if err != nil {
		return fmt.Errorf("listen %s: %w", addr, err)
	}
	url := "http://" + ln.Addr().String() + "/"
	fmt.Printf("开阅 KaiYue: %s\n", url)
	if open {
		openBrowser(url)
	}
	srv := &http.Server{
		Handler:           mux,
		ReadHeaderTimeout: 10 * time.Second,
	}
	return srv.Serve(ln)
}

func handleInfo(w http.ResponseWriter, r *http.Request) {
	if r.Method != http.MethodPost {
		http.Error(w, "POST only", http.StatusMethodNotAllowed)
		return
	}
	r.Body = http.MaxBytesReader(w, r.Body, 300<<20)
	if err := r.ParseMultipartForm(300 << 20); err != nil {
		jsonError(w, "文件太大或表单无效: "+err.Error(), http.StatusBadRequest)
		return
	}
	f, header, err := r.FormFile("file")
	if err != nil {
		jsonError(w, "缺少 file 字段", http.StatusBadRequest)
		return
	}
	defer f.Close()
	data, err := io.ReadAll(io.LimitReader(f, 300<<20))
	if err != nil {
		jsonError(w, "读取文件失败", http.StatusBadRequest)
		return
	}
	kind := kindOf(header.Filename, data)
	switch kind {
	case "ofd":
		path, cleanup, err := tempFile(".ofd", data)
		if err != nil {
			jsonError(w, err.Error(), http.StatusInternalServerError)
			return
		}
		defer cleanup()
		doc, err := ofd.Open(path)
		if err != nil {
			jsonError(w, err.Error(), http.StatusBadRequest)
			return
		}
		text := string([]rune(doc.Text))
		if len([]rune(text)) > 2000 {
			text = string([]rune(text)[:2000]) + "…"
		}
		writeJSON(w, map[string]interface{}{
			"kind":   "ofd",
			"name":   header.Filename,
			"pages":  len(doc.Pages),
			"title":  doc.Title,
			"author": doc.Author,
			"text":   text,
		})
	case "caj":
		path, cleanup, err := tempFile(".caj", data)
		if err != nil {
			jsonError(w, err.Error(), http.StatusInternalServerError)
			return
		}
		defer cleanup()
		info, err := caj.Open(path)
		if err != nil {
			jsonError(w, err.Error(), http.StatusBadRequest)
			return
		}
		writeJSON(w, map[string]interface{}{
			"kind":    "caj",
			"name":    header.Filename,
			"variant": info.Variant,
			"has_pdf": info.HasPDF,
			"size":    info.Size,
		})
	default:
		jsonError(w, "不支持的文件类型（只支持 .ofd / .caj / .kdh / .nh / .teb）", http.StatusBadRequest)
	}
}

func handleConvert(w http.ResponseWriter, r *http.Request, fontPath string) {
	if r.Method != http.MethodPost {
		http.Error(w, "POST only", http.StatusMethodNotAllowed)
		return
	}
	r.Body = http.MaxBytesReader(w, r.Body, 300<<20)
	if err := r.ParseMultipartForm(300 << 20); err != nil {
		jsonError(w, "文件太大或表单无效: "+err.Error(), http.StatusBadRequest)
		return
	}
	f, header, err := r.FormFile("file")
	if err != nil {
		jsonError(w, "缺少 file 字段", http.StatusBadRequest)
		return
	}
	defer f.Close()
	data, err := io.ReadAll(io.LimitReader(f, 300<<20))
	if err != nil {
		jsonError(w, "读取文件失败", http.StatusBadRequest)
		return
	}
	kind := kindOf(header.Filename, data)
	out, err := os.CreateTemp("", "kaiyue-*.pdf")
	if err != nil {
		jsonError(w, err.Error(), http.StatusInternalServerError)
		return
	}
	outPath := out.Name()
	out.Close()
	defer os.Remove(outPath)

	switch kind {
	case "ofd":
		path, cleanup, err := tempFile(".ofd", data)
		if err != nil {
			jsonError(w, err.Error(), http.StatusInternalServerError)
			return
		}
		defer cleanup()
		err = ofd.ConvertFile(path, outPath, fontPath)
		if err != nil {
			jsonError(w, err.Error(), http.StatusBadRequest)
			return
		}
	case "caj":
		path, cleanup, err := tempFile(".caj", data)
		if err != nil {
			jsonError(w, err.Error(), http.StatusInternalServerError)
			return
		}
		defer cleanup()
		err = caj.ConvertFile(path, outPath)
		if err != nil {
			jsonError(w, err.Error(), http.StatusBadRequest)
			return
		}
	default:
		jsonError(w, "不支持的文件类型", http.StatusBadRequest)
		return
	}

	pdf, err := os.ReadFile(outPath)
	if err != nil {
		jsonError(w, "读取转换结果失败", http.StatusInternalServerError)
		return
	}
	w.Header().Set("Content-Type", "application/pdf")
	w.Header().Set("Content-Disposition", "inline; filename=\"converted.pdf\"")
	w.Header().Set("X-Content-Type-Options", "nosniff")
	_, _ = w.Write(pdf)
}

func kindOf(name string, data []byte) string {
	if len(data) >= 2 && data[0] == 'P' && data[1] == 'K' {
		return "ofd"
	}
	if bytes.HasPrefix(data, []byte("%PDF")) {
		return "caj"
	}
	for _, m := range [][]byte{[]byte("CAJ"), []byte("KDH"), []byte("NH"), []byte("TEB")} {
		if bytes.HasPrefix(data, m) {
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

func tempFile(ext string, data []byte) (string, func(), error) {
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

func writeJSON(w http.ResponseWriter, v interface{}) {
	w.Header().Set("Content-Type", "application/json; charset=utf-8")
	_ = json.NewEncoder(w).Encode(v)
}

func jsonError(w http.ResponseWriter, msg string, code int) {
	w.Header().Set("Content-Type", "application/json; charset=utf-8")
	w.WriteHeader(code)
	_ = json.NewEncoder(w).Encode(map[string]string{"error": msg})
}

func openBrowser(url string) {
	var cmd *exec.Cmd
	switch runtime.GOOS {
	case "windows":
		cmd = exec.Command("rundll32", "url.dll,FileProtocolHandler", url)
	case "darwin":
		cmd = exec.Command("open", url)
	default:
		cmd = exec.Command("xdg-open", url)
	}
	_ = cmd.Start()
}
