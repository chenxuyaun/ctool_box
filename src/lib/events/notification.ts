// src/lib/events/notification.ts — System notification event subscription
import { subscribe } from "./bus";

export interface AppNotification {
  kind: "info" | "warning" | "error";
  title: string;
  message: string;
}

export function onNotification(handler: (n: AppNotification) => void) {
  return subscribe<AppNotification>("app-notification", handler);
}
