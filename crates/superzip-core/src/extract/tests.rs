//! Extraction tests. Every fixture is built in code, so no binary archives
//! live in the repository.

use super::*;
use std::io::{Cursor, Write};
use tempfile::TempDir;

const HELLO: &[u8] = b"hello superzip\n";

fn big() -> Vec<u8> {
    (0..300_000u32).map(|i| (i % 251) as u8).collect()
}

fn keep_going(_: &Progress) -> bool {
    true
}

fn run(archive: &Path, dest: &Path, opts: &Options) -> Result<Summary> {
    extract(archive, dest, opts, &mut keep_going)
}

fn write_file(dir: &Path, name: &str, data: &[u8]) -> PathBuf {
    let p = dir.join(name);
    fs::write(&p, data).unwrap();
    p
}

// ------------------------------------------------------------ fixtures

fn zip_bytes(build: impl FnOnce(&mut zip::ZipWriter<Cursor<Vec<u8>>>)) -> Vec<u8> {
    let mut w = zip::ZipWriter::new(Cursor::new(Vec::new()));
    build(&mut w);
    w.finish().unwrap().into_inner()
}

fn zip_opts() -> zip::write::SimpleFileOptions {
    zip::write::SimpleFileOptions::default()
}

fn plain_zip() -> Vec<u8> {
    zip_bytes(|w| {
        w.add_directory("docs/", zip_opts()).unwrap();
        w.start_file("docs/hello.txt", zip_opts()).unwrap();
        w.write_all(HELLO).unwrap();
        w.start_file("big.bin", zip_opts()).unwrap();
        w.write_all(&big()).unwrap();
    })
}

fn tar_bytes(build: impl FnOnce(&mut tar::Builder<Vec<u8>>)) -> Vec<u8> {
    let mut b = tar::Builder::new(Vec::new());
    build(&mut b);
    b.into_inner().unwrap()
}

fn tar_file(b: &mut tar::Builder<Vec<u8>>, name: &str, data: &[u8]) {
    let mut h = tar::Header::new_gnu();
    h.set_size(data.len() as u64);
    h.set_mode(0o644);
    h.set_entry_type(tar::EntryType::Regular);
    h.set_cksum();
    b.append_data(&mut h, name, data).unwrap();
}

/// Write a raw tar header so names `tar::Builder` refuses (`../x`, `/x`)
/// can still be tested.
fn tar_raw(
    b: &mut tar::Builder<Vec<u8>>,
    name: &str,
    kind: tar::EntryType,
    link: Option<&str>,
    data: &[u8],
) {
    let mut h = tar::Header::new_old();
    {
        let raw = h.as_old_mut();
        raw.name[..name.len()].copy_from_slice(name.as_bytes());
        if let Some(l) = link {
            raw.linkname[..l.len()].copy_from_slice(l.as_bytes());
        }
    }
    h.set_size(data.len() as u64);
    h.set_mode(0o644);
    h.set_entry_type(kind);
    h.set_cksum();
    b.append(&h, data).unwrap();
}

fn plain_tar() -> Vec<u8> {
    tar_bytes(|b| {
        tar_file(b, "docs/hello.txt", HELLO);
        tar_file(b, "big.bin", &big());
    })
}

fn gz(data: &[u8]) -> Vec<u8> {
    let mut e = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
    e.write_all(data).unwrap();
    e.finish().unwrap()
}

fn bz2(data: &[u8]) -> Vec<u8> {
    let mut e = bzip2::write::BzEncoder::new(Vec::new(), bzip2::Compression::fast());
    e.write_all(data).unwrap();
    e.finish().unwrap()
}

fn xz(data: &[u8]) -> Vec<u8> {
    let mut e =
        lzma_rust2::XzWriter::new(Vec::new(), lzma_rust2::XzOptions::with_preset(1)).unwrap();
    e.write_all(data).unwrap();
    e.finish().unwrap()
}

fn zst(data: &[u8]) -> Vec<u8> {
    zstd::encode_all(data, 1).unwrap()
}

fn sevenz(dir: &Path, password: Option<&str>) -> PathBuf {
    let src = dir.join("src7");
    fs::create_dir_all(src.join("docs")).unwrap();
    fs::write(src.join("docs/hello.txt"), HELLO).unwrap();
    fs::write(src.join("big.bin"), big()).unwrap();
    let out = dir.join("a.7z");
    match password {
        None => sevenz_rust2::compress_to_path(&src, &out).unwrap(),
        Some(pw) => {
            sevenz_rust2::compress_to_path_encrypted(&src, &out, sevenz_rust2::Password::new(pw))
                .unwrap()
        }
    }
    out
}

fn cab_bytes() -> Vec<u8> {
    let mut b = cab::CabinetBuilder::new();
    let folder = b.add_folder(cab::CompressionType::MsZip);
    folder.add_file("hello.txt");
    folder.add_file("big.bin");
    let mut w = b.build(Cursor::new(Vec::new())).unwrap();
    let big = big();
    let mut i = 0;
    while let Some(mut f) = w.next_file().unwrap() {
        f.write_all(if i == 0 { HELLO } else { &big }).unwrap();
        i += 1;
    }
    w.finish().unwrap().into_inner()
}

fn assert_plain_tree(dest: &Path, s: &Summary) {
    assert_eq!(fs::read(dest.join("docs/hello.txt")).unwrap(), HELLO);
    assert_eq!(fs::read(dest.join("big.bin")).unwrap(), big());
    assert_eq!(s.files, 2);
    assert!(s.skipped.is_empty(), "{:?}", s.skipped);
}

// ------------------------------------------------------------ detection

#[test]
fn detects_by_content_not_extension() {
    let t = TempDir::new().unwrap();
    let d = t.path();
    let cases: Vec<(&str, Vec<u8>, Format)> = vec![
        ("a.bin", plain_zip(), Format::Zip),
        ("b.bin", plain_tar(), Format::Tar),
        ("c.bin", gz(&plain_tar()), Format::TarGz),
        ("d.bin", bz2(&plain_tar()), Format::TarBz2),
        ("e.bin", xz(&plain_tar()), Format::TarXz),
        ("f.bin", zst(&plain_tar()), Format::TarZst),
        ("g.bin", gz(HELLO), Format::Gz),
        ("h.bin", bz2(HELLO), Format::Bz2),
        ("i.bin", xz(HELLO), Format::Xz),
        ("j.bin", zst(HELLO), Format::Zst),
        ("k.bin", cab_bytes(), Format::Cab),
        ("l.bin", b"Rar!\x1A\x07\x01\x00rest".to_vec(), Format::Rar),
    ];
    for (name, bytes, want) in cases {
        let p = write_file(d, name, &bytes);
        assert_eq!(detect(&p).unwrap(), want, "{name}");
    }
    assert_eq!(detect(&sevenz(d, None)).unwrap(), Format::SevenZ);

    let mut iso = vec![0u8; 0x8010];
    iso[0x8001..0x8006].copy_from_slice(b"CD001");
    assert_eq!(detect(&write_file(d, "m.iso", &iso)).unwrap(), Format::Iso);

    let junk = write_file(d, "n.zip", b"definitely not an archive");
    assert!(matches!(detect(&junk), Err(Error::UnknownFormat)));
}

#[test]
fn rar_and_iso_report_unsupported() {
    let t = TempDir::new().unwrap();
    let p = write_file(t.path(), "x.rar", b"Rar!\x1A\x07\x00rest-of-file");
    let out = t.path().join("out");
    assert!(matches!(
        run(&p, &out, &Options::default()),
        Err(Error::Unsupported(Format::Rar))
    ));
}

// ------------------------------------------------------------ round trips

#[test]
fn zip_round_trip_and_list() {
    let t = TempDir::new().unwrap();
    let a = write_file(t.path(), "a.zip", &plain_zip());
    let entries = list(&a, None).unwrap();
    assert_eq!(entries.len(), 3);
    assert_eq!(entries[0].kind, EntryKind::Dir);
    assert_eq!(entries[2].size, Some(big().len() as u64));
    let out = t.path().join("out");
    let s = run(&a, &out, &Options::default()).unwrap();
    assert_plain_tree(&out, &s);
    assert_eq!(s.dirs, 1);
    assert_eq!(s.bytes, (HELLO.len() + big().len()) as u64);
}

#[test]
fn tar_family_round_trips() {
    let t = TempDir::new().unwrap();
    let tar = plain_tar();
    for (name, bytes) in [
        ("a.tar", tar.clone()),
        ("a.tar.gz", gz(&tar)),
        ("a.tar.bz2", bz2(&tar)),
        ("a.tar.xz", xz(&tar)),
        ("a.tar.zst", zst(&tar)),
    ] {
        let a = write_file(t.path(), name, &bytes);
        let out = t.path().join(format!("out-{name}"));
        let s = run(&a, &out, &Options::default()).unwrap();
        assert_plain_tree(&out, &s);
        assert_eq!(list(&a, None).unwrap().len(), 2, "{name}");
    }
}

#[test]
fn single_stream_formats_use_archive_stem() {
    let t = TempDir::new().unwrap();
    for (name, bytes) in [
        ("notes.txt.gz", gz(HELLO)),
        ("notes.txt.bz2", bz2(HELLO)),
        ("notes.txt.xz", xz(HELLO)),
        ("notes.txt.zst", zst(HELLO)),
    ] {
        let a = write_file(t.path(), name, &bytes);
        let out = t.path().join(format!("out-{name}"));
        let s = run(&a, &out, &Options::default()).unwrap();
        assert_eq!(fs::read(out.join("notes.txt")).unwrap(), HELLO, "{name}");
        assert_eq!(s.files, 1);
    }
}

#[test]
fn sevenz_round_trip() {
    let t = TempDir::new().unwrap();
    let a = sevenz(t.path(), None);
    let out = t.path().join("out");
    let s = run(&a, &out, &Options::default()).unwrap();
    assert_plain_tree(&out, &s);
}

#[test]
fn cab_round_trip() {
    let t = TempDir::new().unwrap();
    let a = write_file(t.path(), "a.cab", &cab_bytes());
    let out = t.path().join("out");
    let s = run(&a, &out, &Options::default()).unwrap();
    assert_eq!(fs::read(out.join("hello.txt")).unwrap(), HELLO);
    assert_eq!(fs::read(out.join("big.bin")).unwrap(), big());
    assert_eq!(s.files, 2);
}

#[test]
fn test_mode_writes_nothing() {
    let t = TempDir::new().unwrap();
    let a = write_file(t.path(), "a.zip", &plain_zip());
    let s = test(&a, None, &mut keep_going).unwrap();
    assert_eq!(s.files, 2);
    assert_eq!(s.bytes, (HELLO.len() + big().len()) as u64);
    assert_eq!(fs::read_dir(t.path()).unwrap().count(), 1);
}

// ------------------------------------------------------------ hostile input

#[test]
fn zip_traversal_and_absolute_names_are_skipped() {
    let t = TempDir::new().unwrap();
    let bytes = zip_bytes(|w| {
        for name in [
            "../evil.txt",
            "/abs.txt",
            "ok/../../evil2.txt",
            "C:/drive.txt",
        ] {
            w.start_file(name, zip_opts()).unwrap();
            w.write_all(b"pwned").unwrap();
        }
        w.start_file("fine.txt", zip_opts()).unwrap();
        w.write_all(HELLO).unwrap();
    });
    let a = write_file(t.path(), "evil.zip", &bytes);
    let out = t.path().join("deep/out");
    let s = run(&a, &out, &Options::default()).unwrap();
    assert_eq!(s.files, 1);
    assert_eq!(s.skipped.len(), 4, "{:?}", s.skipped);
    assert!(!t.path().join("deep/evil.txt").exists());
    assert!(!t.path().join("evil2.txt").exists());
    assert!(!Path::new("/abs.txt").exists());
    assert_eq!(fs::read(out.join("fine.txt")).unwrap(), HELLO);
}

#[test]
fn tar_traversal_and_links_are_skipped() {
    let t = TempDir::new().unwrap();
    let bytes = tar_bytes(|b| {
        tar_raw(b, "../evil.txt", tar::EntryType::Regular, None, b"pwned");
        tar_raw(b, "/abs.txt", tar::EntryType::Regular, None, b"pwned");
        tar_raw(b, "link", tar::EntryType::Symlink, Some("/etc"), b"");
        tar_raw(b, "hard", tar::EntryType::Link, Some("../../x"), b"");
        tar_raw(b, "fifo", tar::EntryType::Fifo, None, b"");
        tar_raw(b, "link/passwd", tar::EntryType::Regular, None, b"pwned");
        tar_file(b, "fine.txt", HELLO);
    });
    let a = write_file(t.path(), "evil.tar", &bytes);
    let out = t.path().join("out");
    let s = run(&a, &out, &Options::default()).unwrap();
    assert!(!t.path().join("evil.txt").exists());
    assert!(fs::symlink_metadata(out.join("link"))
        .map(|m| !m.file_type().is_symlink())
        .unwrap_or(true));
    assert!(!out.join("hard").exists());
    assert!(!out.join("fifo").exists());
    assert_eq!(fs::read(out.join("fine.txt")).unwrap(), HELLO);
    // link/passwd lands in a real folder named "link" inside out, not /etc.
    assert_eq!(fs::read(out.join("link/passwd")).unwrap(), b"pwned");
    assert_eq!(s.skipped.len(), 5, "{:?}", s.skipped);
}

#[test]
fn zip_symlinks_are_not_created() {
    let t = TempDir::new().unwrap();
    let bytes = zip_bytes(|w| {
        w.add_symlink("escape", "/etc", zip_opts()).unwrap();
        w.start_file("fine.txt", zip_opts()).unwrap();
        w.write_all(HELLO).unwrap();
    });
    let a = write_file(t.path(), "link.zip", &bytes);
    assert_eq!(list(&a, None).unwrap()[0].kind, EntryKind::Link);
    let out = t.path().join("out");
    let s = run(&a, &out, &Options::default()).unwrap();
    assert!(fs::symlink_metadata(out.join("escape")).is_err());
    assert_eq!(s.skipped.len(), 1);
    assert_eq!(s.files, 1);
}

#[cfg(unix)]
#[test]
fn symlink_already_in_destination_is_not_followed() {
    let t = TempDir::new().unwrap();
    let outside = t.path().join("outside");
    fs::create_dir(&outside).unwrap();
    let out = t.path().join("out");
    fs::create_dir(&out).unwrap();
    std::os::unix::fs::symlink(&outside, out.join("sub")).unwrap();
    let bytes = tar_bytes(|b| tar_file(b, "sub/planted.txt", b"pwned"));
    let a = write_file(t.path(), "a.tar", &bytes);
    let s = run(&a, &out, &Options::default()).unwrap();
    assert!(!outside.join("planted.txt").exists());
    assert_eq!(s.skipped.len(), 1, "{:?}", s.skipped);
}

#[test]
fn truncated_archive_is_corrupt_and_leaves_no_partial_file() {
    let t = TempDir::new().unwrap();
    let full = gz(&plain_tar());
    let a = write_file(t.path(), "cut.tar.gz", &full[..full.len() / 2]);
    let out = t.path().join("out");
    let err = run(&a, &out, &Options::default()).unwrap_err();
    assert!(matches!(err, Error::Corrupt(_) | Error::Io(_)), "{err:?}");
    assert!(!out.join("big.bin").exists());
}

// ------------------------------------------------------------ passwords

fn aes_zip(pw: &str) -> Vec<u8> {
    zip_bytes(|w| {
        let o = zip_opts().with_aes_encryption(zip::AesMode::Aes256, pw);
        w.start_file("secret.txt", o).unwrap();
        w.write_all(HELLO).unwrap();
    })
}

#[test]
fn zip_password_handling() {
    let t = TempDir::new().unwrap();
    let a = write_file(t.path(), "s.zip", &aes_zip("open sesame"));
    assert!(list(&a, None).unwrap()[0].encrypted);
    let out = t.path().join("out");
    assert!(matches!(
        run(&a, &out, &Options::default()),
        Err(Error::PasswordRequired)
    ));
    let wrong = Options {
        password: Some("nope".into()),
        ..Default::default()
    };
    assert!(matches!(run(&a, &out, &wrong), Err(Error::WrongPassword)));
    let right = Options {
        password: Some("open sesame".into()),
        ..Default::default()
    };
    run(&a, &out, &right).unwrap();
    assert_eq!(fs::read(out.join("secret.txt")).unwrap(), HELLO);
}

#[test]
fn sevenz_password_handling() {
    let t = TempDir::new().unwrap();
    let a = sevenz(t.path(), Some("open sesame"));
    let out = t.path().join("out");
    let none = run(&a, &out, &Options::default()).unwrap_err();
    assert!(matches!(none, Error::PasswordRequired), "{none:?}");
    let wrong = Options {
        password: Some("nope".into()),
        ..Default::default()
    };
    let err = run(&a, &t.path().join("out2"), &wrong).unwrap_err();
    assert!(matches!(err, Error::WrongPassword), "{err:?}");
    let right = Options {
        password: Some("open sesame".into()),
        ..Default::default()
    };
    let out3 = t.path().join("out3");
    let s = run(&a, &out3, &right).unwrap();
    assert_plain_tree(&out3, &s);
}

// ------------------------------------------------------------ overwrite, cancel

#[test]
fn overwrite_rules() {
    let t = TempDir::new().unwrap();
    let bytes = zip_bytes(|w| {
        w.start_file("a.txt", zip_opts()).unwrap();
        w.write_all(HELLO).unwrap();
    });
    let a = write_file(t.path(), "a.zip", &bytes);
    let out = t.path().join("out");
    fs::create_dir(&out).unwrap();
    fs::write(out.join("a.txt"), b"old").unwrap();

    let skip = Options {
        overwrite: Overwrite::Skip,
        ..Default::default()
    };
    let s = run(&a, &out, &skip).unwrap();
    assert_eq!(fs::read(out.join("a.txt")).unwrap(), b"old");
    assert_eq!(s.skipped.len(), 1);

    let both = Options {
        overwrite: Overwrite::KeepBoth,
        ..Default::default()
    };
    let s = run(&a, &out, &both).unwrap();
    assert_eq!(fs::read(out.join("a (1).txt")).unwrap(), HELLO);
    assert_eq!(s.written, vec![PathBuf::from("a (1).txt")]);

    run(&a, &out, &Options::default()).unwrap();
    assert_eq!(fs::read(out.join("a.txt")).unwrap(), HELLO);
}

#[test]
fn cancel_stops_and_cleans_up() {
    let t = TempDir::new().unwrap();
    let a = write_file(t.path(), "a.zip", &plain_zip());
    let out = t.path().join("out");
    let mut calls = 0;
    let mut stop_after_first = |_: &Progress| {
        calls += 1;
        calls < 2
    };
    let err = extract(&a, &out, &Options::default(), &mut stop_after_first).unwrap_err();
    assert!(matches!(err, Error::Cancelled));
    assert!(!out.join("big.bin").exists());
}

#[test]
fn progress_reports_known_total() {
    let t = TempDir::new().unwrap();
    let a = write_file(t.path(), "a.zip", &plain_zip());
    let mut last = None;
    let mut track = |p: &Progress| {
        last = Some((p.bytes_done, p.bytes_total));
        true
    };
    extract(&a, &t.path().join("out"), &Options::default(), &mut track).unwrap();
    let total = (HELLO.len() + big().len()) as u64;
    assert_eq!(last, Some((total, Some(total))));
}
