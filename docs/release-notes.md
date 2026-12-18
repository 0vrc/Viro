# VIRO 0.0.3, test build

Free and open source Windows optimizer for Windows 10 22H2 and Windows 11, x64.
VIRO collects no data and makes no network connection. See `PRIVACY.md`.

**Use it on a test PC or a virtual machine.** VIRO applied and undid every tweak
that fits Windows 10 Home 22H2 in a virtual machine. On a Windows 11 laptop, seven
tweaks were applied and undone for real, not all of them.

GitHub Actions built these files from the tagged source. Before publishing them, it
applied and undid every tweak choice that fits a fresh Windows Server machine, and
installed and removed both installers there.

## What changed since 0.0.2

- The Widgets policy is refused. Windows 11 blocked it, even from an administrator,
  and then blocked removing its empty key. Windows Settings can still turn Widgets
  off. A Widgets change made with 0.0.1 or 0.0.2 can still be undone in History.
- When VIRO cannot put a setting back, History says why.
- Windows error messages no longer end in two periods.

## Which file

| File | For |
|---|---|
| `VIRO_0.0.3_x64-setup.exe` | Most people. The uninstaller offers to undo VIRO's changes first. |
| `VIRO_0.0.3_x64_en-US.msi` | Managed installs. Run `viro.exe restore --all` before you remove it. |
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
