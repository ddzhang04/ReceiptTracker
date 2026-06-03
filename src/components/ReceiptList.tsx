import { useCallback, useEffect, useMemo, useState } from "react";
import type { MonthSummary, Receipt } from "../api";
import {
  deleteReceipt,
  getMonthSummary,
  getReceipts,
  listCategories,
} from "../api";
import { currentMonth, formatMoney, imageSrc, isPdf } from "../format";

interface Props {
  refreshKey: number;
  onPickFile: () => void;
}

export function ReceiptList({ refreshKey, onPickFile }: Props) {
  const [receipts, setReceipts] = useState<Receipt[]>([]);
  const [categories, setCategories] = useState<string[]>([]);
  const [summary, setSummary] = useState<MonthSummary | null>(null);
  const [filter, setFilter] = useState("");
  const month = useMemo(() => currentMonth(), []);

  const load = useCallback(async () => {
    const [list, sum] = await Promise.all([
      getReceipts({ status: "confirmed", category: filter || undefined }),
      getMonthSummary(month),
    ]);
    setReceipts(list);
    setSummary(sum);
  }, [filter, month]);

  useEffect(() => {
    void listCategories().then(setCategories);
  }, []);

  useEffect(() => {
    void load();
  }, [load, refreshKey]);

  const currency = summary && receipts[0]?.currency ? receipts[0].currency : "USD";

  async function remove(id: string) {
    await deleteReceipt(id);
    void load();
  }

  return (
    <div className="mx-auto max-w-5xl px-6 py-6">
      <MonthHeader summary={summary} currency={currency} />

      <div className="mb-4 mt-8 flex items-center justify-between">
        <h2 className="text-sm uppercase tracking-wide text-neutral-500">
          All receipts
        </h2>
        <select
          value={filter}
          onChange={(e) => setFilter(e.target.value)}
          className="rounded-md border border-neutral-800 bg-neutral-900 px-3 py-1.5 text-sm text-neutral-200 outline-none focus:border-neutral-500"
        >
          <option value="">All categories</option>
          {categories.map((c) => (
            <option key={c} value={c}>
              {c}
            </option>
          ))}
        </select>
      </div>

      {receipts.length === 0 ? (
        <EmptyState onPickFile={onPickFile} />
      ) : (
        <div className="grid grid-cols-2 gap-4 sm:grid-cols-3 lg:grid-cols-4">
          {receipts.map((r) => (
            <ReceiptCard key={r.id} receipt={r} onDelete={() => remove(r.id)} />
          ))}
        </div>
      )}
    </div>
  );
}

function MonthHeader({
  summary,
  currency,
}: {
  summary: MonthSummary | null;
  currency: string;
}) {
  const total = summary?.totalCents ?? 0;
  return (
    <div className="rounded-2xl border border-neutral-800 bg-neutral-900/40 p-6">
      <p className="text-sm text-neutral-500">Spent this month</p>
      <p className="mt-1 text-4xl font-semibold tracking-tight">
        {formatMoney(total, currency)}
      </p>
      {summary && summary.byCategory.length > 0 && (
        <div className="mt-5 flex flex-wrap gap-x-8 gap-y-2">
          {summary.byCategory.map((c) => (
            <div key={c.category} className="flex items-baseline gap-2 text-sm">
              <span className="text-neutral-400">{c.category}</span>
              <span className="font-medium text-neutral-100">
                {formatMoney(c.totalCents, currency)}
              </span>
            </div>
          ))}
        </div>
      )}
    </div>
  );
}

function ReceiptCard({
  receipt,
  onDelete,
}: {
  receipt: Receipt;
  onDelete: () => void;
}) {
  return (
    <div className="group relative overflow-hidden rounded-xl border border-neutral-800 bg-neutral-900/40">
      <div className="aspect-[3/4] overflow-hidden bg-black">
        {isPdf(receipt.imagePath) ? (
          <div className="flex h-full w-full flex-col items-center justify-center gap-2 bg-neutral-900 text-neutral-500">
            <span className="rounded-md border border-neutral-700 px-3 py-1 text-xs font-semibold tracking-wider">
              PDF
            </span>
          </div>
        ) : (
          <img
            src={imageSrc(receipt.imagePath)}
            alt={receipt.merchant ?? "Receipt"}
            className="h-full w-full object-cover"
          />
        )}
      </div>
      <button
        onClick={onDelete}
        title="Delete"
        className="absolute right-2 top-2 hidden rounded-md bg-black/70 px-2 py-1 text-xs text-neutral-300 hover:text-red-400 group-hover:block"
      >
        Delete
      </button>
      <div className="p-3">
        <div className="flex items-baseline justify-between gap-2">
          <p className="truncate text-sm font-medium">
            {receipt.merchant ?? "Unknown"}
          </p>
          <p className="shrink-0 text-sm font-semibold">
            {formatMoney(receipt.totalCents, receipt.currency)}
          </p>
        </div>
        <div className="mt-1 flex items-center justify-between text-xs text-neutral-500">
          <span>{receipt.purchasedAt ?? "—"}</span>
          {receipt.category && (
            <span className="rounded-full bg-neutral-800 px-2 py-0.5 text-neutral-300">
              {receipt.category}
            </span>
          )}
        </div>
      </div>
    </div>
  );
}

function EmptyState({ onPickFile }: { onPickFile: () => void }) {
  return (
    <div className="flex flex-col items-center justify-center rounded-2xl border border-dashed border-neutral-800 py-20 text-center">
      <p className="text-neutral-400">No receipts yet.</p>
      <p className="mt-1 text-sm text-neutral-600">
        Drag a receipt photo onto the window, or
      </p>
      <button
        onClick={onPickFile}
        className="mt-4 rounded-md bg-neutral-100 px-4 py-2 text-sm font-medium text-neutral-900 hover:bg-white"
      >
        Choose a file
      </button>
    </div>
  );
}
