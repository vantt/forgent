//! POSIX path arithmetic over repository-relative paths.

/// `path.posix.dirname`: the parent directory, `.` for a bare file name.
pub fn dirname(path: &str) -> &str {
    match path.rfind('/') {
        Some(0) => "/",
        Some(i) => &path[..i],
        None => ".",
    }
}

/// `path.posix.basename`.
pub fn basename(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

/// `path.posix.normalize(path.posix.join(dir, rel))`: `.` and `..` resolved, a leading `..` kept.
pub fn join_normalize(dir: &str, rel: &str) -> String {
    let joined = if dir.is_empty() {
        rel.to_string()
    } else {
        format!("{dir}/{rel}")
    };
    normalize(&joined)
}

pub fn normalize(path: &str) -> String {
    if path.is_empty() {
        return ".".to_string();
    }
    let absolute = path.starts_with('/');
    let mut out: Vec<&str> = Vec::new();
    for seg in path.split('/') {
        match seg {
            "" | "." => {}
            ".." => {
                if out.last().is_some_and(|s| *s != "..") {
                    out.pop();
                } else if !absolute {
                    out.push("..");
                }
            }
            s => out.push(s),
        }
    }
    let body = out.join("/");
    let trailing = path.ends_with('/') && !body.is_empty();
    let mut result = if absolute {
        format!("/{body}")
    } else if body.is_empty() {
        ".".to_string()
    } else {
        body
    };
    if trailing {
        result.push('/');
    }
    result
}

/// The filesystem path a `file:` URL names (percent escapes decoded, any host dropped).
pub fn file_url_to_path(url: &str) -> Option<String> {
    let rest = url.strip_prefix("file:")?;
    let rest = rest.strip_prefix("//").map_or(rest, |r| match r.find('/') {
        Some(i) => &r[i..],
        None => "",
    });
    let bytes = rest.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            let hex = std::str::from_utf8(&bytes[i + 1..i + 3]).ok()?;
            out.push(u8::from_str_radix(hex, 16).ok()?);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    let path = String::from_utf8(out).ok()?;
    // `file:///C:/x` names `C:/x`: the slash before a drive letter is URL syntax, not a root.
    Some(match path.strip_prefix('/') {
        Some(drive) if is_drive_path(drive) => drive.to_owned(),
        _ => path,
    })
}

/// A Windows absolute path with a drive letter, spelled with either separator: `C:/x`, `C:\x`.
pub fn is_drive_path(path: &str) -> bool {
    let b = path.as_bytes();
    b.len() >= 3 && b[0].is_ascii_alphabetic() && b[1] == b':' && (b[2] == b'/' || b[2] == b'\\')
}
