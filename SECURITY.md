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
- Messages can only name items from VIRO's built-in list.

## Known limit

Malware that already runs under your account could tamper with the interface and
ask the elevated copy to apply items from VIRO's list. It could not use VIRO to
run other commands. The standalone program is weaker than the installed one,
because other programs can replace a file in your own folders.
