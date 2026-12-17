import { useCallback, useState } from "react";
import { describeError } from "../../lib/errors";
import type { Game } from "../../lib/generated/Game";
import type { GameSetting } from "../../lib/generated/GameSetting";
import type { GameState } from "../../lib/generated/GameState";
import { ipc } from "../../lib/ipc";
import { usePreferences, useStore } from "../../lib/store";
import { useReading } from "../../lib/useReading";
import { Button } from "../../ui/Button";
import { Alert, Empty } from "../../ui/Notice";
import { PageHeader } from "../../ui/Page";
import { Scale } from "../../ui/Scale";

const SETTING: Record<GameSetting, { title: string; choices: { id: string; label: string }[]; windowsDefault: string }> = {
  graphics: {
    title: "Graphics card",
    choices: [
      { id: "saving", label: "Saving" },
      { id: "windows", label: "Windows" },
      { id: "performance", label: "Fastest" },
    ],
    windowsDefault: "windows",
  },
  fullscreenOptimizations: {
    title: "Fullscreen optimizations",
    choices: [{ id: "off", label: "Off" }, { id: "on", label: "On" }],
    windowsDefault: "on",
  },
};

const WIDTH: Record<GameSetting, string> = {
  graphics: "w-60 shrink-0",
  fullscreenOptimizations: "w-40 shrink-0",
};

export function GamesPage() {
  const programs = usePreferences((preferences) => preferences.programs);
  const addProgram = usePreferences((preferences) => preferences.addProgram);
  const revision = useStore((store) => store.revision);
  const read = useCallback(() => ipc.games(programs), [programs]);
  const { value, failure } = useReading(read, revision);
  const machine = useReading(ipc.machine);
  const [problem, setProblem] = useState<string | null>(null);

  const cards = machine.value?.report.graphics;
  const hasOneCard = cards?.kind === "known" && cards.value.length < 2;
  // A card that was picked earlier still shows, so it can be put back.
  const showsCard =
    !hasOneCard ||
    (value ?? []).some((game) =>
      game.settings.some(({ setting, choice, changed }) => setting === "graphics" && (choice !== "windows" || changed)),
    );
  const add = async () => {
    try {
      const program = await ipc.pickProgram();
      if (program !== null) {
        addProgram(program);
      }
      setProblem(null);
    } catch (error) {
      setProblem(describeError(error));
    }
  };
  const addButton = <Button onClick={() => void add()}>Add a program</Button>;
  return (
    <>
      {problem !== null && <Alert>{problem}</Alert>}
      <PageHeader
        title="Games"
        note={
          <>
            {showsCard && "Choose Fastest for a game that runs on the slower graphics card. "}
            Fullscreen optimizations show a game faster when you switch away. Turn them off only if a game stutters or
            flickers in fullscreen.
          </>
        }
      >
        {addButton}
      </PageHeader>
      <div className="relative min-h-0 flex-1 overflow-y-auto border-t border-rule pb-10">
        {value === null && <p className="px-6 py-6 text-secondary">{failure ?? "Reading"}</p>}
        {value?.length === 0 && (
          <Empty action={addButton}>Windows has not recognised any games yet. Add one yourself.</Empty>
        )}
        {value !== null && value.length > 0 && (
          <div
            aria-hidden
            className="sticky top-0 z-10 flex h-7 items-center gap-8 border-b border-rule bg-canvas px-6 text-12 text-tertiary"
          >
            <span className="flex-1">Program</span>
            {showsCard && <span className={`${WIDTH.graphics} text-center`}>{SETTING.graphics.title}</span>}
            <span className={`${WIDTH.fullscreenOptimizations} text-center`}>{SETTING.fullscreenOptimizations.title}</span>
          </div>
        )}
        {value?.map((game) => <Row key={game.program} game={game} showsCard={showsCard} />)}
      </div>
    </>
  );
}

function Row({ game, showsCard }: { game: Game; showsCard: boolean }) {
  const isStaged = useStore((store) => game.settings.some(({ subject }) => subject in store.staged));
  const settings = game.settings.filter(({ setting }) => setting !== "graphics" || showsCard);
  return (
    <div className="relative flex min-h-12 items-center gap-8 border-b border-rule px-6 py-1 hover:bg-panel">
      {isStaged && <span aria-hidden className="absolute inset-y-0 left-0 w-[3px] bg-active" />}
      <div className="min-w-0 flex-1 select-text">
        <p className="truncate font-medium">{game.name}</p>
        <p className="truncate font-mono text-11 text-tertiary" title={game.program}>
          {game.installed ? game.program : `No longer here: ${game.program}`}
        </p>
      </div>
      {settings.map((state) => <Setting key={state.setting} game={game} state={state} />)}
    </div>
  );
}

function Setting({ game, state }: { game: Game; state: GameState }) {
  const { title, choices, windowsDefault } = SETTING[state.setting];
  const staged = useStore((store) => store.staged[state.subject]);
  const stageOther = useStore((store) => store.stageOther);
  const wanted = staged?.kind === "game" ? staged.choice : staged?.kind === "undo" ? null : state.choice;
  return (
    <div className={WIDTH[state.setting]}>
      <Scale
        label={`${title} for ${game.name}`}
        name={state.subject}
        choices={choices}
        current={state.choice}
        wanted={wanted}
        windowsDefault={windowsDefault}
        onPick={(choice) => {
          stageOther(
            state.subject,
            choice === state.choice
              ? null
              : { kind: "game", program: game.program, setting: state.setting, choice },
          );
        }}
      />
    </div>
  );
}
