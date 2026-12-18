# Changelog

This file follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and
versions follow [Semantic Versioning](https://semver.org).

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
