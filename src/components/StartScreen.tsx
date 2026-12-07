import type { ReactNode } from "react";
import type { RecentFile } from "../types";
import { formatBytes, relativeTime } from "../lib/format";
import {
  ArrowRightIcon,
  ClockIcon,
  FileTextIcon,
  FolderOpenIcon,
  KeyboardIcon,
  PrinterIcon,
  SearchIcon,
  ShieldIcon,
  TrashIcon,
} from "../lib/icons";

interface StartScreenProps {
  recent: RecentFile[];
  dragOver: boolean;
  busy: boolean;
  onPick: () => void;
  onOpenPath: (path: string) => void;
  onClearRecent: () => void;
  onShortcuts: () => void;
  version: string;
}

export function StartScreen(props: StartScreenProps) {
  return (
    <main className="start" aria-label="开阅首页">
      <div className="start-aurora" aria-hidden="true" />
      <div className="start-content">
        <section className="start-hero">
          <div className="start-copy">
            <div className="eyebrow">
              <span className="eyebrow-line" />
              本地优先的版式文档阅读器
            </div>
            <h1>
              打开，<span>即刻阅读。</span>
            </h1>
            <p className="start-lead">
              OFD、CAJ 与 PDF，在一个安静、快速的阅读空间里。
              解析、转换与搜索都在本机完成，文件不会离开你的电脑。
            </p>
            <div className="start-actions">
              <button type="button" className="button primary large" onClick={props.onPick}>
                <FolderOpenIcon size={18} />
                打开文档
                <span className="button-shortcut">Ctrl O</span>
              </button>
              {props.recent.length > 0 ? (
                <button
                  type="button"
                  className="button subtle large"
                  onClick={() => document.getElementById("recent")?.scrollIntoView({ behavior: "smooth" })}
                >
                  最近打开
                  <ArrowRightIcon size={17} />
                </button>
              ) : null}
            </div>
            <div className="format-line" aria-label="支持格式">
              <span className="format-chip ofd">OFD</span>
              <span className="format-chip caj">CAJ</span>
              <span className="format-chip kdh">KDH</span>
              <span className="format-chip pdf">PDF</span>
              <span className="format-note">.ofd .caj .kdh .nh .teb .pdf</span>
            </div>
          </div>

          <button
            type="button"
            className={`drop-card ${props.dragOver ? "is-dragging" : ""}`}
            onClick={props.onPick}
            disabled={props.busy}
          >
            <span className="drop-illustration" aria-hidden="true">
              <span className="drop-sheet back" />
              <span className="drop-sheet front">
                <span className="drop-line long" />
                <span className="drop-line" />
                <span className="drop-line short" />
              </span>
              <span className="drop-plus">+</span>
            </span>
            <span className="drop-title">把文档拖到这里</span>
            <span className="drop-sub">或点击选择文件</span>
            <span className="drop-hint">
              <ShieldIcon size={14} />
              只在本地处理，不上传
            </span>
          </button>
        </section>

        <section className="start-section" id="recent">
          <div className="section-heading">
            <div>
              <h2>最近打开</h2>
              <p>继续上次的阅读，不用重新寻找文件。</p>
            </div>
            {props.recent.length > 0 ? (
              <button type="button" className="text-button" onClick={props.onClearRecent}>
                <TrashIcon size={15} />
                清空记录
              </button>
            ) : null}
          </div>

          {props.recent.length === 0 ? (
            <div className="recent-empty-card">
              <span className="empty-icon">
                <ClockIcon size={22} />
              </span>
              <div>
                <strong>还没有阅读记录</strong>
                <p>打开第一份文档后，它会出现在这里。</p>
              </div>
              <button type="button" className="text-button" onClick={props.onPick}>
                选择文件
                <ArrowRightIcon size={15} />
              </button>
            </div>
          ) : (
            <div className="recent-grid">
              {props.recent.slice(0, 8).map((file) => (
                <button
                  key={file.path}
                  type="button"
                  className="recent-card"
                  onClick={() => props.onOpenPath(file.path)}
                  title={file.path}
                >
                  <span className={`file-badge ${file.format.toLowerCase()}`}>
                    {file.format === "PDF" ? "PDF" : file.format === "OFD" ? "OFD" : "CAJ"}
                  </span>
                  <span className="recent-main">
                    <span className="recent-name">{file.name}</span>
                    <span className="recent-path">{file.path}</span>
                  </span>
                  <span className="recent-meta">
                    <span>{relativeTime(file.openedAt)}</span>
                    {file.size > 0 ? <span>{formatBytes(file.size)}</span> : null}
                  </span>
                </button>
              ))}
            </div>
          )}
        </section>

        <section className="feature-row" aria-label="功能">
          <Feature icon={<ShieldIcon size={20} />} title="纯本地" text="全部在本机完成，不上传。" />
          <Feature icon={<SearchIcon size={20} />} title="全文搜索" text="整份文档查找，直接跳到结果。" />
          <Feature icon={<PrinterIcon size={20} />} title="打印与导出" text="保留矢量版式，可打印或导出。" />
          <Feature icon={<FileTextIcon size={20} />} title="格式友好" text="四种格式，一个窗口读完。" />
        </section>

        <footer className="start-footer">
          <span>开阅 oread · {props.version}</span>
          <button type="button" className="text-button" onClick={props.onShortcuts}>
            <KeyboardIcon size={15} />
            键盘快捷键
          </button>
          <span className="footer-note">MIT 开源 · Rust + Tauri + PDF.js</span>
        </footer>
      </div>
    </main>
  );
}

function Feature({ icon, title, text }: { icon: ReactNode; title: string; text: string }) {
  return (
    <div className="feature">
      <span className="feature-icon">{icon}</span>
      <div>
        <strong>{title}</strong>
        <p>{text}</p>
      </div>
    </div>
  );
}
