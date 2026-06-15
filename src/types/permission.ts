// src/types/permission.ts — Capability & risk enums
export enum Capability {
  FsRead = "fs.read",
  FsWrite = "fs.write",
  Network = "network",
  ModelCall = "model.call",
  Clipboard = "clipboard",
  Shell = "shell",
}

export const HIGH_RISK_CAPABILITIES: Capability[] = [
  Capability.FsWrite,
  Capability.Network,
  Capability.Shell,
];

export enum RiskLevel {
  Low = "low",
  Medium = "medium",
  High = "high",
}
