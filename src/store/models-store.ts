// src/store/models-store.ts
import { create } from "zustand";
import type { ModelProvider, ModelConfig } from "@/types/domain";

interface ModelsState {
  providers: ModelProvider[];
  configs: ModelConfig[];
  setProviders: (p: ModelProvider[]) => void;
  setConfigs: (c: ModelConfig[]) => void;
}

export const useModelsStore = create<ModelsState>((set) => ({
  providers: [],
  configs: [],
  setProviders: (providers) => set({ providers }),
  setConfigs: (configs) => set({ configs }),
}));
