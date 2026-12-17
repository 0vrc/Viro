// Collects the licences of everything inside the VIRO program into
// THIRD-PARTY.txt. Run `npm run notices` after changing a dependency.
import { execFileSync } from "node:child_process";
import { readFileSync, readdirSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const run = (program, args) =>
  execFileSync(program, args, { cwd: root, encoding: "utf8", maxBuffer: 1 << 28 });
const readJson = (file) => JSON.parse(readFileSync(file, "utf8"));

function licenceTexts(folder) {
  return readdirSync(folder)
    .filter((name) => /^(licen[cs]e|copying|notice|unlicense)/i.test(name) && !/\.(rs|json|toml)$/i.test(name))
    .sort()
    .flatMap((name) => {
      try {
        return [readFileSync(join(folder, name), "utf8").replaceAll("\r\n", "\n").trim()];
      } catch {
        return [];
      }
    });
}

function crates() {
  const { packages } = JSON.parse(run("cargo", ["metadata", "--format-version", "1", "--locked"]));
  const folders = new Map(packages.map((one) => [`${one.name} v${one.version}`, one]));
  const tree = run("cargo", [
    "tree", "--locked", "-p", "viro", "-e", "normal", "--target", "x86_64-pc-windows-msvc",
    "--prefix", "none", "--format", "{p}",
  ]);
  const used = new Set(tree.split("\n").map((line) => line.trim().split(" ").slice(0, 2).join(" ")));
  return [...used].flatMap((id) => {
    const one = folders.get(id);
    return one?.source
      ? [{ name: one.name, version: one.version, licence: one.license ?? "See below", texts: licenceTexts(dirname(one.manifest_path)) }]
      : [];
  });
}

function packages() {
  const { packages } = readJson(join(root, "package-lock.json"));
  return Object.entries(packages)
    .filter(([path, one]) => path.startsWith("node_modules/") && !one.dev && !one.optional && !one.peer)
    .map(([path, one]) => ({
      name: path.replace(/^.*node_modules\//, ""),
      version: one.version,
      licence: one.license ?? "See below",
      texts: licenceTexts(join(root, path)),
    }));
}

const presentMon = {
  name: "PresentMon",
  version: "2.6.1",
  licence: "MIT",
  texts: [readFileSync(join(root, "src-tauri/resources/PresentMon-LICENSE.txt"), "utf8").replaceAll("\r\n", "\n").trim()],
};

const parts = [presentMon, ...packages(), ...crates()].sort((a, b) => a.name.localeCompare(b.name, "en"));
const usersOf = new Map();
for (const part of parts) {
  for (const text of part.texts) {
    usersOf.set(text, [...(usersOf.get(text) ?? []), `${part.name} ${part.version}`]);
  }
}

const bare = parts.filter((part) => part.texts.length === 0);
const text = [
  "VIRO contains work by other people. Thank you.",
  parts.map((part) => `${part.name} ${part.version}: ${part.licence}`).join("\n"),
  ...[...usersOf].map(([licence, users]) => `${"=".repeat(72)}\n${users.join(", ")}\n\n${licence}`),
].join("\n\n");
writeFileSync(join(root, "THIRD-PARTY.txt"), `${text}\n`);

console.log(`${parts.length} parts, ${usersOf.size} licence texts.`);
if (bare.length > 0) {
  console.log(`Without a licence file: ${bare.map((part) => `${part.name} (${part.licence})`).join(", ")}`);
}
