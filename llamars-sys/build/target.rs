//! Target triple and host environment detection.
//!
//! Resolves the active Cargo target triple plus a few derived properties used
//! across linking strategies (operating system family, library prefix/suffix
//! conventions).

#![allow(dead_code, reason = "populated incrementally during M1")]

use std::env;

#[derive(Debug, Clone)]
pub struct Target {
    pub triple: String,
    pub os: Os,
    pub arch: Arch,
    pub env: Env,
}

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub enum Os {
    Windows,
    Linux,
    MacOs,
    Ios,
    Android,
    Other,
}

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub enum Arch {
    X86_64,
    Aarch64,
    Other,
}

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub enum Env {
    Msvc,
    Gnu,
    Musl,
    Other,
}

impl Target {
    pub fn from_cargo_env() -> Self {
        let triple = env::var("TARGET").unwrap_or_default();
        let os = match env::var("CARGO_CFG_TARGET_OS").as_deref() {
            Ok("windows") => Os::Windows,
            Ok("linux") => Os::Linux,
            Ok("macos") => Os::MacOs,
            Ok("ios") => Os::Ios,
            Ok("android") => Os::Android,
            _ => Os::Other,
        };
        let arch = match env::var("CARGO_CFG_TARGET_ARCH").as_deref() {
            Ok("x86_64") => Arch::X86_64,
            Ok("aarch64") => Arch::Aarch64,
            _ => Arch::Other,
        };
        let env = match env::var("CARGO_CFG_TARGET_ENV").as_deref() {
            Ok("msvc") => Env::Msvc,
            Ok("gnu") => Env::Gnu,
            Ok("musl") => Env::Musl,
            _ => Env::Other,
        };
        Self {
            triple,
            os,
            arch,
            env,
        }
    }

    pub fn static_lib_name(&self, stem: &str) -> String {
        if self.os == Os::Windows && self.env == Env::Msvc {
            format!("{stem}.lib")
        } else {
            format!("lib{stem}.a")
        }
    }

    pub fn shared_lib_name(&self, stem: &str) -> String {
        match self.os {
            Os::Windows => format!("{stem}.dll"),
            Os::MacOs | Os::Ios => format!("lib{stem}.dylib"),
            _ => format!("lib{stem}.so"),
        }
    }

    pub fn cxx_stdlib(&self) -> Option<&'static str> {
        match (self.os, self.env) {
            (Os::Windows, Env::Msvc) => None,
            (Os::MacOs | Os::Ios, _) => Some("c++"),
            (Os::Android, _) => Some("c++_shared"),
            _ => Some("stdc++"),
        }
    }
}
