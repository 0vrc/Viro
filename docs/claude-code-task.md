# Prompt for Claude Code: next VIRO work

Paste everything below the line into Claude Code, started in the VIRO folder.
It relies on `CLAUDE.md`, which Claude Code reads by itself.

---

You are continuing development of VIRO, a Rust/Tauri Windows optimizer. Follow
`CLAUDE.md` strictly. Start in plan mode: read `docs/architecture.md`,
`docs/development.md`, `docs/progress.md`, `crates/viro-core/src/catalog/mod.rs`,
`crates/viro-core/src/catalog/rejected.rs`, `crates/viro-core/src/jobs.rs` and
`crates/viro-windows/src/cleanup.rs`, then show me a plan before editing.

## Context

VIRO has 158 tweaks and refuses 46 popular ones with reasons. A comparison with
Hone.gg and FpsTweak was just done. Already added: Edge, Firefox and Visual Studio
diagnostic data policies, a Discord and Steam cache cleanup place, and 18 new
refusals (interrupt steering, VBS/Hyper-V, timer and DPC presets, offloads,
congestion provider, memory values, native NVMe, NVIDIA HDCP and clocks, NVIDIA
telemetry, Chrome metrics policy, USB polling, firmware tuning, process
suspension, Sleep Study, disk quotas, Windows 11 check bypass, region change).

Do not re-add anything that `rejected.rs` refuses. If you think a refusal is
wrong, show the source and ask me first.

## Step 1: verify what was just added (do this first)

1. Run every check in `CLAUDE.md`. Fix failures without loosening tests.
2. `viro-windows/src/cleanup.rs` gained `chromium_caches` and `app_caches`, and
   these were written without a Windows compiler. Make them compile, keep the
   link-safe deletion path, and make the new test
   `app_caches_leave_cookies_and_find_both_layouts` pass.
3. In a dry run, open Cleanup and Settings: check that "Discord and Steam caches"
   and the new refusals render cleanly at 960 and 1920 pixels wide.

## Step 2: features to build, in this order

For each, write the design in 5 to 10 lines, wait for my OK, then implement with
tests, docs and changelog.

1. **Per-user policies.** Office diagnostic data (`SendTelemetry` = 3 under
   `HKCU\Software\Policies\Microsoft\office\common\clienttelemetry`) needs a
   write to the current user's policy key, which only an administrator can do.
   Propose a safe design: the worker writes only into the hive of the user who
   started the interface (resolve their SID from the pipe client, never from a
   message), journalled in the user's history. Update the
   `policies_belong_to_the_whole_pc` test only as the design requires.
2. **Thumbnail and icon cache cleanup.** A `Jobs` item that restarts Explorer,
   deletes only `thumbcache_*.db` and `iconcache_*.db` in
   `%LOCALAPPDATA%\Microsoft\Windows\Explorer` through the existing handle-based
   delete, and starts Explorer again even when the delete fails.
3. **NVIDIA driver profile settings** (already planned for after 1.0): read and
   write global driver settings through NVAPI DRS, as a new `Resource` kind, with
   the old value journalled. Start with Low Latency Mode, Power management mode
   and Shader cache size. Detect the GPU; hide the page without an NVIDIA card.
4. **Profiles per game.** Let a game on the Games page point to a profile that
   VIRO applies when the user presses Play in VIRO and undoes afterwards. No
   background service and no watching of processes.
5. **Cleanup presets**: "Quick" (the suggested places) and "Everything safe"
   (all places without a cost line that mentions data loss), as buttons that only
   preselect places. The scan and review stay the same.

## Out of scope

In-game overlays, driver downloads, cloud backup, pro-player configs, game deals,
RAM cleaners, timer resolution, MSI or affinity changes, firmware writes, and
anything that disables a security feature.

## Report back

After each step: what changed (files), what you verified and how, what still needs
a real Windows write or a VM, and any refusal you would add to `rejected.rs`.
