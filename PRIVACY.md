# Privacy

VIRO collects no data. It has no telemetry, analytics, crash reports, accounts or
ads.

This program will not transfer any information to other networked systems unless
specifically requested by the user or the person installing or operating it.

## What VIRO keeps on your PC

| What | Where |
|---|---|
| The old and new values of every setting VIRO changed, so it can undo them | `%LOCALAPPDATA%\VIRO\history.jsonl` and `%ProgramData%\VIRO\history.jsonl` |
| Your choices in the window, such as filters, the look and your own profiles | `%LOCALAPPDATA%\com.vanrave.viro` |
| Your choices for cleaning memory, the shortcut and the tray | `%LOCALAPPDATA%\com.vanrave.viro\memory.json` |
| The newest 100 memory cleans: when, what started each one, the memory in use before and after, the parts cleaned and why one failed | `%LOCALAPPDATA%\com.vanrave.viro\memory-cleans.json` |
| A profile you export | The file you choose |

None of it leaves your PC. The uninstaller keeps the history, so a later install can
still undo changes. Delete the two `VIRO` folders to remove it.

To remove the memory choices and the list of cleans, close VIRO with **Exit** on
its icon in the tray, next to the clock. Then delete `memory.json` and
`memory-cleans.json`.

## When something goes over the network

- **A link you click.** VIRO opens sources and documentation in your browser. The
  website then sees your visit as it would any other.
- **The installer, once.** If WebView2 is missing, the installer downloads it from
  Microsoft. Windows 10 and 11 normally have it already.

VIRO itself makes no connection. Its window may only talk to VIRO's own process.
The `connect-src` rule in `src-tauri/tauri.conf.json` sets that limit.

## Questions

Open an issue in the VIRO repository on GitHub.
