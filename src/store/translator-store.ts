// src/store/translator-store.ts
import { create } from "zustand";

interface TranslatorState {
  jobCount: number;
  setJobCount: (n: number) => void;
}

export const useTranslatorStore = create<TranslatorState>((set) => ({
  jobCount: 0,
  setJobCount: (n) => set({ jobCount: n }),
}));
