//! Per-format readers. Each one turns an archive into a stream of
//! [`Entry`] values handed to a [`Visitor`]; no format writes to disk itself.

use super::{Entry, EntryKind, Error, Format, Result, Visitor};
use std::fs::File;
use std::io::{self, BufReader, Read, Seek, SeekFrom};
use std::path::Path;

// ---------------------------------------------------------------- detect

const ISO_MAGIC_OFFSET: u64 = 0x8001;

pub(super) fn detect(path: &Path) -> Result<Format> {
    let mut f = File::open(path)?;
    let mut head = [0u8; 512];
    let n = read_up_to(&mut f, &mut head)?;
    let head = &head[..n];

    let starts = |magic: &[u8]| head.starts_with(magic);
    if starts(b"PK\x03\x04") || starts(b"PK\x05\x06") || starts(b"PK\x07\x08") {
        return Ok(Format::Zip);
    }
    if starts(b"7z\xBC\xAF\x27\x1C") {
        return Ok(Format::SevenZ);
    }
    if starts(b"Rar!\x1A\x07") {
        return Ok(Format::Rar);
    }
    if starts(b"MSCF\0\0\0\0") {
        return Ok(Format::Cab);
    }
    if is_tar_header(head) {
        return Ok(Format::Tar);
    }
    if starts(&[0x1F, 0x8B]) {
        return Ok(if inner_is_tar(Format::Gz, path)? {
            Format::TarGz
        } else {
            Format::Gz
        });
    }
    if starts(b"BZh") {
        return Ok(if inner_is_tar(Format::Bz2, path)? {
            Format::TarBz2
        } else {
            Format::Bz2
        });
    }
    if starts(&[0xFD, b'7', b'z', b'X', b'Z', 0x00]) {
        return Ok(if inner_is_tar(Format::Xz, path)? {
            Format::TarXz
        } else {
            Format::Xz
        });
    }
    if starts(&[0x28, 0xB5, 0x2F, 0xFD]) {
        return Ok(if inner_is_tar(Format::Zst, path)? {
            Format::TarZst
        } else {
            Format::Zst
        });
    }
    let mut iso = [0u8; 5];
    if f.seek(SeekFrom::Start(ISO_MAGIC_OFFSET)).is_ok()
        && read_up_to(&mut f, &mut iso)? == 5
        && &iso == b"CD001"
    {
        return Ok(Format::Iso);
    }
    // Old (pre-POSIX) tar has no magic; trust the extension only for tar.
    if path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("tar"))
        && n >= 512
    {
        return Ok(Format::Tar);
    }
    Err(Error::UnknownFormat)
}

fn read_up_to(r: &mut dyn Read, buf: &mut [u8]) -> io::Result<usize> {
    let mut n = 0;
    while n < buf.len() {
        match r.read(&mut buf[n..]) {
            Ok(0) => break,
            Ok(k) => n += k,
            Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
            Err(e) => return Err(e),
        }
    }
    Ok(n)
}

/// POSIX/GNU tar headers carry "ustar" at offset 257.
fn is_tar_header(head: &[u8]) -> bool {
    head.len() >= 262 && &head[257..262] == b"ustar"
}

/// Decompress just the first block of a stream and look for a tar header.
fn inner_is_tar(stream: Format, path: &Path) -> Result<bool> {
    let mut r = decoder(stream, BufReader::new(File::open(path)?))?;
    let mut head = [0u8; 512];
    match read_up_to(&mut r, &mut head) {
        Ok(n) => Ok(is_tar_header(&head[..n])),
        // Damaged streams are reported later, when they are actually read.
        Err(_) => Ok(false),
    }
}

/// Streaming decoder for the single-stream compressors.
fn decoder<'a, R: Read + 'a>(stream: Format, r: R) -> Result<Box<dyn Read + 'a>> {
    Ok(match stream {
        Format::Gz | Format::TarGz => Box::new(flate2::read::MultiGzDecoder::new(r)),
        Format::Bz2 | Format::TarBz2 => Box::new(bzip2::read::MultiBzDecoder::new(r)),
        Format::Xz | Format::TarXz => Box::new(lzma_rust2::XzReader::new(r, true)),
        Format::Zst | Format::TarZst => Box::new(zstd::stream::read::Decoder::new(r)?),
        other => return Err(Error::Unsupported(other)),
    })
}

/// Output file name for single-stream formats: the archive name minus its
/// compression extension ("notes.txt.gz" gives "notes.txt").
pub(super) fn single_stream_name(format: Format, path: &Path) -> Option<String> {
    if !matches!(format, Format::Gz | Format::Bz2 | Format::Xz | Format::Zst) {
        return None;
    }
    let name = path.file_name()?.to_string_lossy().to_string();
    let lower = name.to_ascii_lowercase();
    for ext in [".gz", ".gzip", ".bz2", ".bzip2", ".xz", ".zst", ".zstd"] {
        if lower.ends_with(ext) && name.len() > ext.len() {
            return Some(name[..name.len() - ext.len()].to_string());
        }
    }
    Some(format!("{name}.out"))
}

// ---------------------------------------------------------------- list

pub(super) fn list(format: Format, path: &Path, password: Option<&str>) -> Result<Vec<Entry>> {
    match format {
        Format::Zip => zip_list(path),
        Format::SevenZ => sevenz_list(path, password),
        Format::Cab => cab_list(path),
        Format::Gz | Format::Bz2 | Format::Xz | Format::Zst => Ok(vec![Entry {
            name: single_stream_name(format, path).unwrap_or_default(),
            kind: EntryKind::File,
            size: None,
            packed: Some(std::fs::metadata(path)?.len()),
            encrypted: false,
        }]),
        _ => {
            // Tar has no index: walk the stream and collect headers.
            let mut c = Collector(Vec::new());
            walk(format, path, password, &mut c)?;
            Ok(c.0)
        }
    }
}

struct Collector(Vec<Entry>);

impl Visitor for Collector {
    fn visit(&mut self, entry: &Entry, _: Option<&mut dyn Read>) -> Result<()> {
        self.0.push(entry.clone());
        Ok(())
    }
}

// ---------------------------------------------------------------- walk

pub(super) fn walk(
    format: Format,
    path: &Path,
    password: Option<&str>,
    v: &mut dyn Visitor,
) -> Result<()> {
    match format {
        Format::Zip => zip_walk(path, password, v),
        Format::SevenZ => sevenz_walk(path, password, v),
        Format::Cab => cab_walk(path, v),
        Format::Tar => tar_walk(BufReader::new(File::open(path)?), v),
        Format::TarGz | Format::TarBz2 | Format::TarXz | Format::TarZst => {
            tar_walk(decoder(format, BufReader::new(File::open(path)?))?, v)
        }
        Format::Gz | Format::Bz2 | Format::Xz | Format::Zst => {
            let mut r = decoder(format, BufReader::new(File::open(path)?))?;
            let entry = Entry {
                name: single_stream_name(format, path).unwrap_or_default(),
                kind: EntryKind::File,
                size: None,
                packed: None,
                encrypted: false,
            };
            v.visit(&entry, Some(&mut r))
        }
        Format::Rar | Format::Iso => Err(Error::Unsupported(format)),
    }
}

// ---------------------------------------------------------------- zip

const S_IFMT: u32 = 0o170000;
const S_IFLNK: u32 = 0o120000;
const S_IFREG: u32 = 0o100000;
const S_IFDIR: u32 = 0o040000;

fn zip_kind(is_dir: bool, unix_mode: Option<u32>) -> EntryKind {
    if is_dir {
        return EntryKind::Dir;
    }
    match unix_mode.map(|m| m & S_IFMT) {
        None | Some(0) | Some(S_IFREG) => EntryKind::File,
        Some(S_IFDIR) => EntryKind::Dir,
        Some(S_IFLNK) => EntryKind::Link,
        Some(_) => EntryKind::Other,
    }
}

fn zip_open(path: &Path) -> Result<zip::ZipArchive<BufReader<File>>> {
    zip::ZipArchive::new(BufReader::new(File::open(path)?)).map_err(map_zip)
}

fn zip_list(path: &Path) -> Result<Vec<Entry>> {
    let mut za = zip_open(path)?;
    let mut out = Vec::with_capacity(za.len());
    for i in 0..za.len() {
        let f = za.by_index_raw(i).map_err(map_zip)?;
        out.push(Entry {
            name: f.name().map_err(map_zip)?.into_owned(),
            kind: zip_kind(f.is_dir(), f.unix_mode()),
            size: Some(f.size()),
            packed: Some(f.compressed_size()),
            encrypted: f.encrypted(),
        });
    }
    Ok(out)
}

fn zip_walk(path: &Path, password: Option<&str>, v: &mut dyn Visitor) -> Result<()> {
    let mut za = zip_open(path)?;
    for i in 0..za.len() {
        let (entry, encrypted) = {
            let f = za.by_index_raw(i).map_err(map_zip)?;
            let e = Entry {
                name: f.name().map_err(map_zip)?.into_owned(),
                kind: zip_kind(f.is_dir(), f.unix_mode()),
                size: Some(f.size()),
                packed: Some(f.compressed_size()),
                encrypted: f.encrypted(),
            };
            (e, f.encrypted())
        };
        if entry.kind != EntryKind::File {
            v.visit(&entry, None)?;
            continue;
        }
        let mut f = match (encrypted, password) {
            (true, None) => return Err(Error::PasswordRequired),
            (true, Some(pw)) => za.by_index_decrypt(i, pw.as_bytes()).map_err(map_zip)?,
            (false, _) => za.by_index(i).map_err(map_zip)?,
        };
        v.visit(&entry, Some(&mut f))?;
    }
    Ok(())
}

fn map_zip(e: zip::result::ZipError) -> Error {
    use zip::result::ZipError as Z;
    match e {
        Z::Io(e) => Error::Io(e),
        Z::InvalidPassword => Error::WrongPassword,
        Z::UnsupportedArchive(msg) if msg.to_ascii_lowercase().contains("password") => {
            Error::PasswordRequired
        }
        other => Error::Corrupt(other.to_string()),
    }
}

// ---------------------------------------------------------------- 7z

fn sevenz_open(
    path: &Path,
    password: Option<&str>,
) -> Result<sevenz_rust2::ArchiveReader<BufReader<File>>> {
    let pw = password
        .map(sevenz_rust2::Password::new)
        .unwrap_or_else(|| sevenz_rust2::Password::new(""));
    sevenz_rust2::ArchiveReader::new(BufReader::new(File::open(path)?), pw).map_err(map_7z)
}

fn sevenz_entry(e: &sevenz_rust2::ArchiveEntry) -> Entry {
    // p7zip stores the Unix mode in the high 16 bits when bit 0x8000 is set.
    let attrs = e.windows_attributes();
    let unix_mode = (attrs & 0x8000 != 0).then_some(attrs >> 16);
    let kind = if e.is_directory() {
        EntryKind::Dir
    } else {
        match unix_mode.map(|m| m & S_IFMT) {
            None | Some(0) | Some(S_IFREG) => EntryKind::File,
            Some(S_IFLNK) => EntryKind::Link,
            Some(S_IFDIR) => EntryKind::Dir,
            Some(_) => EntryKind::Other,
        }
    };
    Entry {
        name: e.name().to_string(),
        kind,
        size: Some(e.size()),
        packed: None,
        encrypted: false,
    }
}

fn sevenz_list(path: &Path, password: Option<&str>) -> Result<Vec<Entry>> {
    let r = sevenz_open(path, password)?;
    Ok(r.archive().files.iter().map(sevenz_entry).collect())
}

fn sevenz_walk(path: &Path, password: Option<&str>, v: &mut dyn Visitor) -> Result<()> {
    let mut r = sevenz_open(path, password)?;
    let mut failure: Option<Error> = None;
    let outcome = r.for_each_entries(|e, data| {
        let entry = sevenz_entry(e);
        let stream: Option<&mut dyn Read> = if e.has_stream() && entry.kind == EntryKind::File {
            Some(data)
        } else {
            None
        };
        match v.visit(&entry, stream) {
            Ok(()) => Ok(true),
            Err(err) => {
                failure = Some(err);
                Ok(false)
            }
        }
    });
    if let Some(err) = failure {
        return Err(match err {
            // A bad AES key surfaces as garbage data.
            Error::Corrupt(_) if password.is_some() => Error::WrongPassword,
            other => other,
        });
    }
    outcome.map_err(map_7z)
}

fn map_7z(e: sevenz_rust2::Error) -> Error {
    use sevenz_rust2::Error as E;
    match e {
        E::PasswordRequired => Error::PasswordRequired,
        E::MaybeBadPassword(_) => Error::WrongPassword,
        E::Io(e, _) => Error::Io(e),
        other => Error::Corrupt(other.to_string()),
    }
}

// ---------------------------------------------------------------- cab

fn cab_list(path: &Path) -> Result<Vec<Entry>> {
    let cab = cab::Cabinet::new(BufReader::new(File::open(path)?)).map_err(cab_err)?;
    let mut out = Vec::new();
    for folder in cab.folder_entries() {
        for file in folder.file_entries() {
            out.push(Entry {
                name: file.name().to_string(),
                kind: EntryKind::File,
                size: Some(u64::from(file.uncompressed_size())),
                packed: None,
                encrypted: false,
            });
        }
    }
    Ok(out)
}

fn cab_walk(path: &Path, v: &mut dyn Visitor) -> Result<()> {
    let entries = cab_list(path)?;
    let mut cab = cab::Cabinet::new(BufReader::new(File::open(path)?)).map_err(cab_err)?;
    for entry in entries {
        let mut r = cab.read_file(&entry.name).map_err(cab_err)?;
        v.visit(&entry, Some(&mut r))?;
    }
    Ok(())
}

fn cab_err(e: io::Error) -> Error {
    match e.kind() {
        io::ErrorKind::InvalidData | io::ErrorKind::UnexpectedEof => Error::Corrupt(e.to_string()),
        _ => Error::Io(e),
    }
}

// ---------------------------------------------------------------- tar

fn tar_walk<R: Read>(r: R, v: &mut dyn Visitor) -> Result<()> {
    let mut archive = tar::Archive::new(r);
    let entries = archive.entries().map_err(tar_err)?;
    for item in entries {
        let mut e = item.map_err(tar_err)?;
        use tar::EntryType as T;
        let kind = match e.header().entry_type() {
            T::Regular | T::Continuous => EntryKind::File,
            T::Directory => EntryKind::Dir,
            T::Symlink | T::Link => EntryKind::Link,
            _ => EntryKind::Other,
        };
        let entry = Entry {
            name: String::from_utf8_lossy(&e.path_bytes()).into_owned(),
            kind,
            size: Some(e.size()),
            packed: None,
            encrypted: false,
        };
        if kind == EntryKind::File {
            v.visit(&entry, Some(&mut e))?;
        } else {
            v.visit(&entry, None)?;
        }
    }
    Ok(())
}

fn tar_err(e: io::Error) -> Error {
    match e.kind() {
        io::ErrorKind::InvalidData | io::ErrorKind::UnexpectedEof | io::ErrorKind::Other => {
            Error::Corrupt(e.to_string())
        }
        _ => Error::Io(e),
    }
}
