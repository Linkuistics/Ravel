//! The language-neutral parts of the data helpers
//! (`docs/specs/configuration-evaluation.md`, *Data helpers*): the version 4
//! UUID and the lexical path functions. Each language calls them from its own
//! host function.

/// A version 4 UUID: 122 random bits from the operating system, with the
/// version and variant bits of RFC 9562 section 5.4.
pub fn uuid_v4() -> Result<String, getrandom::Error> {
    let mut bytes = [0u8; 16];
    // https://docs.rs/getrandom/0.4.2/getrandom/fn.fill.html
    getrandom::fill(&mut bytes)?;
    bytes[6] = bytes[6] & 0x0f | 0x40;
    bytes[8] = bytes[8] & 0x3f | 0x80;
    let hex: String = bytes.iter().map(|byte| format!("{byte:02x}")).collect();
    Ok(format!(
        "{}-{}-{}-{}-{}",
        &hex[..8],
        &hex[8..12],
        &hex[12..16],
        &hex[16..20],
        &hex[20..]
    ))
}

/// The `path.resolve(base, path)` of Node on POSIX, for an absolute `base`: an
/// absolute `path` replaces the base, empty and `.` segments vanish, and `..`
/// removes the segment before it and never rises above `/`.
/// <https://github.com/nodejs/node/blob/v22.x/lib/path.js> (`posix.resolve`)
pub fn resolved(base: &str, path: &str) -> String {
    let joined = if path.starts_with('/') {
        path.to_owned()
    } else {
        format!("{base}/{path}")
    };
    let mut kept: Vec<&str> = Vec::new();
    for segment in joined.split('/') {
        match segment {
            "" | "." => {}
            ".." => {
                kept.pop();
            }
            segment => kept.push(segment),
        }
    }
    format!("/{}", kept.join("/"))
}

/// The `path.dirname(path)` of Node on POSIX, for an absolute `path`. It
/// normalises nothing: it drops trailing slashes and the last segment, and
/// keeps what is left of the rest as it is, so `/a//b` gives `/a/`, and `//a`
/// gives `//`.
/// <https://github.com/nodejs/node/blob/v22.x/lib/path.js> (`posix.dirname`)
pub fn dirname(path: &str) -> String {
    let bytes = path.as_bytes();
    let mut matched_slash = true;
    let mut end = None;
    for index in (1..bytes.len()).rev() {
        if bytes[index] == b'/' {
            if !matched_slash {
                end = Some(index);
                break;
            }
        } else {
            matched_slash = false;
        }
    }
    match end {
        None => "/".to_owned(),
        Some(1) => "//".to_owned(),
        Some(end) => path[..end].to_owned(),
    }
}
