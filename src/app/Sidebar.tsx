import { NavLink } from "react-router-dom";

interface NavGroup {
  label: string;
  items: NavItem[];
}

interface NavItem {
  to: string;
  label: string;
  icon: string;
}

const NAV_GROUPS: NavGroup[] = [
  {
    label: "Overview",
    items: [
      { to: "/", label: "Dashboard", icon: "◧" },
      { to: "/run-logs", label: "Run Logs", icon: "☰" },
    ],
  },
  {
    label: "AI Core",
    items: [
      { to: "/models", label: "Models", icon: "⚙" },
      { to: "/prompts", label: "Prompts", icon: "✎" },
      { to: "/skills", label: "Skills", icon: "⚡" },
      { to: "/agents", label: "Agents", icon: "◉" },
      { to: "/workflows", label: "Workflows", icon: "◫" },
    ],
  },
  {
    label: "Tools",
    items: [
      { to: "/file-tools", label: "File Tools", icon: "📄" },
      { to: "/translator", label: "Translator", icon: "🌐" },
    ],
  },
  {
    label: "System",
    items: [
      { to: "/plugins", label: "Plugins", icon: "🔌" },
      { to: "/settings", label: "Settings", icon: "⚙" },
    ],
  },
];

const navLinkBase =
  "flex items-center gap-2.5 px-3 py-2 rounded-md text-sm font-medium transition-colors";
const navLinkActive = `${navLinkBase} bg-blue-50 text-blue-700 dark:bg-blue-950 dark:text-blue-300`;
const navLinkInactive = `${navLinkBase} text-gray-600 hover:bg-gray-100 dark:text-gray-400 dark:hover:bg-gray-800`;

export function Sidebar() {
  return (
    <aside className="w-56 h-screen border-r border-gray-200 dark:border-gray-700 flex flex-col overflow-y-auto bg-white dark:bg-gray-900 shrink-0">
      <div className="px-4 py-5 border-b border-gray-200 dark:border-gray-700">
        <h1 className="text-lg font-bold tracking-tight text-gray-900 dark:text-white">
          AI Toolbox
        </h1>
        <span className="text-xs text-gray-500 dark:text-gray-400">v0.1.0 MVP</span>
      </div>

      <nav className="flex-1 px-3 py-4 space-y-6">
        {NAV_GROUPS.map((group) => (
          <div key={group.label}>
            <h2 className="mb-1 px-3 text-xs font-semibold uppercase tracking-wider text-gray-400 dark:text-gray-500">
              {group.label}
            </h2>
            <ul className="space-y-0.5">
              {group.items.map((item) => (
                <li key={item.to}>
                  <NavLink
                    to={item.to}
                    end={item.to === "/"}
                    className={({ isActive }) =>
                      isActive ? navLinkActive : navLinkInactive
                    }
                  >
                    <span className="text-lg">{item.icon}</span>
                    <span>{item.label}</span>
                  </NavLink>
                </li>
              ))}
            </ul>
          </div>
        ))}
      </nav>

      <div className="px-4 py-3 border-t border-gray-200 dark:border-gray-700">
        <span className="text-xs text-gray-400 dark:text-gray-500">
          AI Toolbox MVP
        </span>
      </div>
    </aside>
  );
}
