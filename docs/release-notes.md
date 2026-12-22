# VIRO 0.0.4, test build

Free and open source Windows optimizer for Windows 10 22H2 and Windows 11, x64.
VIRO collects no data and makes no network connection. See `PRIVACY.md`.

**Use it on a test PC or a virtual machine.** VIRO applied and undid every tweak
that fits Windows 10 Home 22H2 in a virtual machine. On a Windows 11 laptop, seven
tweaks were applied and undone for real, not all of them.

GitHub Actions built these files from the tagged source. Before publishing them, it
applied and undid every tweak choice that fits a fresh Windows Server machine, and
installed and removed both installers there.

## What changed since 0.0.3

- A new look with glass, a light and a dark theme, and settings for the accent
  colour, transparency, blur, animations, density, font and text size.
- A Memory page that cleans memory when you ask, with a shortcut, above a limit or
  at an interval. VIRO does not promise that this makes a PC faster, and each part
  has its cost next to it.
- An icon in the tray. VIRO can close and minimise to it, and start with Windows.
- A scheduled task that cleans memory without a Windows prompt, only for VIRO in
  Program Files. `SECURITY.md` says what it can do.

Everything that runs by itself is off until you switch it on. Memory was cleaned for
real on Windows Server only, not yet on Windows 10 or 11.

## Which file

| File | For |
|---|---|
| `VIRO_0.0.4_x64-setup.exe` | Most people. The uninstaller offers to undo VIRO's changes first. |
| `VIRO_0.0.4_x64_en-US.msi` | Managed installs. Run `viro.exe restore --all` before you remove it. |
| `VIRO-standalone-x64.zip` | No installation. Unpack it and start `viro.exe`. |

## What is in it

- 157 tweaks on four pages: Windows, Registry, Group Policy and Services. Each
  shows its effect, downside, risk, evidence and the exact values it writes.
- A review before every change, a check after it, and a history with undo.
- Profiles, settings for each game, startup items, app removal, cleanup, the repair
  tools of Windows, and measurements before and after a change.
- A list of 47 popular tweaks VIRO refuses, with the reasons.

The files are not signed, so Windows SmartScreen warns about them. Compare the
SHA-256 values in `SHA256SUMS.txt` with your download.
