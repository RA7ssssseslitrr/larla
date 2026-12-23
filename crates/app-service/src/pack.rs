//! ZIP files. One that comes from outside is never unpacked on the disk: its texts are read in memory, with limits.

use std::io::{Cursor, Read, Write};

use app_shared::{ApiResult, ErrorCode};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

use crate::error::fail;

/// How much is read from a ZIP, already unpacked: a small file can hide something huge.
#[derive(Clone, Copy)]
pub struct Limits {
    pub files: usize,
    pub each: u64,
    pub total: u64,
}

pub fn write<N: AsRef<str>, C: AsRef<[u8]>>(
    files: impl IntoIterator<Item = (N, C)>,
) -> ApiResult<Vec<u8>> {
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    // Without the date and hour of this computer: the same content always gives the same file.
    let options = SimpleFileOptions::default()
        .compression_method(CompressionMethod::Deflated)
        .unix_permissions(0o644);
    let mut put = |name: &str, content: &[u8]| -> zip::result::ZipResult<()> {
        zip.start_file(name, options)?;
        zip.write_all(content)?;
        Ok(())
    };
    for (name, content) in files {
        put(name.as_ref(), content.as_ref()).map_err(|e| fail(ErrorCode::Internal, e))?;
    }
    Ok(zip
        .finish()
        .map_err(|e| fail(ErrorCode::Internal, e))?
        .into_inner())
}

/// A file of a ZIP. `content` is a reason (`too_big`, `unreadable`, `unsafe_path`…) when it was left out.
pub struct Packed {
    pub name: String,
    pub content: Result<Vec<u8>, &'static str>,
}

/// Reads a ZIP. `wanted` says which files are worth reading; the rest come as `code_file`.
pub fn read(bytes: &[u8], limits: Limits, wanted: impl Fn(&str) -> bool) -> ApiResult<Vec<Packed>> {
    let bad = |e: zip::result::ZipError| fail(ErrorCode::BadLibrary, e);
    let mut zip = ZipArchive::new(Cursor::new(bytes)).map_err(bad)?;
    if zip.len() > limits.files {
        return Err(ErrorCode::TooBig.into());
    }
    let mut left = limits.total;
    let mut found = Vec::new();
    for n in 0..zip.len() {
        let Ok(mut file) = zip.by_index(n) else {
            // One with a password, or packed in a way that is not known here, does not spoil the rest.
            let name = zip.name_for_index(n).and_then(Result::ok);
            let name = name.map_or_else(|| "?".to_owned(), |n| n.into_owned());
            let content = Err("unreadable");
            found.push(Packed { name, content });
            continue;
        };
        if file.is_dir() {
            continue;
        }
        let Ok(name) = file.name().map(|n| n.into_owned()) else {
            found.push(Packed {
                name: "?".into(),
                content: Err("unreadable"),
            });
            continue;
        };
        let safe = !name.contains(['\\', ':', '\0'])
            && !name.starts_with('/')
            && !name
                .split('/')
                .any(|p| p.is_empty() || p == "." || p == ".." || p.eq_ignore_ascii_case(".git"));
        let content = if !safe {
            Err("unsafe_path")
        } else if !file.is_file() || file.is_symlink() {
            Err("link")
        } else if !wanted(&name) {
            Err("code_file")
        } else if file.encrypted() {
            Err("unreadable")
        } else {
            let most = limits.each.min(left);
            let mut content = Vec::new();
            // The size that the ZIP says can be a lie: what counts is what comes out.
            match (&mut file).take(most + 1).read_to_end(&mut content) {
                Err(_) => Err("unreadable"),
                Ok(_) if content.len() as u64 > limits.each => Err("too_big"),
                Ok(_) if content.len() as u64 > left => return Err(ErrorCode::TooBig.into()),
                Ok(_) => {
                    left -= content.len() as u64;
                    Ok(content)
                }
            }
        };
        found.push(Packed { name, content });
    }
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::*;

    const LIMITS: Limits = Limits {
        files: 10,
        each: 100,
        total: 250,
    };

    #[test]
    fn it_goes_and_comes_back() {
        let bytes = write([("a.md", "hello"), ("b/c.md", "ñ")]).unwrap();
        assert_eq!(bytes, write([("a.md", "hello"), ("b/c.md", "ñ")]).unwrap());
        let read = read(&bytes, LIMITS, |n| n != "a.md").unwrap();
        assert_eq!(read[0].content, Err("code_file"));
        assert_eq!(
            (read[1].name.as_str(), read[1].content.clone()),
            ("b/c.md", Ok("ñ".as_bytes().to_vec()))
        );
    }

    #[test]
    fn one_file_that_cannot_be_opened_does_not_spoil_the_rest() {
        let mut bytes = write([("a.md", "one"), ("b.md", "two")]).unwrap();
        // The mark that says «it has a password», in the two places where a ZIP describes its first file.
        for (start, flags) in [(b"PK\x03\x04", 6), (b"PK\x01\x02", 8)] {
            let at = bytes.windows(4).position(|w| w == start).unwrap();
            bytes[at + flags] |= 1;
        }
        let read: Vec<_> = read(&bytes, LIMITS, |_| true)
            .unwrap()
            .into_iter()
            .map(|p| (p.name, p.content))
            .collect();
        assert_eq!(
            read,
            [
                ("a.md".to_owned(), Err("unreadable")),
                ("b.md".to_owned(), Ok(b"two".to_vec()))
            ]
        );
    }

    #[test]
    fn names_that_escape_and_files_that_grow_stay_out() {
        let big = "a".repeat(101);
        let bytes = write([
            ("../a.md", "x"),
            ("/etc/a.md", "x"),
            ("a\\..\\b.md", "x"),
            (".git/config", "x"),
            ("big.md", &big),
            ("ok.md", "x"),
        ])
        .unwrap();
        let read: Vec<_> = read(&bytes, LIMITS, |_| true)
            .unwrap()
            .into_iter()
            .map(|p| p.content.map(|_| ()))
            .collect();
        assert_eq!(
            read,
            [
                Err("unsafe_path"),
                Err("unsafe_path"),
                Err("unsafe_path"),
                Err("unsafe_path"),
                Err("too_big"),
                Ok(())
            ]
        );
        let full = "a".repeat(100);
        let bytes = write([("1", &full), ("2", &full), ("3", &full)]).unwrap();
        assert_eq!(
            super::read(&bytes, LIMITS, |_| true).err().map(|e| e.code),
            Some(ErrorCode::TooBig)
        );
        let many = write((0..11).map(|n| (n.to_string(), ""))).unwrap();
        assert_eq!(
            super::read(&many, LIMITS, |_| true).err().map(|e| e.code),
            Some(ErrorCode::TooBig)
        );
        assert!(super::read(b"not a zip", LIMITS, |_| true).is_err());
    }
}
