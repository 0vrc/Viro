import { type ReactNode, useEffect, useState } from "react";
import { describeError } from "../../lib/errors";
import type { ToolInfo } from "../../lib/generated/ToolInfo";
import type { ToolResult } from "../../lib/generated/ToolResult";
import type { Usage } from "../../lib/generated/Usage";
import { ipc } from "../../lib/ipc";
import { useStore } from "../../lib/store";
import { useKeptState } from "../../lib/useKeptState";
import { useReading } from "../../lib/useReading";
import { bytes } from "../../lib/words";
import { Button } from "../../ui/Button";
import { Group } from "../../ui/Group";
import { Icon } from "../../ui/Icon";
import { Problem, Waiting } from "../../ui/Notice";
import { PageHeader } from "../../ui/Page";
import { Tabs } from "../../ui/Tabs";
import { Findings } from "./Findings";
import { hardware, system } from "./hardware";
import { Readings } from "./Readings";

type Tab = "hardware" | "programs" | "repair";

export function SystemPage() {
  const [tab, setTab] = useKeptState<Tab>("system.tab", "hardware");
  return (
    <>
      <PageHeader title="System" />
      <Tabs
        label="System"
        tabs={[["hardware", "This PC"], ["programs", "Running now"], ["repair", "Repair"]]}
        current={tab}
        onPick={setTab}
      />
      <div className="@container page-scroll px-page">
        {tab === "hardware" && <Hardware />}
        {tab === "programs" && <Programs />}
        {tab === "repair" && <Repair />}
      </div>
    </>
  );
}

function Hardware() {
  const { value, failure } = useReading(ipc.machine, useStore((store) => store.revision));
  if (value === null) {
    return <Waiting failure={failure} />;
  }
  return (
    <div className="grid max-w-5xl gap-gap">
      <div className="grid items-start gap-gap @min-[52rem]:grid-cols-2">
        <Group title="Hardware">
          <Readings readings={hardware(value.report)} />
        </Group>
        <Group title="Windows">
          <Readings readings={system(value.report)} />
        </Group>
      </div>
      {value.findings.length > 0 && <Findings findings={value.findings} />}
    </div>
  );
}

const SHOWN = 40;

function Programs() {
  const [usage, setUsage] = useState<Usage | null>(null);
  const [failure, setFailure] = useState<string | null>(null);
  const [byMemory, setByMemory] = useState(true);

  useEffect(() => {
    let timer = 0;
    let open = true;
    const read = async () => {
      try {
        const usage = await ipc.usage();
        if (open) {
          setUsage(usage);
          setFailure(null);
        }
      } catch (error) {
        if (open) {
          setFailure(describeError(error));
        }
      }
      if (open) {
        timer = window.setTimeout(() => void read(), 2000);
      }
    };
    void read();
    return () => {
      open = false;
      window.clearTimeout(timer);
    };
  }, []);

  if (usage === null) {
    return <Waiting failure={failure} />;
  }
  const programs = [...usage.programs]
    .sort((a, b) => (byMemory ? b.memory - a.memory : b.processorPercent - a.processorPercent))
    .slice(0, SHOWN);
  const measured = usage.processorPercent !== null;
  const sorted = (active: boolean) => ({ "aria-sort": active ? ("descending" as const) : ("none" as const) });
  return (
    <div className="max-w-5xl">
      <div className="grid grid-cols-2 divide-x divide-rule rounded-group border border-rule bg-panel select-text">
        <Level share={usage.memoryUsed / usage.memoryTotal}>
          Memory {bytes(usage.memoryUsed)} of {bytes(usage.memoryTotal)} in use.
        </Level>
        <Level share={(usage.processorPercent ?? 0) / 100}>
          Processor{" "}
          {usage.processorPercent === null ? "being measured" : `${usage.processorPercent.toFixed(0)}% in use`}.
        </Level>
      </div>
      <p className="px-1 pt-2 pb-1 text-12 text-secondary">
        Updates every two seconds. Memory is what no other program shares. To close a program, use the program itself or Task Manager.
      </p>
      {/* The box is drawn by the cells, so the column names can stay above it while the rows scroll. */}
      <table className="w-full table-fixed border-separate border-spacing-0 text-left">
        <thead className="sticky top-0 z-10 text-12 text-secondary glass-page">
          <tr>
            <th className={HEAD}>Program</th>
            <th className={`${HEAD} w-24 text-right`}>Processes</th>
            <th className={`${HEAD} w-28 text-right`} {...sorted(!byMemory)}>
              <SortButton active={!byMemory} onClick={() => { setByMemory(false); }}>Processor</SortButton>
            </th>
            <th className={`${HEAD} w-28 text-right`} {...sorted(byMemory)}>
              <SortButton active={byMemory} onClick={() => { setByMemory(true); }}>Memory</SortButton>
            </th>
          </tr>
        </thead>
        <tbody className={BODY}>
          {programs.map((program) => (
            <tr key={program.name}>
              <td className="truncate" title={program.name}>{program.name}</td>
              <td className="text-right text-secondary">{program.processes}</td>
              <td className="text-right">{measured ? `${program.processorPercent.toFixed(1)}%` : "–"}</td>
              <td className="text-right">{bytes(program.memory)}</td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}

const HEAD = "h-9 px-4 font-normal";

const BODY = [
  "tabular-nums [&_td]:h-8 [&_td]:border-b [&_td]:border-rule [&_td]:bg-panel [&_td]:px-4 [&_td]:py-1",
  "[&_td:first-child]:border-l [&_td:last-child]:border-r [&_tr:first-child_td]:border-t",
  "[&_tr:first-child_td:first-child]:rounded-tl-group [&_tr:first-child_td:last-child]:rounded-tr-group",
  "[&_tr:last-child_td:first-child]:rounded-bl-group [&_tr:last-child_td:last-child]:rounded-br-group",
].join(" ");

/** A reading in words, with a bar that shows the same number. */
function Level({ share, children }: { share: number; children: ReactNode }) {
  return (
    <div className="px-4 py-3">
      <p className="font-medium tabular-nums">{children}</p>
      <div aria-hidden className="mt-2 h-1 overflow-hidden rounded-full bg-control/25">
        <div
          className="h-full origin-left accent-fill transition-transform duration-(--calm)"
          style={{ transform: `scaleX(${String(share)})` }}
        />
      </div>
    </div>
  );
}

function SortButton(props: { active: boolean; onClick: () => void; children: string }) {
  return (
    <button
      type="button"
      onClick={props.onClick}
      className={`inline-flex h-control items-center gap-1 rounded-control ${
        props.active ? "font-medium text-active" : "hover:text-primary"
      }`}
    >
      {/* Before the word, so the word stays in line with the numbers below it. */}
      {props.active && <Icon name="chevron" className="size-3 rotate-90" />}
      {props.children}
    </button>
  );
}

function Repair() {
  const { value, failure } = useReading(ipc.maintenance);
  const [running, setRunning] = useKeptState<string | null>("repair.running", null);
  const refresh = useStore((store) => store.refresh);
  if (value === null) {
    return <Waiting failure={failure} />;
  }
  return (
    <div className="max-w-5xl">
      <p className="px-1 pb-2 text-secondary">
        These tools are part of Windows. VIRO starts them and shows what they answer. They cannot be undone.
      </p>
      <ul className="divide-y divide-rule overflow-hidden rounded-group border border-rule bg-panel">
        {value.tools.map((tool) => (
          <ToolRow
            key={tool.tool}
            tool={tool}
            isBusy={running !== null}
            onRun={async () => {
              setRunning(tool.tool);
              try {
                return await ipc.runTool(tool.tool);
              } finally {
                setRunning(null);
                void refresh();
              }
            }}
          />
        ))}
      </ul>
    </div>
  );
}

type Answer = { kind: "running" } | { kind: "done"; result: ToolResult } | { kind: "failed"; message: string };

function ToolRow({ tool, isBusy, onRun }: { tool: ToolInfo; isBusy: boolean; onRun: () => Promise<ToolResult> }) {
  const [answer, setAnswer] = useKeptState<Answer | null>(`repair.${tool.tool}`, null);
  const run = async () => {
    setAnswer({ kind: "running" });
    try {
      setAnswer({ kind: "done", result: await onRun() });
    } catch (error) {
      setAnswer({ kind: "failed", message: describeError(error) });
    }
  };
  return (
    <li className="px-4 py-2.5">
      <div className="flex items-center gap-6">
        <div className="min-w-0 flex-1">
          <h2 className="font-medium">{tool.title}</h2>
          <p className="text-12 text-secondary">
            {tool.detail} {tool.cost} {tool.administrator && "Needs administrator access."}
          </p>
          <p className="font-mono text-11 wrap-anywhere text-tertiary select-text">{tool.command}</p>
        </div>
        <Button disabled={isBusy} aria-label={`Run ${tool.title}`} onClick={() => void run()}>Run</Button>
      </div>
      <div role="status">
        {answer?.kind === "running" && <p className="mt-2 font-medium">Running. Keep VIRO open.</p>}
        {answer?.kind === "failed" && <Problem>{answer.message}</Problem>}
        {answer?.kind === "done" && (
          <div className="mt-2 select-text">
            <p className="flex items-center gap-2 font-medium">
              {answer.result.succeeded
                ? <Icon name="check" className="size-4 text-good" />
                : <Icon name="warning" className="size-4 text-warn" />}
              <span className={answer.result.succeeded ? "" : "text-warn"}>
                {answer.result.succeeded ? "Finished." : "Windows reported a problem."}{" "}
                {answer.result.needsRestart && "Restart Windows to complete it."}
              </span>
            </p>
            {answer.result.output.length > 0 && (
              <pre className="mt-2 rounded-control bg-canvas px-3 py-2 font-mono text-12 wrap-anywhere whitespace-pre-wrap text-secondary">
                {answer.result.output.join("\n")}
              </pre>
            )}
          </div>
        )}
      </div>
    </li>
  );
}
