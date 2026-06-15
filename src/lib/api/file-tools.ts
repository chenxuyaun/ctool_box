// src/lib/api/file-tools.ts — File job commands (UI placeholder, no real impl)
import { apiInvoke } from "./client";
import type { Paginated } from "@/types/common";
import type { FileJob } from "@/types/domain";

export async function listFileJobs(): Promise<Paginated<FileJob>> {
  return apiInvoke<Paginated<FileJob>>("list_file_jobs");
}
