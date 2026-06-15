// src/store/plugins-store.ts
import { create } from "zustand";
import type { PluginManifest } from "@/types/domain";

interface PluginsState {
  plugins: PluginManifest[];
  setPlugins: (p: PluginManifest[]) => void;
}

export const usePluginsStore = create<PluginsState>((set) => ({
  plugins: [],
  setPlugins: (plugins) => set({ plugins }),
}));
