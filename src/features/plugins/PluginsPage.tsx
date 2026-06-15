import { useEffect, useState } from "react";
import { PageHeader } from "@/components/PageHeader";
import { EmptyState } from "@/components/EmptyState";
import type { PluginManifest } from "@/types/domain";
import { PLUGIN_TO_SYSTEM_CAPABILITY } from "@/types/plugin";
import * as api from "@/lib/api/plugins";

export default function PluginsPage() {
  const [plugins, setPlugins] = useState<PluginManifest[]>([]);
  useEffect(() => { api.listPlugins().then(setPlugins).catch(() => { /* ignore */ }); }, []);

  return (
    <div>
      <PageHeader title="Plugins" description="View built-in and registered plugins with their permissions." />

      {plugins.length === 0 ? <EmptyState icon="🔌" title="No plugins registered" /> : (
        <div className="space-y-4">
          {plugins.map((p) => (
            <div key={p.id} className="p-4 rounded border border-gray-200 dark:border-gray-700 bg-white dark:bg-gray-800">
              <div className="flex items-center justify-between mb-2">
                <div>
                  <h3 className="font-semibold">{p.name}</h3>
                  <p className="text-xs text-gray-400">v{p.version} — {p.builtin ? "Built-in" : "Third-party"}</p>
                </div>
                <span className={`px-2 py-0.5 rounded text-xs font-medium ${p.enabled ? "bg-green-100 text-green-700 dark:bg-green-900 dark:text-green-300" : "bg-gray-100 text-gray-500"}`}>{p.enabled ? "Enabled" : "Disabled"}</span>
              </div>
              <p className="text-sm text-gray-600 dark:text-gray-400 mb-3">{p.description}</p>
              <h4 className="text-xs font-semibold mb-1">Declared Permissions:</h4>
              <div className="flex flex-wrap gap-1">
                {p.permissions.map((perm) => {
                  const sysCaps = PLUGIN_TO_SYSTEM_CAPABILITY[perm] ?? [];
                  return (
                    <span key={perm} className="px-2 py-0.5 rounded text-xs bg-gray-100 dark:bg-gray-700 text-gray-700 dark:text-gray-300" title={`System capabilities: ${sysCaps.join(", ")}`}>
                      {perm} → [{sysCaps.join(", ")}]
                    </span>
                  );
                })}
              </div>
            </div>
          ))}
        </div>
      )}
    </div>
  );
}
