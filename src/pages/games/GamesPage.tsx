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
      <PageHeader title="Games">{addButton}</PageHeader>
      <div className="max-w-5xl px-8 pb-4 text-secondary">
        {hasOneCard ? (
          <p>This PC has one active graphics card, so there is no card to choose for each game.</p>
        ) : (
          <p>
            <span className="text-primary">Graphics card</span> decides which card runs a game. Choose Fastest if a
            game runs on the slower one.
          </p>
        )}
        <p>
          <span className="text-primary">Fullscreen optimizations</span> let Windows show a fullscreen game faster when
          you switch away. Turn them off only if a game stutters or flickers in fullscreen.
        </p>
      </div>
      <div className="relative min-h-0 flex-1 overflow-y-auto border-t border-rule pb-10">
        {value === null && <p className="px-8 py-6 text-secondary">{failure ?? "Reading"}</p>}
        {value?.length === 0 && (
          <Empty action={addButton}>Windows has not recognised any games yet. Add one yourself.</Empty>
        )}
        {value?.map((game) => <Row key={game.program} game={game} hasOneCard={hasOneCard} />)}
      </div>
    </>
  );
}

function Row({ game, hasOneCard }: { game: Game; hasOneCard: boolean }) {
  const isStaged = useStore((store) => game.settings.some(({ subject }) => subject in store.staged));
  // The card still shows where it was set earlier, so it can be put back.
  const settings = game.settings.filter(
    ({ setting, choice, changed }) => setting !== "graphics" || !hasOneCard || choice !== "windows" || changed,
  );
  return (
    <div className="relative flex min-h-19 items-center gap-8 border-b border-rule px-8 py-2">
      {isStaged && <span aria-hidden className="absolute inset-y-0 left-0 w-[3px] bg-active" />}
      <div className="max-w-[560px] min-w-0 flex-1 select-text">
        <p className="truncate text-15 font-medium">{game.name}</p>
        <p className="truncate font-mono text-12 text-tertiary" title={game.program}>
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
    <div className={`shrink-0 ${state.setting === "graphics" ? "w-60" : "w-40"}`}>
      <p className="text-center text-12 text-tertiary">{title}</p>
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
