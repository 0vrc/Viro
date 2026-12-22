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

## Cleaning memory

A second process cleans memory. A list of names from the seven parts of memory is
the only message it understands.

- Without the scheduled task, one Windows prompt starts it, and it runs as long as
  VIRO does. That includes the time VIRO sits in the tray without a window.
- With the scheduled task, there is no prompt. The task runs the same process as
  SYSTEM, with all its rights, because Windows does not let a task limit them for
  that account. What limits the process is the one message it understands.
- The task has no trigger. Anyone who is signed in can start it. Only an
  administrator can change it.
- The process cleans only for a program that runs from VIRO's own file.
- VIRO makes the task only when it sits in Program Files and no normal program
  can change its file or its folder. It checks this when you switch the task on.
- Switching the task on or off is a change like any other, with a review, a place
  in History and an undo. Uninstalling VIRO removes the task, also when you keep
  your other changes.
- UAC stays as it is.

What is left: any program that runs on this PC, for you or for someone else who is
signed in, could put its own code into VIRO or change VIRO's settings file. Then it
can clean memory as often as it likes, also the parts that can freeze the PC for a
moment. It can also keep the task busy, so that VIRO cannot clean. Through this
process it can do nothing more.

## Known limit

Malware that already runs under your account could tamper with the interface and
ask the elevated copy for anything in the list above, such as switching off the
startup item of an antivirus. It could not use VIRO to run other commands.

The standalone program is weaker than the installed one. Other programs can
replace it, or put a library next to it, when it sits in one of your own folders.
Use the installer on a PC that you share.
