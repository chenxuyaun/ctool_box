import { useThemeStore } from "@/store/theme-store";

export function Navbar() {
  const { theme, toggle } = useThemeStore();

  return (
    <header className="h-12 border-b border-gray-200 dark:border-gray-700 flex items-center justify-between px-4 bg-white dark:bg-gray-900 shrink-0">
      <div className="flex items-center gap-2 text-sm text-gray-500 dark:text-gray-400">
        <span>AI Toolbox</span>
      </div>

      <div className="flex items-center gap-2">
        <button
          onClick={toggle}
          className="px-2.5 py-1 rounded text-xs font-medium border border-gray-300 dark:border-gray-600 hover:bg-gray-100 dark:hover:bg-gray-800 transition-colors"
        >
          {theme === "light" ? "🌙 Dark" : "☀️ Light"}
        </button>
      </div>
    </header>
  );
}
