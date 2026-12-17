/// What this launch of `viro.exe` is for. One executable has three roles.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Mode {
    Interface,
    Worker { pipe: String },
    RestoreAll,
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
            ["worker", "--pipe", pipe] if is_pipe_id(pipe) => Ok(Self::Worker {
                pipe: (*pipe).to_owned(),
            }),
            ["restore", "--all"] => Ok(Self::RestoreAll),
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

    #[test]
    fn restore_must_be_spelled_out() {
        assert_eq!(Mode::parse(&["restore", "--all"]), Ok(Mode::RestoreAll));
        assert_eq!(Mode::parse(&["restore"]), Err(UnknownArguments));
        assert_eq!(
            Mode::parse(&["restore", "--all", "x"]),
            Err(UnknownArguments)
        );
    }
}
