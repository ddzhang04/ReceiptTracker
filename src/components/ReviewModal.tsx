import { useEffect, useState } from "react";
import type { Receipt } from "../api";
import {
  confirmReceipt,
  deleteReceipt,
  listCategories,
  updateReceipt,
} from "../api";
import { imageSrc, isPdf } from "../format";

interface Props {
  receipt: Receipt;
  onClose: (confirmed: boolean) => void;
}

export function ReviewModal({ receipt, onClose }: Props) {
  const [categories, setCategories] = useState<string[]>([]);
  const [merchant, setMerchant] = useState(receipt.merchant ?? "");
  const [total, setTotal] = useState(
    receipt.totalCents ? (receipt.totalCents / 100).toFixed(2) : "",
  );
  const [date, setDate] = useState(receipt.purchasedAt ?? "");
  const [category, setCategory] = useState(receipt.category ?? "");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    void listCategories().then(setCategories);
  }, []);

  const noOcr =
    !receipt.merchant && !receipt.totalCents && !receipt.purchasedAt && !receipt.category;

  async function save() {
    setBusy(true);
    setError(null);
    try {
      const cents = Math.round(parseFloat(total || "0") * 100);
      await updateReceipt(receipt.id, {
        merchant: merchant.trim() || null,
        totalCents: Number.isFinite(cents) ? cents : 0,
        purchasedAt: date.trim() || null,
        category: category || null,
      });
      await confirmReceipt(receipt.id);
      onClose(true);
    } catch (e) {
      setError(String(e));
      setBusy(false);
    }
  }

  async function discard() {
    setBusy(true);
    try {
      await deleteReceipt(receipt.id);
    } finally {
      onClose(false);
    }
  }

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/80 p-6">
      <div className="flex max-h-full w-full max-w-4xl overflow-hidden rounded-2xl border border-neutral-800 bg-neutral-950">
        <div className="hidden w-1/2 items-center justify-center bg-black p-4 sm:flex">
          {isPdf(receipt.imagePath) ? (
            <embed
              src={imageSrc(receipt.imagePath)}
              type="application/pdf"
              className="h-[70vh] w-full rounded-lg"
            />
          ) : (
            <img
              src={imageSrc(receipt.imagePath)}
              alt="Receipt"
              className="max-h-[70vh] w-auto rounded-lg object-contain"
            />
          )}
        </div>

        <div className="flex w-full flex-col gap-4 p-6 sm:w-1/2">
          <div>
            <h2 className="text-lg font-semibold">Review receipt</h2>
            <p className="mt-1 text-sm text-neutral-500">
              {noOcr
                ? "Couldn't auto-read this one — enter the details manually."
                : "Check the extracted details and fix anything wrong."}
            </p>
          </div>

          <Field label="Merchant">
            <input
              value={merchant}
              onChange={(e) => setMerchant(e.target.value)}
              placeholder="Merchant name"
              className={inputClass}
            />
          </Field>

          <div className="flex gap-3">
            <Field label={`Total (${receipt.currency})`} className="flex-1">
              <input
                value={total}
                onChange={(e) => setTotal(e.target.value)}
                inputMode="decimal"
                placeholder="0.00"
                className={inputClass}
              />
            </Field>
            <Field label="Date" className="flex-1">
              <input
                type="date"
                value={date}
                onChange={(e) => setDate(e.target.value)}
                className={inputClass}
              />
            </Field>
          </div>

          <Field label="Category">
            <select
              value={category}
              onChange={(e) => setCategory(e.target.value)}
              className={inputClass}
            >
              <option value="">Uncategorized</option>
              {categories.map((c) => (
                <option key={c} value={c}>
                  {c}
                </option>
              ))}
            </select>
          </Field>

          {error && <p className="text-sm text-red-400">{error}</p>}

          <div className="mt-auto flex justify-between gap-3 pt-2">
            <button
              onClick={discard}
              disabled={busy}
              className="rounded-md px-4 py-2 text-sm text-neutral-400 hover:text-red-400 disabled:opacity-50"
            >
              Discard
            </button>
            <button
              onClick={save}
              disabled={busy}
              className="rounded-md bg-neutral-100 px-5 py-2 text-sm font-medium text-neutral-900 hover:bg-white disabled:opacity-50"
            >
              {busy ? "Saving…" : "Confirm"}
            </button>
          </div>
        </div>
      </div>
    </div>
  );
}

const inputClass =
  "w-full rounded-md border border-neutral-800 bg-neutral-900 px-3 py-2 text-sm text-neutral-100 outline-none focus:border-neutral-500";

function Field({
  label,
  className = "",
  children,
}: {
  label: string;
  className?: string;
  children: React.ReactNode;
}) {
  return (
    <label className={`flex flex-col gap-1.5 ${className}`}>
      <span className="text-xs uppercase tracking-wide text-neutral-500">{label}</span>
      {children}
    </label>
  );
}
