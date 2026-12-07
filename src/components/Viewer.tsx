import {
  forwardRef,
  useEffect,
  useImperativeHandle,
  useRef,
  useState,
  type RefObject,
} from "react";
import { TextLayer } from "pdfjs-dist";
import type { PageSize, ViewportSize } from "../types";
import type { PDFDocumentProxy, PDFPageProxy } from "../lib/pdf";

export interface ViewerHandle {
  scrollToPage: (page: number, smooth?: boolean) => void;
}

interface ViewerProps {
  pdf: PDFDocumentProxy;
  pageCount: number;
  scale: number;
  rotation: number;
  currentPage: number;
  pageSize: PageSize;
  searchQuery: string;
  activeSearchPage: number | null;
  onCurrentPage: (page: number) => void;
  onViewport: (size: ViewportSize) => void;
}

export const Viewer = forwardRef<ViewerHandle, ViewerProps>(function Viewer(props, ref) {
  const scrollRef = useRef<HTMLDivElement>(null);
  const pageRefs = useRef(new Map<number, HTMLDivElement>());
  const scrollFrame = useRef(0);

  useImperativeHandle(
    ref,
    () => ({
      scrollToPage(page, smooth = false) {
        const node = pageRefs.current.get(page);
        const scroller = scrollRef.current;
        if (!node || !scroller) return;
        scroller.scrollTo({
          top: Math.max(0, node.offsetTop - 16),
          behavior: smooth ? "smooth" : "auto",
        });
      },
    }),
    [],
  );

  useEffect(() => {
    const node = scrollRef.current;
    if (!node) return;
    const observer = new ResizeObserver((entries) => {
      const entry = entries[0];
      if (entry) {
        props.onViewport({
          width: entry.contentRect.width,
          height: entry.contentRect.height,
        });
      }
    });
    observer.observe(node);
    return () => observer.disconnect();
  }, [props.onViewport]);

  useEffect(() => {
    const node = scrollRef.current;
    if (!node) return;
    const report = () => {
      scrollFrame.current = 0;
      const target = node.scrollTop + node.clientHeight * 0.32;
      let bestPage = 1;
      let bestDistance = Number.POSITIVE_INFINITY;
      for (const [page, element] of pageRefs.current) {
        const top = element.offsetTop;
        const bottom = top + element.offsetHeight;
        if (target >= top - 8 && target <= bottom + 8) {
          bestPage = page;
          bestDistance = 0;
          break;
        }
        const distance = Math.min(Math.abs(top - target), Math.abs(bottom - target));
        if (distance < bestDistance) {
          bestDistance = distance;
          bestPage = page;
        }
      }
      if (bestPage !== props.currentPage) props.onCurrentPage(bestPage);
    };
    const onScroll = () => {
      if (scrollFrame.current) return;
      scrollFrame.current = requestAnimationFrame(report);
    };
    node.addEventListener("scroll", onScroll, { passive: true });
    return () => {
      node.removeEventListener("scroll", onScroll);
      if (scrollFrame.current) cancelAnimationFrame(scrollFrame.current);
    };
  }, [props.currentPage, props.onCurrentPage]);

  const registerPage = (page: number, node: HTMLDivElement | null) => {
    if (node) pageRefs.current.set(page, node);
    else pageRefs.current.delete(page);
  };

  return (
    <div className="viewer-scroll" ref={scrollRef} tabIndex={0} aria-label="文档页面">
      <div className="pages">
        {Array.from({ length: props.pageCount }, (_, index) => {
          const pageNumber = index + 1;
          return (
            <PageSlot
              key={pageNumber}
              pdf={props.pdf}
              pageNumber={pageNumber}
              scale={props.scale}
              rotation={props.rotation}
              baseSize={props.pageSize}
              root={scrollRef}
              registerPage={registerPage}
              highlightQuery={props.searchQuery}
              active={props.activeSearchPage === pageNumber}
            />
          );
        })}
      </div>
    </div>
  );
});

interface PageSlotProps {
  pdf: PDFDocumentProxy;
  pageNumber: number;
  scale: number;
  rotation: number;
  baseSize: PageSize;
  root: RefObject<HTMLDivElement | null>;
  registerPage: (page: number, node: HTMLDivElement | null) => void;
  highlightQuery: string;
  active: boolean;
}

function PageSlot({
  pdf,
  pageNumber,
  scale,
  rotation,
  baseSize,
  root,
  registerPage,
  highlightQuery,
  active,
}: PageSlotProps) {
  const wrapperRef = useRef<HTMLDivElement>(null);
  const canvasRef = useRef<HTMLCanvasElement>(null);
  const pageRef = useRef<HTMLDivElement>(null);
  const [visible, setVisible] = useState(pageNumber === 1);
  const [dimensions, setDimensions] = useState(() => {
    const rotated = rotation % 180 !== 0;
    return {
      width: (rotated ? baseSize.height : baseSize.width) * scale,
      height: (rotated ? baseSize.width : baseSize.height) * scale,
    };
  });
  const [textReady, setTextReady] = useState(false);

  useEffect(() => {
    const node = wrapperRef.current;
    if (!node) return;
    const observer = new IntersectionObserver(
      (entries) => {
        setVisible(entries.some((entry) => entry.isIntersecting));
      },
      { root: root.current, rootMargin: "900px 0px" },
    );
    observer.observe(node);
    return () => observer.disconnect();
  }, [root.current]);

  useEffect(() => {
    const rotated = rotation % 180 !== 0;
    setDimensions({
      width: (rotated ? baseSize.height : baseSize.width) * scale,
      height: (rotated ? baseSize.width : baseSize.height) * scale,
    });
  }, [baseSize.height, baseSize.width, rotation, scale]);

  useEffect(() => {
    if (!visible) return;
    let cancelled = false;
    let renderTask: ReturnType<PDFPageProxy["render"]> | null = null;
    let textLayer: TextLayer | null = null;
    setTextReady(false);

    (async () => {
      try {
        const page = await pdf.getPage(pageNumber);
        if (cancelled) return;
        const viewport = page.getViewport({ scale, rotation });
        setDimensions({ width: viewport.width, height: viewport.height });
        const canvas = canvasRef.current;
        const textContainer = pageRef.current;
        if (!canvas || !textContainer) return;
        const outputScale = Math.min(window.devicePixelRatio || 1, 2);
        canvas.width = Math.max(1, Math.floor(viewport.width * outputScale));
        canvas.height = Math.max(1, Math.floor(viewport.height * outputScale));
        canvas.style.width = `${viewport.width}px`;
        canvas.style.height = `${viewport.height}px`;
        const context = canvas.getContext("2d", { alpha: false });
        if (!context) return;
        renderTask = page.render({
          canvas,
          canvasContext: context,
          viewport,
          transform: outputScale === 1 ? undefined : [outputScale, 0, 0, outputScale, 0, 0],
        });
        await renderTask.promise;
        if (cancelled) return;

        textContainer.innerHTML = "";
        textContainer.style.setProperty("--total-scale-factor", String(scale));
        textContainer.style.width = `${viewport.width}px`;
        textContainer.style.height = `${viewport.height}px`;
        textLayer = new TextLayer({
          textContentSource: page.streamTextContent(),
          container: textContainer,
          viewport,
        });
        await textLayer.render();
        if (!cancelled) setTextReady(true);
      } catch {
        // The page-level error is surfaced by PDF.js in the app shell.
      }
    })();

    return () => {
      cancelled = true;
      renderTask?.cancel();
      textLayer?.cancel();
    };
  }, [pdf, pageNumber, rotation, scale, visible]);

  useEffect(() => {
    const container = pageRef.current;
    if (!container || !textReady) return;
    const query = highlightQuery.trim();
    const lower = query.toLocaleLowerCase();
    container.querySelectorAll("span").forEach((span) => {
      const original = span.dataset.originalHtml ?? span.innerHTML;
      span.dataset.originalHtml = original;
      span.innerHTML = original;
      if (!lower) return;
      if (span.children.length > 0) return;
      const text = span.textContent ?? "";
      if (!text.toLocaleLowerCase().includes(lower)) return;
      const pattern = new RegExp(escapeRegExp(query), "gi");
      span.innerHTML = escapeHtml(text).replace(
        pattern,
        (match) => `<mark class="search-hit">${match}</mark>`,
      );
      if (active) {
        span.querySelectorAll("mark.search-hit").forEach((mark) => {
          mark.classList.add("search-hit-active");
        });
      }
    });
  }, [active, highlightQuery, textReady]);

  const style = {
    width: `${Math.max(1, dimensions.width)}px`,
    height: `${Math.max(1, dimensions.height)}px`,
  };

  return (
    <div
      className="page-slot"
      ref={(node) => {
        wrapperRef.current = node;
        registerPage(pageNumber, node);
      }}
      data-page={pageNumber}
    >
      <div className={`page-paper ${visible ? "is-rendered" : ""}`} style={style}>
        {visible ? (
          <>
            <canvas ref={canvasRef} className="page-canvas" />
            <div ref={pageRef} className="textLayer" />
          </>
        ) : (
          <PageSkeleton pageNumber={pageNumber} />
        )}
        {!textReady && !visible ? null : null}
      </div>
      <span className="page-badge">{pageNumber}</span>
    </div>
  );
}

function escapeHtml(value: string): string {
  return value.replace(/[&<>"']/g, (character) => {
    switch (character) {
      case "&":
        return "&amp;";
      case "<":
        return "&lt;";
      case ">":
        return "&gt;";
      case '"':
        return "&quot;";
      default:
        return "&#39;";
    }
  });
}

function escapeRegExp(value: string): string {
  return value.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
}

function PageSkeleton({ pageNumber }: { pageNumber: number }) {
  return (
    <div className="page-skeleton" aria-label={`第 ${pageNumber} 页正在加载`}>
      <span className="skeleton-line title" />
      <span className="skeleton-line" />
      <span className="skeleton-line" />
      <span className="skeleton-line short" />
      <span className="skeleton-block" />
    </div>
  );
}
