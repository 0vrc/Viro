/// What Windows adds when it starts VIRO as someone signs in.
pub const STARTUP: &str = "--startup";

/// What this launch of `viro.exe` is for. One executable has all these roles.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Mode {
    Interface,
    /// Windows started VIRO as someone signed in.
    Startup,
    Worker {
        pipe: String,
    },
    /// Cleans memory, as administrator or as SYSTEM, and can do nothing else.
    Memory {
        pipe: String,
    },
    RestoreAll,
    /// Removes the entries VIRO made for itself. The uninstallers use it, also
    /// when someone keeps the other changes.
    RestoreOwn,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("unknown arguments. Usage: viro.exe, or viro.exe restore --all")]
pub struct UnknownArguments;

impl Mode {
    /// Reads the arguments that follow the program name.
    pub fn parse<S: AsRef<str>>(args: &[S]) -> Result<Self, UnknownArguments> {
        let args: Vec<&str> = args.iter().map(AsRef::as_ref).collect();
        match args.as_slice() {
            [] => Ok(Self::Interface),
            [STARTUP] => Ok(Self::Startup),
            ["worker", "--pipe", pipe] if is_pipe_id(pipe) => Ok(Self::Worker {
                pipe: (*pipe).to_owned(),
            }),
            ["memory", "--pipe", pipe] if is_pipe_id(pipe) => Ok(Self::Memory {
                pipe: (*pipe).to_owned(),
            }),
            ["restore", "--all"] => Ok(Self::RestoreAll),
            ["restore", "--own"] => Ok(Self::RestoreOwn),
            _ => Err(UnknownArguments),
        }
    }
}

/// A pipe id is the hex form of a GUID, so it can never name another path.
fn is_pipe_id(id: &str) -> bool {
    id.len() == 32 && id.bytes().all(|b| b.is_ascii_hexdigit())
}

#[cfg(test)]
mod tests {
    use super::*;

    const ID: &str = "0123456789abcdef0123456789ABCDEF";

    #[test]
    fn no_arguments_opens_the_interface() {
        assert_eq!(Mode::parse::<&str>(&[]), Ok(Mode::Interface));
    }

    #[test]
    fn worker_needs_a_valid_pipe_id() {
        assert_eq!(
            Mode::parse(&["worker", "--pipe", ID]),
            Ok(Mode::Worker { pipe: ID.into() })
        );
        for bad in ["", "abc", r"..\..\evil", "0123456789abcdef0123456789ABCDEG"] {
            assert_eq!(
                Mode::parse(&["worker", "--pipe", bad]),
                Err(UnknownArguments)
            );
        }
        assert_eq!(Mode::parse(&["worker"]), Err(UnknownArguments));
    }

    /// Anyone who is signed in can start the scheduled task and choose the text
    /// after `--pipe`, so nothing there may lead to another mode.
    #[test]
    fn the_memory_task_can_be_nothing_else() {
        let start = |pipe: &str| {
            let line = format!("memory --pipe {pipe}");
            Mode::parse(&line.split(' ').collect::<Vec<_>>())
        };
        assert_eq!(start(ID), Ok(Mode::Memory { pipe: ID.into() }));
        for bad in ["", "x", "restore --all", r"..\evil"] {
            assert_eq!(start(bad), Err(UnknownArguments), "{bad}");
            assert_eq!(
                start(&format!("{ID} {bad}")),
                Err(UnknownArguments),
                "{bad}"
            );
        }
    }

    #[test]
    fn windows_starts_viro_with_one_argument() {
        assert_eq!(Mode::parse(&["--startup"]), Ok(Mode::Startup));
        assert_eq!(Mode::parse(&["--startup", "x"]), Err(UnknownArguments));
    }

    #[test]
    fn restore_must_be_spelled_out() {
        assert_eq!(Mode::parse(&["restore", "--all"]), Ok(Mode::RestoreAll));
        assert_eq!(Mode::parse(&["restore", "--own"]), Ok(Mode::RestoreOwn));
        assert_eq!(Mode::parse(&["restore"]), Err(UnknownArguments));
        assert_eq!(
            Mode::parse(&["restore", "--all", "x"]),
            Err(UnknownArguments)
        );
    }
}
