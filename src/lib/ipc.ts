import { invoke } from "@tauri-apps/api/core";
import type { AppInfo } from "./generated/AppInfo";
import type { WorkerStatus } from "./generated/WorkerStatus";

export const ipc = {
  appInfo: () => invoke<AppInfo>("app_info"),
  startWorker: () => invoke<WorkerStatus>("start_worker"),
};
