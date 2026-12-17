import type { Probe } from "../../lib/generated/Probe";
import type { Report } from "../../lib/generated/Report";
import { bytes, count } from "../../lib/words";

export interface Row {
  label: string;
  value: string;
  detail: string;
}

const DRIVE = { nvme: "NVMe SSD", ssd: "SSD", hardDisk: "Hard disk", unknown: "Drive" };
const CONNECTION = { wired: "Wired", wireless: "Wi-Fi", other: "Connection" };

/** A missing reading says why, and is never filled in with a guess. */
function rows<T>(label: string, probe: Probe<T>, describe: (value: T) => Omit<Row, "label">[]): Row[] {
  if (probe.kind === "unknown") {
    return [{ label, value: "Not available", detail: probe.value }];
  }
  const found = describe(probe.value);
  return found.length === 0
    ? [{ label, value: "None found", detail: "" }]
    : found.map((row) => ({ ...row, label }));
}

const list = (parts: (string | false | null)[]) => parts.filter(Boolean).join(", ");

export function hardware(report: Report): Row[] {
  return [
    ...rows("Processor", report.processor, ({ name, cores, efficiencyCores, threads }) => [{
      value: name.replace(/\((R|TM)\)/g, "").replace(/\s+/g, " "),
      detail: list([
        efficiencyCores > 0
          ? `${String(cores - efficiencyCores)} performance and ${count(efficiencyCores, "efficiency core")}`
          : count(cores, "core"),
        count(threads, "thread"),
      ]),
    }]),
    ...rows("Graphics", report.graphics, (cards) =>
      cards.map(({ name, dedicatedBytes, driver }) => ({
        value: name,
        detail: list([`${bytes(dedicatedBytes)} of its own memory`, driver !== null && `driver ${driver}`]),
      })),
    ),
    ...rows("Memory", report.memory, ({ usableBytes, modules, slots }) => {
      const first = modules[0];
      const installed = modules.reduce((sum, module) => sum + module.bytes, 0);
      return [{
        value: list([bytes(installed === 0 ? usableBytes : installed), first !== undefined && first.kind]).replace(",", ""),
        detail: list([
          first !== undefined && `${count(modules.length, "module")} in ${count(slots, "slot")}`,
          first !== undefined && first.speed > 0 && `running at ${String(first.speed)} MT/s`,
        ]),
      }];
    }),
    ...rows("Display", report.displays, (displays) =>
      displays.map(({ name, width, height, refresh, highestRefresh }) => ({
        value: `${String(width)} × ${String(height)} at ${String(refresh)} Hz`,
        detail: list([name, highestRefresh > refresh && `offers up to ${String(highestRefresh)} Hz`]),
      })),
    ),
    ...rows("Storage", report.drives, (drives) =>
      drives.map(({ letter, model, kind, bytes: size, freeBytes }) => ({
        value: `${letter}: ${bytes(freeBytes)} free of ${bytes(size)}`,
        detail: list([DRIVE[kind], model]),
      })),
    ),
    ...rows("Network", report.network, ({ adapter, kind, bitsPerSecond }) => [{
      value: list([CONNECTION[kind], bitsPerSecond > 0 && `${(bitsPerSecond / 1e6).toLocaleString("en")} Mbps`]),
      detail: adapter,
    }]),
  ];
}

/** Details that only matter on the System page. */
export function system(report: Report): Row[] {
  const { windows, security } = report;
  return [
    { label: "Windows", value: windows.name, detail: `Build ${windows.build}` },
    { label: "Started", value: new Date(windows.started).toLocaleString(undefined, { dateStyle: "medium", timeStyle: "short" }), detail: "" },
    ...rows("Computer", report.board, ({ computer, board }) => [{
      value: computer === "" ? "Not named by its maker" : computer,
      detail: board === "" ? "" : `Motherboard ${board}`,
    }]),
    ...rows("Firmware", report.board, ({ firmware }) => [{ value: firmware === "" ? "Not stated" : firmware, detail: "" }]),
    ...rows("Power", report.power, ({ pluggedIn, batteryPercent }) => [{
      value: pluggedIn ? "Plugged in" : "On battery",
      detail: batteryPercent === null ? "No battery" : `Battery at ${String(batteryPercent)}%`,
    }]),
    ...rows("Secure Boot", security.secureBoot, (on) => [{ value: on ? "On" : "Off", detail: "" }]),
    ...rows("Memory Integrity", security.memoryIntegrity, (on) => [{ value: on ? "On" : "Off", detail: "VIRO shows this and does not change it." }]),
  ];
}
