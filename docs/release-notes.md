# VIRO 0.0.1, test build

Free Windows optimizer for Windows 10 22H2 and Windows 11, x64.

**Use it on a test PC or a virtual machine.** Nobody has yet let VIRO write a
setting to a real Windows. The tests and a dry run cover everything up to that
last step.

## Which file

| File | For |
|---|---|
| `VIRO_0.0.1_x64-setup.exe` | Most people. The uninstaller offers to undo VIRO's changes first. |
| `VIRO_0.0.1_x64_en-US.msi` | Managed installs. Run `viro.exe restore --all` before you remove it. |
| `VIRO-standalone-x64.zip` | No installation. Unpack it and start `viro.exe`. |

## What is in it

- 155 tweaks on four pages: Windows, Registry, Group Policy and Services. Each
  shows its effect, downside, risk, evidence and the exact values it writes.
- A review before every change, a check after it, and a history with undo.
- Profiles, settings for each game, startup items, app removal, cleanup, the repair
  tools of Windows, and measurements before and after a change.
- A list of 29 popular tweaks VIRO refuses, with the reasons.

The files are not signed, so Windows SmartScreen warns about them. Compare the
SHA-256 values in `SHA256SUMS.txt` with your download.
