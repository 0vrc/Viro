import { Channel, invoke } from "@tauri-apps/api/core";
import type { AppInfo } from "./generated/AppInfo";
import type { Catalog } from "./generated/Catalog";
import type { Entry } from "./generated/Entry";
import type { Intent } from "./generated/Intent";
import type { Progress } from "./generated/Progress";
import type { RestorePoint } from "./generated/RestorePoint";
import type { Review } from "./generated/Review";
import type { Tab } from "./generated/Tab";
import type { ToApply } from "./generated/ToApply";
import type { TweakState } from "./generated/TweakState";
import type { Capture } from "./generated/Capture";
import type { Cleaned } from "./generated/Cleaned";
import type { Found } from "./generated/Found";
import type { Game } from "./generated/Game";
import type { Imported } from "./generated/Imported";
import type { InstalledApp } from "./generated/InstalledApp";
import type { Machine } from "./generated/Machine";
import type { Maintenance } from "./generated/Maintenance";
import type { Place } from "./generated/Place";
import type { RecordingStage } from "./generated/RecordingStage";
import type { StartupEntry } from "./generated/StartupEntry";
import type { Tool } from "./generated/Tool";
import type { ToolResult } from "./generated/ToolResult";
import type { Usage } from "./generated/Usage";
import type { WindowLook } from "./generated/WindowLook";
import type { WindowsPage } from "./generated/WindowsPage";

/** Every call the interface can make to the backend. */
export const ipc = {
  appInfo: () => invoke<AppInfo>("app_info"),
  /** Theme and glass of the window itself. The page draws the rest. */
  setWindowLook: (look: WindowLook) => invoke<null>("set_window_look", { look }),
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

  machine: () => invoke<Machine>("get_machine"),
  usage: () => invoke<Usage>("get_usage"),
  openPage: (page: WindowsPage) => invoke<null>("open_page", { page }),
  openWindowsTool: (tab: Tab) => invoke<null>("open_windows_tool", { tab }),
  maintenance: () => invoke<Maintenance>("get_maintenance"),
  runTool: (tool: Tool) => invoke<ToolResult>("run_tool", { tool }),
  scan: (places: Place[]) => invoke<Found[]>("scan_places", { places }),
  clean: (places: Place[]) => invoke<Cleaned[]>("clean_places", { places }),
  apps: () => invoke<InstalledApp[]>("get_apps"),
  removeApp: (family: string) => invoke<null>("remove_app", { family }),
  openStorePage: (family: string) => invoke<null>("open_store_page", { family }),
  startup: () => invoke<StartupEntry[]>("get_startup"),
  games: (added: string[]) => invoke<Game[]>("get_games", { added }),
  pickProgram: () => invoke<string | null>("pick_program"),
  exportProfile: (name: string, choices: [string, string][]) =>
    invoke<boolean>("export_profile", { name, choices }),
  importProfile: () => invoke<Imported | null>("import_profile"),
  recordFrames: (delay: number, seconds: number, onStage: (stage: RecordingStage) => void) =>
    invoke<Capture[]>("record_frames", { delay, seconds, stage: new Channel(onStage) }),
};
