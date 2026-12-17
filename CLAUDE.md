# CLAUDE.md: rules for working on VIRO

VIRO is a Windows optimizer written in Rust (Tauri 2 + React). Its value is that
every change is sourced, reviewed, verified and undoable. A tweak that cannot meet
that bar is refused and listed with a reason; it is never added "just in case".
Read `docs/architecture.md` and `docs/development.md` before changing code.

## Layout

| Crate | Owns | Must not |
|---|---|---|
| `crates/viro-core` | Catalog, planning, journal, protocol, statistics | Call Windows |
| `crates/viro-windows` | Every Windows call | Decide policy |
| `crates/viro-worker` | Elevated loop and its client | Use `unsafe` |
| `src-tauri` | Window, commands, shared state | Contain system logic |
| `src/` | React UI | Decide what a tweak writes |

## Hard rules

1. **A tweak is data.** Add it to `crates/viro-core/src/catalog/*.rs`. New code is
   needed only for a new kind of setting (`Resource` in `resource.rs` plus its
   read and write in `viro-windows/src/settings`).
2. **Evidence decides the tier.** `Documented` (Microsoft or the vendor) or
   `WindowsSetting` can be Recommended or Optional. `Community` is Advanced or
   Experimental only. No source means it goes into `catalog/rejected.rs` with a
   verdict (Placebo, Unproven, Harmful) and a one-sentence reason.
3. **Every choice writes the same settings.** The first choice names every value
   any other choice writes, and one setting belongs to exactly one tweak. The
   tests enforce this; never weaken them to make an entry pass.
4. **Never touch security or core services**: Defender, Firewall, Windows Update,
   BITS, VBS/HVCI, mitigations (`FeatureSettingsOverride`, `MitigationOptions`),
   UAC, SmartScreen. See `PROTECTED` in `catalog/mod.rs`.
5. **User settings are written by the interface, machine settings by the worker.**
   Policies under `HKCU\Software\Policies` cannot be written by the interface, so
   per-user policies are out until a design for them is approved.
6. **Undoable vs not.** Anything with an old value goes through
   `Intent -> plan -> Review -> apply -> verify` and the journal. Anything that
   cannot be undone (delete, remove app, repair tool) is a `Jobs` item and must
   say so before it starts.
7. **No network, no telemetry, no accounts, no injection into games.** Nothing
   is downloaded or uploaded. Measurement uses PresentMon only.
8. **Commands take names, not paths, values or commands** (see
   `docs/development.md`, "Add a command").
9. **Writing style in user-facing text:** short plain sentences, each ending in a
   period, no long dashes, no promises of FPS for `Impact::None`. The downside is
   always stated.

## Before you say a task is done

```
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace          # also regenerates docs/tweaks.md and src/lib/generated
npm run lint && npm test && npm run build
```

Commit the regenerated `docs/tweaks.md` and `src/lib/generated`. Do **not** run
the `round_trip` test or `tests/installer.ps1` on this PC; they change the
machine and need a disposable VM. Develop with `$env:VIRO_DRY_RUN = 1`.

Update `CHANGELOG.md`, the counts in `README.md` and `docs/progress.md` when the
catalog changes.

## How to work

- Plan first for anything touching more than one crate; list files and tests.
- Small, reviewable commits, one concern each.
- If a request conflicts with the rules above, stop and explain the conflict with
  the safer alternative instead of implementing it.
- Report what you verified and what you could not (for example, anything that
  needs a real Windows write or a VM).
