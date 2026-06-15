// src/store/skills-store.ts
import { create } from "zustand";
import type { Skill } from "@/types/domain";

interface SkillsState {
  skills: Skill[];
  setSkills: (s: Skill[]) => void;
}

export const useSkillsStore = create<SkillsState>((set) => ({
  skills: [],
  setSkills: (skills) => set({ skills }),
}));
