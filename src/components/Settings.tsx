import { useEffect, useState } from "react";
import { getSettings, hasApiKey, setApiKey, setSetting } from "../api";

const CURRENCIES = ["USD", "EUR", "GBP", "CAD", "AUD", "JPY", "CHF", "CNY", "INR"];

export function Settings() {
  const [keyInput, setKeyInput] = useState("");
  const [keyStored, setKeyStored] = useState(false);
  const [currency, setCurrency] = useState("USD");
  const [savedMsg, setSavedMsg] = useState<string | null>(null);

  useEffect(() => {
    void hasApiKey().then(setKeyStored);
    void getSettings().then((s) => setCurrency(s.currency ?? "USD"));
  }, []);

  function flash(msg: string) {
    setSavedMsg(msg);
    setTimeout(() => setSavedMsg(null), 2000);
  }

  async function saveKey() {
    if (!keyInput.trim()) return;
    await setApiKey(keyInput.trim());
    setKeyInput("");
    setKeyStored(true);
    flash("API key saved to keychain");
  }

  async function saveCurrency(value: string) {
    setCurrency(value);
    await setSetting("currency", value);
    flash("Currency updated");
  }

  return (
    <div className="mx-auto max-w-2xl px-6 py-8">
      <h2 className="text-xl font-semibold">Settings</h2>

      <section className="mt-8">
        <h3 className="text-sm uppercase tracking-wide text-neutral-500">
          Gemini API key
        </h3>
        <p className="mt-1 text-sm text-neutral-500">
          Stored in your OS keychain — never written to disk or the database.
          {keyStored && (
            <span className="ml-1 text-emerald-400">A key is configured.</span>
          )}
        </p>
        <div className="mt-3 flex gap-2">
          <input
            type="password"
            value={keyInput}
            onChange={(e) => setKeyInput(e.target.value)}
            placeholder={keyStored ? "Enter a new key to replace" : "Paste your API key"}
            className="flex-1 rounded-md border border-neutral-800 bg-neutral-900 px-3 py-2 text-sm outline-none focus:border-neutral-500"
          />
          <button
            onClick={saveKey}
            className="rounded-md bg-neutral-100 px-4 py-2 text-sm font-medium text-neutral-900 hover:bg-white"
          >
            Save
          </button>
        </div>
      </section>

      <section className="mt-8">
        <h3 className="text-sm uppercase tracking-wide text-neutral-500">Currency</h3>
        <p className="mt-1 text-sm text-neutral-500">
          Applied to new receipts and all totals.
        </p>
        <select
          value={currency}
          onChange={(e) => saveCurrency(e.target.value)}
          className="mt-3 rounded-md border border-neutral-800 bg-neutral-900 px-3 py-2 text-sm outline-none focus:border-neutral-500"
        >
          {CURRENCIES.map((c) => (
            <option key={c} value={c}>
              {c}
            </option>
          ))}
        </select>
      </section>

      {savedMsg && (
        <p className="mt-6 text-sm text-emerald-400">{savedMsg}</p>
      )}
    </div>
  );
}
