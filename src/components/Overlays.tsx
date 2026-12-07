import { useEffect, useRef, type ReactNode } from "react";
import type { AppInfo, Toast } from "../types";
import {
  AlertIcon,
  CheckIcon,
  CloseIcon,
  InfoIcon,
  KeyboardIcon,
} from "../lib/icons";

interface ModalProps {
  title: string;
  subtitle?: string;
  children: ReactNode;
  onClose: () => void;
  wide?: boolean;
}

export function Modal({ title, subtitle, children, onClose, wide }: ModalProps) {
  const closeRef = useRef<HTMLButtonElement>(null);

  useEffect(() => {
    closeRef.current?.focus();
    const onKey = (event: KeyboardEvent) => {
      if (event.key === "Escape") onClose();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [onClose]);

  return (
    <div
      className="modal-backdrop"
      onMouseDown={(event) => {
        if (event.target === event.currentTarget) onClose();
      }}
    >
      <div className={`modal ${wide ? "wide" : ""}`} role="dialog" aria-modal="true" aria-labelledby="modal-title">
        <div className="modal-head">
          <div>
            <h2 id="modal-title">{title}</h2>
            {subtitle ? <p>{subtitle}</p> : null}
          </div>
          <button ref={closeRef} type="button" className="icon-button" onClick={onClose} aria-label="关闭">
            <CloseIcon size={17} />
          </button>
        </div>
        <div className="modal-body">{children}</div>
      </div>
    </div>
  );
}

export function AboutModal({ info, onClose }: { info: AppInfo; onClose: () => void }) {
  return (
    <Modal title="关于开阅" subtitle="本地优先的版式文档阅读器" onClose={onClose}>
      <div className="about-head">
        <span className="about-mark" aria-hidden="true">
          <svg viewBox="0 0 32 32" width="36" height="36">
            <path
              d="M7 8.4c3.1-.5 5.7.3 9 2.1 3.3-1.8 5.9-2.6 9-2.1v15.1c-3.1-.4-5.7.4-9 2.1-3.3-1.7-5.9-2.5-9-2.1V8.4Z"
              fill="none"
              stroke="currentColor"
              strokeWidth="1.7"
              strokeLinejoin="round"
            />
            <path d="M16 10.6v14.7" stroke="currentColor" strokeWidth="1.7" />
          </svg>
        </span>
        <div>
          <h3>开阅 oread</h3>
          <p>版本 {info.version}</p>
        </div>
      </div>
      <p className="about-text">
        开阅是一款完全本地运行的文档阅读器，支持 OFD、CAJ、KDH、NH、TEB 与 PDF。
        所有解析与转换都在本机完成，不上传文件，不依赖云服务。
      </p>
      <div className="about-badges">
        <span>Rust</span>
        <span>Tauri 2</span>
        <span>PDF.js</span>
        <span>React</span>
        <span>MIT</span>
      </div>
      <div className="about-note">
        <InfoIcon size={16} />
        <span>
          只转换你有权访问的文档。开阅不提供受版权保护的内容，也不绕过 DRM 或付费墙。
        </span>
      </div>
    </Modal>
  );
}

const shortcutGroups = [
  {
    title: "文档",
    items: [
      ["打开文档", "Ctrl O"],
      ["保存 PDF", "Ctrl S"],
      ["打印", "Ctrl P"],
      ["关闭当前文档", "Ctrl W"],
    ],
  },
  {
    title: "阅读",
    items: [
      ["下一页", "Alt →"],
      ["上一页", "Alt ←"],
      ["跳到首页 / 末页", "Home / End"],
      ["旋转页面", "R"],
      ["切换深色 / 浅色", "Ctrl Shift D"],
      ["全屏", "F11"],
    ],
  },
  {
    title: "缩放与查找",
    items: [
      ["放大 / 缩小", "Ctrl + / -"],
      ["适合页面", "Ctrl 0"],
      ["100%", "Ctrl 1"],
      ["适合宽度", "Ctrl 2"],
      ["查找", "Ctrl F"],
      ["查找下一个 / 上一个", "Enter / Shift Enter"],
    ],
  },
];

export function ShortcutsModal({ onClose }: { onClose: () => void }) {
  return (
    <Modal title="键盘快捷键" subtitle="不用离开键盘" onClose={onClose} wide>
      <div className="shortcut-grid">
        {shortcutGroups.map((group) => (
          <section key={group.title}>
            <h3>
              <KeyboardIcon size={15} />
              {group.title}
            </h3>
            <dl>
              {group.items.map(([label, keys]) => (
                <div key={label}>
                  <dt>{label}</dt>
                  <dd>
                    {keys.split(" / ").map((key) => (
                      <kbd key={key}>{key}</kbd>
                    ))}
                  </dd>
                </div>
              ))}
            </dl>
          </section>
        ))}
      </div>
    </Modal>
  );
}

export function LoadingOverlay({ title, detail }: { title: string; detail?: string }) {
  return (
    <div className="loading-overlay" role="status" aria-live="polite">
      <div className="loading-card">
        <span className="spinner large" />
        <strong>{title}</strong>
        {detail ? <span>{detail}</span> : null}
        <div className="loading-bar">
          <span />
        </div>
      </div>
    </div>
  );
}

const toastIcons = {
  success: CheckIcon,
  error: AlertIcon,
  info: InfoIcon,
};

export function Toasts({ toasts, onDismiss }: { toasts: Toast[]; onDismiss: (id: number) => void }) {
  return (
    <div className="toasts" aria-live="polite" aria-atomic="false">
      {toasts.map((toast) => {
        const Icon = toastIcons[toast.kind];
        return (
          <div key={toast.id} className={`toast ${toast.kind}`} role="status">
            <span className="toast-icon">
              <Icon size={17} />
            </span>
            <div className="toast-copy">
              <strong>{toast.title}</strong>
              {toast.detail ? <span>{toast.detail}</span> : null}
            </div>
            <button type="button" className="toast-close" onClick={() => onDismiss(toast.id)} aria-label="关闭通知">
              <CloseIcon size={14} />
            </button>
          </div>
        );
      })}
    </div>
  );
}
