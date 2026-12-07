import * as pdfjsLib from "pdfjs-dist";
import workerSrc from "pdfjs-dist/build/pdf.worker.min.mjs?url";
import type { PDFDocumentProxy, PDFPageProxy } from "pdfjs-dist";
import type { OutlineItem, SearchHit } from "../types";

pdfjsLib.GlobalWorkerOptions.workerSrc = workerSrc;

const BASE_OPTIONS = {
  cMapUrl: "/pdfjs/cmaps/",
  cMapPacked: true,
  standardFontDataUrl: "/pdfjs/standard_fonts/",
  wasmUrl: "/pdfjs/wasm/",
  isEvalSupported: false,
} as const;

export { pdfjsLib };
export type { PDFDocumentProxy, PDFPageProxy };

export function loadPdf(data: Uint8Array): pdfjsLib.PDFDocumentLoadingTask {
  return pdfjsLib.getDocument({ data, ...BASE_OPTIONS });
}

export function textOfItems(items: Array<{ str?: string } | { type: string }>): string {
  return items
    .map((item) => ("str" in item ? item.str ?? "" : ""))
    .join("")
    .replace(/\s+/g, " ")
    .trim();
}

export async function searchDocument(
  doc: PDFDocumentProxy,
  rawQuery: string,
  signal: AbortSignal,
  onUpdate: (hits: SearchHit[], done: boolean) => void,
): Promise<SearchHit[]> {
  const query = rawQuery.trim().toLocaleLowerCase();
  if (!query) {
    onUpdate([], true);
    return [];
  }

  const hits: SearchHit[] = [];
  const total = doc.numPages;
  let nextPage = 1;
  let completed = 0;
  const workerCount = Math.min(4, total);

  const scan = async () => {
    while (!signal.aborted) {
      const pageNumber = nextPage++;
      if (pageNumber > total || hits.length >= 500) return;
      let found = 0;
      let excerpt = "";
      try {
        const page = await doc.getPage(pageNumber);
        const content = await page.getTextContent();
        const text = textOfItems(content.items);
        const haystack = text.toLocaleLowerCase();
        let from = 0;
        while (from < haystack.length) {
          const index = haystack.indexOf(query, from);
          if (index < 0) break;
          found++;
          if (!excerpt) {
            const start = Math.max(0, index - 36);
            const end = Math.min(text.length, index + query.length + 56);
            excerpt = `${start > 0 ? "…" : ""}${text.slice(start, end)}${end < text.length ? "…" : ""}`;
          }
          from = index + query.length;
        }
        if (found > 0) {
          hits.push({ page: pageNumber, excerpt, count: found });
          hits.sort((a, b) => a.page - b.page);
        }
      } catch {
        // A damaged page should not abort the search for the rest of the document.
      } finally {
        completed++;
        if (!signal.aborted) onUpdate([...hits], completed >= total);
      }
    }
  };

  await Promise.all(Array.from({ length: workerCount }, scan));
  if (!signal.aborted) onUpdate([...hits], true);
  return hits;
}

async function resolveDestination(
  doc: PDFDocumentProxy,
  destination: string | unknown[] | null,
): Promise<number | null> {
  if (!destination) return null;
  let dest = destination;
  if (typeof dest === "string") {
    dest = (await doc.getDestination(dest)) ?? [];
  }
  if (!Array.isArray(dest) || dest.length === 0) return null;
  const first = dest[0];
  if (typeof first === "number") return first + 1;
  if (first && typeof first === "object") {
    try {
      return (await doc.getPageIndex(first as never)) + 1;
    } catch {
      return null;
    }
  }
  return null;
}

export async function loadOutline(doc: PDFDocumentProxy): Promise<OutlineItem[]> {
  const raw = await doc.getOutline().catch(() => null);
  if (!raw) return [];

  const walk = async (items: typeof raw): Promise<OutlineItem[]> => {
    const result: OutlineItem[] = [];
    for (const item of items) {
      const page = await resolveDestination(doc, item.dest ?? null);
      const children = item.items?.length ? await walk(item.items) : [];
      result.push({
        title: item.title || "未命名章节",
        page,
        children,
        expanded: true,
      });
    }
    return result;
  };

  return walk(raw);
}
