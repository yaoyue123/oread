import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";
import { revealItemInDir } from "@tauri-apps/plugin-opener";
import type { AppInfo, DocumentInfo, RecentFile } from "../types";

export const isTauri = () => "__TAURI_INTERNALS__" in window;

export async function openDocument(path: string): Promise<DocumentInfo> {
  return invoke<DocumentInfo>("open_document", { path });
}

export async function pdfData(): Promise<string> {
  return invoke<string>("pdf_data");
}

export async function pickDocument(): Promise<DocumentInfo | null> {
  const selected = await open({
    multiple: false,
    directory: false,
    title: "打开文档",
    filters: [
      {
        name: "OFD / CAJ / PDF",
        extensions: ["ofd", "caj", "kdh", "nh", "teb", "pdf"],
      },
      { name: "OFD 文档", extensions: ["ofd"] },
      { name: "CAJ / KDH 文档", extensions: ["caj", "kdh", "nh", "teb"] },
      { name: "PDF 文档", extensions: ["pdf"] },
    ],
  });
  if (typeof selected !== "string" || !selected) return null;
  return openDocument(selected);
}

export async function recentFiles(): Promise<RecentFile[]> {
  return invoke<RecentFile[]>("recent_files");
}

export async function clearRecent(): Promise<void> {
  return invoke("clear_recent");
}

export async function exportPdf(path: string): Promise<string> {
  return invoke<string>("export_pdf", { path });
}

export async function printDocument(): Promise<string> {
  return invoke<string>("print_document");
}

export async function revealPath(path: string): Promise<void> {
  await revealItemInDir(path);
}

export async function startupPath(): Promise<string | null> {
  return invoke<string | null>("startup_path");
}

export async function appInfo(): Promise<AppInfo> {
  return invoke<AppInfo>("app_info");
}

export function supportedExtension(path: string): boolean {
  return /\.(ofd|caj|kdh|nh|teb|pdf)$/i.test(path);
}
