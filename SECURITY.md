# Security

## Report a vulnerability

Use **Report a vulnerability** on the repository's Security tab. Please do not
open a public issue.

## How administrator access works

- The interface always runs as a normal user. A second copy of `viro.exe` runs
  elevated only after you accept the Windows prompt. It ends with the interface,
  or after about 10 idle minutes.
- The two copies talk over a named pipe. Only SYSTEM and elevated
  administrators can open it, and the interface refuses any process it did not
  start. The elevated copy refuses to serve a different program file.
- Messages name things and never hold a registry path, a command or a value to
  write. They can name a tweak or cleanup place from VIRO's built-in list, one of
  seven repair tools, or a startup item.
- The elevated copy refuses to switch off Windows' own scheduled tasks and the
  Windows Security icon.
- It starts Intel's PresentMon only when the file has the published hash.

## Known limit

Malware that already runs under your account could tamper with the interface and
ask the elevated copy for anything in the list above, such as switching off the
startup item of an antivirus. It could not use VIRO to run other commands.

The standalone program is weaker than the installed one. Other programs can
replace it, or put a library next to it, when it sits in one of your own folders.
Use the installer on a PC that you share.
