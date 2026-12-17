import { Channel, invoke } from "@tauri-apps/api/core";
import type { AppInfo } from "./generated/AppInfo";
import type { Catalog } from "./generated/Catalog";
import type { Entry } from "./generated/Entry";
import type { Intent } from "./generated/Intent";
import type { Progress } from "./generated/Progress";
import type { RestorePoint } from "./generated/RestorePoint";
import type { Review } from "./generated/Review";
import type { ToApply } from "./generated/ToApply";
import type { TweakState } from "./generated/TweakState";

/** Every call the interface can make to the backend. */
export const ipc = {
  appInfo: () => invoke<AppInfo>("app_info"),
  catalog: () => invoke<Catalog>("get_catalog"),
  states: () => invoke<TweakState[]>("get_states"),
  review: (intents: Intent[]) => invoke<Review[]>("review_changes", { intents }),
  apply: (changes: ToApply[], onProgress: (progress: Progress) => void) =>
    invoke<null>("apply_changes", { changes, progress: new Channel(onProgress) }),
  history: () => invoke<Entry[]>("get_history"),
  createRestorePoint: () => invoke<RestorePoint>("create_restore_point"),
  /** Opens a tweak's documentation in the default browser. */
  openSource: (tweak: string) => invoke<null>("open_source", { tweak }),
  repair: () => invoke<null>("repair_changes"),
};
