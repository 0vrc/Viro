import { useEffect } from "react";
import { flushSync } from "react-dom";
import { useStore } from "../lib/store";
import { AppsPage } from "../pages/apps/AppsPage";
import { CleanupPage } from "../pages/cleanup/CleanupPage";
import { GamesPage } from "../pages/games/GamesPage";
import { HistoryPage } from "../pages/history/HistoryPage";
import { MeasurePage } from "../pages/measure/MeasurePage";
import { OverviewPage } from "../pages/overview/OverviewPage";
import { ProfilesPage } from "../pages/profiles/ProfilesPage";
import { SettingsPage } from "../pages/settings/SettingsPage";
import { StartupPage } from "../pages/startup/StartupPage";
import { SystemPage } from "../pages/system/SystemPage";
import { SEARCH, TweaksPage } from "../pages/tweaks/TweaksPage";
import { ReviewDialog } from "../review/ReviewDialog";
import { Alert } from "../ui/Notice";
import { ChangeTray } from "./ChangeTray";
import { Sidebar } from "./Sidebar";

const PAGES = {
  overview: OverviewPage,
  tweaks: TweaksPage,
  profiles: ProfilesPage,
  games: GamesPage,
  startup: StartupPage,
  apps: AppsPage,
  cleanup: CleanupPage,
  system: SystemPage,
  measure: MeasurePage,
  history: HistoryPage,
  settings: SettingsPage,
};

export default function App() {
  const load = useStore((store) => store.load);
  const refresh = useStore((store) => store.refresh);
  const open = useStore((store) => store.open);
  const failure = useStore((store) => store.failure);
  const dryRun = useStore((store) => store.info?.dryRun === true);
  const reviewing = useStore((store) => store.reviewing);
  const Current = PAGES[useStore((store) => store.page)];

  useEffect(() => {
    void load();
  }, [load]);

  // Windows settings can change while VIRO is in the background.
  useEffect(() => {
    const onFocus = () => void refresh();
    window.addEventListener("focus", onFocus);
    return () => { window.removeEventListener("focus", onFocus); };
  }, [refresh]);

  useEffect(() => {
    const search = (event: KeyboardEvent) => {
      if (event.ctrlKey && event.key.toLowerCase() === "k" && document.querySelector("dialog") === null) {
        event.preventDefault();
        flushSync(() => { open("tweaks"); });
        document.querySelector<HTMLInputElement>(`#${SEARCH}`)?.select();
      }
    };
    window.addEventListener("keydown", search);
    return () => { window.removeEventListener("keydown", search); };
  }, [open]);

  return (
    <div className="flex h-screen">
      <Sidebar />
      <main className="flex min-w-0 flex-1 flex-col">
        {dryRun && (
          <p className="shrink-0 border-b border-control bg-raised px-8 py-1.5 text-12 text-secondary">
            Dry run for development. Every reading is real, and no change reaches Windows.
          </p>
        )}
        {failure !== null && (
          <Alert
            action={
              <button type="button" className="underline outline-canvas" onClick={() => void load()}>
                Try again
              </button>
            }
          >
            {failure}
          </Alert>
        )}
        <div className="flex min-h-0 flex-1 flex-col"><Current /></div>
        <ChangeTray />
      </main>
      {reviewing !== null && <ReviewDialog intents={reviewing} />}
    </div>
  );
}
