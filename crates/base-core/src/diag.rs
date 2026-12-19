//! The diagnostics file: one zip with what a person helping with a machine problem asks for first, the report of the
//! program, the settings of the controller, the console and the program that was loaded.
use std::io::Write;
use std::path::Path;

/// One file of the zip: a name and its text.
pub struct Part<'a> {
    pub name: &'a str,
    pub text: &'a str,
}

/// Write the zip. Names are plain file names; empty parts are left out. Returns the number of files.
pub fn write(dest: &Path, parts: &[Part]) -> Result<usize, String> {
    let file = std::fs::File::create(dest).map_err(|e| e.to_string())?;
    let mut zip = zip::ZipWriter::new(file);
    let opts = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    let mut n = 0;
    for p in parts {
        if p.text.is_empty() || p.name.contains(['/', '\\']) {
            continue;
        }
        zip.start_file(p.name, opts).map_err(|e| e.to_string())?;
        zip.write_all(p.text.as_bytes()).map_err(|e| e.to_string())?;
        n += 1;
    }
    zip.finish().map_err(|e| e.to_string())?;
    Ok(n)
}

/// Names of the parameters of an address that hold a login or a key: `http://camera/snap?user=admin&pwd=secret`.
const SECRET_PARAMS: [&str; 18] = ["user", "usr", "username", "loginuse", "login", "password", "passwd", "pass", "pwd", "pw", "loginpas", "token", "access_token", "key", "apikey", "api_key", "auth", "secret"];

/// Hide the logins in the addresses of a text: `http://user:secret@host/` becomes `http://***@host/`, and `?user=a&pwd=b` becomes
/// `?user=***&pwd=***`. A text without them comes back as it is.
pub fn hide_passwords(text: &str) -> String {
    // An address in a text ends at a blank or at a quote.
    let stops = |c: char| c.is_whitespace() || c == '"';
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(i) = rest.find("://") {
        out.push_str(&rest[..i + 3]);
        rest = &rest[i + 3..];
        let whole = rest.find(stops).unwrap_or(rest.len());
        let host = rest[..whole].find(['/', '?', '#']).unwrap_or(whole);
        // A password with a slash in it, typed as it is: what follows the first colon is no port.
        let odd = !rest.starts_with('[') && rest[..host].split_once(':').is_some_and(|(_, p)| p.chars().any(|c| !c.is_ascii_digit()));
        let end = if odd && !rest[..host].contains('@') { whole } else { host };
        if let Some(at) = rest[..end].rfind('@') {
            out.push_str("***");
            rest = &rest[at..];
        }
    }
    out.push_str(rest);

    let text = out;
    let mut out = String::with_capacity(text.len());
    let mut rest = text.as_str();
    while let Some(i) = rest.find(['?', '&']) {
        out.push_str(&rest[..=i]);
        rest = &rest[i + 1..];
        let Some(eq) = rest.find(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '-')).filter(|e| rest[*e..].starts_with('=')) else { continue };
        if SECRET_PARAMS.contains(&rest[..eq].to_ascii_lowercase().as_str()) {
            out.push_str(&rest[..=eq]);
            rest = &rest[eq + 1..];
            let end = rest.find(|c: char| stops(c) || c == '&' || c == '#').unwrap_or(rest.len());
            // The backslash of a quote in a quoted text is not a part of the value.
            let end = if rest[end..].starts_with('"') { rest[..end].trim_end_matches('\\').len() } else { end };
            if end > 0 {
                out.push_str("***");
            }
            rest = &rest[end..];
        }
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;

    #[test]
    fn logins_in_addresses_are_hidden() {
        for (a, b) in [
            ("\"rtsp://user:secret@192.168.1.5/live\" and http://host:80/x", "\"rtsp://***@192.168.1.5/live\" and http://host:80/x"),
            ("no address, a@b?", "no address, a@b?"),
            ("http://u:pa/s@s@h:81/v?x=1 http://h/@me", "http://***@h:81/v?x=1 http://h/@me"),
            ("http://[fe80::1]:80/a@b", "http://[fe80::1]:80/a@b"),
            ("http://u:p?w@h/", "http://***@h/"),
            ("http://h/snap.cgi?User=admin&pwd=a%20b&res=2", "http://h/snap.cgi?User=***&pwd=***&res=2"),
            (r#"cams=\"http://h/s?cmd=Snap&password=x\" y"#, r#"cams=\"http://h/s?cmd=Snap&password=***\" y"#),
            ("http://h/s?monkey=1&pwd=", "http://h/s?monkey=1&pwd="),
            ("rtsp://a:b@h/1\nrtsp://c:d@h/2", "rtsp://***@h/1\nrtsp://***@h/2"),
        ] {
            assert_eq!(hide_passwords(a), b, "{a}");
        }
    }

    #[test]
    fn the_parts_go_into_the_zip_and_empty_or_odd_ones_do_not() {
        let dir = std::env::temp_dir().join(format!("bc-diag-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let z = dir.join("d.zip");
        let n = write(&z, &[Part { name: "report.txt", text: "hello" }, Part { name: "empty.txt", text: "" }, Part { name: "../evil.txt", text: "x" }, Part { name: "console.txt", text: "> $$" }]).unwrap();
        assert_eq!(n, 2);
        let mut a = zip::ZipArchive::new(std::fs::File::open(&z).unwrap()).unwrap();
        let mut s = String::new();
        a.by_name("console.txt").unwrap().read_to_string(&mut s).unwrap();
        assert_eq!(s, "> $$");
        assert_eq!(a.len(), 2);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
