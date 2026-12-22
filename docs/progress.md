# Progress

Last updated on 22 December 2026. Everything here was run on one laptop with
Windows 11 Pro build 26300, unless a line says otherwise.

| Phase | Built | Checked | Open |
|---|---|---|---|
| 0. Foundation | Yes | Build, pipe, title bar, CI on GitHub | |
| 1. Design and brand | Yes, redesigned | Pictures of every page in both themes and six sizes, keyboard, screen reader names, contrast of every colour | Approval of the icon and the look, and the look on Windows 10 |
| 2. Engine | Yes | Interrupted at every step in tests, round trip on Windows 10 | Round trip on Windows 11 |
| 3. Elevated worker | Yes | Refuses foreign processes, prompt declined and accepted | A second administrator account |
| 4. First usable version | Yes | Install, use, update and uninstall on Windows 10 | The same on Windows 11 |
| 5. Full library | Yes, 157 tweaks | Catalog rules, every policy against the definitions of Windows, every service default against the files Windows installs from | Round trip on Windows 11 |
| 6. System | Yes | Values match Windows on this PC | Two more PCs |
| 7. Apps and cleanup | Yes | Junction attack and changed files in tests, real removal and cleaning on Windows 10 | |
| 8. Measure | Yes | Identical runs give no change, a halved frame rate is found | A real game |
| 9. Release 1.0 | Partly | Licences, keyboard, high contrast | Signing |

## Redesign

The interface has a new look with glass, a light and a dark theme, and settings for
both. It was released in 0.0.4. No feature was removed.
[Redesign](redesign.md) has the phases, the evidence, the speed and the checklist of
every feature.

## Memory

A page that cleans memory by hand, on a schedule or with a shortcut, and an icon in the
tray. It was released in 0.0.4.

| Phase | Built | Checked | Open |
|---|---|---|---|
| 1. Engine | Yes | Every part cleaned for real on Windows Server | Windows 10 and 11 |
| 2. Permission | Yes | On Windows Server, an account without administrator rights cleaned through the task and could do nothing else. Undo removed the task. | Windows 10 and 11 |
| 3. Background | Yes | Tray, shortcut and schedule in a dry run. Both installers with VIRO in the tray, on Windows Server. | A real sign-in |
| 4. Page | Yes | Every control by mouse and keyboard in a dry run, both themes, 960 to 1920 pixels | |
| 5. Test and document | Yes | Every check on GitHub | |

## Tested for real

On 18 December 2026 VIRO ran in a virtual machine with Windows 10 Home 22H2, build
19045.3803. These wrote real settings:

| Test | Result |
|---|---|
| `round_trip` | 134 choices applied and undone. 33 tweaks skipped, most because they need Windows 11. |
| Copies of the registry, services, power plan, tasks, DNS and adapter settings, before and after | Equal in every place VIRO writes |
| Changes, undo and "Undo everything" in the window | The registry followed each one |
| Windows permission prompt | Declined: nothing changed and the choice stayed. Accepted: one prompt lasted for the session. |
| Restore point | Windows lists it. VIRO says so when System Protection is off. |
| NSIS and MSI | Install, `restore --all` and uninstall pass. An update keeps the changes, also with VIRO open. |
| Restore question when uninstalling | No keeps the settings, Yes puts them back |
| Cleanup | Removed old files and caches. Cookies, new files and a file behind a junction stayed. |
| Startup items | One entry switched off as Task Manager does it, then returned to no value |
| App removal | Tips and 3D Viewer were removed |
| Repair tools | Every tool ran, with the Explorer restart, except the Windows image repair. Windows refused to remove replaced updates, because an update was waiting. |

The tests found four faults, which are fixed. VIRO continued after the restore point
was declined. An update failed while the administrator process ran. Undo left
`DelayedAutostart = 0` on seven services. The drive tool reported success for a
drive Windows could not optimize.

On the same day, release 0.0.2 was installed on this Windows 11 laptop, build 26300,
after a restore point. Seven tweaks were applied in the window, one from each kind of
setting, and then undone with "Undo everything".

| Test | Result |
|---|---|
| Install | The setup put VIRO in Program Files. Installed apps lists Van Rave B. as the publisher. |
| Six of seven tweaks | Applied, checked and undone: transparency, fast startup, PCI Express power saving, the classic right-click menu, the Recall policy and the Maps service |
| Copies of the policies, services, power plan and the account's classes, before and after | Equal, apart from one empty key |
| Widgets policy | Windows refused the write with "Access is denied", although the administrator process has full control of the key. Undo was refused the same way. VIRO had created `HKLM\SOFTWARE\Policies\Microsoft\Dsh` and could not remove it. Windows' own `reg.exe`, run as administrator, could not delete the empty key either. The likely cause is Windows' UserChoice Protection Driver, which runs here. This is not confirmed. |
| Restore point | Windows kept the one made minutes before, and VIRO said so |
| GitHub Actions on Windows Server | 162 choices applied and undone, and both installers pass |

## Still open

- The new look has not run on Windows 10, on a weaker graphics card, or on a screen
  that Windows scales. Scaling was tested inside the web view and in a window that
  did not fit its screen.
- Since the redesign, changes were applied for real only on GitHub's Windows Server.
  It applied and undid 161 choices on 22 December 2026.
- Memory was not cleaned for real on Windows 10 or 11. Starting at a real sign-in was
  not tried either. The effect of cleaning the registry cache could not be measured.
- One time, the window stayed open and black after a script closed it while a person
  was also clicking in VIRO. The cause is unknown. In 56 further closes it did not
  come back, but one of those had not finished after 4 seconds. Closing twice at
  almost the same moment, 16 times on Windows 11, did not cause it either.
- The Widgets policy is now refused. VIRO still creates the keys a setting needs
  before writing it, so another protected key could leave an empty key behind. History
  now names such a key.
- Windows 11 has had seven tweaks applied for real, not a full round trip. The 33
  tweaks skipped on Windows 10 are untested.
- Not tried for real: game settings, the Windows image repair, a capture of a real
  game, a second administrator's password, and changes after a restart of Windows.

## Measured

| Question | Result |
|---|---|
| Does Measure find the right frame rate? | A window drawing at 144 Hz gave 144.0 FPS in 5 of 6 runs of the test and 143.9 in the other. Drawing every second frame gave 72.0. |
| Do identical runs give "No measurable change"? | Yes, for the average and the 1% low, with three runs on each side. |
| Does memory per program match Windows? | `svchost.exe` gave 108 MB, and the Windows counter gave 110 MB moments later. |
| Does undo return every tweak? | In a dry run, yes. 344 changes covered every choice of the 150 tweaks this PC supports. After undo, every reading matched the start. |
| How fast does it start? | The window of the release build appeared after 102 ms, the median of 5 runs. Version 0.0.3 took 103 ms in the same test. |
| What does it use when idle? | 117 MB with the WebView2 processes, the median of 5 runs. VIRO itself uses 6 MB of it. WebView2 works for about 35 seconds after a start. After that, all of them together use at most 1 ms of processor time in 5 seconds. |
| Is the pipe private? | Yes. A normal process gets access denied, and an unexpected elevated process is refused. |

## Decisions that differ from the plan

- **No log files.** The history already records every change and its outcome, and
  errors appear where they happen.
- **No UI test framework.** The flows were driven in the real window with a script.
  Playwright would be worth adding once the repository has CI.
- **No `sysinfo` library.** It counted protected programs as using nothing.
- **Glass instead of black and white.** The first design had no colour, no blur and no
  light theme. The Graphite accent stays close to it.
- **Left out of the catalog.** Encrypted DNS, page file size, memory compression
  and processor idle states. They need a new kind of setting, or have no shown
  benefit. NVIDIA driver profiles are planned for after 1.0.
- **Four pages instead of one.** The plan had one list for every tweak. With 157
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
