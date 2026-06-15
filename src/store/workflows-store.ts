// src/store/workflows-store.ts
import { create } from "zustand";
import type { Workflow } from "@/types/domain";

interface WorkflowsState {
  workflows: Workflow[];
  setWorkflows: (w: Workflow[]) => void;
}

export const useWorkflowsStore = create<WorkflowsState>((set) => ({
  workflows: [],
  setWorkflows: (workflows) => set({ workflows }),
}));
