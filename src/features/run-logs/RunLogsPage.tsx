import { useCallback, useEffect, useState } from "react";
import { PageHeader } from "@/components/PageHeader";
import { EmptyState } from "@/components/EmptyState";
import { RunLogViewer } from "@/components/RunLogViewer";
import { StatusBadge } from "@/components/StatusBadge";
import type { AuditLog, WorkflowRun, WorkflowRunStep, StepLogEntry } from "@/types/domain";
import * as api from "@/lib/api/workflows";

type Tab = "runs" | "audit";

export default function RunLogsPage() {
  const [tab, setTab] = useState<Tab>("runs");
  const [runs, setRuns] = useState<WorkflowRun[]>([]);
  const [auditLogs, setAuditLogs] = useState<AuditLog[]>([]);
  const [selected, setSelected] = useState<string | null>(null);
  const [steps, setSteps] = useState<{ step: WorkflowRunStep; logs: StepLogEntry[] }[]>([]);
  const [statusFilter, setStatusFilter] = useState("");

  const refreshRuns = useCallback(
    () => { api.listRunLogs(undefined, statusFilter || undefined).then(setRuns).catch(() => { /* ignore */ }); },
    [statusFilter],
  );
  const refreshAudit = useCallback(
    () => { api.listAuditLogs(50).then(setAuditLogs).catch(() => { /* ignore */ }); },
    [],
  );
  useEffect(() => { void refreshRuns(); }, [refreshRuns]);
  useEffect(() => { if (tab === "audit") refreshAudit(); }, [tab, refreshAudit]);

  const openDetail = async (runId: string) => {
    setSelected(runId);
    try {
      const detail = await api.getRunStepLogs(runId);
      const parsed = (detail as { step: WorkflowRunStep; logs: unknown[] }[]).map((s) => ({
        step: s.step,
        logs: (s.logs ?? []) as StepLogEntry[],
      }));
      setSteps(parsed);
    } catch { setSteps([]); }
  };

  const auditResultStyle = (r: string) => {
    switch (r) {
      case "allowed": case "completed": case "confirmed": return "bg-green-100 text-green-700 dark:bg-green-900 dark:text-green-300";
      case "denied": case "error": return "bg-red-100 text-red-700 dark:bg-red-900 dark:text-red-300";
      case "started": return "bg-blue-100 text-blue-700 dark:bg-blue-900 dark:text-blue-300";
      case "cancelled": return "bg-yellow-100 text-yellow-700 dark:bg-yellow-900 dark:text-yellow-300";
      default: return "bg-gray-100 text-gray-600 dark:bg-gray-700 dark:text-gray-300";
    }
  };

  return (
    <div>
      <PageHeader title="Run & Audit Logs" description="View execution history and audit trail." />

      <div className="flex gap-2 mb-4">
        {(["runs", "audit"] as Tab[]).map((t) => (
          <button key={t} onClick={() => setTab(t)} className={`px-3 py-1 rounded text-sm ${tab === t ? "bg-blue-100 text-blue-700 dark:bg-blue-900 dark:text-blue-300" : "bg-gray-100 text-gray-600 dark:bg-gray-800 dark:text-gray-400 hover:bg-gray-200 dark:hover:bg-gray-700"}`}>{t === "runs" ? "Run Logs" : "Audit Logs"}</button>
        ))}
      </div>

      {tab === "runs" && (<>
        <div className="flex gap-2 mb-4">
          <select className="border rounded px-2 py-1 text-sm" value={statusFilter} onChange={(e) => setStatusFilter(e.target.value)}>
            <option value="">All status</option><option value="completed">Completed</option><option value="failed">Failed</option><option value="running">Running</option><option value="cancelled">Cancelled</option>
          </select>
          <button onClick={refreshRuns} className="px-3 py-1 text-sm rounded border border-gray-300 dark:border-gray-600 hover:bg-gray-100 dark:hover:bg-gray-800">Refresh</button>
        </div>
        {runs.length === 0 ? <EmptyState icon="☰" title="No run logs yet" /> : (
          <div className="space-y-2">{runs.map((r) => (
            <div key={r.id}>
              <div className="flex items-center justify-between p-3 rounded border border-gray-200 dark:border-gray-700 bg-white dark:bg-gray-800 hover:bg-gray-50 dark:hover:bg-gray-750 cursor-pointer" onClick={() => openDetail(r.id)}>
                <div><span className="font-mono text-xs">{r.id.slice(0, 8)}...</span> <StatusBadge status={r.status} /> {r.durationMs != null && <span className="text-xs text-gray-400 ml-2">{r.durationMs}ms</span>} {r.tokenIn != null && <span className="text-xs text-gray-400 ml-2">↑{r.tokenIn}↓{r.tokenOut}</span>}</div>
                <span className="text-xs text-gray-400">{r.createdAt?.slice(0, 19)}</span>
              </div>
              {selected === r.id && (
                <div className="ml-4 mt-1 p-4 rounded border border-gray-200 dark:border-gray-700 bg-gray-50 dark:bg-gray-900">
                  <h4 className="text-sm font-semibold mb-2">Run Detail — {r.id}</h4>
                  <div className="text-xs mb-2">Status: <StatusBadge status={r.status} /> | Duration: {r.durationMs}ms | Tokens: ↑{r.tokenIn} ↓{r.tokenOut} | Cost: {r.cost}</div>
                  {r.error && <p className="text-xs text-red-500 mb-2">Error: {r.error}</p>}
                  <div className="grid grid-cols-2 gap-2 mb-3">
                    <div><p className="text-xs font-medium">Input:</p><pre className="text-xs bg-gray-100 dark:bg-gray-800 p-2 rounded max-h-32 overflow-auto">{JSON.stringify(r.input, null, 2)}</pre></div>
                    <div><p className="text-xs font-medium">Output:</p><pre className="text-xs bg-gray-100 dark:bg-gray-800 p-2 rounded max-h-32 overflow-auto">{JSON.stringify(r.output, null, 2)}</pre></div>
                  </div>
                  <h4 className="text-sm font-semibold mb-1">Steps ({steps.length})</h4>
                  {steps.map((s, i) => (
                    <div key={i} className="mb-2 p-2 rounded bg-white dark:bg-gray-800 border">
                      <p className="text-xs font-medium">#{s.step.orderIndex} — <StatusBadge status={s.step.status} /> — {s.step.durationMs}ms</p>
                      <RunLogViewer logs={s.logs} />
                    </div>
                  ))}
                </div>
              )}
            </div>
          ))}</div>
        )}
      </>)}

      {tab === "audit" && (<>
        <button onClick={refreshAudit} className="mb-4 px-3 py-1 text-sm rounded border border-gray-300 dark:border-gray-600 hover:bg-gray-100 dark:hover:bg-gray-800">Refresh</button>
        {auditLogs.length === 0 ? <EmptyState icon="🔍" title="No audit log entries yet. Run a skill, agent, or workflow test." /> : (
          <div className="space-y-1">
            {auditLogs.map((a) => (
              <div key={a.id} className="flex items-center justify-between p-2 rounded border border-gray-200 dark:border-gray-700 bg-white dark:bg-gray-800 text-sm">
                <div className="flex items-center gap-2">
                  <span className="font-mono text-xs text-gray-400">{a.id.slice(0, 8)}</span>
                  <span className="px-1.5 py-0.5 rounded text-xs font-medium bg-gray-100 dark:bg-gray-700">{a.action}</span>
                  <span className={`px-1.5 py-0.5 rounded text-xs font-medium ${auditResultStyle(a.result)}`}>{a.result}</span>
                  <span className="text-gray-600 dark:text-gray-400">{a.actor}</span>
                  <span className="text-gray-400">{a.target}</span>
                </div>
                <span className="text-xs text-gray-400">{a.createdAt?.slice(0, 19)}</span>
              </div>
            ))}
          </div>
        )}
      </>)}
    </div>
  );
}
