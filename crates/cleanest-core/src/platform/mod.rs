//! Thin, safe wrappers over the Windows APIs the engine needs.

pub mod com;
pub mod env;
pub mod files;
pub mod process;
pub mod reg;
pub mod runtime;
pub mod services;
pub mod shell;
pub mod tasks;

/// Encodes text as a null-terminated UTF-16 string.
pub(crate) fn wide(text: impl AsRef<std::ffi::OsStr>) -> Vec<u16> {
    use std::os::windows::ffi::OsStrExt;
    text.as_ref().encode_wide().chain([0]).collect()
}

/// Decodes a fixed-size buffer up to its terminator.
pub(crate) fn from_wide(buffer: &[u16]) -> String {
    let length = buffer.iter().position(|&c| c == 0).unwrap_or(buffer.len());
    String::from_utf16_lossy(&buffer[..length])
}
