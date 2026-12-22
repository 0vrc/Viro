# Redesign

This file tracks the glass redesign on the branch `redesign`, which started on 22 December 2026.
The engine, the catalog and what a tweak writes do not change.

## Status

| Phase | State | Evidence |
|---|---|---|
| 1. Analyse | Done | The checklist and the baseline below |
| 2. Strategy | Done | The real window opened and closed 20 times with glass behind a see-through web view. No window was black. |
| 3. Design system | Done | `tokens.test.ts` checks the contrast of 10 accents in both themes. Inter is bundled, and the icon and the installer art are redrawn. |
| 4. Shell | Done | Pictures at 960, 1200 and 1920 px in both themes. Theme and glass switch in the open window, and 3 of 3 restarts open in the saved look without a white flash. |
| 5. Pages | Done | All 26 calls to the backend and all 61 uses of saved state are still there. Of 418 texts, 8 were reworded. Pictures show every page in both themes and 25 rare states. |
| 6. Motion | Done | See below. Only transforms, fades and colours move. Nothing moves in the reduced setting, and nothing starts when motion is off. |
| 7. Appearance settings | Done | `appearance.test.ts` covers saving, defaults, a reset, broken values and preferences of 0.0.3. Every setting applies without a reload. |
| 8. Responsiveness, accessibility and speed | Pending | |
| 9. Test | Pending | |
| 10. Polish | Pending | |

## Baseline

Release 0.0.3, built on 18 December 2026, measured on this laptop with `perf.ps1`, 7 runs.

| Measure | Runs | Median |
|---|---|---|
| Window shown after | 69, 74, 75, 79, 81, 198 and 2238 ms. The first run was cold. | 79 ms |
| Processor time in 15 idle seconds, all processes | 31, 47, 94, 125 and 188 ms | 94 ms |
| Private memory, 7 processes | 106 to 108 MB, of which `viro.exe` 6.1 to 6.6 MB | 107 MB |

Research ran at the same time, so the processor numbers are noisy. Phase 8 measures the old and
the new build side by side, in turns.

## Scrolling

The release build on a 143 Hz screen, all 147 settings that exist on this PC, 4,000 px a second,
10 passes with blur on and off in turns. Only the time in which the list moves counts.

- The median frame takes 6.9 ms and 99 of 100 take at most 7.6 ms, except 13.9 ms in the first pass.
- 0 to 4 of about 260 frames in a pass miss one refresh, never two in a row. Blur makes no difference.
- Rows out of sight are skipped. That opens the list in 24 ms instead of 45 ms (median of 15).

## Checklist

Every item must still work after the redesign. Phase 9 checks each one in the window.

### Shell

- [ ] Sidebar: Overview, Tweaks (All, Windows, Registry, Group Policy, Services, with counts), Play (Profiles, Games, Measure), Maintain (Startup, Apps, Cleanup), This PC (System, History), Settings.
- [ ] Ctrl+K opens All and selects the search, except while a dialog is open.
- [ ] Ctrl+Enter opens the review of everything staged.
- [ ] Change tray: the count, "Nothing happens until you review and apply.", Discard and Review.
- [ ] Dry-run bar, and the failure alert with "Try again".
- [ ] Settings are read again when the window gets focus.

### Overview

- [ ] Name of the PC, Windows name and build, six hardware cells with "Reading" while loading.
- [ ] Register of every setting: marks per tab, hover description, click opens the tweak, tab buttons, legend.
- [ ] Next steps: recommended settings not in use with "Look at them", changes with "Open history", changes waiting for a restart.
- [ ] Worth a look: findings with "Open in Windows".

### Tweaks

- [ ] All and the four tabs, titles and notes, the Windows tool button on each tab.
- [ ] Search by name, effect, category, technical name and registry path. Escape clears it.
- [ ] Category tabs, the Show menu (5 choices), the scale legend, "Stage N Windows defaults", "Stage N suggestions".
- [ ] Groups with sticky headers, rows with tier mark, title, effect, technical name and scale, the staged bar.
- [ ] Notes: waiting for a restart, changed by something else. Hidden advanced tweaks with "Show them".
- [ ] Six empty states with "Clear the filter".
- [ ] Arrow keys move between rows. Left and right move within a scale.
- [ ] Scale: now, staged, Windows default, before VIRO, custom value, unavailable reason.
- [ ] Inspector: every section and fact, "Stage suggestion", "Undo VIRO's change", source link, exact settings. Escape and the close button. Overlay below 1100 px.

### Other pages

- [ ] Profiles: Import, Save current settings, own profiles with Export and Delete, catalog profiles with meter, "Stage N changes" or "In use", "Show N settings", the delete and save dialogs.
- [ ] Games: Add a program, graphics card and fullscreen scales, missing program note, empty state.
- [ ] Measure: two recorders, Length menu, status lines, the "Which one is the game?" dialog, verdicts, run strips with keyboard focus, frame times with pointer scrub, the table of runs with Remove, Start over.
- [ ] Startup: On, Off and All tabs with counts, source and command, warnings, scale, staged bar.
- [ ] Apps: selection, "Remove N apps", the remove dialog with progress, "Get it back".
- [ ] Cleanup: Scan and Scan as administrator, selection, sizes, "Show what is in it", the delete dialog, results.
- [ ] System: This PC, Running now (updates every 2 seconds, sort by processor and memory), Repair (Run, answers, output).
- [ ] History: interrupted alert with Repair, Undo everything, rows that open, Undo on the latest change, empty state.
- [ ] Settings: both switches, the refused tweaks, About, the two licence dialogs.
- [ ] Review: reading, ready, applying, done and failed. Administrator note, restore point check and outcome, per change status, Restart Explorer, Close.

### Must stay true

- [ ] Paths, values, commands and errors stay selectable. Everything else is not.
- [ ] Meaning never depends on colour alone. Shapes and words stay.
- [ ] Contrast themes of Windows keep every mark visible.
- [ ] Every control works with the keyboard and has a visible focus ring.
- [ ] Code that finds things by `dialog`, `#search` and `data-row` still works.
