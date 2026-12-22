# Architecture

## One program, several modes

| Command | Runs as | Purpose |
|---|---|---|
| `viro.exe` | Normal user | The interface |
| `viro.exe --startup` | Normal user | The interface, as Windows starts it at sign-in. It opens no window unless that choice is off. |
| `viro.exe worker --pipe <id>` | Administrator | Changes to the whole PC, started by the interface |
| `viro.exe memory --pipe <id>` | Administrator or SYSTEM | Cleans memory and can do nothing else. Started by the interface or by VIRO's scheduled task. |
| `viro.exe restore --all` | Caller | Recovery without the interface. The uninstaller uses it. |
| `viro.exe restore --own` | Caller | Removes the scheduled task and the start entry, and leaves every other change. For the uninstallers. |

`src-tauri/src/main.rs` picks the mode before Tauri starts, so the elevated modes
never load a web view. One file keeps the standalone build complete and leaves
one file to sign.

## Crates

| Crate | Owns | Must not |
|---|---|---|
| `viro-core` | The catalog, planning, history, messages, statistics, the rule for when to clean memory | Call Windows |
| `viro-windows` | Every Windows call | Decide policy |
| `viro-worker` | The two elevated processes and the clients that start them | Use `unsafe` |
| `src-tauri` | The window, commands and shared state | Contain system logic |

## Where a tweak appears

Nobody picks the page of a tweak by hand. `Tweak::tab` in `viro-core` derives it
from what the tweak writes.

| Page | Rule |
|---|---|
| Services | It sets a service |
| Group Policy | It writes to a key under `Policies` |
| Registry | It writes only to the registry, and Windows has no switch for it |
| Windows | Everything else |

## Two kinds of work

**Changes** can be undone. A tweak, a startup item, a game setting, a profile and
an undo all become the same thing, a list of steps with an old and a new value.

```
Intent -> plan -> Review (shown to the user) -> Approved -> apply -> verify
```

1. The interface sends an `Intent`, which holds only names.
2. `plan` reads the current values and returns a `Review` with a fingerprint.
3. The user approves. The interface sends the intent and the fingerprint back.
4. `apply` plans again. If the fingerprint differs, something changed in the
   meantime, and nothing is written.
5. The engine saves the old value to disk, writes, reads back and records the
   outcome.

**Jobs** cannot be undone: removing apps, deleting files, repair tools. They use
the separate trait `Jobs`, which has no undo to promise.

Cleaning memory is neither. It changes no setting, so it has no review and no
history entry. See [Cleaning memory](#cleaning-memory).

Starting VIRO with Windows and the scheduled task are changes. They are the two
entries of `Own` in `viro-core`.

## History

Each history is a file with one JSON record per line, flushed before the next
step. It survives a torn last line.

| File | Written by | Holds |
|---|---|---|
| `%LOCALAPPDATA%\VIRO\history.jsonl` | The interface | Settings of one user |
| `%ProgramData%\VIRO\history.jsonl` | The worker | Settings of the whole PC. Only administrators can write it. |

- The first value VIRO ever saw is the one undo returns to.
- "Missing" is a value too, so undo deletes what VIRO created.
- After a crash, opening the history finishes or reverts the interrupted step.
- If another program changed a value after VIRO, undo says so and does not
  overwrite it.

A setting of a user is never written by the worker. When someone types another
person's password into the prompt, the worker runs as that other person.

## Interface to Rust

React calls the functions in `src/lib/ipc.ts`. `cargo test` generates the types in
`src/lib/generated` from Rust. Failures arrive as `ViroError`, and
`src/lib/errors.ts` turns each into a sentence.

Staged changes live in one map in `src/lib/store.ts`, so every page shares the
tray, the review and the history.

## The look

The page owns how VIRO looks. `src/lib/appearance.ts` saves the look apart from
the other preferences, so a broken look can never cost someone a saved profile.
It writes each choice to the root element, and `src/styles/tokens.css` turns the
choices into colours, sizes and motion. A component names a token and never a
colour. `tokens.test.ts` reads the same file and checks the contrast of each pair
in both themes.

The page cannot draw the material of the window or its title bar. It sends the
theme and the transparency to `src-tauri/src/window.rs`, which picks the material.
Under a contrast theme of Windows it always asks for full transparency, because the
title bar then keeps the colours of that theme.

| Transparency | Windows 11 | Windows 10 |
|---|---|---|
| Full | Mica Alt, or Mica before build 22523 | Solid |
| Subtle | Mica | Solid |
| Off | Solid | Solid |

Windows 10 has a material too, but it lags behind a window that moves. The window
keeps its part of the look in `window.json`, so the next start has the right
colours before the page has loaded.

Only what floats above other content is glass: menus, dialogs, the tray and the
headings that stay in view. The page under them is opaque, because blur needs
something to blur.

## Interface to worker

1. The interface creates a pipe with a random name that only elevated processes
   can open.
2. It starts `viro.exe worker` with the Windows elevation prompt.
3. It accepts the connection only from the process it just started.
4. The worker checks that the pipe belongs to the same program file. It compares the
   paths and never opens the other file, which could be on another computer.
5. Each message is a four-byte length and then JSON, up to 1 MiB.

The pipe is synchronous, so Windows runs one operation on it at a time. The
worker reads and replies from a single loop. A second thread waiting to read
would block every reply.

## Cleaning memory

1. The button, the icon next to the clock, the shortcut or the schedule calls
   `Background::clean` in `src-tauri/src/background.rs`. Only one clean runs at a
   time.
2. It takes the ticked parts. A clean that nobody asked for at that moment leaves
   out the parts that can freeze the PC.
3. `Backend::empty_memory` picks who does the work. With VIRO's scheduled task, it
   starts the task with the id of a new pipe. Without it, it uses a
   `viro.exe memory` process that one Windows prompt started. VIRO running as
   administrator does the work itself.
4. The process receives a list of part names, calls Windows through
   `viro-windows/src/memory.rs`, and answers how each part ended.
5. VIRO reads the memory before and after, and keeps the newest 100 cleans.

The schedule waits while a full-screen game or program is in front, while a change
or a job runs, and while cleaning would need a Windows prompt. After a clean, the
limit waits until use has been at or below it once, and at least five minutes. A
part that Windows does not know switches itself off.

| File in `%LOCALAPPDATA%\com.vanrave.viro` | Holds |
|---|---|
| `window.json` | The part of the look that the page cannot draw |
| `memory.json` | The choices for cleaning, the shortcut and the tray |
| `memory-cleans.json` | The newest 100 cleans |

## Without a window

VIRO has an icon in the tray, next to the clock, for as long as it runs. With closing
to the tray on, closing the window frees the page and its memory, and VIRO keeps
running. With staged changes or running work, the window only hides, and **Exit** asks
first. Minimising to the tray also only hides it.

The shortcut and the schedule run in the Rust process, so they need no window. The
schedule's thread sleeps while the limit and the interval are both off.

## Cleanup

The scan remembers each file with its size and time. Cleaning opens each file
again without following links, checks that its real location is still inside the
scanned folder and that nothing changed, and deletes it through that same handle.
This stops another program from swapping a folder for a link in between.

## Measure

The worker starts Intel's PresentMon, which reads events that Windows already
records. Nothing is loaded into the game. The worker holds the file open while it
checks the hash and runs it, so it cannot be replaced in between.

Two groups count as different only when no run of one overlaps the other, the
middle runs are further apart than either group is wide, and the difference is at
least 2 percent.
