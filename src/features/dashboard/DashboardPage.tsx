import { useEffect, useState } from "react";
import { Link } from "react-router-dom";
import { listRunLogs } from "@/lib/api/workflows";
import type { WorkflowRun } from "@/types/domain";

const FEATURES = [
  { to: "/models", label: "Models", icon: "⚙", desc: "Configure AI model providers and API keys" },
  { to: "/prompts", label: "Prompts", icon: "✎", desc: "Manage prompt templates with variables" },
  { to: "/skills", label: "Skills", icon: "⚡", desc: "Create and test reusable skill pipelines" },
  { to: "/agents", label: "Agents", icon: "◉", desc: "Configure AI agents with tools and permissions" },
  { to: "/workflows", label: "Workflows", icon: "◫", desc: "Orchestrate multi-step AI workflows" },
  { to: "/file-tools", label: "File Tools", icon: "📄", desc: "Process PDF, Word, Excel, images and more" },
  { to: "/translator", label: "Translator", icon: "🌐", desc: "Translate text and files with glossary support" },
  { to: "/plugins", label: "Plugins", icon: "🔌", desc: "Manage built-in and third-party plugins" },
  { to: "/settings", label: "Settings", icon: "⚙", desc: "Application preferences and security" },
  { to: "/run-logs", label: "Run Logs", icon: "☰", desc: "View workflow, skill, and agent execution history" },
];

export default function DashboardPage() {
  const [recentRuns, setRecentRuns] = useState<WorkflowRun[]>([]);

  useEffect(() => {
    listRunLogs(undefined, undefined).then((runs) => setRecentRuns(runs.slice(0, 5))).catch(() => { /* ignore */ });
  }, []);

  return (
    <div>
      <h1 className="text-2xl font-bold text-gray-900 dark:text-white mb-2">Dashboard</h1>
      <p className="text-sm text-gray-500 dark:text-gray-400 mb-6">Welcome to AI Toolbox. Select a module to get started.</p>

      <div className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 xl:grid-cols-4 gap-4">
        {FEATURES.map((f) => (
          <Link key={f.to} to={f.to} className="block p-5 rounded-lg border border-gray-200 dark:border-gray-700 bg-white dark:bg-gray-800 hover:shadow-md hover:border-blue-300 dark:hover:border-blue-600 transition-all">
            <span className="text-2xl">{f.icon}</span>
            <h2 className="mt-2 font-semibold text-gray-900 dark:text-white">{f.label}</h2>
            <p className="mt-1 text-sm text-gray-500 dark:text-gray-400">{f.desc}</p>
          </Link>
        ))}
      </div>

      <div className="mt-8">
        <h2 className="text-lg font-semibold text-gray-900 dark:text-white mb-3">Recent Runs</h2>
        {recentRuns.length === 0 ? (
          <div className="rounded-lg border border-dashed border-gray-300 dark:border-gray-600 p-8 text-center text-sm text-gray-400">No runs yet.</div>
        ) : (
          <div className="space-y-2">
            {recentRuns.map((r) => (
              <Link key={r.id} to="/run-logs" className="block p-3 rounded border border-gray-200 dark:border-gray-700 bg-white dark:bg-gray-800 hover:bg-gray-50 dark:hover:bg-gray-750">
                <div className="flex items-center justify-between text-sm">
                  <span className="font-medium">{r.id.slice(0, 8)}...</span>
                  <span className={`px-2 py-0.5 rounded text-xs font-medium ${r.status === "completed" ? "bg-green-100 text-green-700 dark:bg-green-900 dark:text-green-300" : "bg-gray-100 text-gray-600 dark:bg-gray-700 dark:text-gray-300"}`}>{r.status}</span>
                </div>
                <div className="text-xs text-gray-400 mt-1">{r.createdAt}</div>
              </Link>
            ))}
          </div>
        )}
      </div>
    </div>
  );
}
