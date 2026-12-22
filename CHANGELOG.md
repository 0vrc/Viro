# Changelog

This file follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and
versions follow [Semantic Versioning](https://semver.org).

## 0.0.4 - 2026-12-22

### Added

- Appearance settings: theme, ten accent colours, transparency, blur, animations,
  density, font and text size. Each one shows at once and is kept.
- A light theme. VIRO follows the theme of Windows until you pick one.
- A Memory page that cleans memory when you ask. A limit, an interval and a
  shortcut can clean too. They are off until you switch them on. Cleaning changes
  no setting, and VIRO does not promise that it makes anything faster.
- An icon in the tray, next to the clock. VIRO can close and minimise to the tray,
  and start with Windows.
- A scheduled task that cleans memory without a Windows prompt, for VIRO in
  Program Files. It is off until you switch it on, and it can be undone.

### Changed

- Every page, dialog and menu has a new look. On Windows 11 the wallpaper shows
  through the sidebar and the title bar. On Windows 10 the window stays solid.
- VIRO follows Windows when you switch off its transparency or animation effects, or
  use a contrast theme.
- Settings stays in reach when the list of pages has to scroll.
- The list shows names and descriptions in full at the normal window size. Beside
  open details it shows one line of each. Long hardware readings show in full.
- A registry path that needs more than one line breaks after a backslash.
- Large counts have separators, such as 29,717 files.

### Fixed

- The keyboard keeps its place when a dialog or the details of a tweak close.
  Opened with a key, the details now take the focus.
- The window fits a small or strongly scaled screen. It used to open taller than
  the screen and could not be made lower than 600 pixels.
- The Overview no longer says "Reading" after a reading has failed.
- Startup no longer counts 0 programs while it still reads them.

### Removed

- The refusal of clearing standby memory. The Memory page offers it, unticked and
  never on a schedule, with its cost next to it: Windows reads the same files from
  disk again, and the PC can freeze for a moment. A smaller part, the standby list
  without priority, can run on a schedule when you tick it. Combining equal memory
  pages is now on the refused list instead.

## 0.0.3 - 2026-12-18

### Removed

- The Widgets policy. Windows 11 refused it, even from an administrator, and then
  refused to remove its empty key. It is now listed among the refused tweaks, with
  a new verdict for changes Windows blocks. Settings in Windows can still turn
  Widgets off. A Widgets change made with 0.0.1 or 0.0.2 can still be undone.

### Fixed

- Windows error messages no longer end in two periods.
- When VIRO cannot put a setting back, History says why, for example a key that
  Windows will not let it remove.

## 0.0.2 - 2026-12-18

### Changed

- GitHub Actions builds and publishes each release from a version tag, after the
  tests pass. The program does the same as 0.0.1.
- The README states the code signing policy.

## 0.0.1 - 2026-12-18

First test build.

### Added

- A privacy statement and terms of use, shown in both installers before you
  install. The installers also put the license next to `viro.exe`.
- Van Rave B. as the publisher in Installed apps.
- 158 tweaks with their effect, downside, risk, evidence and exact values, and a
  list of 46 popular tweaks VIRO refuses.
- Diagnostic data switches for Microsoft Edge, Firefox and Visual Studio.
- Cleanup of the Discord and Steam caches.
- Separate pages for Windows, Registry, Group Policy and Services tweaks, each with
  a button for the matching Windows tool.
- A review of every old and new value before a change, and a check after it.
- A history that can undo one change or all of them, also after a crash.
- Profiles: Balanced, Gaming, Competitive Gaming and Maximum Performance. Your own
  can be saved, exported and imported.
- Settings for each game, startup items, and removal of apps that came with
  Windows.
- A cleanup that scans first and shows the files.
- Hardware details, running programs, and the repair tools of Windows.
- Measurements before and after a change, with Intel's PresentMon.
- An administrator process that starts only when a change needs it.
- `viro.exe restore --all`, which undoes every change without the interface.
- NSIS and MSI installers, and a standalone executable.
