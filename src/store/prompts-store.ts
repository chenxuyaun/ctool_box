// src/store/prompts-store.ts
import { create } from "zustand";
import type { PromptTemplate } from "@/types/domain";

interface PromptsState {
  prompts: PromptTemplate[];
  setPrompts: (p: PromptTemplate[]) => void;
}

export const usePromptsStore = create<PromptsState>((set) => ({
  prompts: [],
  setPrompts: (prompts) => set({ prompts }),
}));
