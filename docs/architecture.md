# Architecture

## One program, three modes

| Command | Runs as | Purpose |
|---|---|---|
| `viro.exe` | Normal user | The interface |
| `viro.exe worker --pipe <id>` | Administrator | Machine-level changes, started by the interface |
| `viro.exe restore --all` | Caller | Recovery without the interface. The uninstaller uses it. |

`src-tauri/src/main.rs` picks the mode before Tauri starts, so the elevated modes
never load a web view. One file keeps the standalone build complete and leaves
one file to sign.

## Crates

| Crate | Owns | Must not |
|---|---|---|
| `viro-core` | Types, modes, worker messages, errors | Call Windows |
| `viro-windows` | Every Windows call | Decide policy |
| `viro-worker` | The elevated loop and the client that starts it | Use `unsafe` |
| `src-tauri` | The window, commands and shared state | Contain system logic |

## Interface to Rust

React calls the functions in `src/lib/ipc.ts`. `src-tauri/build.rs` lists every
command, and `src-tauri/capabilities/default.json` grants them to the main
window. A new command needs both, or Tauri refuses it.

`cargo test` generates the TypeScript types in `src/lib/generated` from Rust.
Failures arrive as `ViroError`, and `src/lib/errors.ts` turns each into a sentence.

## Interface to worker

1. The interface creates a pipe with a random name that only elevated processes
   can open.
2. It starts `viro.exe worker` with the Windows elevation prompt.
3. It accepts the connection only from the process it just started.
4. The worker checks that the pipe belongs to the same program file.
5. Each message is a four-byte length and then JSON, up to 1 MiB.

The interface owns the pipe so that the access list still fits when a standard
user types another account's administrator password. That case is not tested yet.

The pipe is synchronous, so Windows runs one operation on it at a time. The
worker reads and replies from a single loop. A second thread waiting to read
would block every reply.
