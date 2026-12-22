// Drives an installed VIRO through its own page, over the DevTools port that
// tests/installer.ps1 opens. It switches on what an uninstaller must remove.
const port = process.argv[2] ?? "9222";

async function findPage() {
  for (let attempt = 0; attempt < 60; attempt++) {
    const targets = await fetch(`http://127.0.0.1:${port}/json`).then((r) => r.json(), () => []);
    const page = targets.find((target) => target.type === "page" && /localhost/.test(target.url));
    if (page) return page;
    await new Promise((resolve) => setTimeout(resolve, 500));
  }
  throw new Error(`VIRO showed no page on port ${port}.`);
}

// Runs inside VIRO's page.
async function inPage() {
  const { invoke, transformCallback } = window.__TAURI_INTERNALS__;
  const check = (ok, sentence, found) => {
    if (!ok) throw new Error(`${sentence} ${JSON.stringify(found)}`);
  };

  const intents = ["startup", "memoryTask"].map((entry) => ({ kind: "own", entry, enabled: true }));
  const reviews = await invoke("review_changes", { intents });
  check(reviews.every((review) => review.problem === null), "VIRO refuses its own entries.", reviews);
  const results = [];
  const channel = transformCallback((raw) => results.push(raw.message));
  await invoke("apply_changes", {
    changes: reviews
      .filter((review) => review.lines.length > 0)
      .map(({ administrator, intent, fingerprint }) => ({ administrator, approved: { intent, fingerprint } })),
    progress: `__CHANNEL__:${channel}`,
  });
  const entries = await invoke("get_own_entries");
  check(entries.every((entry) => entry.enabled), "VIRO did not switch its entries on.", results);

  const clean = await invoke("clean_memory");
  check(clean.areas.length > 0 && clean.areas.every((area) => area.problem === null),
    "Cleaning memory reported a problem.", clean.areas);

  const view = await invoke("get_memory");
  check(view.allowed, "VIRO may not clean memory without a prompt.", view.allowed);
  await invoke("set_memory_settings", { settings: { ...view.settings, closeToTray: true } });
}

const page = await findPage();
const socket = new WebSocket(page.webSocketDebuggerUrl);
await new Promise((resolve, reject) => {
  socket.onopen = resolve;
  socket.onerror = () => reject(new Error("The DevTools port refused the connection."));
});
let sent = 0;
const evaluate = (expression) => new Promise((resolve, reject) => {
  const id = ++sent;
  const timer = setTimeout(() => reject(new Error("VIRO did not answer within a minute.")), 60_000);
  socket.addEventListener("message", ({ data }) => {
    const message = JSON.parse(data);
    if (message.id === id) {
      clearTimeout(timer);
      resolve(message);
    }
  });
  socket.send(JSON.stringify({
    id,
    method: "Runtime.evaluate",
    params: { expression, awaitPromise: true, returnByValue: true },
  }));
});
// The first document is empty, and a script that runs in it ends when the page replaces it.
const ready = `location.hostname.endsWith("localhost") && document.readyState === "complete" && !!window.__TAURI_INTERNALS__`;
for (let attempt = 0; (await evaluate(ready)).result?.result.value !== true; attempt++) {
  if (attempt === 60) throw new Error("VIRO's page did not finish loading.");
  await new Promise((resolve) => setTimeout(resolve, 500));
}
const answer = await evaluate(`(${inPage})()`);
socket.close();
const failure = answer.error ?? answer.result.exceptionDetails;
if (failure) {
  console.error(failure.exception?.description ?? failure.exception?.value ?? JSON.stringify(failure));
  process.exitCode = 1;
} else {
  console.log("VIRO switched on its entries, cleaned memory and set close to the tray.");
}
