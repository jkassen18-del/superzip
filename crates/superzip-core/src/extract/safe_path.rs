//! Turning untrusted archive entry names into safe relative paths.
//!
//! Archives are untrusted input. An entry name must never let a write land
//! outside the destination folder ("zip slip"). Names are checked here as
//! text; the extractor separately re-checks the real parent directory on
//! disk before each write, which also covers symlinks already present in
//! the destination.

use std::path::PathBuf;

/// Why an entry name was refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Unsafe {
    Empty,
    Absolute,
    ParentDir,
    NulByte,
    /// A character or name Windows cannot store safely (drive letters,
    /// alternate data streams, reserved device names, trailing dots).
    WindowsInvalid,
}

impl std::fmt::Display for Unsafe {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Unsafe::Empty => "empty path",
            Unsafe::Absolute => "absolute path",
            Unsafe::ParentDir => "path climbs out of the destination (..)",
            Unsafe::NulByte => "path contains a NUL byte",
            Unsafe::WindowsInvalid => "path is not valid on Windows",
        })
    }
}

/// Convert an archive entry name into a relative path made only of normal
/// components. Both `/` and `\` count as separators, because archives made
/// on Windows often use backslashes.
pub fn sanitize(name: &str) -> Result<PathBuf, Unsafe> {
    if name.contains('\0') {
        return Err(Unsafe::NulByte);
    }
    let unified = name.replace('\\', "/");
    if unified.starts_with('/') {
        return Err(Unsafe::Absolute);
    }
    // "C:foo", "C:/foo" and "//server/share" are absolute on Windows.
    let bytes = unified.as_bytes();
    if bytes.len() >= 2 && bytes[1] == b':' && bytes[0].is_ascii_alphabetic() {
        return Err(Unsafe::Absolute);
    }

    let mut out = PathBuf::new();
    for part in unified.split('/') {
        match part {
            "" | "." => continue,
            ".." => return Err(Unsafe::ParentDir),
            p => {
                if !windows_ok(p) {
                    return Err(Unsafe::WindowsInvalid);
                }
                out.push(p);
            }
        }
    }
    if out.as_os_str().is_empty() {
        return Err(Unsafe::Empty);
    }
    Ok(out)
}

/// On Windows, refuse components Windows would reinterpret. On other
/// platforms these names are legal and are kept.
fn windows_ok(part: &str) -> bool {
    if !cfg!(windows) {
        return true;
    }
    if part.ends_with('.') || part.ends_with(' ') {
        return false;
    }
    if part
        .chars()
        .any(|c| matches!(c, '<' | '>' | ':' | '"' | '|' | '?' | '*') || (c as u32) < 32)
    {
        return false;
    }
    let stem = part.split('.').next().unwrap_or("").to_ascii_uppercase();
    let reserved = matches!(
        stem.as_str(),
        "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
    ) || ((stem.starts_with("COM") || stem.starts_with("LPT"))
        && stem.len() == 4
        && stem.as_bytes()[3].is_ascii_digit());
    !reserved
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn keeps_normal_paths() {
        assert_eq!(sanitize("a/b/c.txt").unwrap(), Path::new("a/b/c.txt"));
        assert_eq!(sanitize("a\\b\\c.txt").unwrap(), Path::new("a/b/c.txt"));
        assert_eq!(sanitize("./a//b/./c").unwrap(), Path::new("a/b/c"));
        assert_eq!(sanitize("dir/").unwrap(), Path::new("dir"));
        assert_eq!(sanitize("..data/x").unwrap(), Path::new("..data/x"));
    }

    #[test]
    fn refuses_escapes() {
        assert_eq!(sanitize("../evil"), Err(Unsafe::ParentDir));
        assert_eq!(sanitize("a/../../evil"), Err(Unsafe::ParentDir));
        assert_eq!(sanitize("a\\..\\..\\evil"), Err(Unsafe::ParentDir));
        assert_eq!(sanitize("/etc/passwd"), Err(Unsafe::Absolute));
        assert_eq!(sanitize("\\Windows\\x"), Err(Unsafe::Absolute));
        assert_eq!(sanitize("\\\\server\\share\\x"), Err(Unsafe::Absolute));
        assert_eq!(sanitize("C:\\x"), Err(Unsafe::Absolute));
        assert_eq!(sanitize("c:x"), Err(Unsafe::Absolute));
        assert_eq!(sanitize("a\0b"), Err(Unsafe::NulByte));
        assert_eq!(sanitize(""), Err(Unsafe::Empty));
        assert_eq!(sanitize("./"), Err(Unsafe::Empty));
    }

    #[cfg(windows)]
    #[test]
    fn refuses_windows_specials() {
        assert_eq!(sanitize("a/CON"), Err(Unsafe::WindowsInvalid));
        assert_eq!(sanitize("com1.txt"), Err(Unsafe::WindowsInvalid));
        assert_eq!(sanitize("file.txt:stream"), Err(Unsafe::WindowsInvalid));
        assert_eq!(sanitize("trailing."), Err(Unsafe::WindowsInvalid));
        assert!(sanitize("console.txt").is_ok());
    }
}
