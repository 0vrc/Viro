# VIRO 0.0.2, test build

Free and open source Windows optimizer for Windows 10 22H2 and Windows 11, x64.
VIRO collects no data and makes no network connection. See `PRIVACY.md`.

**Use it on a test PC or a virtual machine.** VIRO applied and undid every tweak
that fits Windows 10 Home 22H2 in a virtual machine. It has not done so on
Windows 11 yet.

GitHub Actions built these files from the tagged source. Before publishing them, it
applied and undid 162 tweak choices and installed and removed both installers on a
fresh Windows Server machine. The program does the same as 0.0.1, which was built
on a personal PC.

## Which file

| File | For |
|---|---|
| `VIRO_0.0.2_x64-setup.exe` | Most people. The uninstaller offers to undo VIRO's changes first. |
| `VIRO_0.0.2_x64_en-US.msi` | Managed installs. Run `viro.exe restore --all` before you remove it. |
| `VIRO-standalone-x64.zip` | No installation. Unpack it and start `viro.exe`. |

## What is in it

- 158 tweaks on four pages: Windows, Registry, Group Policy and Services. Each
  shows its effect, downside, risk, evidence and the exact values it writes.
- A review before every change, a check after it, and a history with undo.
- Profiles, settings for each game, startup items, app removal, cleanup, the repair
  tools of Windows, and measurements before and after a change.
- A list of 46 popular tweaks VIRO refuses, with the reasons.

The files are not signed, so Windows SmartScreen warns about them. Compare the
SHA-256 values in `SHA256SUMS.txt` with your download.
