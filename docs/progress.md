# Progress

| Phase | State |
|---|---|
| 0. Foundation | Built. Checks that need a disposable machine are open. |
| 1. Design and brand | Not started |
| 2. Engine | Not started |
| 3. Elevated worker | Connection only, from the phase 0 prototype |
| 4. First usable version | Not started |
| 5. Full tweak library | Not started |
| 6. System detection | Not started |
| 7. Apps and cleanup | Not started |
| 8. Measure | Prototype only |
| 9. Release 1.0 | Not started |

## Phase 0 prototypes

All results are from one PC with Windows 11 build 26300, on 17 December 2026.

| Question | Result |
|---|---|
| Can one program elevate itself and talk over a pipe in the release build? | Yes, from an elevated interface. The worker is reused, replaced after being killed, and ends with the interface. The path from a normal interface through the Windows prompt still needs a person to test it. |
| Is the pipe private? | Yes. A normal process gets access denied, and an unexpected elevated process is refused. `crates/viro-windows/tests/pipe.rs` covers both. |
| Can the uninstaller restore changes first? | The hook compiles into the installer. It has not been run. `tests/installer.ps1` runs it on a disposable machine. |
| Can the native title bar match the interface? | Yes on Windows 11. Windows 10 and Snap Layouts are not tested. |
| Can PresentMon measure frames without injection? | Yes. Version 2.6.1 recorded the desktop compositor at a median of 6.95 ms, which matches the 144 Hz display. It was started from an administrator terminal, not by the worker, and not with a game. |

## Open

- CI is written but has never run, because the repository is not on GitHub.
- The program icon is still the Tauri template's. Phase 1 replaces it.
- The identifier `com.vanrave.viro` names the data folders and becomes permanent
  at the first public release.
