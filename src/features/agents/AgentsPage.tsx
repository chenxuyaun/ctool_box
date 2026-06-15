import { useEffect, useState } from "react";
import { PageHeader } from "@/components/PageHeader";
import { EmptyState } from "@/components/EmptyState";
import { RunLogViewer } from "@/components/RunLogViewer";
import type { Agent } from "@/types/domain";
import type { StepLogEntry } from "@/types/domain";
import * as api from "@/lib/api/agents";
import * as wfApi from "@/lib/api/workflows";

type View = "list" | "detail";

export default function AgentsPage() {
  const [agents, setAgents] = useState<Agent[]>([]);
  const [view, setView] = useState<View>("list");
  const [selected, setSelected] = useState<Agent | null>(null);
  const [runResult, setRunResult] = useState<Record<string, unknown> | null>(null);
  const [stepLogs, setStepLogs] = useState<StepLogEntry[]>([]);
  const [testMessage, setTestMessage] = useState("Hello, can you help me?");

  const refresh = () => api.listAgents().then((r) => setAgents(r.items)).catch(() => { /* ignore */ });
  useEffect(() => { void refresh(); }, []);

  // Create form
  const [showForm, setShowForm] = useState(false);
  const [aName, setAName] = useState("");
  const [aRole, setARole] = useState("");
  const [aPrompt, setAPrompt] = useState("");
  const [aTools, setATools] = useState("");

  const handleCreate = async () => {
    const tools = aTools.split(",").map((s) => s.trim()).filter(Boolean);
    await api.createAgent({ name: aName, role: aRole, systemPrompt: aPrompt, allowedTools: tools, permissionScope: {}, memoryConfig: { type: "none", maxTurns: 10, persist: false }, strategy: { maxRetries: 2, timeoutMs: 30000, stopCondition: "" } });
    setShowForm(false); refresh();
  };

  const runTest = async (agentId: string) => {
    try {
      const result = await api.runAgentTest({ agentId, userMessage: testMessage });
      setRunResult(result as unknown as Record<string, unknown>);
      const runId = (result as unknown as Record<string, string>).run_id;
      if (runId) {
        try { const detail = await wfApi.getRunStepLogs(runId); setStepLogs(extractLogs(detail)); } catch { /* best-effort */ }
      }
    } catch (e) { alert(String(e)); }
  };

  if (view === "detail" && selected) {
    const a = selected;
    return (
      <div>
        <button onClick={() => { setView("list"); setRunResult(null); refresh(); }} className="text-sm text-blue-600 hover:underline mb-4">&larr; Back</button>
        <h1 className="text-2xl font-bold mb-2">{a.name}</h1>
        <p className="text-sm text-gray-500 mb-2">Role: {a.role}</p>
        <div className="p-3 rounded bg-gray-50 dark:bg-gray-900 border text-sm mb-4">
          <p className="font-medium mb-1">System Prompt:</p>
          <pre className="whitespace-pre-wrap text-gray-700 dark:text-gray-300">{a.systemPrompt}</pre>
        </div>
        <p className="text-xs mb-2">Tools: {a.allowedTools.join(", ") || "none"}</p>
        <div className="p-3 rounded border bg-gray-50 dark:bg-gray-900 text-xs mb-4">
          <p className="font-medium mb-1">Memory: {JSON.stringify(a.memoryConfig)}</p>
          <p className="font-medium">Strategy: {JSON.stringify(a.strategy)}</p>
        </div>

        <div className="flex gap-2 mb-4">
          <input className="flex-1 border rounded px-2 py-1 text-sm" value={testMessage} onChange={(e) => setTestMessage(e.target.value)} placeholder="Test message..." />
          <button onClick={() => runTest(a.id)} className="px-3 py-1 text-sm rounded bg-green-600 text-white hover:bg-green-700">▶ Run Mock Test</button>
        </div>

        {runResult && (
          <div className="p-4 rounded border border-green-200 dark:border-green-800 bg-green-50 dark:bg-green-950">
            <h3 className="font-semibold mb-2">Mock Run Result</h3>
            <pre className="text-xs overflow-auto max-h-48">{JSON.stringify(runResult, null, 2)}</pre>
            {stepLogs.length > 0 && <div className="mt-3"><h4 className="text-sm font-medium mb-1">Step Logs</h4><RunLogViewer logs={stepLogs} /></div>}
          </div>
        )}
      </div>
    );
  }

  return (
    <div>
      <PageHeader title="Agents" description="Configure AI agents with roles, prompts, tools, and permissions.">
        <button onClick={() => setShowForm(true)} className="px-3 py-1.5 text-sm rounded bg-blue-600 text-white hover:bg-blue-700">+ New Agent</button>
      </PageHeader>

      {agents.length === 0 ? <EmptyState icon="◉" title="No agents yet" /> : (
        <div className="space-y-2">{agents.map((a) => (
          <div key={a.id} className="flex items-center justify-between p-3 rounded border border-gray-200 dark:border-gray-700 bg-white dark:bg-gray-800 cursor-pointer hover:bg-gray-50 dark:hover:bg-gray-750" onClick={() => { setSelected(a); setView("detail"); }}>
            <div><span className="font-medium">{a.name}</span> <span className="text-xs text-gray-400 ml-2">{a.role}</span></div>
            <div className="flex gap-2" onClick={(e) => e.stopPropagation()}>
              <button onClick={() => { setSelected(a); setView("detail"); }} className="text-blue-500 text-sm hover:underline">Open</button>
              <button onClick={async () => { await api.deleteAgent(a.id); refresh(); }} className="text-red-500 text-sm hover:underline">Delete</button>
            </div>
          </div>
        ))}</div>
      )}

      {showForm && (
        <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/40" onClick={() => setShowForm(false)}>
          <div className="bg-white dark:bg-gray-800 rounded-lg p-6 max-w-md w-full shadow-xl" onClick={(e) => e.stopPropagation()}>
            <h3 className="text-lg font-semibold mb-4">New Agent</h3>
            <div className="space-y-3">
              <input className="w-full border rounded px-2 py-1 text-sm" placeholder="Name" value={aName} onChange={(e) => setAName(e.target.value)} />
              <input className="w-full border rounded px-2 py-1 text-sm" placeholder="Role" value={aRole} onChange={(e) => setARole(e.target.value)} />
              <textarea className="w-full border rounded px-2 py-1 text-sm" rows={3} placeholder="System Prompt" value={aPrompt} onChange={(e) => setAPrompt(e.target.value)} />
              <input className="w-full border rounded px-2 py-1 text-sm" placeholder="Tools (comma-separated)" value={aTools} onChange={(e) => setATools(e.target.value)} />
              <button onClick={handleCreate} className="w-full py-1.5 bg-blue-600 text-white rounded text-sm">Save</button>
            </div>
          </div>
        </div>
      )}
    </div>
  );
}

function extractLogs(detail: unknown): StepLogEntry[] {
  try {
    const arr = detail as { logs: unknown[] }[];
    return arr.flatMap((s) => (s.logs ?? []) as StepLogEntry[]);
  } catch { return []; }
}
