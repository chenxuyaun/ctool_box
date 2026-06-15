import { useEffect, useState } from "react";
import { PageHeader } from "@/components/PageHeader";
import { EmptyState } from "@/components/EmptyState";
import { RunLogViewer } from "@/components/RunLogViewer";
import type { Workflow, WorkflowNode } from "@/types/domain";
import type { StepLogEntry } from "@/types/domain";
import * as api from "@/lib/api/workflows";

const NODE_TYPES = ["text_input", "prompt_template", "skill_call", "agent_call", "model_call", "output"];
type View = "list" | "detail";

export default function WorkflowsPage() {
  const [workflows, setWorkflows] = useState<Workflow[]>([]);
  const [view, setView] = useState<View>("list");
  const [selected, setSelected] = useState<Workflow | null>(null);
  const [runResult, setRunResult] = useState<Record<string, unknown> | null>(null);
  const [stepLogs, setStepLogs] = useState<StepLogEntry[]>([]);
  const [testInput, setTestInput] = useState("Hello AI Toolbox");

  const refresh = () => { api.listWorkflows().then((r) => setWorkflows(r.items)).catch(() => { /* ignore */ }); };
  useEffect(() => { void refresh(); }, []);

  // Create form
  const [showForm, setShowForm] = useState(false);
  const [wName, setWName] = useState("");
  const [wDesc, setWDesc] = useState("");

  const handleCreate = async () => {
    await api.createWorkflow({ name: wName, description: wDesc, layout: "list", version: "1.0.0" });
    setShowForm(false); refresh();
  };

  const addNode = async (wfId: string) => {
    const ty = prompt("Node type: " + NODE_TYPES.join(", "));
    if (!ty) return;
    const label = prompt("Label:");
    await api.invokeWorkflowCmd<WorkflowNode>("add_workflow_node", { workflowId: wfId, orderIndex: 0, type: ty, config: { label: label || ty } });
    refresh();
  };

  const runWorkflow = async (wfId: string) => {
    try {
      const result = await api.runWorkflow({ workflowId: wfId, input: { text: testInput } });
      setRunResult(result);
      const runId = result.run_id as string;
      if (runId) {
        try { const detail = await api.getRunStepLogs(runId); setStepLogs(extractLogs(detail)); } catch { /* log fetch best-effort */ }
      }
    } catch (e) { alert(String(e)); }
  };

  if (view === "detail" && selected) {
    const w = selected;
    return (
      <div>
        <button onClick={() => { setView("list"); setRunResult(null); refresh(); }} className="text-sm text-blue-600 hover:underline mb-4">&larr; Back</button>
        <h1 className="text-2xl font-bold mb-2">{w.name}</h1>
        <p className="text-sm text-gray-500 mb-4">{w.description}</p>

        <div className="flex items-center justify-between mb-2">
          <h3 className="font-semibold">Nodes ({w.nodes?.length ?? 0})</h3>
          <button onClick={() => addNode(w.id)} className="text-xs text-blue-600 hover:underline">+ Add Node</button>
        </div>
        {w.nodes?.map((n, i) => (
          <div key={n.id} className="flex items-center justify-between p-2 border rounded mb-1 text-sm">
            <div>
              <span className="font-medium">#{i + 1}</span> <span className="px-1.5 py-0.5 rounded text-xs bg-gray-100 dark:bg-gray-700">{n.type}</span>
              <span className="ml-2 text-gray-500">{typeof n.config === "object" && n.config && "label" in n.config ? String((n.config as Record<string,unknown>).label) : ""}</span>
            </div>
            <button onClick={async () => { await api.deleteNode(n.id); refresh(); }} className="text-red-500 text-xs hover:underline">Del</button>
          </div>
        ))}

        {w.nodes?.length ? (
          <div className="flex gap-2 mt-4">
            <input className="flex-1 border rounded px-2 py-1 text-sm" value={testInput} onChange={(e) => setTestInput(e.target.value)} placeholder="Input text..." />
            <button onClick={() => runWorkflow(w.id)} className="px-3 py-1 text-sm rounded bg-green-600 text-white hover:bg-green-700">▶ Run Mock</button>
          </div>
        ) : <p className="text-xs text-gray-400 mt-2">Add nodes to run</p>}

        {runResult && (
          <div className="mt-6 p-4 rounded border border-green-200 dark:border-green-800 bg-green-50 dark:bg-green-950">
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
      <PageHeader title="Workflows" description="Orchestrate multi-step AI workflows with sequential node execution.">
        <button onClick={() => setShowForm(true)} className="px-3 py-1.5 text-sm rounded bg-blue-600 text-white hover:bg-blue-700">+ New Workflow</button>
      </PageHeader>

      {workflows.length === 0 ? <EmptyState icon="◫" title="No workflows yet" /> : (
        <div className="space-y-2">{workflows.map((w) => (
          <div key={w.id} className="flex items-center justify-between p-3 rounded border border-gray-200 dark:border-gray-700 bg-white dark:bg-gray-800 cursor-pointer hover:bg-gray-50 dark:hover:bg-gray-750" onClick={() => { setSelected(w); setView("detail"); }}>
            <div><span className="font-medium">{w.name}</span> <span className="text-xs text-gray-400 ml-2">{w.nodes?.length ?? 0} nodes</span> <span className="text-xs text-gray-400 ml-2">{w.layout}</span></div>
            <div className="flex gap-2" onClick={(e) => e.stopPropagation()}>
              <button onClick={() => { setSelected(w); setView("detail"); }} className="text-blue-500 text-sm hover:underline">Open</button>
              <button onClick={async () => { await api.deleteWorkflow(w.id); refresh(); }} className="text-red-500 text-sm hover:underline">Delete</button>
            </div>
          </div>
        ))}</div>
      )}

      {showForm && (
        <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/40" onClick={() => setShowForm(false)}>
          <div className="bg-white dark:bg-gray-800 rounded-lg p-6 max-w-md w-full shadow-xl" onClick={(e) => e.stopPropagation()}>
            <h3 className="text-lg font-semibold mb-4">New Workflow</h3>
            <div className="space-y-3">
              <input className="w-full border rounded px-2 py-1 text-sm" placeholder="Name" value={wName} onChange={(e) => setWName(e.target.value)} />
              <input className="w-full border rounded px-2 py-1 text-sm" placeholder="Description" value={wDesc} onChange={(e) => setWDesc(e.target.value)} />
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
