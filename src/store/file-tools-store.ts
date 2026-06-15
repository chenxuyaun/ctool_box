// src/store/file-tools-store.ts
import { create } from "zustand";

interface FileToolsState {
  jobCount: number;
  setJobCount: (n: number) => void;
}

export const useFileToolsStore = create<FileToolsState>((set) => ({
  jobCount: 0,
  setJobCount: (n) => set({ jobCount: n }),
}));
