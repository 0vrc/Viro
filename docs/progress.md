# Progress

Last updated on 18 December 2026. Everything here was run on one laptop with
Windows 11 Pro build 26300, unless a line says otherwise.

| Phase | Built | Checked | Open |
|---|---|---|---|
| 0. Foundation | Yes | Build, pipe, title bar | CI has never run |
| 1. Design and brand | Yes | Screenshots at 960, 1200 and 1920 pixels, keyboard, contrast | Approval of the logo |
| 2. Engine | Yes | Interrupted at every step in tests | Real round trip in a virtual machine |
| 3. Elevated worker | Yes | Refuses foreign processes | Real round trip, the Windows prompt, a second administrator account |
| 4. First usable version | Yes | Whole flow in a dry run | Install, use and uninstall in a virtual machine |
| 5. Full library | Yes, 158 tweaks | Catalog rules, every policy against the definitions of Windows, every service default against the files Windows installs from | Round trip on each Windows release |
| 6. System | Yes | Values match Windows on this PC | Two more PCs |
| 7. Apps and cleanup | Yes | Junction attack and changed files in tests | Real removal and cleaning |
| 8. Measure | Yes | Identical runs give no change, a halved frame rate is found | A real game |
| 9. Release 1.0 | Partly | Licences, keyboard, high contrast | Signing, upgrade tests |

## What has never happened for real

VIRO has not written a single setting to a real Windows yet. The dry run and the
tests replace the last step, the write itself. Before a release, a disposable
machine must confirm these:

- Every tweak, startup item and game setting, applied and undone
- Restore points, app removal, the repair tools, cleaning and the Explorer restart
- Both installers, the uninstaller's restore question, and an upgrade
- The elevation prompt, accepted and declined, also with another person's password
- Anything on Windows 10

`round_trip` and `tests/installer.ps1` cover the first and third line, and CI runs
both once the repository is on GitHub. CI machines run Windows Server, so they do
not replace a test on Windows 10 and 11.

## Measured

| Question | Result |
|---|---|
| Does Measure find the right frame rate? | A window drawing at 144 Hz gave 144.0 FPS in 5 of 6 runs of the test and 143.9 in the other. Drawing every second frame gave 72.0. |
| Do identical runs give "No measurable change"? | Yes, for the average and the 1% low, with three runs on each side. |
| Does memory per program match Windows? | `svchost.exe` gave 108 MB, and the Windows counter gave 110 MB moments later. |
| Does undo return every tweak? | In a dry run, yes. 344 changes covered every choice of the 150 tweaks this PC supports. After undo, every reading matched the start. |
| How fast does it start? | The window of the release build appeared after 79 ms, the median of 7 runs. The first of them took 372 ms. |
| What does it use when idle? | 103 MB with the WebView2 processes, the median of 5 runs. VIRO itself uses 4 MB of it. In 15 seconds, all of them together used at most 78 ms of processor time. |
| Is the pipe private? | Yes. A normal process gets access denied, and an unexpected elevated process is refused. |

## Decisions that differ from the plan

- **No log files.** The history already records every change and its outcome, and
  errors appear where they happen.
- **No UI test framework.** The flows were driven in the real window with a script.
  Playwright would be worth adding once the repository has CI.
- **No `sysinfo` library.** It counted protected programs as using nothing.
- **Left out of the catalog.** Encrypted DNS, page file size, memory compression
  and processor idle states. They need a new kind of setting, or have no shown
  benefit. NVIDIA driver profiles are planned for after 1.0.
- **Four pages instead of one.** The plan had one list for every tweak. With 158
  of them, the page follows from what a tweak writes.
- **Left out after reading Hone, FPSTweaks, Adamx and HyperTune.** Overclocking,
  driver debloating, switching off processor security, and a fixed priority for
  games. Settings gives the reason for the ones VIRO refuses. AMD driver settings
  are missing because no AMD card was available to test them.
- **Second review of Hone 1.4 and FpsTweak, December 2026.** Added the Edge,
  Firefox and Visual Studio diagnostic data policies and the Discord and Steam
  caches. Refused 18 more, each with its reason in Settings. Office diagnostic
  data is left out because Office reads it only from a policy of the account,
  which the interface process cannot write. A thumbnail cache cleaner is left out
  because Explorer holds those files open.
- **Security settings are shown and never changed.** Memory Integrity costs some
  performance on some PCs. VIRO opens the Windows page for it.

## Before the first public release

- The identifier `com.vanrave.viro` names the data folders and becomes permanent.
- Nobody has checked whether the name VIRO is free to use as a trademark.
- The files are unsigned, so SmartScreen will warn.
