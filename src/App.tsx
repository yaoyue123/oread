import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import { open, save } from "@tauri-apps/plugin-dialog";
import type { PDFDocumentLoadingTask, PDFDocumentProxy } from "pdfjs-dist";
import { TitleBar } from "./components/TitleBar";
import { CommandBar } from "./components/CommandBar";
import { StartScreen } from "./components/StartScreen";
import { Sidebar } from "./components/Sidebar";
import { Viewer, type ViewerHandle } from "./components/Viewer";
import { FindBar } from "./components/FindBar";
import {
  AboutModal,
  LoadingOverlay,
  ShortcutsModal,
  Toasts,
} from "./components/Overlays";
import {
  appInfo,
  clearRecent,
  exportPdf,
  isTauri,
  openDocument,
  pdfData,
  printDocument,
  recentFiles,
  revealPath,
  startupPath,
  supportedExtension,
} from "./lib/api";
import { loadOutline, loadPdf, searchDocument } from "./lib/pdf";
import { useTheme } from "./lib/theme";
import { baseName, clamp, formatBytes, isEditableTarget } from "./lib/format";
import type {
  AppInfo,
  DocumentInfo,
  OutlineItem,
  PageSize,
  RecentFile,
  SearchHit,
  SidebarTab,
  ThemeMode,
  Toast,
  ToastKind,
  ViewportSize,
  ZoomMode,
} from "./types";
import { AlertIcon, BrandMark, FolderOpenIcon } from "./lib/icons";

const BASE_SCALE = 96 / 72;
const A4: PageSize = { width: 595.28, height: 841.89 };

export default function App() {
  const { mode: themeMode, resolved, setMode: setThemeMode } = useTheme();
  const [doc, setDoc] = useState<DocumentInfo | null>(null);
  const [pdf, setPdf] = useState<PDFDocumentProxy | null>(null);
  const [pdfState, setPdfState] = useState<"idle" | "loading" | "ready" | "error">("idle");
  const [pdfError, setPdfError] = useState("");
  const [reloadKey, setReloadKey] = useState(0);
  const [pdfMeta, setPdfMeta] = useState<Record<string, unknown>>({});
  const [pageCount, setPageCount] = useState(0);
  const [pageSize, setPageSize] = useState<PageSize>(A4);
  const [currentPage, setCurrentPage] = useState(1);
  const [viewerSize, setViewerSize] = useState<ViewportSize>({ width: 1080, height: 700 });
  const [zoomMode, setZoomMode] = useState<ZoomMode>("fit-width");
  const [zoom, setZoom] = useState(1);
  const [rotation, setRotation] = useState(0);
  const [sidebarOpen, setSidebarOpen] = useState(true);
  const [sidebarTab, setSidebarTab] = useState<SidebarTab>("thumbs");
  const [outline, setOutline] = useState<OutlineItem[]>([]);
  const [recent, setRecent] = useState<RecentFile[]>([]);
  const [dragOver, setDragOver] = useState(false);
  const [busy, setBusy] = useState<{ title: string; detail?: string } | null>(null);
  const [toasts, setToasts] = useState<Toast[]>([]);
  const [aboutOpen, setAboutOpen] = useState(false);
  const [shortcutsOpen, setShortcutsOpen] = useState(false);
  const [appDetails, setAppDetails] = useState<AppInfo>({ name: "开阅", version: "0.1.0" });
  const [findOpen, setFindOpen] = useState(false);
  const [findQuery, setFindQuery] = useState("");
  const [findHits, setFindHits] = useState<SearchHit[]>([]);
  const [findIndex, setFindIndex] = useState(0);
  const [findBusy, setFindBusy] = useState(false);
  const viewerRef = useRef<ViewerHandle>(null);
  const toastId = useRef(0);
  const loadingTaskRef = useRef<PDFDocumentLoadingTask | null>(null);

  const pushToast = useCallback((kind: ToastKind, title: string, detail?: string) => {
    const id = ++toastId.current;
    setToasts((items) => [...items, { id, kind, title, detail }]);
    window.setTimeout(() => {
      setToasts((items) => items.filter((item) => item.id !== id));
    }, 5200);
  }, []);

  const refreshRecent = useCallback(() => {
    if (!isTauri()) return;
    recentFiles()
      .then(setRecent)
      .catch(() => setRecent([]));
  }, []);

  const adoptDocument = useCallback((info: DocumentInfo) => {
    setDoc(info);
    setPdf(null);
    setPdfState("loading");
    setPdfError("");
    setPdfMeta({});
    setPageCount(info.pages);
    setPageSize(A4);
    setCurrentPage(1);
    setZoomMode("fit-width");
    setZoom(1);
    setRotation(0);
    setSidebarTab("thumbs");
    setFindOpen(false);
    setFindQuery("");
    setFindHits([]);
    setFindIndex(0);
    setOutline([]);
  }, []);

  const openPath = useCallback(
    async (path: string) => {
      if (!isTauri()) {
        pushToast("error", "请在桌面应用中使用", "浏览器预览无法读取本地文件。");
        return;
      }
      setBusy({ title: "正在解析文档", detail: baseName(path) });
      try {
        const info = await openDocument(path);
        adoptDocument(info);
        refreshRecent();
      } catch (error) {
        pushToast("error", "打开失败", errorMessage(error));
      } finally {
        setBusy(null);
      }
    },
    [adoptDocument, pushToast, refreshRecent],
  );

  const handlePick = useCallback(async () => {
    try {
      const selected = await open({
        multiple: false,
        directory: false,
        title: "打开文档",
        filters: [
          { name: "OFD / CAJ / PDF", extensions: ["ofd", "caj", "kdh", "nh", "teb", "pdf"] },
          { name: "OFD 文档", extensions: ["ofd"] },
          { name: "CAJ / KDH 文档", extensions: ["caj", "kdh", "nh", "teb"] },
          { name: "PDF 文档", extensions: ["pdf"] },
        ],
      });
      if (typeof selected === "string" && selected) await openPath(selected);
    } catch (error) {
      pushToast("error", "无法打开文件选择器", errorMessage(error));
    }
  }, [openPath, pushToast]);

  const closeDocument = useCallback(() => {
    setDoc(null);
    setPdf(null);
    setPdfState("idle");
    setPdfError("");
    setPdfMeta({});
    setPageCount(0);
    setCurrentPage(1);
    setFindOpen(false);
    setFindQuery("");
    setFindHits([]);
    setOutline([]);
    setRotation(0);
    setZoomMode("fit-width");
    setSidebarTab("thumbs");
  }, []);

  useEffect(() => {
    refreshRecent();
    if (!isTauri()) return;
    appInfo().then(setAppDetails).catch(() => undefined);
    startupPath()
      .then((path) => {
        if (path) void openPath(path);
      })
      .catch(() => undefined);
  }, [openPath, refreshRecent]);

  useEffect(() => {
    if (!doc) {
      setPdf(null);
      setPdfState("idle");
      return;
    }
    let cancelled = false;
    loadingTaskRef.current?.destroy();
    setPdf(null);
    setPdfState("loading");
    setPdfError("");
    setPdfMeta({});
    setPageCount(doc.pages);
    setCurrentPage(1);

    let task: PDFDocumentLoadingTask | null = null;
    (async () => {
      const encoded = await pdfData();
      if (cancelled) return;
      const binary = atob(encoded);
      const bytes = new Uint8Array(binary.length);
      for (let index = 0; index < binary.length; index++) {
        bytes[index] = binary.charCodeAt(index);
      }
      if (cancelled) return;
      task = loadPdf(bytes);
      loadingTaskRef.current = task;
      const proxy = await task.promise;
      {
        if (cancelled) {
          void proxy.destroy();
          return;
        }
        const first = await proxy.getPage(1);
        const viewport = first.getViewport({ scale: 1 });
        if (cancelled) return;
        setPageSize({ width: viewport.width, height: viewport.height });
        setPageCount(proxy.numPages);
        setPdf(proxy);
        setPdfState("ready");
        proxy
          .getMetadata()
          .then((metadata) => {
            if (!cancelled && metadata.info) {
              setPdfMeta(metadata.info as Record<string, unknown>);
            }
          })
          .catch(() => undefined);
      }
    })()
      .catch((error) => {
        if (cancelled) return;
        setPdfState("error");
        setPdfError(errorMessage(error));
      });

    return () => {
      cancelled = true;
      if (task) void task.destroy();
      if (loadingTaskRef.current === task) loadingTaskRef.current = null;
    };
  }, [doc, reloadKey]);

  useEffect(() => {
    if (!pdf) {
      setOutline([]);
      return;
    }
    let cancelled = false;
    loadOutline(pdf)
      .then((items) => {
        if (!cancelled) setOutline(items);
      })
      .catch(() => {
        if (!cancelled) setOutline([]);
      });
    return () => {
      cancelled = true;
    };
  }, [pdf]);

  const rotated = rotation % 180 !== 0;
  const baseWidth = rotated ? pageSize.height : pageSize.width;
  const baseHeight = rotated ? pageSize.width : pageSize.height;
  const scale = useMemo(() => {
    const width = Math.max(260, viewerSize.width - 88);
    const height = Math.max(260, viewerSize.height - 56);
    let value: number;
    if (zoomMode === "fit-width") value = width / Math.max(1, baseWidth);
    else if (zoomMode === "fit-page") value = Math.min(width / Math.max(1, baseWidth), height / Math.max(1, baseHeight));
    else value = zoom * BASE_SCALE;
    return clamp(value, 0.12, 6);
  }, [baseHeight, baseWidth, viewerSize.height, viewerSize.width, zoom, zoomMode]);
  const zoomPercent = Math.round((scale / BASE_SCALE) * 100);

  const goToPage = useCallback(
    (page: number, smooth = false) => {
      const target = clamp(Math.round(Number.isFinite(page) ? page : 1), 1, Math.max(1, pageCount));
      setCurrentPage(target);
      viewerRef.current?.scrollToPage(target, smooth);
    },
    [pageCount],
  );

  const setZoomPercent = useCallback((next: number) => {
    setZoomMode("custom");
    setZoom(clamp(next, 20, 500) / 100);
  }, []);

  const zoomIn = useCallback(() => {
    setZoomPercent(zoomPercent < 100 ? zoomPercent + 10 : zoomPercent + 25);
  }, [setZoomPercent, zoomPercent]);

  const zoomOut = useCallback(() => {
    setZoomPercent(zoomPercent > 100 ? zoomPercent - 25 : zoomPercent - 10);
  }, [setZoomPercent, zoomPercent]);

  useEffect(() => {
    if (pageCount > 0 && currentPage > pageCount) setCurrentPage(pageCount);
  }, [currentPage, pageCount]);

  useEffect(() => {
    if (!findOpen || !pdf || !findQuery.trim()) {
      setFindHits([]);
      setFindBusy(false);
      return;
    }
    const controller = new AbortController();
    setFindHits([]);
    setFindIndex(0);
    setFindBusy(true);
    const timer = window.setTimeout(() => {
      searchDocument(pdf, findQuery, controller.signal, (hits, done) => {
        if (controller.signal.aborted) return;
        setFindHits(hits);
        if (done) setFindBusy(false);
      })
        .then((hits) => {
          if (!controller.signal.aborted) {
            setFindHits(hits);
            setFindBusy(false);
          }
        })
        .catch(() => {
          if (!controller.signal.aborted) setFindBusy(false);
        });
    }, 220);
    return () => {
      window.clearTimeout(timer);
      controller.abort();
    };
  }, [findOpen, findQuery, pdf]);

  const activeHit = findHits[findIndex] ?? null;

  useEffect(() => {
    if (activeHit) goToPage(activeHit.page, true);
  }, [activeHit?.page, goToPage]);

  const closeFind = useCallback(() => {
    setFindOpen(false);
    setFindQuery("");
    setFindHits([]);
    setFindIndex(0);
  }, []);

  const handleSave = useCallback(async () => {
    if (!doc) return;
    try {
      const stem = doc.name.replace(/\.[^.]+$/, "");
      const target = await save({
        title: "保存 PDF",
        defaultPath: `${stem}.pdf`,
        filters: [{ name: "PDF", extensions: ["pdf"] }],
      });
      if (typeof target !== "string" || !target) return;
      const saved = await exportPdf(target);
      pushToast("success", "PDF 已保存", saved);
    } catch (error) {
      pushToast("error", "保存失败", errorMessage(error));
    }
  }, [doc, pushToast]);

  const handlePrint = useCallback(async () => {
    if (!doc) return;
    try {
      const message = await printDocument();
      pushToast("info", "打印", message);
    } catch (error) {
      pushToast("error", "打印失败", errorMessage(error));
    }
  }, [doc, pushToast]);

  const handleReveal = useCallback(async () => {
    if (!doc) return;
    try {
      await revealPath(doc.path);
    } catch (error) {
      pushToast("error", "无法打开文件位置", errorMessage(error));
    }
  }, [doc, pushToast]);

  const handleClearRecent = useCallback(async () => {
    if (!window.confirm("清空最近打开记录？文件本身不会被删除。")) return;
    try {
      await clearRecent();
      setRecent([]);
      pushToast("success", "已清空最近记录");
    } catch (error) {
      pushToast("error", "清空失败", errorMessage(error));
    }
  }, [pushToast]);

  const toggleFullscreen = useCallback(async () => {
    if (!isTauri()) return;
    const appWindow = getCurrentWindow();
    const full = await appWindow.isFullscreen();
    await appWindow.setFullscreen(!full);
  }, []);

  const documentTitle = doc ? (doc.title || stringValue(pdfMeta.Title) || doc.name) : "";

  useEffect(() => {
    if (!isTauri()) return;
    getCurrentWindow()
      .setTitle(doc ? `${documentTitle} — 开阅` : "开阅")
      .catch(() => undefined);
  }, [doc, documentTitle]);

  useEffect(() => {
    if (!isTauri()) return;
    let disposed = false;
    const unlisten = getCurrentWebview().onDragDropEvent((event) => {
      if (disposed) return;
      if (event.payload.type === "enter" || event.payload.type === "over") {
        setDragOver(true);
        return;
      }
      if (event.payload.type === "leave") {
        setDragOver(false);
        return;
      }
      if (event.payload.type === "drop") {
        setDragOver(false);
        const path = event.payload.paths.find(supportedExtension);
        if (path) {
          void openPath(path);
        } else if (event.payload.paths.length > 0) {
          pushToast("error", "不支持这个文件", "请拖入 OFD、CAJ、KDH 或 PDF 文件。");
        }
      }
    });
    return () => {
      disposed = true;
      unlisten.then((dispose) => dispose());
    };
  }, [openPath, pushToast]);

  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      const mod = event.ctrlKey || event.metaKey;
      const key = event.key.toLowerCase();
      if (mod && key === "o") {
        event.preventDefault();
        void handlePick();
      } else if (mod && key === "s") {
        event.preventDefault();
        void handleSave();
      } else if (mod && key === "p") {
        event.preventDefault();
        void handlePrint();
      } else if (mod && key === "f") {
        event.preventDefault();
        if (doc) setFindOpen(true);
      } else if (mod && key === "w") {
        event.preventDefault();
        closeDocument();
      } else if (mod && (event.key === "+" || event.key === "=")) {
        event.preventDefault();
        zoomIn();
      } else if (mod && event.key === "-") {
        event.preventDefault();
        zoomOut();
      } else if (mod && event.key === "0") {
        event.preventDefault();
        setZoomMode("fit-page");
      } else if (mod && event.key === "1") {
        event.preventDefault();
        setZoomPercent(100);
      } else if (mod && event.key === "2") {
        event.preventDefault();
        setZoomMode("fit-width");
      } else if (mod && event.shiftKey && key === "d") {
        event.preventDefault();
        setThemeMode(resolved === "dark" ? "light" : "dark");
      } else if (event.key === "F11") {
        event.preventDefault();
        void toggleFullscreen();
      } else if (event.key === "Escape" && findOpen) {
        closeFind();
      } else if (!isEditableTarget(event.target) && doc) {
        if (event.key === "r" && !mod) {
          setRotation((value) => (value + 90) % 360);
        } else if (event.key === "Home") {
          event.preventDefault();
          goToPage(1, true);
        } else if (event.key === "End") {
          event.preventDefault();
          goToPage(pageCount, true);
        } else if (event.altKey && event.key === "ArrowRight") {
          event.preventDefault();
          goToPage(currentPage + 1, true);
        } else if (event.altKey && event.key === "ArrowLeft") {
          event.preventDefault();
          goToPage(currentPage - 1, true);
        }
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [
    closeDocument,
    closeFind,
    currentPage,
    doc,
    findOpen,
    goToPage,
    handlePick,
    handlePrint,
    handleSave,
    pageCount,
    setThemeMode,
    setZoomPercent,
    resolved,
    toggleFullscreen,
    zoomIn,
    zoomOut,
  ]);

  const onViewport = useCallback((size: ViewportSize) => setViewerSize(size), []);

  return (
    <div className={`app ${resolved}`}>
      <TitleBar
        documentTitle={documentTitle}
        themeMode={themeMode}
        resolvedTheme={resolved}
        onTheme={setThemeMode}
      />

      {doc ? (
        <>
          <CommandBar
            page={currentPage}
            pageCount={pageCount}
            zoomPercent={zoomPercent}
            fitMode={zoomMode}
            rotation={rotation}
            sidebarOpen={sidebarOpen}
            busy={busy !== null}
            themeMode={themeMode}
            onOpen={handlePick}
            onSave={handleSave}
            onPrint={handlePrint}
            onPage={(page) => goToPage(page, true)}
            onZoomIn={zoomIn}
            onZoomOut={zoomOut}
            onFitWidth={() => setZoomMode("fit-width")}
            onFitPage={() => setZoomMode("fit-page")}
            onActualSize={() => setZoomPercent(100)}
            onRotate={() => setRotation((value) => (value + 90) % 360)}
            onToggleSidebar={() => setSidebarOpen((value) => !value)}
            onFind={() => setFindOpen(true)}
            onFullscreen={toggleFullscreen}
            onShortcuts={() => setShortcutsOpen(true)}
            onAbout={() => setAboutOpen(true)}
            onCloseDocument={closeDocument}
            onTheme={(mode: ThemeMode) => setThemeMode(mode)}
          />

          <div className="workspace">
            {sidebarOpen ? (
              <Sidebar
                doc={doc}
                pdf={pdf}
                page={currentPage}
                pageCount={pageCount}
                pageSize={pageSize}
                outline={outline}
                tab={sidebarTab}
                onTab={setSidebarTab}
                onPage={(page) => goToPage(page, true)}
                onReveal={handleReveal}
                onSave={handleSave}
                onPrint={handlePrint}
                metadata={pdfMeta}
              />
            ) : null}

            <section className="reader-stage">
              <div className="viewer-frame">
                {pdfState === "ready" && pdf ? (
                  <Viewer
                    ref={viewerRef}
                    pdf={pdf}
                    pageCount={pageCount}
                    scale={scale}
                    rotation={rotation}
                    currentPage={currentPage}
                    pageSize={pageSize}
                    searchQuery={findOpen ? findQuery : ""}
                    activeSearchPage={activeHit?.page ?? null}
                    onCurrentPage={setCurrentPage}
                    onViewport={onViewport}
                  />
                ) : pdfState === "error" ? (
                  <div className="viewer-error" role="alert">
                    <span className="viewer-error-icon">
                      <AlertIcon size={26} />
                    </span>
                    <h2>无法显示这份文档</h2>
                    <p>{pdfError || "PDF 渲染器没有返回页面。"}</p>
                    <div className="viewer-error-actions">
                      <button type="button" className="button primary" onClick={() => setReloadKey((value) => value + 1)}>
                        重试
                      </button>
                      <button type="button" className="button subtle" onClick={handlePick}>
                        <FolderOpenIcon size={16} />
                        打开其他文档
                      </button>
                    </div>
                  </div>
                ) : (
                  <div className="viewer-loading" role="status">
                    <div className="viewer-loading-pages" aria-hidden="true">
                      <div className="loading-page large" />
                      <div className="loading-page" />
                    </div>
                    <div className="viewer-loading-copy">
                      <span className="spinner" />
                      <div>
                        <strong>正在准备页面</strong>
                        <span>{doc.format} · {formatBytes(doc.size)}</span>
                      </div>
                    </div>
                  </div>
                )}

                {findOpen ? (
                  <FindBar
                    query={findQuery}
                    hits={findHits}
                    index={findIndex}
                    busy={findBusy}
                    onQuery={setFindQuery}
                    onNext={() => setFindIndex((index) => (findHits.length ? (index + 1) % findHits.length : 0))}
                    onPrev={() =>
                      setFindIndex((index) =>
                        findHits.length ? (index - 1 + findHits.length) % findHits.length : 0,
                      )
                    }
                    onClose={closeFind}
                    onSelect={(index) => {
                      setFindIndex(index);
                      const hit = findHits[index];
                      if (hit) goToPage(hit.page, true);
                    }}
                  />
                ) : null}
              </div>
            </section>
          </div>

          <footer className="statusbar">
            <div className="status-left">
              <span className={`status-badge ${doc.format.toLowerCase()}`}>{doc.format}</span>
              <span>{doc.note || (doc.format === "PDF" ? "本地文档" : doc.variant)}</span>
              <span className="status-dot" />
              <span>{pageCount || doc.pages || "—"} 页</span>
              <span>{formatBytes(doc.size)}</span>
            </div>
            <div className="status-right">
              <span className="status-local">
                <span className="local-dot" />
                本地处理 · 不上传
              </span>
              <span>{Math.round((pageSize.width * 25.4) / 72)} × {Math.round((pageSize.height * 25.4) / 72)} mm</span>
              <span>第 {currentPage} 页</span>
              <span>{zoomPercent}%</span>
            </div>
          </footer>
        </>
      ) : (
        <StartScreen
          recent={recent}
          dragOver={dragOver}
          busy={busy !== null}
          onPick={handlePick}
          onOpenPath={openPath}
          onClearRecent={handleClearRecent}
          onShortcuts={() => setShortcutsOpen(true)}
          version={appDetails.version}
        />
      )}

      {dragOver ? (
        <div className="drop-overlay" aria-hidden="true">
          <div className="drop-overlay-card">
            <BrandMark size={44} />
            <strong>释放以打开文档</strong>
            <span>支持 OFD、CAJ、KDH 与 PDF</span>
          </div>
        </div>
      ) : null}

      {busy ? <LoadingOverlay title={busy.title} detail={busy.detail} /> : null}
      {aboutOpen ? <AboutModal info={appDetails} onClose={() => setAboutOpen(false)} /> : null}
      {shortcutsOpen ? <ShortcutsModal onClose={() => setShortcutsOpen(false)} /> : null}
      <Toasts toasts={toasts} onDismiss={(id) => setToasts((items) => items.filter((item) => item.id !== id))} />
    </div>
  );
}

function stringValue(value: unknown): string {
  return typeof value === "string" ? value : "";
}

function errorMessage(error: unknown): string {
  if (typeof error === "string") return error;
  if (error instanceof Error) return error.message;
  if (error && typeof error === "object" && "message" in error) {
    return typeof error.message === "string" ? error.message : String(error.message);
  }
  return "未知错误";
}
