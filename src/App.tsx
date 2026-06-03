import { useCallback, useEffect, useState } from "react";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import { open } from "@tauri-apps/plugin-dialog";
import type { Receipt } from "./api";
import { importImage } from "./api";
import { ReceiptList } from "./components/ReceiptList";
import { ReviewModal } from "./components/ReviewModal";
import { Settings } from "./components/Settings";

type View = "receipts" | "settings";

const ACCEPTED_EXTS = ["png", "jpg", "jpeg", "webp", "heic", "heif", "gif", "pdf"];

function isAccepted(path: string): boolean {
  const ext = path.split(".").pop()?.toLowerCase() ?? "";
  return ACCEPTED_EXTS.includes(ext);
}

export default function App() {
  const [view, setView] = useState<View>("receipts");
  const [dragging, setDragging] = useState(false);
  const [reading, setReading] = useState(false);
  const [review, setReview] = useState<Receipt | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [refreshKey, setRefreshKey] = useState(0);

  const refresh = useCallback(() => setRefreshKey((k) => k + 1), []);

  const ingest = useCallback(async (path: string) => {
    setError(null);
    setReading(true);
    try {
      const receipt = await importImage(path);
      setReview(receipt);
    } catch (e) {
      setError(String(e));
    } finally {
      setReading(false);
    }
  }, []);

  // OS-level drag-drop is intercepted by Tauri and delivered here as paths.
  useEffect(() => {
    const unlisten = getCurrentWebview().onDragDropEvent((event) => {
      const p = event.payload;
      if (p.type === "enter" || p.type === "over") {
        setDragging(true);
      } else if (p.type === "leave") {
        setDragging(false);
      } else if (p.type === "drop") {
        setDragging(false);
        const file = p.paths.find(isAccepted);
        if (file) void ingest(file);
        else setError("Drop an image or PDF (png, jpg, webp, heic, pdf).");
      }
    });
    return () => {
      void unlisten.then((fn) => fn());
    };
  }, [ingest]);

  const pickFile = useCallback(async () => {
    const selected = await open({
      multiple: false,
      directory: false,
      filters: [{ name: "Receipts", extensions: ACCEPTED_EXTS }],
    });
    if (typeof selected === "string") void ingest(selected);
  }, [ingest]);

  const closeReview = useCallback(
    (confirmed: boolean) => {
      setReview(null);
      if (confirmed) refresh();
    },
    [refresh],
  );

  return (
    <div className="min-h-screen flex flex-col">
      <header className="flex items-center justify-between px-6 py-4 border-b border-neutral-800">
        <h1 className="text-lg font-semibold tracking-tight">Receipt Tracker</h1>
        <nav className="flex items-center gap-1">
          <NavButton active={view === "receipts"} onClick={() => setView("receipts")}>
            Receipts
          </NavButton>
          <NavButton active={view === "settings"} onClick={() => setView("settings")}>
            Settings
          </NavButton>
          <button
            onClick={pickFile}
            className="ml-3 rounded-md bg-neutral-100 px-3 py-1.5 text-sm font-medium text-neutral-900 hover:bg-white transition-colors"
          >
            Add receipt
          </button>
        </nav>
      </header>

      <main className="flex-1 overflow-y-auto">
        {view === "receipts" ? (
          <ReceiptList refreshKey={refreshKey} onPickFile={pickFile} />
        ) : (
          <Settings />
        )}
      </main>

      {dragging && (
        <div className="fixed inset-0 z-40 flex items-center justify-center bg-black/70 backdrop-blur-sm pointer-events-none">
          <div className="rounded-2xl border-2 border-dashed border-neutral-500 px-16 py-12 text-center">
            <p className="text-xl font-medium">Drop receipt to add</p>
          </div>
        </div>
      )}

      {reading && (
        <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/80">
          <div className="flex items-center gap-3 text-neutral-200">
            <Spinner />
            <span>Reading receipt…</span>
          </div>
        </div>
      )}

      {error && (
        <div className="fixed bottom-4 left-1/2 z-50 -translate-x-1/2">
          <div className="flex items-center gap-3 rounded-lg border border-red-900 bg-red-950 px-4 py-2 text-sm text-red-200">
            <span>{error}</span>
            <button onClick={() => setError(null)} className="text-red-400 hover:text-red-200">
              ✕
            </button>
          </div>
        </div>
      )}

      {review && <ReviewModal receipt={review} onClose={closeReview} />}
    </div>
  );
}

function NavButton({
  active,
  onClick,
  children,
}: {
  active: boolean;
  onClick: () => void;
  children: React.ReactNode;
}) {
  return (
    <button
      onClick={onClick}
      className={`rounded-md px-3 py-1.5 text-sm transition-colors ${
        active
          ? "bg-neutral-800 text-neutral-100"
          : "text-neutral-400 hover:text-neutral-200"
      }`}
    >
      {children}
    </button>
  );
}

function Spinner() {
  return (
    <span className="h-5 w-5 animate-spin rounded-full border-2 border-neutral-600 border-t-neutral-200" />
  );
}
