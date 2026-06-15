// src/store/dashboard-store.ts
import { create } from "zustand";

interface DashboardState {
  recentRunCount: number;
  setRecentRunCount: (n: number) => void;
}

export const useDashboardStore = create<DashboardState>((set) => ({
  recentRunCount: 0,
  setRecentRunCount: (n) => set({ recentRunCount: n }),
}));
