import { useEffect, useState } from "react";
import { PageHeader } from "@/components/PageHeader";
import { EmptyState } from "@/components/EmptyState";
import type { ModelProvider, ModelConfig, SecretRef } from "@/types/domain";
import * as api from "@/lib/api/models";

type Tab = "providers" | "configs" | "secrets";

export default function ModelsPage() {
  const [tab, setTab] = useState<Tab>("providers");
  const [providers, setProviders] = useState<ModelProvider[]>([]);
  const [configs, setConfigs] = useState<ModelConfig[]>([]);
  const [secrets, setSecrets] = useState<SecretRef[]>([]);

  const refresh = () => {
    if (tab === "providers") api.listProviders().then((r) => setProviders(r.items)).catch(() => { /* ignore */ });
    if (tab === "configs") api.listConfigs().then((r) => setConfigs(r.items)).catch(() => { /* ignore */ });
    if (tab === "secrets") api.listSecretRefs().then(setSecrets).catch(() => { /* ignore */ });
  };
  useEffect(refresh, [tab]);

  const [showForm, setShowForm] = useState(false);
  const [editId, setEditId] = useState<string | null>(null);

  // Provider form state
  const [pName, setPName] = useState("");
  const [pKind, setPKind] = useState("openai");
  const [pUrl, setPUrl] = useState("");
  const [pEnabled, setPEnabled] = useState(true);

  // Config form state
  const [cProvId, setCProvId] = useState("");
  const [cName, setCName] = useState("");
  const [cModelId, setCModelId] = useState("");
  const [cCtxLen, setCCtxLen] = useState(8192);
  const cTemp = 0.7;
  const cPrice = "";
  const cEnabled = true;

  // Secret form
  const [sAlias, setSAlias] = useState("");
  const [sKeyName, setSKeyName] = useState("");

  const openCreate = () => { setEditId(null); setShowForm(true); };
  const closeForm = () => setShowForm(false);

  const handleProviderSave = async () => {
    if (editId) {
      await api.updateProvider({ id: editId, name: pName, enabled: pEnabled });
    } else {
      await api.createProvider({ name: pName, kind: pKind, baseUrl: pUrl, enabled: pEnabled });
    }
    closeForm(); refresh();
  };

  const handleConfigSave = async () => {
    if (editId) {
      await api.updateConfig({ id: editId, name: cName, contextLength: cCtxLen, defaultTemperature: cTemp, priceNote: cPrice, enabled: cEnabled });
    } else {
      await api.createConfig({ providerId: cProvId, name: cName, modelId: cModelId, apiKeyRefId: null, contextLength: cCtxLen, defaultTemperature: cTemp, priceNote: cPrice, enabled: cEnabled });
    }
    closeForm(); refresh();
  };

  const handleSecretSave = async () => {
    await api.createSecretRef({ alias: sAlias, store: "os_keychain", keyName: sKeyName });
    closeForm(); refresh();
  };

  return (
    <div>
      <PageHeader title="Models" description="Configure AI model providers, model configs, and API key references.">
        <button onClick={openCreate} className="px-3 py-1.5 text-sm rounded bg-blue-600 text-white hover:bg-blue-700">+ New</button>
      </PageHeader>

      <div className="flex gap-2 mb-4">
        {(["providers", "configs", "secrets"] as Tab[]).map((t) => (
          <button key={t} onClick={() => setTab(t)} className={`px-3 py-1 rounded text-sm ${tab === t ? "bg-blue-100 text-blue-700 dark:bg-blue-900 dark:text-blue-300" : "bg-gray-100 text-gray-600 dark:bg-gray-800 dark:text-gray-400 hover:bg-gray-200 dark:hover:bg-gray-700"}`}>{t.charAt(0).toUpperCase() + t.slice(1)}</button>
        ))}
      </div>

      {tab === "providers" && (providers.length === 0 ? <EmptyState icon="⚙" title="No providers yet" /> :
        <div className="space-y-2">{providers.map((p) => (
          <div key={p.id} className="flex items-center justify-between p-3 rounded border border-gray-200 dark:border-gray-700 bg-white dark:bg-gray-800">
            <div><span className="font-medium">{p.name}</span> <span className="text-xs text-gray-400 ml-2">{p.kind}</span> <span className="text-xs text-gray-400 ml-2">{p.baseUrl}</span></div>
            <div className="flex gap-2">
              <button onClick={() => { api.deleteProvider(p.id).then(refresh); }} className="text-red-500 text-sm hover:underline">Delete</button>
            </div>
          </div>
        ))}</div>
      )}

      {tab === "configs" && (configs.length === 0 ? <EmptyState icon="⚙" title="No configs yet" /> :
        <div className="space-y-2">{configs.map((c) => (
          <div key={c.id} className="flex items-center justify-between p-3 rounded border border-gray-200 dark:border-gray-700 bg-white dark:bg-gray-800">
            <div><span className="font-medium">{c.name}</span> <span className="text-xs text-gray-400 ml-2">{c.modelId}</span> <span className="text-xs text-gray-400 ml-2">ctx={c.contextLength}</span></div>
            <div className="flex gap-2">
              <button onClick={() => { api.deleteConfig(c.id).then(refresh); }} className="text-red-500 text-sm hover:underline">Delete</button>
            </div>
          </div>
        ))}</div>
      )}

      {tab === "secrets" && (secrets.length === 0 ? <EmptyState icon="🔑" title="No secret refs" /> :
        <div className="space-y-2">{secrets.map((s) => (
          <div key={s.id} className="p-3 rounded border border-gray-200 dark:border-gray-700 bg-white dark:bg-gray-800">
            <span className="font-medium">{s.alias}</span> <span className="text-xs text-gray-400 ml-2">{s.store} → {s.keyName}</span>
          </div>
        ))}</div>
      )}

      {showForm && (
        <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/40" onClick={closeForm}>
          <div className="bg-white dark:bg-gray-800 rounded-lg p-6 max-w-md w-full shadow-xl" onClick={(e) => e.stopPropagation()}>
            <h3 className="text-lg font-semibold mb-4">New {tab === "secrets" ? "Secret Ref" : tab === "configs" ? "Model Config" : "Provider"}</h3>
            <div className="space-y-3">
              {tab === "providers" && <>
                <input className="w-full border rounded px-2 py-1 text-sm" placeholder="Name" value={pName} onChange={(e) => setPName(e.target.value)} />
                <select className="w-full border rounded px-2 py-1 text-sm" value={pKind} onChange={(e) => setPKind(e.target.value)}>
                  <option value="openai">OpenAI</option><option value="claude">Claude</option><option value="gemini">Gemini</option><option value="ollama">Ollama</option><option value="openrouter">OpenRouter</option><option value="custom">Custom</option>
                </select>
                <input className="w-full border rounded px-2 py-1 text-sm" placeholder="Base URL" value={pUrl} onChange={(e) => setPUrl(e.target.value)} />
                <label className="text-sm"><input type="checkbox" checked={pEnabled} onChange={(e) => setPEnabled(e.target.checked)} /> Enabled</label>
                <button onClick={handleProviderSave} className="w-full py-1.5 bg-blue-600 text-white rounded text-sm">Save</button>
              </>}
              {tab === "configs" && <>
                <select className="w-full border rounded px-2 py-1 text-sm" value={cProvId} onChange={(e) => setCProvId(e.target.value)}>
                  <option value="">Select provider...</option>
                  {providers.map((p) => <option key={p.id} value={p.id}>{p.name}</option>)}
                </select>
                <input className="w-full border rounded px-2 py-1 text-sm" placeholder="Name" value={cName} onChange={(e) => setCName(e.target.value)} />
                <input className="w-full border rounded px-2 py-1 text-sm" placeholder="Model ID (e.g. gpt-4o)" value={cModelId} onChange={(e) => setCModelId(e.target.value)} />
                <input className="w-full border rounded px-2 py-1 text-sm" type="number" placeholder="Context Length" value={cCtxLen} onChange={(e) => setCCtxLen(Number(e.target.value))} />
                <button onClick={handleConfigSave} className="w-full py-1.5 bg-blue-600 text-white rounded text-sm">Save</button>
              </>}
              {tab === "secrets" && <>
                <input className="w-full border rounded px-2 py-1 text-sm" placeholder="Alias" value={sAlias} onChange={(e) => setSAlias(e.target.value)} />
                <input className="w-full border rounded px-2 py-1 text-sm" placeholder="Key name in keychain" value={sKeyName} onChange={(e) => setSKeyName(e.target.value)} />
                <button onClick={handleSecretSave} className="w-full py-1.5 bg-blue-600 text-white rounded text-sm">Save</button>
              </>}
            </div>
          </div>
        </div>
      )}
    </div>
  );
}
