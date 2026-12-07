import { useState, type ReactNode } from "react";
import type { PDFDocumentProxy } from "../lib/pdf";
import type { DocumentInfo, OutlineItem, SidebarTab } from "../types";
import { formatBytes } from "../lib/format";
import {
  ChevronDownIcon,
  ChevronRightIcon,
  ExternalLinkIcon,
  FileTextIcon,
  GridIcon,
  InfoIcon,
  ListIcon,
  PrinterIcon,
  SaveIcon,
} from "../lib/icons";
import { Thumbnail } from "./Thumbnail";

interface SidebarProps {
  doc: DocumentInfo;
  pdf: PDFDocumentProxy | null;
  page: number;
  pageCount: number;
  pageSize: { width: number; height: number };
  outline: OutlineItem[];
  tab: SidebarTab;
  onTab: (tab: SidebarTab) => void;
  onPage: (page: number) => void;
  onReveal: () => void;
  onSave: () => void;
  onPrint: () => void;
  metadata: Record<string, unknown>;
}

export function Sidebar(props: SidebarProps) {
  return (
    <aside className="sidebar" aria-label="文档侧栏">
      <div className="sidebar-tabs" role="tablist" aria-label="侧栏视图">
        <TabButton id="thumbs" current={props.tab} onSelect={props.onTab} icon={<GridIcon size={16} />} label="缩略图" />
        <TabButton id="outline" current={props.tab} onSelect={props.onTab} icon={<ListIcon size={16} />} label="大纲" />
        <TabButton id="info" current={props.tab} onSelect={props.onTab} icon={<InfoIcon size={16} />} label="信息" />
      </div>
      <div className="sidebar-body">
        {props.tab === "thumbs" ? (
          props.pdf ? (
            <div className="thumbnails" role="listbox" aria-label="页面缩略图">
              {Array.from({ length: props.pageCount }, (_, index) => (
                <Thumbnail
                  key={index + 1}
                  pdf={props.pdf as PDFDocumentProxy}
                  pageNumber={index + 1}
                  active={props.page === index + 1}
                  onSelect={props.onPage}
                />
              ))}
            </div>
          ) : (
            <SidebarLoading label="正在生成缩略图" />
          )
        ) : null}

        {props.tab === "outline" ? (
          props.outline.length > 0 ? (
            <nav className="outline" aria-label="文档大纲">
              {props.outline.map((item, index) => (
                <OutlineNode key={`${item.title}-${index}`} item={item} onPage={props.onPage} />
              ))}
            </nav>
          ) : (
            <SidebarEmpty
              title="没有书签目录"
              text="这份文档没有内嵌大纲，可以直接使用缩略图或页码导航。"
            />
          )
        ) : null}

        {props.tab === "info" ? (
          <div className="doc-info">
            <div className="info-cover">
              <FileTextIcon size={26} />
              <span>{props.doc.format}</span>
            </div>
            <h3>{props.doc.title || stringMeta(props.metadata, "Title") || props.doc.name}</h3>
            <p className="info-file">{props.doc.name}</p>
            {props.doc.note ? <div className="info-note">{props.doc.note}</div> : null}

            <dl className="info-list">
              <InfoRow label="标题" value={props.doc.title || stringMeta(props.metadata, "Title") || "—"} />
              <InfoRow label="作者" value={props.doc.author || stringMeta(props.metadata, "Author") || "—"} />
              <InfoRow label="页数" value={String(props.pageCount || props.doc.pages || "—")} />
              <InfoRow
                label="页面尺寸"
                value={
                  props.pageSize.width > 0
                    ? `${Math.round((props.pageSize.width * 25.4) / 72)} × ${Math.round(
                        (props.pageSize.height * 25.4) / 72,
                      )} mm`
                    : "—"
                }
              />
              <InfoRow label="格式" value={props.doc.variant || props.doc.format} />
              <InfoRow label="文件大小" value={formatBytes(props.doc.size)} />
              <InfoRow label="位置" value={props.doc.path} mono />
            </dl>

            <div className="info-actions">
              <button type="button" className="button subtle" onClick={props.onReveal}>
                <ExternalLinkIcon size={16} />
                在文件夹中显示
              </button>
              <button type="button" className="button subtle" onClick={props.onSave}>
                <SaveIcon size={16} />
                保存 PDF
              </button>
              <button type="button" className="button subtle" onClick={props.onPrint}>
                <PrinterIcon size={16} />
                打印
              </button>
            </div>
          </div>
        ) : null}
      </div>
    </aside>
  );
}

function TabButton({
  id,
  current,
  onSelect,
  icon,
  label,
}: {
  id: SidebarTab;
  current: SidebarTab;
  onSelect: (tab: SidebarTab) => void;
  icon: ReactNode;
  label: string;
}) {
  return (
    <button
      type="button"
      role="tab"
      aria-selected={current === id}
      className={`sidebar-tab ${current === id ? "is-active" : ""}`}
      onClick={() => onSelect(id)}
      data-tooltip={label}
    >
      {icon}
      <span>{label}</span>
    </button>
  );
}

function OutlineNode({
  item,
  onPage,
  depth = 0,
}: {
  item: OutlineItem;
  onPage: (page: number) => void;
  depth?: number;
}) {
  const [open, setOpen] = useState(item.expanded);
  const hasChildren = item.children.length > 0;
  return (
    <div className="outline-node">
      <div className="outline-row" style={{ paddingLeft: `${10 + depth * 16}px` }}>
        {hasChildren ? (
          <button
            type="button"
            className="outline-toggle"
            onClick={() => setOpen((value) => !value)}
            aria-label={open ? "收起" : "展开"}
          >
            {open ? <ChevronDownIcon size={14} /> : <ChevronRightIcon size={14} />}
          </button>
        ) : (
          <span className="outline-toggle" />
        )}
        <button
          type="button"
          className="outline-link"
          disabled={item.page === null}
          onClick={() => item.page && onPage(item.page)}
          title={item.title}
        >
          {item.title}
        </button>
        {item.page ? <span className="outline-page">{item.page}</span> : null}
      </div>
      {hasChildren && open ? (
        <div className="outline-children">
          {item.children.map((child, index) => (
            <OutlineNode key={`${child.title}-${index}`} item={child} onPage={onPage} depth={depth + 1} />
          ))}
        </div>
      ) : null}
    </div>
  );
}

function InfoRow({ label, value, mono = false }: { label: string; value: string; mono?: boolean }) {
  return (
    <div className="info-row">
      <dt>{label}</dt>
      <dd className={mono ? "mono" : ""} title={value}>
        {value}
      </dd>
    </div>
  );
}

function SidebarLoading({ label }: { label: string }) {
  return (
    <div className="sidebar-loading">
      <span className="spinner small" />
      <span>{label}…</span>
    </div>
  );
}

function SidebarEmpty({ title, text }: { title: string; text: string }) {
  return (
    <div className="sidebar-empty">
      <ListIcon size={24} />
      <strong>{title}</strong>
      <p>{text}</p>
    </div>
  );
}

function stringMeta(metadata: Record<string, unknown>, key: string): string {
  const value = metadata[key];
  return typeof value === "string" ? value : "";
}
