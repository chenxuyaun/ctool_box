import type { StepLogEntry } from "@/types/domain";

interface RunLogViewerProps {
  logs: StepLogEntry[];
}

export function RunLogViewer({ logs }: RunLogViewerProps) {
  if (logs.length === 0) {
    return <p className="text-sm text-gray-400 dark:text-gray-500">No log entries.</p>;
  }
  return (
    <div className="bg-gray-900 dark:bg-black rounded-lg p-4 font-mono text-xs text-green-400 overflow-auto max-h-64">
      {logs.map((entry, i) => (
        <div key={i} className="flex gap-3">
          <span className="text-gray-500 shrink-0">[{entry.timestamp}]</span>
          <span className={`shrink-0 w-10 ${entry.level === "error" ? "text-red-400" : entry.level === "warn" ? "text-yellow-400" : "text-blue-300"}`}>{entry.level}</span>
          <span>{entry.message}</span>
        </div>
      ))}
    </div>
  );
}
