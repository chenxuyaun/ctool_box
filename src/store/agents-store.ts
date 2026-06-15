// src/store/agents-store.ts
import { create } from "zustand";
import type { Agent } from "@/types/domain";

interface AgentsState {
  agents: Agent[];
  setAgents: (a: Agent[]) => void;
}

export const useAgentsStore = create<AgentsState>((set) => ({
  agents: [],
  setAgents: (agents) => set({ agents }),
}));
