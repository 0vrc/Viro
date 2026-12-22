import type { Probe } from "../../lib/generated/Probe";
import type { Report } from "../../lib/generated/Report";
import { bytes, count } from "../../lib/words";
import type { IconName } from "../../ui/Icon";

export interface Reading {
  icon: IconName;
  label: string;
  value: string;
  detail: string;
}

const DRIVE = { nvme: "NVMe SSD", ssd: "SSD", hardDisk: "Hard disk", unknown: "Drive" };
const CONNECTION = { wired: "Wired", wireless: "Wi-Fi", other: "Connection" };

/** A missing reading says why, and is never filled in with a guess. */
function read<T>(
  icon: IconName,
  label: string,
  probe: Probe<T>,
  describe: (value: T) => Omit<Reading, "icon" | "label">[],
): Reading[] {
  if (probe.kind === "unknown") {
    return [{ icon, label, value: "Not available", detail: probe.value }];
  }
  const found = describe(probe.value);
  return found.length === 0
    ? [{ icon, label, value: "None found", detail: "" }]
    : found.map((reading) => ({ ...reading, icon, label }));
}

const list = (parts: (string | false | null)[]) => parts.filter(Boolean).join(", ");

export function hardware(report: Report): Reading[] {
  return [
    ...read("system", "Processor", report.processor, ({ name, cores, efficiencyCores, threads }) => [{
      value: name.replace(/\((R|TM)\)/g, "").replace(/\s+/g, " "),
      detail: list([
        efficiencyCores > 0
          ? `${String(cores - efficiencyCores)} performance and ${count(efficiencyCores, "efficiency core")}`
          : count(cores, "core"),
        count(threads, "thread"),
      ]),
    }]),
    ...read("graphics", "Graphics", report.graphics, (cards) =>
      cards.map(({ name, dedicatedBytes, driver }) => ({
        value: name,
        detail: list([`${bytes(dedicatedBytes)} of its own memory`, driver !== null && `driver ${driver}`]),
      })),
    ),
    ...read("memory", "Memory", report.memory, ({ usableBytes, modules, slots }) => {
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
    ...read("display", "Display", report.displays, (displays) =>
      displays.map(({ name, width, height, refresh, highestRefresh }) => ({
        value: `${String(width)} × ${String(height)} at ${String(refresh)} Hz`,
        detail: list([name, highestRefresh > refresh && `offers up to ${String(highestRefresh)} Hz`]),
      })),
    ),
    ...read("storage", "Storage", report.drives, (drives) =>
      drives.map(({ letter, model, kind, bytes: size, freeBytes }) => ({
        value: `${letter}: ${bytes(freeBytes)} free of ${bytes(size)}`,
        detail: list([DRIVE[kind], model]),
      })),
    ),
    ...read("network", "Network", report.network, ({ adapter, kind, bitsPerSecond }) => [{
      value: list([CONNECTION[kind], bitsPerSecond > 0 && `${(bitsPerSecond / 1e6).toLocaleString("en")} Mbps`]),
      detail: adapter,
    }]),
  ];
}

/** Details that only matter on the System page. */
export function system(report: Report): Reading[] {
  const { windows, security } = report;
  return [
    { icon: "windows", label: "Windows", value: windows.name, detail: `Build ${windows.build}` },
    { icon: "history", label: "Started", value: new Date(windows.started).toLocaleString(undefined, { dateStyle: "medium", timeStyle: "short" }), detail: "" },
    ...read("computer", "Computer", report.board, ({ computer, board }) => [{
      value: computer === "" ? "Not named by its maker" : computer,
      detail: board === "" ? "" : `Motherboard ${board}`,
    }]),
    ...read("system", "Firmware", report.board, ({ firmware }) => [{ value: firmware === "" ? "Not stated" : firmware, detail: "" }]),
    ...read("startup", "Power", report.power, ({ pluggedIn, batteryPercent }) => [{
      value: pluggedIn ? "Plugged in" : "On battery",
      detail: batteryPercent === null ? "No battery" : `Battery at ${String(batteryPercent)}%`,
    }]),
    ...read("shield", "Secure Boot", security.secureBoot, (on) => [{ value: on ? "On" : "Off", detail: "" }]),
    ...read("shield", "Memory Integrity", security.memoryIntegrity, (on) => [{ value: on ? "On" : "Off", detail: "VIRO shows this and does not change it." }]),
  ];
}
