// src/types/common.ts — 通用类型
export type Timestamp = string; // ISO8601 UTC
export type Uuid = string; // UUID v4

export interface Page {
  offset: number;
  limit: number;
}

export interface Paginated<T> {
  items: T[];
  total: number;
}

export interface BaseEntity {
  id: Uuid;
  createdAt: Timestamp;
  updatedAt: Timestamp;
}
