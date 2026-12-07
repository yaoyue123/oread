export type DocumentFormat = "OFD" | "CAJ" | "PDF";

export interface DocumentInfo {
  name: string;
  path: string;
  format: DocumentFormat;
  variant: string;
  pages: number;
  title: string;
  author: string;
  size: number;
  note: string;
}

export interface RecentFile {
  path: string;
  name: string;
  format: DocumentFormat;
  size: number;
  openedAt: number;
}

export interface AppInfo {
  name: string;
  version: string;
}

export interface SearchHit {
  page: number;
  excerpt: string;
  count: number;
}

export type ThemeMode = "system" | "light" | "dark";
export type ThemeResolved = "light" | "dark";
export type SidebarTab = "thumbs" | "outline" | "info";
export type ZoomMode = "custom" | "fit-width" | "fit-page";
export type ToastKind = "success" | "error" | "info";

export interface Toast {
  id: number;
  kind: ToastKind;
  title: string;
  detail?: string;
}

export interface OutlineItem {
  title: string;
  page: number | null;
  children: OutlineItem[];
  expanded: boolean;
}

export interface PageSize {
  width: number;
  height: number;
}

export interface ViewportSize {
  width: number;
  height: number;
}
