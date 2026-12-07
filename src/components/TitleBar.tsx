import { useEffect, useMemo, useRef, useState } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { isTauri } from "../lib/api";
import type { ThemeMode, ThemeResolved } from "../types";
import {
  CheckIcon,
  CloseIcon,
  MaximizeIcon,
  MinimizeIcon,
  MoonIcon,
  MonitorIcon,
  RestoreIcon,
  SunIcon,
} from "../lib/icons";

interface TitleBarProps {
  documentTitle: string;
  themeMode: ThemeMode;
  resolvedTheme: ThemeResolved;
  onTheme: (mode: ThemeMode) => void;
}

export function TitleBar({ documentTitle, themeMode, resolvedTheme, onTheme }: TitleBarProps) {
  const [maximized, setMaximized] = useState(false);
  const [themeOpen, setThemeOpen] = useState(false);
  const themeRef = useRef<HTMLDivElement>(null);
  const appWindow = useMemo(() => (isTauri() ? getCurrentWindow() : null), []);

  useEffect(() => {
    if (!appWindow) return;
    let alive = true;
    const sync = () => {
      appWindow.isMaximized().then((value) => {
        if (alive) setMaximized(value);
      });
    };
    sync();
    const unlisten = appWindow.onResized(sync);
    return () => {
      alive = false;
      unlisten.then((dispose) => dispose());
    };
  }, [appWindow]);

  useEffect(() => {
    if (!themeOpen) return;
    const close = (event: MouseEvent) => {
      if (!themeRef.current?.contains(event.target as Node)) setThemeOpen(false);
    };
    window.addEventListener("mousedown", close);
    return () => window.removeEventListener("mousedown", close);
  }, [themeOpen]);

  const operate = (action: "min" | "max" | "close") => {
    if (!appWindow) return;
    if (action === "min") void appWindow.minimize();
    if (action === "max") void appWindow.toggleMaximize();
    if (action === "close") void appWindow.close();
  };

  const ThemeIcon = themeMode === "system" ? MonitorIcon : resolvedTheme === "dark" ? MoonIcon : SunIcon;
  const themeLabel =
    themeMode === "system" ? "跟随系统" : themeMode === "light" ? "浅色" : "深色";

  return (
    <header className="titlebar" data-tauri-drag-region>
      <div className="titlebar-brand" data-tauri-drag-region>
        <span className={`titlebar-logo ${resolvedTheme}`} aria-hidden="true">
          <svg viewBox="0 0 32 32" width="18" height="18">
            <path
              d="M7 8.4c3.1-.5 5.7.3 9 2.1 3.3-1.8 5.9-2.6 9-2.1v15.1c-3.1-.4-5.7.4-9 2.1-3.3-1.7-5.9-2.5-9-2.1V8.4Z"
              fill="none"
              stroke="currentColor"
              strokeWidth="1.8"
              strokeLinejoin="round"
            />
            <path d="M16 10.6v14.7" stroke="currentColor" strokeWidth="1.8" />
          </svg>
        </span>
        <span className="titlebar-name">开阅</span>
        <span className="titlebar-sub">oread</span>
        {documentTitle ? (
          <>
            <span className="titlebar-divider" aria-hidden="true" />
            <span className="titlebar-doc" title={documentTitle}>
              {documentTitle}
            </span>
          </>
        ) : null}
      </div>

      <div className="titlebar-actions">
        <div className="theme-anchor" ref={themeRef}>
          <button
            type="button"
            className="titlebar-button"
            aria-label={`主题：${themeLabel}`}
            aria-haspopup="menu"
            aria-expanded={themeOpen}
            data-tooltip={`主题：${themeLabel}`}
            onClick={() => setThemeOpen((value) => !value)}
          >
            <ThemeIcon size={16} />
          </button>
          {themeOpen ? (
            <div className="popover theme-popover" role="menu" aria-label="选择主题">
              {(
                [
                  ["system", "跟随系统", MonitorIcon],
                  ["light", "浅色", SunIcon],
                  ["dark", "深色", MoonIcon],
                ] as const
              ).map(([mode, label, Icon]) => (
                <button
                  key={mode}
                  type="button"
                  role="menuitemradio"
                  aria-checked={themeMode === mode}
                  className="menu-item"
                  onClick={() => {
                    onTheme(mode);
                    setThemeOpen(false);
                  }}
                >
                  <Icon size={16} />
                  <span>{label}</span>
                  {themeMode === mode ? <CheckIcon size={15} className="menu-check" /> : null}
                </button>
              ))}
            </div>
          ) : null}
        </div>
        <span className="titlebar-rule" aria-hidden="true" />
        <button
          type="button"
          className="window-button"
          aria-label="最小化"
          data-tooltip="最小化"
          onClick={() => operate("min")}
        >
          <MinimizeIcon size={15} />
        </button>
        <button
          type="button"
          className="window-button"
          aria-label={maximized ? "还原" : "最大化"}
          data-tooltip={maximized ? "还原" : "最大化"}
          onClick={() => operate("max")}
        >
          {maximized ? <RestoreIcon size={14} /> : <MaximizeIcon size={13} />}
        </button>
        <button
          type="button"
          className="window-button window-close"
          aria-label="关闭"
          data-tooltip="关闭"
          onClick={() => operate("close")}
        >
          <CloseIcon size={15} />
        </button>
      </div>
    </header>
  );
}
