import { useEffect, useState } from "react";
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
import { PageHeader } from "../../ui/Page";
import { Tabs } from "../../ui/Tabs";
import { Findings } from "./Findings";
import { hardware, system } from "./hardware";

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
      <div className="relative min-h-0 flex-1 overflow-y-auto px-8 py-4 pb-10">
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
    return <p className="text-secondary">{failure ?? "Reading"}</p>;
  }
  return (
    <div className="max-w-4xl">
      <dl className="select-text">
        {[...hardware(value.report), ...system(value.report)].map(({ label, value, detail }, index) => (
          <div key={index} className="grid grid-cols-[160px_minmax(0,1fr)] gap-4 border-b border-rule py-2.5">
            <dt className="text-secondary">{label}</dt>
            <dd>
              <span className="text-15 font-medium">{value}</span>
              {detail !== "" && <span className="block text-secondary">{detail}</span>}
            </dd>
          </div>
        ))}
      </dl>
      {value.findings.length > 0 && (
        <>
          <h2 className="mt-10 pb-2 text-20 font-semibold">Worth a look</h2>
          <Findings findings={value.findings} />
        </>
      )}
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
    return <p className="text-secondary">{failure ?? "Reading"}</p>;
  }
  const programs = [...usage.programs]
    .sort((a, b) => (byMemory ? b.memory - a.memory : b.processorPercent - a.processorPercent))
    .slice(0, SHOWN);
  const measured = usage.processorPercent !== null;
  const sorted = (active: boolean) => ({ "aria-sort": active ? ("descending" as const) : ("none" as const) });
  return (
    <div className="max-w-4xl">
      <p className="pb-4 text-15 select-text">
        Memory {bytes(usage.memoryUsed)} of {bytes(usage.memoryTotal)} in use. Processor{" "}
        {usage.processorPercent === null ? "being measured" : `${usage.processorPercent.toFixed(0)}% in use`}.
        <span className="block text-13 text-secondary">
          Updates every two seconds. Memory is what no other program shares. To close a program, use the program itself or Task Manager.
        </span>
      </p>
      <table className="w-full text-left">
        <thead className="text-12 text-tertiary">
          <tr className="border-b border-rule">
            <th className="py-2 font-normal">Program</th>
            <th className="w-28 py-2 text-right font-normal">Processes</th>
            <th className="w-32 py-2 text-right font-normal" {...sorted(!byMemory)}>
              <SortButton active={!byMemory} onClick={() => { setByMemory(false); }}>Processor</SortButton>
            </th>
            <th className="w-32 py-2 text-right font-normal" {...sorted(byMemory)}>
              <SortButton active={byMemory} onClick={() => { setByMemory(true); }}>Memory</SortButton>
            </th>
          </tr>
        </thead>
        <tbody className="tabular-nums">
          {programs.map((program) => (
            <tr key={program.name} className="border-b border-rule">
              <td className="max-w-0 truncate py-1.5">{program.name}</td>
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

function SortButton(props: { active: boolean; onClick: () => void; children: string }) {
  return (
    <button
      type="button"
      onClick={props.onClick}
      className={props.active ? "font-medium text-active" : "hover:text-primary"}
    >
      {props.children} {props.active && "↓"}
    </button>
  );
}

function Repair() {
  const { value, failure } = useReading(ipc.maintenance);
  const [running, setRunning] = useKeptState<string | null>("repair.running", null);
  const refresh = useStore((store) => store.refresh);
  if (value === null) {
    return <p className="text-secondary">{failure ?? "Reading"}</p>;
  }
  return (
    <div className="max-w-4xl">
      <p className="pb-4 text-secondary">
        These tools are part of Windows. VIRO starts them and shows what they answer. They cannot be undone.
      </p>
      <ul>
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
    <li className="border-t border-rule py-4">
      <div className="flex items-center gap-6">
        <div className="min-w-0 flex-1">
          <h2 className="text-15 font-medium">{tool.title}</h2>
          <p>{tool.detail}</p>
          <p className="text-secondary">
            {tool.cost} {tool.administrator && "Needs administrator access."}
          </p>
          <p className="mt-1 font-mono text-12 text-tertiary select-text">{tool.command}</p>
        </div>
        <Button disabled={isBusy} aria-label={`Run ${tool.title}`} onClick={() => void run()}>Run</Button>
      </div>
      <div role="status">
        {answer?.kind === "running" && <p className="mt-3">Running. Keep VIRO open.</p>}
        {answer?.kind === "failed" && (
          <p className="mt-3 bg-active px-3 py-2 font-medium text-canvas">{answer.message}</p>
        )}
        {answer?.kind === "done" && (
          <div className="mt-3 select-text">
            <p className="font-medium">
              {answer.result.succeeded ? "Finished." : "Windows reported a problem."}{" "}
              {answer.result.needsRestart && "Restart Windows to complete it."}
            </p>
            {answer.result.output.length > 0 && (
              <pre className="mt-2 border-l border-control pl-4 font-mono text-12 whitespace-pre-wrap text-secondary">
                {answer.result.output.join("\n")}
              </pre>
            )}
          </div>
        )}
      </div>
    </li>
  );
}
