# VIRO

**Free and open source. No ads, no accounts, no data collection.**

VIRO is a Windows optimizer for gaming and everyday use. It runs on Windows 10
22H2 and Windows 11, x64. It is licensed under the GPL, version 3 or later.

**Status: 0.0.4, a test build.** VIRO applied and undid its tweaks on a real Windows 10
in a virtual machine. Windows 11 has not had that test yet, so do not use VIRO on
a PC you rely on. [Progress](docs/progress.md) lists what is tested and what is
not.

[Privacy](PRIVACY.md) and [terms of use](TERMS.md) are short. VIRO collects
nothing and makes no network connection.

## What it does

| Page | Purpose |
|---|---|
| Overview | Your hardware, what is worth a look, and what VIRO has changed |
| Windows | 72 settings that Windows, a power plan or a device has its own switch for |
| Registry | 16 settings that only the registry holds |
| Group Policy | 40 rules for the whole PC. Windows Home has no editor for these, so VIRO writes the same values itself. |
| Services | 29 choices for when background services start |
| Profiles | Balanced, Gaming, Competitive Gaming and Maximum Performance, or your own. Import and export as a file. |
| Games | The graphics card and fullscreen optimizations for each game |
| Startup | What starts with Windows, switched the way Task Manager does it |
| Apps | Removes apps that came with Windows, from a list of safe ones |
| Cleanup | Scans first, shows the files, then deletes only what you select. Covers temporary files, shader, browser, Discord and Steam caches, crash reports and old update downloads. |
| Memory | Cleans memory when you ask, with a shortcut or on a schedule |
| System | Hardware, running programs, and the repair tools of Windows |
| Measure | Records a game before and after a change, and says when there is no difference |
| History | Every change, with undo for one or all |

[Every tweak](docs/tweaks.md) lists its effect, downside, risk, evidence and the
exact values it writes. VIRO hides a tweak that your Windows version, edition or
hardware does not support, and can tell you why.

### Cleaning memory

The Memory page asks Windows to empty the parts of memory you tick. Windows fills
them again as programs need them, so each part has its cost next to it. VIRO does
not promise that cleaning makes anything faster.

- Three parts use calls that Microsoft documents, and start ticked. The other four
  use calls it does not document. They are marked and start unticked.
- **Modified page list** and **Standby list** can freeze the PC for a moment. They
  run only when you ask.
- The limit (85%), the interval (15 minutes), the shortcut (Ctrl + F1),
  notifications, starting with Windows, and closing or minimising to the tray are
  all off until you switch them on.
- VIRO has an icon in the tray, next to the clock, for as long as it runs.
- Cleaning needs administrator access. Windows asks once each time you run VIRO.
  VIRO in Program Files can make a scheduled task instead, and then there is no
  prompt. [Security](SECURITY.md) says what that task can do.
- Cleaning changes no setting. There is nothing to undo, and it is not in History.
  The page lists the newest 100 cleans.

## How it looks

| Overview | A tweak with its details |
|---|---|
| ![The Overview page, with one mark for each setting, the next steps and the hardware](docs/images/overview.png) | ![The list of tweaks beside the details of Game Mode, with its benefit and its downside](docs/images/tweak.png) |
| **The review, before anything changes** | **Appearance, in the light theme** |
| ![Eight changes with the old and the new value of each registry entry](docs/images/review.png) | ![Settings for the theme, the accent colour, transparency, blur, animations, density, font and text size](docs/images/settings.png) |

VIRO follows the theme of Windows. You can also pick a theme, one of ten accent
colours, the transparency, the blur, the animations, the density, the font and the
text size.

## What VIRO holds to

- You see the exact old and new value of every setting before anything changes.
- The old value is saved first, and undo returns exactly that value.
- Removing apps, deleting files and repair tools cannot be undone. VIRO says so
  before you start them.
- A tweak without a source is left out. VIRO lists the popular tweaks it refuses,
  with the reason.
- Defender, Firewall and Windows Update are never switched off.
- No ads, accounts, telemetry or paid features. VIRO sends nothing over the
  internet.

Expect small gains. Most tweaks help only in specific cases, and the Measure page
exists so that you can check instead of believe.

## Build it

You need Windows, [Rust](https://rustup.rs) (stable, MSVC),
[Node.js](https://nodejs.org) 24 or later, and the Visual Studio C++ build tools.

```
npm ci
npm run tauri build
```

| File | Location |
|---|---|
| Standalone program | `target/release/viro.exe` |
| NSIS installer | `target/release/bundle/nsis/` |
| MSI installer | `target/release/bundle/msi/` |

The program needs the WebView2 runtime. Windows 11 includes it, and the
installers download it when it is missing. To measure games with the standalone
program, put `src-tauri/resources/PresentMon.exe` in the same folder.

The files are not signed, so Windows SmartScreen warns about them. See
[Code signing policy](#code-signing-policy).

If VIRO itself does not start, `viro.exe restore --all` undoes its changes.
Windows asks for permission when some of them affect the whole PC. The NSIS
uninstaller offers this. The MSI cannot, so restore before you remove it. Both
remove VIRO's scheduled task and its start entry, also when you keep the rest.

## Code signing policy

Releases are not signed yet. VIRO is applying to SignPath Foundation for a free
code signing certificate. Until it is signed, compare each download with
`SHA256SUMS.txt` from the same release.

From 0.0.2 on, only files that GitHub Actions builds from a version tag in this
repository are released and, once approved, signed. No file built on a personal
PC is signed. Release 0.0.1 was built on the maintainer's PC.

| Role | Members |
|---|---|
| Committers and reviewers | Van Rave B. ([@0vrc](https://github.com/0vrc)) |
| Approvers | Van Rave B. ([@0vrc](https://github.com/0vrc)) |

Each signing request is approved by hand. Every member uses two-factor sign-in on
GitHub and SignPath. See [Privacy](PRIVACY.md) for what VIRO does with your data,
which is nothing.

## More

- [Architecture](docs/architecture.md)
- [Development](docs/development.md)
- [Contributing](CONTRIBUTING.md)
- [Security](SECURITY.md)
- [Changelog](CHANGELOG.md)

## License

[GPL-3.0-or-later](LICENSE). VIRO includes
[work by other people](THIRD-PARTY.txt), such as Intel's PresentMon.
