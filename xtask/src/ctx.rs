//! Workspace discovery and shared command-execution helpers.

use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use crate::error::Error;

/// Resolved workspace context. Computed once at the start of the run so every
/// task can reuse the same paths.
#[derive(Debug, Clone)]
pub struct Context {
    pub workspace_root: PathBuf,
}

impl Context {
    /// Walk upwards from the current working directory until a workspace
    /// `Cargo.toml` is located.
    pub fn detect() -> Result<Self, Error> {
        let cwd = std::env::current_dir()?;
        find_workspace_root(&cwd)
            .map(|workspace_root| Self { workspace_root })
            .ok_or(Error::WorkspaceNotFound)
    }

    /// Path to the `llamars-sys` crate inside the workspace.
    #[must_use]
    pub fn sys_dir(&self) -> PathBuf {
        self.workspace_root.join("llamars-sys")
    }

    /// Path to the committed bindings directory.
    #[must_use]
    pub fn bindings_dir(&self) -> PathBuf {
        self.sys_dir().join("src").join("bindings")
    }

    /// Run a `cargo` subcommand inside the workspace, inheriting the parent's
    /// stdout/stderr so the user sees real-time output.
    pub fn cargo<I, S>(&self, args: I) -> Result<(), Error>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<std::ffi::OsStr>,
    {
        self.cargo_with_env(args, std::iter::empty::<(&str, &str)>())
    }

    /// Like [`Context::cargo`], but with extra environment overrides.
    pub fn cargo_with_env<I, S, E, K, V>(&self, args: I, envs: E) -> Result<(), Error>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<std::ffi::OsStr>,
        E: IntoIterator<Item = (K, V)>,
        K: AsRef<std::ffi::OsStr>,
        V: AsRef<std::ffi::OsStr>,
    {
        let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
        let mut cmd = Command::new(&cargo);
        cmd.current_dir(&self.workspace_root)
            .stdout(Stdio::inherit())
            .stderr(Stdio::inherit())
            .args(args)
            .envs(envs);
        let displayed = format!(
            "{} {:?}",
            cargo.to_string_lossy(),
            cmd.get_args().collect::<Vec<_>>()
        );
        let status = cmd.status()?;
        if !status.success() {
            return Err(Error::CommandFailed {
                command: displayed,
                status,
            });
        }
        Ok(())
    }

    /// Run any external command inside the workspace and capture its output
    /// for inspection by the caller.
    pub fn capture(&self, program: &str, args: &[&str]) -> Result<Output, Error> {
        let output = Command::new(program)
            .current_dir(&self.workspace_root)
            .args(args)
            .output()?;
        if !output.status.success() {
            return Err(Error::CommandFailed {
                command: format!("{program} {}", args.join(" ")),
                status: output.status,
            });
        }
        Ok(output)
    }
}

fn find_workspace_root(start: &Path) -> Option<PathBuf> {
    let mut current = Some(start);
    while let Some(dir) = current {
        let candidate = dir.join("Cargo.toml");
        if candidate.is_file()
            && std::fs::read_to_string(&candidate)
                .ok()
                .is_some_and(|s| s.contains("[workspace]"))
        {
            return Some(dir.to_path_buf());
        }
        current = dir.parent();
    }
    None
}
