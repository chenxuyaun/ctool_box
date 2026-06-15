import { useEffect, useState } from "react";
import { PageHeader } from "@/components/PageHeader";
import { EmptyState } from "@/components/EmptyState";
import type { PromptTemplate } from "@/types/domain";
import * as api from "@/lib/api/prompts";

export default function PromptsPage() {
  const [prompts, setPrompts] = useState<PromptTemplate[]>([]);
  const refresh = () => api.listPrompts().then((r) => setPrompts(r.items)).catch(() => { /* ignore */ });
  useEffect(() => { void refresh(); }, []);

  const [showForm, setShowForm] = useState(false);
  const [editId, setEditId] = useState<string | null>(null);
  const [name, setName] = useState("");
  const [category, setCategory] = useState("general");
  const [body, setBody] = useState("");
  const [varsStr, setVarsStr] = useState(""); // comma-separated
  const [preview, setPreview] = useState("");
  const [varsValues, setVarsValues] = useState<Record<string, string>>({});

  const openEdit = (p: PromptTemplate) => {
    setEditId(p.id); setName(p.name); setCategory(p.category); setBody(p.body);
    setVarsStr(p.variables.join(",")); setShowForm(true);
    const init: Record<string, string> = {};
    p.variables.forEach((v) => { init[v] = ""; });
    setVarsValues(init);
  };

  const handleSave = async () => {
    const vars = varsStr.split(",").map((s) => s.trim()).filter(Boolean);
    if (editId) {
      await api.updatePrompt({ id: editId, name, category, body, variables: vars });
    } else {
      await api.createPrompt({ name, category, body, variables: vars, favorite: false, version: "1.0.0" });
    }
    setShowForm(false); refresh();
  };

  const renderPreview = () => {
    let result = body;
    Object.entries(varsValues).forEach(([k, v]) => {
      result = result.replace(new RegExp(`\\{\\{${k}\\}\\}`, "g"), v || `[${k}]`);
    });
    setPreview(result);
  };

  useEffect(renderPreview, [body, varsValues]);

  return (
    <div>
      <PageHeader title="Prompts" description="Manage prompt templates with variable placeholders.">
        <button onClick={() => { setEditId(null); setName(""); setCategory("general"); setBody(""); setVarsStr(""); setShowForm(true); }} className="px-3 py-1.5 text-sm rounded bg-blue-600 text-white hover:bg-blue-700">+ New</button>
      </PageHeader>

      {prompts.length === 0 ? <EmptyState icon="✎" title="No prompt templates yet" /> : (
        <div className="space-y-2">{prompts.map((p) => (
          <div key={p.id} className="p-3 rounded border border-gray-200 dark:border-gray-700 bg-white dark:bg-gray-800">
            <div className="flex items-center justify-between">
              <div><span className="font-medium">{p.name}</span> <span className="text-xs text-gray-400 ml-2">{p.category} v{p.version}</span></div>
              <div className="flex gap-2">
                <button onClick={() => openEdit(p)} className="text-blue-500 text-sm hover:underline">Edit</button>
                <button onClick={async () => { await api.deletePrompt(p.id); refresh(); }} className="text-red-500 text-sm hover:underline">Delete</button>
              </div>
            </div>
            <p className="text-sm text-gray-600 dark:text-gray-400 mt-1 truncate">{p.body}</p>
            <div className="flex gap-1 mt-1">{p.variables.map((v) => <span key={v} className="px-1.5 py-0.5 text-xs rounded bg-blue-50 dark:bg-blue-900 text-blue-700 dark:text-blue-300">{`{{${v}}}`}</span>)}</div>
          </div>
        ))}</div>
      )}

      {showForm && (
        <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/40" onClick={() => setShowForm(false)}>
          <div className="bg-white dark:bg-gray-800 rounded-lg p-6 max-w-lg w-full shadow-xl max-h-[80vh] overflow-y-auto" onClick={(e) => e.stopPropagation()}>
            <h3 className="text-lg font-semibold mb-4">{editId ? "Edit" : "New"} Prompt</h3>
            <div className="space-y-3">
              <input className="w-full border rounded px-2 py-1 text-sm" placeholder="Name" value={name} onChange={(e) => setName(e.target.value)} />
              <input className="w-full border rounded px-2 py-1 text-sm" placeholder="Category" value={category} onChange={(e) => setCategory(e.target.value)} />
              <textarea className="w-full border rounded px-2 py-1 text-sm font-mono" rows={4} placeholder="Body with {{variables}}" value={body} onChange={(e) => setBody(e.target.value)} />
              <input className="w-full border rounded px-2 py-1 text-sm" placeholder="Variables (comma-separated)" value={varsStr} onChange={(e) => { setVarsStr(e.target.value); const newVals: Record<string, string> = {}; e.target.value.split(",").map((s) => s.trim()).filter(Boolean).forEach((v) => { newVals[v] = varsValues[v] ?? ""; }); setVarsValues(newVals); }} />
              <div className="p-3 rounded bg-gray-50 dark:bg-gray-900 border text-sm">
                <p className="font-medium mb-1">Preview:</p>
                <pre className="whitespace-pre-wrap text-gray-700 dark:text-gray-300">{preview}</pre>
              </div>
              <div className="space-y-1">
                <p className="text-xs text-gray-500">Variable values for preview:</p>
                {Object.keys(varsValues).map((k) => (
                  <input key={k} className="w-full border rounded px-2 py-1 text-xs" placeholder={k} value={varsValues[k]} onChange={(e) => setVarsValues({ ...varsValues, [k]: e.target.value })} />
                ))}
              </div>
              <button onClick={handleSave} className="w-full py-1.5 bg-blue-600 text-white rounded text-sm">Save</button>
            </div>
          </div>
        </div>
      )}
    </div>
  );
}
