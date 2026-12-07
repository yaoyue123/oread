import { useEffect, useRef, useState } from "react";
import type { ThemeMode } from "../types";
import {
  ChevronLeftIcon,
  ChevronRightIcon,
  FitPageIcon,
  FitWidthIcon,
  FolderOpenIcon,
  FullscreenIcon,
  KeyboardIcon,
  InfoIcon,
  MoreIcon,
  PrinterIcon,
  RotateIcon,
  SaveIcon,
  SearchIcon,
  SidebarIcon,
  ZoomInIcon,
  ZoomOutIcon,
} from "../lib/icons";

interface CommandBarProps {
  page: number;
  pageCount: number;
  zoomPercent: number;
  fitMode: "custom" | "fit-width" | "fit-page";
  rotation: number;
  sidebarOpen: boolean;
  busy: boolean;
  themeMode: ThemeMode;
  onOpen: () => void;
  onSave: () => void;
  onPrint: () => void;
  onPage: (page: number) => void;
  onZoomIn: () => void;
  onZoomOut: () => void;
  onFitWidth: () => void;
  onFitPage: () => void;
  onActualSize: () => void;
  onRotate: () => void;
  onToggleSidebar: () => void;
  onFind: () => void;
  onFullscreen: () => void;
  onShortcuts: () => void;
  onAbout: () => void;
  onCloseDocument: () => void;
  onTheme: (mode: ThemeMode) => void;
}

export function CommandBar(props: CommandBarProps) {
  const [menuOpen, setMenuOpen] = useState(false);
  const menuRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (!menuOpen) return;
    const close = (event: MouseEvent) => {
      if (!menuRef.current?.contains(event.target as Node)) setMenuOpen(false);
    };
    window.addEventListener("mousedown", close);
    return () => window.removeEventListener("mousedown", close);
  }, [menuOpen]);

  return (
    <div className="commandbar" role="toolbar" aria-label="文档命令">
      <div className="command-group command-group-primary">
        <button type="button" className="command primary" onClick={props.onOpen} data-tooltip="打开文档 · Ctrl+O">
          <FolderOpenIcon size={17} />
          <span className="command-label">打开</span>
        </button>
        <button type="button" className="icon-button" onClick={props.onSave} aria-label="保存 PDF" data-tooltip="保存 PDF · Ctrl+S">
          <SaveIcon size={17} />
        </button>
        <button type="button" className="icon-button" onClick={props.onPrint} aria-label="打印" data-tooltip="打印 · Ctrl+P">
          <PrinterIcon size={17} />
        </button>
      </div>

      <span className="command-divider" aria-hidden="true" />

      <div className="command-group">
        <button
          type="button"
          className={`icon-button ${props.sidebarOpen ? "is-active" : ""}`}
          onClick={props.onToggleSidebar}
          aria-label="侧栏"
          aria-pressed={props.sidebarOpen}
          data-tooltip="侧栏"
        >
          <SidebarIcon size={17} />
        </button>
      </div>

      <div className="command-group page-navigation">
        <button
          type="button"
          className="icon-button"
          onClick={() => props.onPage(props.page - 1)}
          disabled={props.page <= 1}
          aria-label="上一页"
          data-tooltip="上一页 · Alt+←"
        >
          <ChevronLeftIcon size={17} />
        </button>
        <PageInput page={props.page} pageCount={props.pageCount} onPage={props.onPage} />
        <button
          type="button"
          className="icon-button"
          onClick={() => props.onPage(props.page + 1)}
          disabled={props.page >= props.pageCount}
          aria-label="下一页"
          data-tooltip="下一页 · Alt+→"
        >
          <ChevronRightIcon size={17} />
        </button>
      </div>

      <span className="command-divider" aria-hidden="true" />

      <div className="command-group zoom-group">
        <button type="button" className="icon-button" onClick={props.onZoomOut} aria-label="缩小" data-tooltip="缩小 · Ctrl+-">
          <ZoomOutIcon size={17} />
        </button>
        <button type="button" className="zoom-value" onClick={props.onActualSize} title="恢复 100%">
          {props.zoomPercent}%
        </button>
        <button type="button" className="icon-button" onClick={props.onZoomIn} aria-label="放大" data-tooltip="放大 · Ctrl++">
          <ZoomInIcon size={17} />
        </button>
        <button
          type="button"
          className={`icon-button ${props.fitMode === "fit-width" ? "is-active" : ""}`}
          onClick={props.onFitWidth}
          aria-label="适合宽度"
          aria-pressed={props.fitMode === "fit-width"}
          data-tooltip="适合宽度 · Ctrl+2"
        >
          <FitWidthIcon size={17} />
        </button>
        <button
          type="button"
          className={`icon-button ${props.fitMode === "fit-page" ? "is-active" : ""}`}
          onClick={props.onFitPage}
          aria-label="适合页面"
          aria-pressed={props.fitMode === "fit-page"}
          data-tooltip="适合页面 · Ctrl+0"
        >
          <FitPageIcon size={17} />
        </button>
        <button
          type="button"
          className="icon-button"
          onClick={props.onRotate}
          aria-label="旋转"
          data-tooltip={`旋转 · R（${props.rotation}°）`}
        >
          <RotateIcon size={17} />
        </button>
      </div>

      <div className="command-spacer" />

      <div className="command-group">
        <button type="button" className="icon-button" onClick={props.onFind} aria-label="查找" data-tooltip="查找 · Ctrl+F">
          <SearchIcon size={17} />
        </button>
        <button
          type="button"
          className="icon-button"
          onClick={props.onFullscreen}
          aria-label="全屏"
          data-tooltip="全屏 · F11"
        >
          <FullscreenIcon size={17} />
        </button>
        <div className="menu-anchor" ref={menuRef}>
          <button
            type="button"
            className={`icon-button ${menuOpen ? "is-active" : ""}`}
            onClick={() => setMenuOpen((value) => !value)}
            aria-label="更多"
            aria-haspopup="menu"
            aria-expanded={menuOpen}
            data-tooltip="更多"
          >
            <MoreIcon size={18} />
          </button>
          {menuOpen ? (
            <div className="popover more-menu" role="menu" aria-label="更多命令">
              <div className="menu-heading">显示</div>
              <button
                type="button"
                className="menu-item"
                role="menuitemradio"
                aria-checked={props.themeMode === "system"}
                onClick={() => { props.onTheme("system"); setMenuOpen(false); }}
              >
                <span>主题：跟随系统</span>
                {props.themeMode === "system" ? <span className="menu-dot" /> : null}
              </button>
              <button
                type="button"
                className="menu-item"
                role="menuitemradio"
                aria-checked={props.themeMode === "light"}
                onClick={() => { props.onTheme("light"); setMenuOpen(false); }}
              >
                <span>主题：浅色</span>
                {props.themeMode === "light" ? <span className="menu-dot" /> : null}
              </button>
              <button
                type="button"
                className="menu-item"
                role="menuitemradio"
                aria-checked={props.themeMode === "dark"}
                onClick={() => { props.onTheme("dark"); setMenuOpen(false); }}
              >
                <span>主题：深色</span>
                {props.themeMode === "dark" ? <span className="menu-dot" /> : null}
              </button>
              <div className="menu-separator" />
              <button type="button" className="menu-item" onClick={() => { props.onShortcuts(); setMenuOpen(false); }}>
                <KeyboardIcon size={16} />
                <span>键盘快捷键</span>
              </button>
              <button type="button" className="menu-item" onClick={() => { props.onAbout(); setMenuOpen(false); }}>
                <InfoIcon size={16} />
                <span>关于开阅</span>
              </button>
              <div className="menu-separator" />
              <button type="button" className="menu-item" onClick={props.onCloseDocument} disabled={props.busy}>
                <span>关闭当前文档</span>
                <kbd>Ctrl W</kbd>
              </button>
            </div>
          ) : null}
        </div>
      </div>
    </div>
  );
}

function PageInput({
  page,
  pageCount,
  onPage,
}: {
  page: number;
  pageCount: number;
  onPage: (page: number) => void;
}) {
  const [value, setValue] = useState(String(page));
  const [focused, setFocused] = useState(false);

  useEffect(() => {
    if (!focused) setValue(String(page));
  }, [page, focused]);

  const commit = () => {
    const parsed = Number.parseInt(value, 10);
    if (Number.isFinite(parsed)) onPage(parsed);
    setValue(String(page));
  };

  return (
    <label className="page-input-wrap">
      <span className="visually-hidden">页码</span>
      <input
        className="page-input"
        value={value}
        inputMode="numeric"
        aria-label="页码"
        onFocus={(event) => {
          setFocused(true);
          event.currentTarget.select();
        }}
        onBlur={() => {
          setFocused(false);
          setValue(String(page));
        }}
        onChange={(event) => setValue(event.target.value.replace(/[^\d]/g, ""))}
        onKeyDown={(event) => {
          if (event.key === "Enter") {
            commit();
            event.currentTarget.blur();
          }
          if (event.key === "Escape") {
            setValue(String(page));
            event.currentTarget.blur();
          }
        }}
      />
      <span className="page-total">/ {pageCount || "—"}</span>
    </label>
  );
}
