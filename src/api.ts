import { invoke } from "@tauri-apps/api/core";

export interface Receipt {
  id: string;
  merchant: string | null;
  totalCents: number;
  currency: string;
  purchasedAt: string | null;
  category: string | null;
  imagePath: string;
  rawOcr: string | null;
  status: "pending" | "confirmed";
  createdAt: string;
  updatedAt: string;
}

export interface ReceiptUpdate {
  merchant?: string | null;
  totalCents?: number;
  purchasedAt?: string | null;
  category?: string | null;
}

export interface ReceiptFilter {
  category?: string;
  status?: string;
}

export interface CategoryTotal {
  category: string;
  totalCents: number;
}

export interface MonthSummary {
  month: string;
  totalCents: number;
  byCategory: CategoryTotal[];
}

export const importImage = (path: string) =>
  invoke<Receipt>("import_image", { path });

export const getReceipts = (filter?: ReceiptFilter) =>
  invoke<Receipt[]>("get_receipts", { filter: filter ?? null });

export const updateReceipt = (id: string, fields: ReceiptUpdate) =>
  invoke<Receipt>("update_receipt", { id, fields });

export const confirmReceipt = (id: string) =>
  invoke<Receipt>("confirm_receipt", { id });

export const deleteReceipt = (id: string) =>
  invoke<void>("delete_receipt", { id });

export const getMonthSummary = (month: string) =>
  invoke<MonthSummary>("get_month_summary", { month });

export const listCategories = () => invoke<string[]>("list_categories");

export const getSettings = () =>
  invoke<Record<string, string>>("get_settings");

export const setSetting = (key: string, value: string) =>
  invoke<void>("set_setting", { key, value });

export const setApiKey = (key: string) => invoke<void>("set_api_key", { key });

export const hasApiKey = () => invoke<boolean>("has_api_key");
