import { useEffect, useState } from "react";
import { PageHeader } from "@/components/PageHeader";
import { EmptyState } from "@/components/EmptyState";
import { RunLogViewer } from "@/components/RunLogViewer";
import type { Skill, SkillStep } from "@/types/domain";
import type { StepLogEntry } from "@/types/domain";
import * as api from "@/lib/api/skills";
import * as wfApi from "@/lib/api/workflows";

type View = "list" | "detail";
const STEP_KINDS = ["text_input", "file_read", "text_process", "model_call", "prompt_template", "condition", "loop", "output", "sub_skill_call"];

export default function SkillsPage() {
  const [skills, setSkills] = useState<Skill[]>([]);
  const [view, setView] = useState<View>("list");
  const [selected, setSelected] = useState<Skill | null>(null);
  const [runResult, setRunResult] = useState<Record<string, unknown> | null>(null);
  const [stepLogs, setStepLogs] = useState<StepLogEntry[]>([]);

  const refreshSkills = () => api.listSkills().then((r) => setSkills(r.items)).catch(() => { /* ignore */ });
  useEffect(() => { void refreshSkills(); }, []);

  // ── Create/Edit Skill form ──
  const [showSkillForm, setShowSkillForm] = useState(false);
  const [sName, setSName] = useState("");
  const [sDesc, setSDesc] = useState("");
  const [sTools, setSTools] = useState("");
  const [editSkillId, setEditSkillId] = useState<string | null>(null);

  const handleSkillSave = async () => {
    const tools = sTools.split(",").map((s) => s.trim()).filter(Boolean);
    if (editSkillId) {
      await api.updateSkill(editSkillId, { name: sName, description: sDesc, dependsTools: tools });
    } else {
      await api.createSkill({ name: sName, description: sDesc, triggerScenario: "", inputSchema: {}, dependsTools: tools, version: "1.0.0" });
    }
    setShowSkillForm(false); refreshSkills();
  };

  // ── Step management ──
  const addStep = async (skillId: string, kind: string, label: string) => {
    await api.invokeSkillCmd<SkillStep>("add_skill_step", { skillId, orderIndex: 0, kind, config: { label } });
    refreshSkills();
  };

  const deleteStep = async (stepId: string) => {
    await api.invokeSkillCmd("delete_skill_step", { id: stepId });
    refreshSkills();
  };

  // ── Test Case management ──
  const addTestCase = async (skillId: string, tcName: string) => {
    await api.invokeSkillCmd("add_skill_test_case", { skillId, name: tcName, input: { text: "test" }, expected: { status: "completed" } });
    refreshSkills();
  };

  // ── Mock Run ──
  const runTest = async (skillId: string) => {
    const skill = skills.find((s) => s.id === skillId);
    const testCases = skill?.testCases;
    if (!testCases?.length || !testCases[0]) return;
    try {
      const result = await api.runSkillTest({ skillId, testCaseId: testCases[0].id });
      setRunResult(result as unknown as Record<string, unknown>);
      // Fetch step logs
      const runId = (result as unknown as Record<string, string>).run_id;
      if (runId) {
        try { const detail = await wfApi.getRunStepLogs(runId); setStepLogs(extractLogs(detail)); } catch { /* best-effort */ }
      }
    } catch (e) { alert(String(e)); }
  };

  if (view === "detail" && selected) {
    const s = selected;
    return (
      <div>
        <button onClick={() => { setView("list"); setRunResult(null); refreshSkills(); }} className="text-sm text-blue-600 hover:underline mb-4">&larr; Back</button>
        <h1 className="text-2xl font-bold mb-2">{s.name}</h1>
        <p className="text-sm text-gray-500 mb-4">{s.description}</p>
        <p className="text-xs mb-4">Version {s.version} &middot; Tools: {s.dependsTools.join(", ") || "none"}</p>

        <div className="grid grid-cols-2 gap-6">
          <div>
            <div className="flex items-center justify-between mb-2">
              <h3 className="font-semibold">Steps ({s.steps?.length ?? 0})</h3>
              <button onClick={() => { const k = prompt("Step kind: " + STEP_KINDS.join(", ")); if (k) { const l = prompt("Label:"); if (l) addStep(s.id, k, l); } }} className="text-xs text-blue-600 hover:underline">+ Add Step</button>
            </div>
            {s.steps?.map((st) => (
              <div key={st.id} className="flex items-center justify-between p-2 border rounded mb-1 text-sm">
                <span>{st.kind} — {typeof st.config === "object" && st.config && "label" in st.config ? String((st.config as Record<string,unknown>).label) : ""}</span>
                <button onClick={() => deleteStep(st.id)} className="text-red-500 text-xs hover:underline">Del</button>
              </div>
            ))}
          </div>
          <div>
            <div className="flex items-center justify-between mb-2">
              <h3 className="font-semibold">Test Cases ({s.testCases?.length ?? 0})</h3>
              <button onClick={() => { const n = prompt("Test case name:"); if (n) addTestCase(s.id, n); }} className="text-xs text-blue-600 hover:underline">+ Add</button>
            </div>
            {s.testCases?.map((tc) => (
              <div key={tc.id} className="p-2 border rounded mb-1 text-sm">{tc.name}</div>
            ))}
            {s.testCases?.length ? (
              <button onClick={() => runTest(s.id)} className="mt-2 px-3 py-1 text-sm rounded bg-green-600 text-white hover:bg-green-700">▶ Run Mock Test</button>
            ) : <p className="text-xs text-gray-400">Add a test case to run</p>}
          </div>
        </div>

        {runResult && (
          <div className="mt-6 p-4 rounded border border-green-200 dark:border-green-800 bg-green-50 dark:bg-green-950">
            <h3 className="font-semibold mb-2 text-green-800 dark:text-green-200">Mock Run Result</h3>
            <pre className="text-xs overflow-auto max-h-48">{JSON.stringify(runResult, null, 2)}</pre>
            {stepLogs.length > 0 && <div className="mt-3"><h4 className="text-sm font-medium mb-1">Step Logs</h4><RunLogViewer logs={stepLogs} /></div>}
          </div>
        )}
      </div>
    );
  }

  return (
    <div>
      <PageHeader title="Skills" description="Create and test reusable skill pipelines.">
        <button onClick={() => { setShowSkillForm(true); setEditSkillId(null); }} className="px-3 py-1.5 text-sm rounded bg-blue-600 text-white hover:bg-blue-700">+ New Skill</button>
      </PageHeader>

      {skills.length === 0 ? <EmptyState icon="⚡" title="No skills yet" /> : (
        <div className="space-y-2">{skills.map((s) => (
          <div key={s.id} className="flex items-center justify-between p-3 rounded border border-gray-200 dark:border-gray-700 bg-white dark:bg-gray-800 cursor-pointer hover:bg-gray-50 dark:hover:bg-gray-750" onClick={() => { setSelected(s); setView("detail"); }}>
            <div><span className="font-medium">{s.name}</span> <span className="text-xs text-gray-400 ml-2">v{s.version}</span><span className="text-xs text-gray-400 ml-2">{s.steps?.length ?? 0} steps</span></div>
            <div className="flex gap-2" onClick={(e) => e.stopPropagation()}>
              <button onClick={() => { setSelected(s); setView("detail"); }} className="text-blue-500 text-sm hover:underline">Open</button>
              <button onClick={async () => { await api.deleteSkill(s.id); refreshSkills(); }} className="text-red-500 text-sm hover:underline">Delete</button>
            </div>
          </div>
        ))}</div>
      )}

      {showSkillForm && (
        <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/40" onClick={() => setShowSkillForm(false)}>
          <div className="bg-white dark:bg-gray-800 rounded-lg p-6 max-w-md w-full shadow-xl" onClick={(e) => e.stopPropagation()}>
            <h3 className="text-lg font-semibold mb-4">New Skill</h3>
            <div className="space-y-3">
              <input className="w-full border rounded px-2 py-1 text-sm" placeholder="Name" value={sName} onChange={(e) => setSName(e.target.value)} />
              <input className="w-full border rounded px-2 py-1 text-sm" placeholder="Description" value={sDesc} onChange={(e) => setSDesc(e.target.value)} />
              <input className="w-full border rounded px-2 py-1 text-sm" placeholder="Tools (comma-separated)" value={sTools} onChange={(e) => setSTools(e.target.value)} />
              <button onClick={handleSkillSave} className="w-full py-1.5 bg-blue-600 text-white rounded text-sm">Save</button>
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
    const all = arr.flatMap((s) => (s.logs ?? []) as StepLogEntry[]);
    return all;
  } catch { return []; }
}
