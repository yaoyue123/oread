export function formatBytes(bytes: number): string {
  if (!Number.isFinite(bytes) || bytes < 0) return "—";
  if (bytes < 1024) return `${bytes} B`;
  const units = ["KB", "MB", "GB"];
  let value = bytes / 1024;
  let unit = 0;
  while (value >= 1024 && unit < units.length - 1) {
    value /= 1024;
    unit++;
  }
  return `${value.toFixed(value >= 10 ? 1 : 2)} ${units[unit]}`;
}

export function baseName(path: string): string {
  return path.split(/[\\/]/).pop() || path;
}

export function extensionOf(path: string): string {
  const match = /\.([^.\\/]+)$/.exec(path);
  return match ? match[1].toLowerCase() : "";
}

export function relativeTime(unixSeconds: number): string {
  const then = unixSeconds * 1000;
  const delta = Date.now() - then;
  if (!Number.isFinite(delta) || delta < 0) return "刚刚";
  const minute = 60_000;
  const hour = 60 * minute;
  const day = 24 * hour;
  if (delta < minute) return "刚刚";
  if (delta < hour) return `${Math.floor(delta / minute)} 分钟前`;
  if (delta < day) return `${Math.floor(delta / hour)} 小时前`;
  if (delta < 7 * day) return `${Math.floor(delta / day)} 天前`;
  return new Date(then).toLocaleDateString("zh-CN", {
    month: "short",
    day: "numeric",
  });
}

export function clamp(value: number, min: number, max: number): number {
  return Math.min(max, Math.max(min, value));
}

export function percent(scale: number): number {
  return Math.max(10, Math.round(scale * 100));
}

export function pageLabel(page: number, total: number): string {
  if (total <= 0) return "—";
  return `${page} / ${total}`;
}

export function isEditableTarget(target: EventTarget | null): boolean {
  if (!(target instanceof HTMLElement)) return false;
  return (
    target.tagName === "INPUT" ||
    target.tagName === "TEXTAREA" ||
    target.tagName === "SELECT" ||
    target.isContentEditable
  );
}
