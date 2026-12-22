# Development

## Run VIRO without changing your PC

A development build has a dry run. It reads the real settings and keeps every
write in memory. A notice at the top of the window says so.

```powershell
$env:VIRO_DRY_RUN = 1
npm run tauri dev
```

In a dry run, undo and history work on the changes in memory. Cleanup scans for
real and deletes nothing. App removal, repair tools and restore points refuse.
Release builds do not contain the dry run.

On the Memory page, the readings are real and nothing is cleaned. **Registry
cache** always fails, so that you can see how a failure looks. The memory choices
and the list of cleans go to `%TEMP%\viro-dry-run`.

**Without the variable, applying a change in a development build changes your real
settings.**

## Look at what VIRO reads

These only read, and print to the terminal.

```
cargo run -p viro-windows --example states   # every tweak and its current value
cargo run -p viro-windows --example report   # hardware
cargo run -p viro-windows --example lists    # startup items, games, apps, cleanup
```

## Test

| Command | Checks |
|---|---|
| `cargo test --workspace` | Engine, catalog rules, parsers, pipe, backend. Also writes `src/lib/generated` and `docs/tweaks.md`. |
| `npm test` | Staging, filters, the comparison of runs, the saved look, and the contrast of every colour |
| `npm run lint` and `npm run build` | Interface types and style |
| `cargo test -p viro-windows --test round_trip -- --ignored --nocapture` | **Changes the machine.** Applies and undoes every tweak for real. |
| `cargo test -p viro-windows --test memory -- --ignored --nocapture` | **Changes the machine.** Cleans every part of memory for real. |
| `cargo test -p viro-worker --test memory_task` | **Changes the machine.** Makes the scheduled task and shows that a normal account can clean memory with it and do nothing else. |
| `tests/installer.ps1` | **Changes the machine.** Installs and removes both installers. |

Run the last four only on a virtual machine or in CI. The first three of them do
nothing without `VIRO_DISPOSABLE_MACHINE=1`, and the installer test needs
`-ThisIsADisposableMachine`.

The unit tests use a fake system that can stop at any step. They prove that an
interrupted change is always repaired, or returned to the value before VIRO.

## Add a tweak

1. Find the source. A Microsoft document or a switch in Windows itself is enough.
   A forum post allows only the Advanced or Experimental tier.
2. Add an entry to the right file in `crates/viro-core/src/catalog`. The first
   choice must name every setting that any other choice writes.
   `Evidence` also decides the page. Use `WindowsSetting` only when Windows has a
   switch for it.
3. Run `cargo test -p viro-core`. The tests reject a missing downside, weak
   evidence, a setting that another tweak owns, and anything that touches
   security. They also update `docs/tweaks.md`.
   `cargo test -p viro-windows --test policies` checks a policy against the
   definitions in your own Windows. CI skips it, because it runs Windows Server.
4. Run the round trip on a virtual machine.

You need new code only for a new kind of setting. Add it to `Resource` in
`crates/viro-core/src/resource.rs`, and its reading and writing to
`crates/viro-windows/src/settings`.

## Add a command

1. Write the function in `src-tauri/src/commands`.
2. Name it in `src-tauri/src/lib.rs`, `src-tauri/build.rs` and
   `src-tauri/capabilities/default.json`.
3. Add it to `src/lib/ipc.ts`.

A command takes names, never a path, a command or a value to write. The one
exception is a game's program path, which must be an existing kind of path and is
used only as the name of a setting.

## Change the look

Colours, sizes and motion are tokens in `src/styles/tokens.css`. Change a value
there, and `npm test` tells you when a text or a mark becomes hard to see. A
colour class that is not a token has no style, so a new colour starts as a token.

Look at a change in both themes, with a contrast theme of Windows, and at 960
pixels with the text size at 125%. Look at it in a release build too, because the
build rewrites the colours. A release build has no dry run, so apply nothing there.

## Build a release

```powershell
powershell -ExecutionPolicy Bypass -File scripts/release.ps1
```

This builds both installers and puts them in `target/release/github`, with the
standalone program, the hashes and the release notes. It uploads nothing. The script
also removes the path of your account from the program, which a plain
`npm run tauri build` leaves in.

Update `docs/release-notes.md` and the version in `Cargo.toml` first.

## Change a dependency

Run `cargo deny check` and `npm run notices`, then commit `THIRD-PARTY.txt`.

PresentMon is bundled as a file. `crates/viro-windows/src/capture.rs` holds its
hash, and VIRO refuses to start any other file. To update it, download the release
from Intel's GitHub page, compare the hash there, and change both.
