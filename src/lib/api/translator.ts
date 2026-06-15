// src/lib/api/translator.ts — Translation job commands (UI placeholder, no real impl)
import { apiInvoke } from "./client";
import type { Paginated } from "@/types/common";
import type { TranslationJob } from "@/types/domain";

export async function listTranslationJobs(): Promise<Paginated<TranslationJob>> {
  return apiInvoke<Paginated<TranslationJob>>("list_translation_jobs");
}
