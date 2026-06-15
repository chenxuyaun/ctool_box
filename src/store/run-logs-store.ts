// src/store/run-logs-store.ts
import { create } from "zustand";
import type { WorkflowRun } from "@/types/domain";

interface RunLogsState {
  runs: WorkflowRun[];
  setRuns: (r: WorkflowRun[]) => void;
}

export const useRunLogsStore = create<RunLogsState>((set) => ({
  runs: [],
  setRuns: (runs) => set({ runs }),
}));
