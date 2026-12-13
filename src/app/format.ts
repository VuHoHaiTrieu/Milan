export function formatBytes(bytes: number, language?: "vi" | "en"): string {
  if (!Number.isFinite(bytes) || bytes < 0) return "Unavailable";
  if (bytes < 1024) return `${language ? new Intl.NumberFormat(language).format(bytes) : bytes} B`;
  const units = ["KiB", "MiB", "GiB", "TiB"];
  let value = bytes; let unit = -1;
  while (value >= 1024 && unit < units.length - 1) { value /= 1024; unit += 1; }
  const fractionDigits = value >= 10 ? 0 : 1;
  const formatted = language
    ? new Intl.NumberFormat(language, { maximumFractionDigits: fractionDigits }).format(value)
    : value.toFixed(fractionDigits);
  return `${formatted} ${units[unit]}`;
}

export function formatPercent(value: number): string { return `${Math.max(0, Math.min(100, value)).toFixed(1)}%`; }

export function calculateUsagePercent(used: number | null, total: number | null): number | null { return used !== null && total !== null && total > 0 ? (used / total) * 100 : null; }

export function isNearlyFull(usagePercent: number | null): boolean { return usagePercent !== null && usagePercent >= 85; }

export function formatTimestamp(timestampMs: number, language: "vi" | "en" = "vi"): string {
  const date = new Date(timestampMs);
  return Number.isNaN(date.getTime()) ? "Unavailable" : date.toLocaleTimeString(language === "vi" ? "vi-VN" : "en-US");
}
