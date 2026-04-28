//! Top-level error type for xtask.

use std::fmt;
use std::io;
use std::process::ExitStatus;

#[derive(Debug)]
pub enum Error {
    UnknownCommand(String),
    InvalidArgs(String),
    Io(io::Error),
    CommandFailed { command: String, status: ExitStatus },
    WorkspaceNotFound,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownCommand(cmd) => write!(
                f,
                "unknown command `{cmd}`; run `cargo xtask help` for a list"
            ),
            Self::InvalidArgs(msg) => write!(f, "invalid arguments: {msg}"),
            Self::Io(err) => write!(f, "io error: {err}"),
            Self::CommandFailed { command, status } => {
                write!(f, "command `{command}` exited with {status}")
            }
            Self::WorkspaceNotFound => write!(
                f,
                "could not locate the workspace root (no Cargo.toml ancestor)"
            ),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(err) => Some(err),
            _ => None,
        }
    }
}

impl From<io::Error> for Error {
    fn from(value: io::Error) -> Self {
        Self::Io(value)
    }
}
