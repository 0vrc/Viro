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
| 6. Motion | Done | See below. Only transforms, fades and colours move. Nothing moves in the reduced setting, and nothing starts when motion is off, menus and held buttons included. |
| 7. Appearance settings | Done | `appearance.test.ts` covers saving, defaults, a reset, broken values and preferences of 0.0.3. Every setting applies without a reload. |
| 8. Responsiveness, accessibility and speed | Done | On 15 pages in six sizes, no text is cut without a tooltip that shows the rest. The accessibility checker axe finds nothing on them in both themes. Every page works with real keys. Start and idle use did not change, see Speed. |
| 9. Test | Done | Every command of CLAUDE.md passes. 229 checks in the dry-run window cover every flow of the checklist. Pictures and the accessibility checker cover the rest. Three review agents then found faults that the checks had missed. They are fixed, see Review. |
| 10. Polish | Done | The change log, the README with its pictures, the progress page, the architecture and the notices for the new font are up to date. The release build is built again and looked at. |

## Review

Three review agents, which had no part in the redesign, read the code and the pictures. They
found these faults:

- In the release build, all three theme previews in Settings had the colours of the current theme.
  The development build does not show this. Now 76 pictures of every page and every look are
  compared between the two builds, and they match to the pixel.
- With animations off, a menu still faded and a held button still shrank.
- Escape in an open menu also closed the details behind it.
- Long names, hardware readings and one label of the scale were cut.
- Names looked thin in the light theme.
- Titles, tabs and the groups in Settings did not line up with the rest.

All of them are fixed. One finding stays as it is. The path of a missing game takes two lines,
because the whole path matters there. The pictures for the README showed one more fault. A
registry path could end its line inside a name, and now it breaks after a backslash.

## Speed

Release 0.0.3 and the redesign (release build of `1876902`), started in turns on this laptop, 5 times
each. The table shows the median and the range.

| Measure | 0.0.3 | Redesign | Difference |
|---|---|---|---|
| Window shown after | 103 ms (90 to 180) | 102 ms (82 to 109) | None that can be measured |
| First paint of the page after | 588 ms (575 to 613) | 569 ms (534 to 617) | None that can be measured |
| Page complete after | 596 ms (579 to 621) | 581 ms (570 to 625) | None that can be measured |
| Private memory, 7 processes | 109 MB (108 to 110) | 117 MB (116 to 117) | 7% more |
| Frames that miss a refresh in the first scroll | 28 (11 to 30) | 11 (9 to 17) | Fewer |
| Longest frame of that scroll | 15 ms (14 to 15) | 15 ms (14 to 27) | One late frame in 2 of 5 scrolls |

Idle use needs a wait. WebView2 works for about 35 seconds after a start, and both builds use the
same time for it. After that, all 7 processes together use at most 1 ms of processor time in 5 seconds
in both builds.

The very first scroll on a PC has one frame of about 60 ms, while the graphics driver prepares the
effects. The result is kept on disk, so it does not come back.

## Baseline

Release 0.0.3, built on 18 December 2026, measured on this laptop with `perf.ps1`, 7 runs.

| Measure | Runs | Median |
|---|---|---|
| Window shown after | 69, 74, 75, 79, 81, 198 and 2238 ms. The first run was cold. | 79 ms |
| Processor time in 15 idle seconds, all processes | 31, 47, 94, 125 and 188 ms | 94 ms |
| Private memory, 7 processes | 106 to 108 MB, of which `viro.exe` 6.1 to 6.6 MB | 107 MB |

Research ran at the same time, and the 15 seconds fell into the work of WebView2 after a start, so the
processor numbers are noisy. The table under Speed replaces them.

## Scrolling

The release build on a 143 Hz screen, all 147 settings that exist on this PC, 4,000 px a second,
10 passes with blur on and off in turns. Only the time in which the list moves counts.

- The median frame takes 6.9 ms and 99 of 100 take at most 7.6 ms, except 13.9 ms in the first pass.
- 0 to 4 of about 260 frames in a pass miss one refresh, never two in a row. Blur makes no difference.
- Rows out of sight are skipped. That opens the list in 24 ms instead of 45 ms (median of 15).

## Checklist

Every item must still work after the redesign. Phase 9 checked each one in the window.

### Shell

- [x] Sidebar: Overview, Tweaks (All, Windows, Registry, Group Policy, Services, with counts), Play (Profiles, Games, Measure), Maintain (Startup, Apps, Cleanup), This PC (System, History), Settings.
- [x] Ctrl+K opens All and selects the search, except while a dialog is open.
- [x] Ctrl+Enter opens the review of everything staged.
- [x] Change tray: the count, "Nothing happens until you review and apply.", Discard and Review.
- [x] Dry-run bar, and the failure alert with "Try again".
- [x] Settings are read again when the window gets focus.

### Overview

- [x] Name of the PC, Windows name and build, six hardware cells with "Reading" while loading.
- [x] Register of every setting: marks per tab, hover description, click opens the tweak, tab buttons, legend.
- [x] Next steps: recommended settings not in use with "Look at them", changes with "Open history", changes waiting for a restart.
- [x] Worth a look: findings with "Open in Windows".

### Tweaks

- [x] All and the four tabs, titles and notes, the Windows tool button on each tab.
- [x] Search by name, effect, category, technical name and registry path. Escape clears it.
- [x] Category tabs, the Show menu (5 choices), the scale legend, "Stage N Windows defaults", "Stage N suggestions".
- [x] Groups with sticky headers, rows with tier mark, title, effect, technical name and scale, the staged bar.
- [x] Notes: waiting for a restart, changed by something else. Hidden advanced tweaks with "Show them".
- [x] Six empty states with "Clear the filter".
- [x] Arrow keys move between rows. Left and right move within a scale.
- [x] Scale: now, staged, Windows default, before VIRO, custom value, unavailable reason.
- [x] Inspector: every section and fact, "Stage suggestion", "Undo VIRO's change", source link, exact settings. Escape and the close button. Overlay below 1100 px.

### Other pages

- [x] Profiles: Import, Save current settings, own profiles with Export and Delete, catalog profiles with meter, "Stage N changes" or "In use", "Show N settings", the delete and save dialogs.
- [x] Games: Add a program, graphics card and fullscreen scales, missing program note, empty state.
- [x] Measure: two recorders, Length menu, status lines, the "Which one is the game?" dialog, verdicts, run strips with keyboard focus, frame times with pointer scrub, the table of runs with Remove, Start over.
- [x] Startup: On, Off and All tabs with counts, source and command, warnings, scale, staged bar.
- [x] Apps: selection, "Remove N apps", the remove dialog with progress, "Get it back".
- [x] Cleanup: Scan and Scan as administrator, selection, sizes, "Show what is in it", the delete dialog, results.
- [x] System: This PC, Running now (updates every 2 seconds, sort by processor and memory), Repair (Run, answers, output).
- [x] History: interrupted alert with Repair, Undo everything, rows that open, Undo on the latest change, empty state.
- [x] Settings: both switches, the refused tweaks, About, the two licence dialogs.
- [x] Review: reading, ready, applying, done and failed. Administrator note, restore point check and outcome, per change status, Restart Explorer, Close.

### Must stay true

- [x] Paths, values, commands and errors stay selectable. Everything else is not.
- [x] Meaning never depends on colour alone. Shapes and words stay.
- [x] Contrast themes of Windows keep every mark visible.
- [x] Every control works with the keyboard and has a visible focus ring.
- [x] Code that finds things by `dialog`, `#search` and `data-row` still works.
