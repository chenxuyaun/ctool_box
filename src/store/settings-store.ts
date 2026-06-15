// src/store/settings-store.ts
import { create } from "zustand";

interface SettingsState {
  language: string;
  defaultModel: string;
  logRetentionDays: number;
  setLanguage: (l: string) => void;
  setDefaultModel: (m: string) => void;
  setLogRetentionDays: (d: number) => void;
}

export const useSettingsStore = create<SettingsState>((set) => ({
  language: "en",
  defaultModel: "",
  logRetentionDays: 30,
  setLanguage: (language) => set({ language }),
  setDefaultModel: (defaultModel) => set({ defaultModel }),
  setLogRetentionDays: (logRetentionDays) => set({ logRetentionDays }),
}));
