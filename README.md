# VIRO

VIRO is a free, open-source Windows optimizer for gaming and everyday use. It
targets Windows 10 22H2 and Windows 11, x64.

**Status: foundation build.** VIRO has no optimization features yet, and this
version changes no Windows settings. See [progress](docs/progress.md).

## What VIRO will hold to

- Every change shows its exact effect, its evidence and its downside first.
- The original value is saved before anything changes, so it can be undone.
- Tweaks without a source or a measurement are left out, and VIRO says why.
- Defender, Firewall and Windows Update are never disabled.
- No ads, accounts, telemetry or paid features.

## Build it

You need Windows, [Rust](https://rustup.rs) (stable, MSVC),
[Node.js](https://nodejs.org) 24 or later, and the Visual Studio C++ build tools.

```
npm ci
npm run tauri dev      # run in development
npm run tauri build    # build the program and both installers
```

`npm run tauri build` writes:

| File | Location |
|---|---|
| Standalone program | `target/release/viro.exe` |
| NSIS installer | `target/release/bundle/nsis/` |
| MSI installer | `target/release/bundle/msi/` |

The program needs the WebView2 runtime. Windows 11 includes it, and the
installers download it when it is missing.

## More

- [Architecture](docs/architecture.md)
- [Contributing](CONTRIBUTING.md)
- [Security](SECURITY.md)
- [Changelog](CHANGELOG.md)

## License

[GPL-3.0-or-later](LICENSE)
