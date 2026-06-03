import { convertFileSrc } from "@tauri-apps/api/core";

export function formatMoney(cents: number, currency: string): string {
  try {
    return new Intl.NumberFormat(undefined, {
      style: "currency",
      currency,
    }).format(cents / 100);
  } catch {
    return `${(cents / 100).toFixed(2)} ${currency}`;
  }
}

export function imageSrc(path: string): string {
  return convertFileSrc(path);
}

export function isPdf(path: string): boolean {
  return path.split(".").pop()?.toLowerCase() === "pdf";
}

export function currentMonth(): string {
  const now = new Date();
  const m = String(now.getMonth() + 1).padStart(2, "0");
  return `${now.getFullYear()}-${m}`;
}
