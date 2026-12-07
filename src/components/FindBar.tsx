import { useEffect, useRef } from "react";
import type { SearchHit } from "../types";
import { ChevronDownIcon, ChevronUpIcon, CloseIcon, SearchIcon } from "../lib/icons";

interface FindBarProps {
  query: string;
  hits: SearchHit[];
  index: number;
  busy: boolean;
  onQuery: (query: string) => void;
  onNext: () => void;
  onPrev: () => void;
  onClose: () => void;
  onSelect: (index: number) => void;
}

export function FindBar(props: FindBarProps) {
  const inputRef = useRef<HTMLInputElement>(null);

  useEffect(() => {
    inputRef.current?.focus();
    inputRef.current?.select();
  }, []);

  const countLabel = props.busy
    ? props.hits.length > 0
      ? `已找到 ${props.hits.length} 页，继续搜索…`
      : "正在搜索…"
    : props.query.trim()
      ? props.hits.length > 0
        ? `${props.index + 1} / ${props.hits.length} 页`
        : "没有找到"
      : "";

  return (
    <div className="findbar" role="search" aria-label="在文档中查找">
      <div className="findbar-main">
        <SearchIcon size={17} className="findbar-icon" />
        <input
          ref={inputRef}
          value={props.query}
          onChange={(event) => props.onQuery(event.target.value)}
          onKeyDown={(event) => {
            if (event.key === "Enter") {
              event.preventDefault();
              if (event.shiftKey) props.onPrev();
              else props.onNext();
            }
            if (event.key === "Escape") props.onClose();
          }}
          placeholder="查找文字"
          aria-label="查找文字"
          spellCheck={false}
        />
        <span className={`findbar-count ${props.busy ? "is-busy" : ""}`} aria-live="polite">
          {countLabel}
        </span>
        <button
          type="button"
          className="icon-button compact"
          onClick={props.onPrev}
          disabled={props.hits.length === 0}
          aria-label="上一个结果"
          data-tooltip="上一个结果 · Shift+Enter"
        >
          <ChevronUpIcon size={16} />
        </button>
        <button
          type="button"
          className="icon-button compact"
          onClick={props.onNext}
          disabled={props.hits.length === 0}
          aria-label="下一个结果"
          data-tooltip="下一个结果 · Enter"
        >
          <ChevronDownIcon size={16} />
        </button>
        <button type="button" className="icon-button compact" onClick={props.onClose} aria-label="关闭查找" data-tooltip="关闭 · Esc">
          <CloseIcon size={16} />
        </button>
      </div>

      {props.hits.length > 0 ? (
        <div className="find-results" role="listbox" aria-label="查找结果">
          {props.hits.slice(0, 60).map((hit, index) => (
            <button
              key={`${hit.page}-${index}`}
              type="button"
              role="option"
              aria-selected={index === props.index}
              className={`find-result ${index === props.index ? "is-active" : ""}`}
              onClick={() => props.onSelect(index)}
            >
              <span className="find-page">第 {hit.page} 页</span>
              <span className="find-excerpt">{hit.excerpt}</span>
            </button>
          ))}
        </div>
      ) : null}
    </div>
  );
}
