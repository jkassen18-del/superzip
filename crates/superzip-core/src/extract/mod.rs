//! Archive detection, listing, testing and extraction.
//!
//! Entry points: [`detect`], [`list`], [`test`] and [`extract`]. Every
//! format feeds entries through one [`Visitor`], so the safety rules in
//! [`Extractor`] apply to all formats the same way:
//!
//! * entry names are cleaned by [`safe_path::sanitize`];
//! * the real parent folder is re-checked to sit inside the destination;
//! * symlinks, hardlinks and special files are never created;
//! * refused entries are skipped and reported, not fatal.

mod formats;
pub mod safe_path;

use serde::Serialize;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

/// Archive formats superzip can read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Format {
    Zip,
    SevenZ,
    Tar,
    TarGz,
    TarBz2,
    TarXz,
    TarZst,
    Gz,
    Bz2,
    Xz,
    Zst,
    Cab,
    /// Detected but not yet supported (OFF-86 phase 2).
    Rar,
    /// Detected but not yet supported (OFF-86 phase 2).
    Iso,
}

impl Format {
    /// Whether this build can open the format.
    pub const fn supported(self) -> bool {
        !matches!(self, Format::Rar | Format::Iso)
    }
}

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("not a recognised archive")]
    UnknownFormat,
    #[error("{0:?} archives are not supported yet")]
    Unsupported(Format),
    #[error("this archive is encrypted: a password is required")]
    PasswordRequired,
    #[error("wrong password")]
    WrongPassword,
    #[error("the archive is damaged: {0}")]
    Corrupt(String),
    #[error("cancelled")]
    Cancelled,
    #[error(transparent)]
    Io(#[from] io::Error),
}

pub type Result<T> = std::result::Result<T, Error>;

/// Kind of an archive entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum EntryKind {
    File,
    Dir,
    /// Symlink or hardlink. Never created on disk.
    Link,
    /// Device, FIFO or other special entry. Never created on disk.
    Other,
}

/// One entry as listed in the archive.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Entry {
    /// Name exactly as stored in the archive (lossy UTF-8).
    pub name: String,
    pub kind: EntryKind,
    /// Uncompressed size, when the format records it.
    pub size: Option<u64>,
    /// Compressed size, when the format records it per entry.
    pub packed: Option<u64>,
    pub encrypted: bool,
}

/// What to do when a file already exists at the destination.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Overwrite {
    #[default]
    Replace,
    Skip,
    /// Write `name (1).ext`, `name (2).ext`, ...
    KeepBoth,
}

#[derive(Debug, Clone, Default)]
pub struct Options {
    pub password: Option<String>,
    pub overwrite: Overwrite,
}

/// Progress report passed to the callback.
#[derive(Debug, Clone, Serialize)]
pub struct Progress<'a> {
    /// Entry currently being processed.
    pub entry: &'a str,
    pub entries_done: u64,
    pub bytes_done: u64,
    /// Total uncompressed bytes, when known up front.
    pub bytes_total: Option<u64>,
}

/// Why an entry was not written.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Skipped {
    pub name: String,
    pub reason: String,
}

/// Result of [`extract`] or [`test`].
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Summary {
    pub files: u64,
    pub dirs: u64,
    pub bytes: u64,
    pub skipped: Vec<Skipped>,
    /// Paths written, relative to the destination.
    #[serde(skip)]
    pub written: Vec<PathBuf>,
}

/// Identify an archive by its content, not its extension.
pub fn detect(path: &Path) -> Result<Format> {
    formats::detect(path)
}

/// List entries without extracting.
pub fn list(path: &Path, password: Option<&str>) -> Result<Vec<Entry>> {
    let format = supported(detect(path)?)?;
    formats::list(format, path, password)
}

/// Decompress every entry without writing anything, verifying checksums
/// where the format has them.
pub fn test(
    path: &Path,
    password: Option<&str>,
    progress: &mut dyn FnMut(&Progress) -> bool,
) -> Result<Summary> {
    let format = supported(detect(path)?)?;
    let total = known_total(format, path, password);
    let mut v = Tester {
        progress,
        total,
        summary: Summary::default(),
        entries_done: 0,
    };
    formats::walk(format, path, password, &mut v)?;
    Ok(v.summary)
}

/// Extract into `dest`, creating it if needed.
pub fn extract(
    path: &Path,
    dest: &Path,
    options: &Options,
    progress: &mut dyn FnMut(&Progress) -> bool,
) -> Result<Summary> {
    let format = supported(detect(path)?)?;
    let password = options.password.as_deref();
    let total = known_total(format, path, password);
    fs::create_dir_all(dest)?;
    let mut v = Extractor {
        dest: dest.to_path_buf(),
        dest_canon: dest.canonicalize()?,
        overwrite: options.overwrite,
        progress,
        total,
        summary: Summary::default(),
        entries_done: 0,
        single_name: formats::single_stream_name(format, path),
    };
    formats::walk(format, path, password, &mut v)?;
    Ok(v.summary)
}

fn supported(f: Format) -> Result<Format> {
    if f.supported() {
        Ok(f)
    } else {
        Err(Error::Unsupported(f))
    }
}

/// Total size from the central directory, for formats that have one.
fn known_total(format: Format, path: &Path, password: Option<&str>) -> Option<u64> {
    if !matches!(format, Format::Zip | Format::SevenZ | Format::Cab) {
        return None;
    }
    let entries = formats::list(format, path, password).ok()?;
    Some(entries.iter().filter_map(|e| e.size).sum())
}

/// Receives entries from a format walker.
pub(crate) trait Visitor {
    /// `data` is the entry's content stream; `None` for entries without data.
    fn visit(&mut self, entry: &Entry, data: Option<&mut dyn Read>) -> Result<()>;
}

const CHUNK: usize = 64 * 1024;

/// Copy `src` to `dst`, reporting progress and honouring cancel.
fn pump(
    src: &mut dyn Read,
    dst: &mut dyn Write,
    name: &str,
    bytes_done: &mut u64,
    entries_done: u64,
    total: Option<u64>,
    progress: &mut dyn FnMut(&Progress) -> bool,
) -> Result<u64> {
    let mut buf = vec![0u8; CHUNK];
    let mut written = 0u64;
    loop {
        let n = match src.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => n,
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(classify_read_error(e)),
        };
        dst.write_all(&buf[..n])?;
        written += n as u64;
        *bytes_done += n as u64;
        let p = Progress {
            entry: name,
            entries_done,
            bytes_done: *bytes_done,
            bytes_total: total,
        };
        if !progress(&p) {
            return Err(Error::Cancelled);
        }
    }
    Ok(written)
}

/// Decoders report bad data and bad passwords as I/O errors.
fn classify_read_error(e: io::Error) -> Error {
    match e.kind() {
        io::ErrorKind::InvalidData | io::ErrorKind::UnexpectedEof => Error::Corrupt(e.to_string()),
        _ => Error::Io(e),
    }
}

struct Tester<'p> {
    progress: &'p mut dyn FnMut(&Progress) -> bool,
    total: Option<u64>,
    summary: Summary,
    entries_done: u64,
}

impl Visitor for Tester<'_> {
    fn visit(&mut self, entry: &Entry, data: Option<&mut dyn Read>) -> Result<()> {
        match (entry.kind, data) {
            (EntryKind::File, Some(r)) => {
                pump(
                    r,
                    &mut io::sink(),
                    &entry.name,
                    &mut self.summary.bytes,
                    self.entries_done,
                    self.total,
                    self.progress,
                )?;
                self.summary.files += 1;
            }
            (EntryKind::Dir, _) => self.summary.dirs += 1,
            _ => {}
        }
        self.entries_done += 1;
        Ok(())
    }
}

struct Extractor<'p> {
    dest: PathBuf,
    dest_canon: PathBuf,
    overwrite: Overwrite,
    progress: &'p mut dyn FnMut(&Progress) -> bool,
    total: Option<u64>,
    summary: Summary,
    entries_done: u64,
    /// Output name for single-stream formats (.gz, .xz, ...).
    single_name: Option<String>,
}

impl Extractor<'_> {
    fn skip(&mut self, name: &str, reason: impl Into<String>) {
        self.summary.skipped.push(Skipped {
            name: name.to_string(),
            reason: reason.into(),
        });
    }

    /// Create `rel`'s parent folders and confirm the real parent is inside
    /// the destination (defends against symlinks already on disk).
    fn prepare_parent(&self, full: &Path) -> std::result::Result<(), String> {
        let parent = full.parent().ok_or("no parent folder")?;
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        let canon = parent.canonicalize().map_err(|e| e.to_string())?;
        if !canon.starts_with(&self.dest_canon) {
            return Err("path resolves outside the destination".into());
        }
        Ok(())
    }

    /// Open the output file according to the overwrite rule.
    /// `Ok(None)` means skip this entry.
    fn open_output(&self, full: &Path) -> io::Result<Option<(File, PathBuf)>> {
        if let Ok(meta) = fs::symlink_metadata(full) {
            if meta.file_type().is_symlink() || meta.is_dir() {
                return Err(io::Error::other("a link or folder is in the way"));
            }
            match self.overwrite {
                Overwrite::Skip => return Ok(None),
                Overwrite::Replace => {
                    let f = OpenOptions::new().write(true).truncate(true).open(full)?;
                    return Ok(Some((f, full.to_path_buf())));
                }
                Overwrite::KeepBoth => {
                    for n in 1..10_000 {
                        let candidate = numbered(full, n);
                        match OpenOptions::new()
                            .write(true)
                            .create_new(true)
                            .open(&candidate)
                        {
                            Ok(f) => return Ok(Some((f, candidate))),
                            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
                            Err(e) => return Err(e),
                        }
                    }
                    return Err(io::Error::other("too many copies"));
                }
            }
        }
        let f = OpenOptions::new().write(true).create_new(true).open(full)?;
        Ok(Some((f, full.to_path_buf())))
    }
}

impl Visitor for Extractor<'_> {
    fn visit(&mut self, entry: &Entry, data: Option<&mut dyn Read>) -> Result<()> {
        self.entries_done += 1;
        let name = self
            .single_name
            .as_deref()
            .unwrap_or(&entry.name)
            .to_string();
        let rel = match safe_path::sanitize(&name) {
            Ok(r) => r,
            Err(why) => {
                self.skip(&entry.name, why.to_string());
                return Ok(());
            }
        };
        let full = self.dest.join(&rel);
        match entry.kind {
            EntryKind::Link => self.skip(&entry.name, "links are not extracted"),
            EntryKind::Other => self.skip(&entry.name, "special files are not extracted"),
            EntryKind::Dir => {
                if let Err(why) = self.prepare_parent(&full.join("_")) {
                    self.skip(&entry.name, why);
                } else {
                    self.summary.dirs += 1;
                }
            }
            EntryKind::File => {
                if let Err(why) = self.prepare_parent(&full) {
                    self.skip(&entry.name, why);
                    return Ok(());
                }
                let (mut out, path) = match self.open_output(&full) {
                    Ok(Some(x)) => x,
                    Ok(None) => {
                        self.skip(&entry.name, "already exists");
                        return Ok(());
                    }
                    Err(e) => {
                        self.skip(&entry.name, e.to_string());
                        return Ok(());
                    }
                };
                let mut empty = io::empty();
                let src: &mut dyn Read = match data {
                    Some(r) => r,
                    None => &mut empty,
                };
                let result = pump(
                    src,
                    &mut out,
                    &entry.name,
                    &mut self.summary.bytes,
                    self.entries_done,
                    self.total,
                    self.progress,
                )
                .and_then(|n| out.flush().map(|_| n).map_err(Error::from));
                drop(out);
                if let Err(e) = result {
                    // Never leave a half-written file behind.
                    let _ = fs::remove_file(&path);
                    return Err(e);
                }
                self.summary.files += 1;
                let rel_written = path.strip_prefix(&self.dest).unwrap_or(&path).to_path_buf();
                self.summary.written.push(rel_written);
            }
        }
        Ok(())
    }
}

fn numbered(path: &Path, n: u32) -> PathBuf {
    let stem = path
        .file_stem()
        .map(|s| s.to_string_lossy())
        .unwrap_or_default();
    let name = match path.extension() {
        Some(ext) => format!("{stem} ({n}).{}", ext.to_string_lossy()),
        None => format!("{stem} ({n})"),
    };
    path.with_file_name(name)
}

#[cfg(test)]
mod tests;
