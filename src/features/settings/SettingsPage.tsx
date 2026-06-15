import { useEffect, useState } from "react";
import { PageHeader } from "@/components/PageHeader";
import { useThemeStore } from "@/store/theme-store";
import * as api from "@/lib/api/settings";

export default function SettingsPage() {
  const { theme, toggle } = useThemeStore();
  const [logDays, setLogDays] = useState(30);
  const [saved, setSaved] = useState(false);

  useEffect(() => {
    api.getSetting("log_retention_days").then((s) => {
      if (s?.value && typeof s.value === "object" && "days" in s.value) {
        setLogDays(Number((s.value as Record<string,unknown>).days) || 30);
      }
    }).catch(() => { /* ignore */ });
  }, []);

  const handleSave = async () => {
    await api.setSetting({ key: "log_retention_days", value: { days: logDays } });
    setSaved(true);
    setTimeout(() => setSaved(false), 2000);
  };

  return (
    <div>
      <PageHeader title="Settings" description="Application preferences, theme, default model, and log retention." />

      <div className="space-y-6 max-w-lg">
        <div className="p-4 rounded border border-gray-200 dark:border-gray-700 bg-white dark:bg-gray-800">
          <h3 className="font-semibold mb-2">Theme</h3>
          <button onClick={toggle} className="px-3 py-1 text-sm rounded border border-gray-300 dark:border-gray-600 hover:bg-gray-100 dark:hover:bg-gray-800">
            Current: {theme} &mdash; Switch to {theme === "light" ? "Dark" : "Light"}
          </button>
        </div>

        <div className="p-4 rounded border border-gray-200 dark:border-gray-700 bg-white dark:bg-gray-800">
          <h3 className="font-semibold mb-2">Default Model</h3>
          <p className="text-sm text-gray-500">Set a default model config from the Models page.</p>
        </div>

        <div className="p-4 rounded border border-gray-200 dark:border-gray-700 bg-white dark:bg-gray-800">
          <h3 className="font-semibold mb-2">Log Retention</h3>
          <div className="flex items-center gap-3">
            <input type="number" className="border rounded px-2 py-1 text-sm w-20" value={logDays} onChange={(e) => setLogDays(Number(e.target.value))} />
            <span className="text-sm text-gray-500">days</span>
          </div>
        </div>

        <button onClick={handleSave} className={`px-4 py-2 rounded text-sm text-white ${saved ? "bg-green-600" : "bg-blue-600 hover:bg-blue-700"}`}>
          {saved ? "Saved ✓" : "Save Settings"}
        </button>
      </div>
    </div>
  );
}
