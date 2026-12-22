import { useCallback, useState } from "react";
import { describeError } from "../../lib/errors";
import type { Game } from "../../lib/generated/Game";
import type { GameSetting } from "../../lib/generated/GameSetting";
import type { GameState } from "../../lib/generated/GameState";
import { ipc } from "../../lib/ipc";
import { usePreferences, useStore } from "../../lib/store";
import { useReading } from "../../lib/useReading";
import { Button } from "../../ui/Button";
import { Group, StagedMark } from "../../ui/Group";
import { Icon } from "../../ui/Icon";
import { Alert, Empty, Waiting } from "../../ui/Notice";
import { PageHeader } from "../../ui/Page";
import { Path } from "../../ui/Path";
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

// The column names and the rows share these, so the two line up.
const COLUMNS = "flex items-center gap-4 px-4 @max-[36rem]:gap-3 @min-[52rem]:gap-8";
const WIDTH: Record<GameSetting, string> = {
  graphics: "w-48 shrink-0 @min-[52rem]:w-60",
  fullscreenOptimizations: "w-36 shrink-0 @max-[36rem]:w-28 @min-[52rem]:w-40",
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
      <div className="@container page-scroll px-page">
        {value === null && <Waiting failure={failure} />}
        {value?.length === 0 && (
          <Empty action={addButton}>Windows has not recognised any games yet. Add one yourself.</Empty>
        )}
        {value !== null && value.length > 0 && (
          <>
            {/* The clear border stands in for the one of the box below. */}
            <div
              aria-hidden
              className={`sticky top-0 z-10 h-9 border-x border-transparent glass-page text-12 text-secondary ${COLUMNS}`}
            >
              <span className="min-w-0 flex-1">Program</span>
              {showsCard && <span className={`${WIDTH.graphics} text-center leading-4`}>{SETTING.graphics.title}</span>}
              <span className={`${WIDTH.fullscreenOptimizations} text-center leading-4`}>
                {SETTING.fullscreenOptimizations.title}
              </span>
            </div>
            <Group>
              {value.map((game) => <Row key={game.program} game={game} showsCard={showsCard} />)}
            </Group>
          </>
        )}
      </div>
    </>
  );
}

function Row({ game, showsCard }: { game: Game; showsCard: boolean }) {
  const isStaged = useStore((store) => game.settings.some(({ subject }) => subject in store.staged));
  const settings = game.settings.filter(({ setting }) => setting !== "graphics" || showsCard);
  return (
    <div className={`lazy-row relative py-1.5 transition-colors hover:bg-hover ${COLUMNS}`}>
      {isStaged && <StagedMark />}
      <div className="min-w-0 flex-1 select-text">
        <p className="truncate leading-[18px] font-medium" title={game.name}>{game.name}</p>
        {game.installed ? (
          <p className="truncate font-mono text-11 leading-4 text-tertiary" title={game.program}>{game.program}</p>
        ) : (
          <p className="flex items-start gap-1.5 font-mono text-11 leading-4 text-warn" title={game.program}>
            <Icon name="warning" className="mt-px size-3.5" />
            <span className="line-clamp-2 min-w-0 wrap-anywhere">No longer here: <Path>{game.program}</Path></span>
          </p>
        )}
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
