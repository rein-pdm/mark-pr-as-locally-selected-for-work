//! Print the path of the pick file for these targets. It replaces rein pr-pick's `scripts/pick-file.sh`.

use std::{env, fmt, fs, path::PathBuf, process::ExitCode};

const USAGE: &str =
    "usage: mark-pr-as-locally-selected-for-work [--run <id>] <owner|owner/repo>...";

/// Why the arguments are rejected. Printed on stderr before the usage line.
#[derive(Debug)]
enum ParseError {
    NotUtf8(usize),
    MissingRunId,
    BadRunId(String),
    NoTargets,
    BadTarget(String),
    Flag(String),
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::NotUtf8(n) => write!(f, "argument {n} is not valid UTF-8"),
            Self::MissingRunId => write!(f, "--run needs an id"),
            Self::BadRunId(id) => write!(
                f,
                "invalid run id: {id:?}; it must be non-empty, must not start with '-', and must not contain whitespace"
            ),
            Self::NoTargets => write!(f, "no targets given"),
            Self::BadTarget(t) => write!(
                f,
                "invalid target: {t:?}; it must be non-empty and must not contain whitespace"
            ),
            Self::Flag(t) => write!(f, "unknown or misplaced flag: {t:?}; --run must come first"),
        }
    }
}

fn main() -> ExitCode {
    let mut args = Vec::new();
    for (index, arg) in env::args_os().skip(1).enumerate() {
        match arg.into_string() {
            Ok(arg) => args.push(arg),
            Err(_) => return usage_error(&ParseError::NotUtf8(index + 1)),
        }
    }
    let (run, targets) = match parse(&args) {
        Ok(parsed) => parsed,
        Err(e) => return usage_error(&e),
    };
    let dir = state_dir();
    // Exit 1: the state folder cannot be created. Exit 0 prints the pick file path below.
    if let Err(e) = fs::create_dir_all(&dir) {
        eprintln!(
            "mark-pr-as-locally-selected-for-work: {}: {e}",
            dir.display()
        );
        return ExitCode::from(1);
    }
    // Without --run: one line per target, the same bytes that `printf '%s\n' "$@"` writes.
    // With --run: a `run <id>` line, then the targets sorted byte-wise, each once.
    let mut sorted: Vec<&String> = targets.iter().collect();
    if run.is_some() {
        sorted.sort();
        sorted.dedup();
    }
    let mut input = run.map(|id| format!("run {id}\n")).unwrap_or_default();
    for t in sorted {
        input.push_str(t);
        input.push('\n');
    }
    // The file name is pick-<POSIX cksum of input>.json, so the same input gives the same file.
    println!(
        "{}",
        dir.join(format!("pick-{}.json", posix_cksum(input.as_bytes())))
            .display()
    );
    ExitCode::SUCCESS
}

/// Print the reason and the usage line on stderr, then exit 2.
fn usage_error(e: &ParseError) -> ExitCode {
    eprintln!("mark-pr-as-locally-selected-for-work: {e}");
    eprintln!("{USAGE}");
    ExitCode::from(2)
}

/// Split the arguments into the optional `--run` id and the targets. Err on a usage error.
/// Run id: non-empty, no leading `-`, no whitespace. `--run` must come first.
/// Target: non-empty, no whitespace. Any other argument starting with `-` is a flag error,
/// which includes `--`, `--run=<id>`, and a repeated `--run`. Non-UTF-8 input is handled in `main`.
fn parse(args: &[String]) -> Result<(Option<&str>, &[String]), ParseError> {
    let (run, targets) = match args.first() {
        Some(first) if first == "--run" => (
            Some(args.get(1).ok_or(ParseError::MissingRunId)?.as_str()),
            &args[2..],
        ),
        _ => (None, args),
    };
    // Flags are rejected as targets too, so a repeated or non-leading `--run` fails here.
    let bad = |s: &str| s.is_empty() || s.starts_with('-') || s.chars().any(char::is_whitespace);
    if let Some(id) = run.filter(|id| bad(id)) {
        return Err(ParseError::BadRunId(id.to_string()));
    }
    if targets.is_empty() {
        return Err(ParseError::NoTargets);
    }
    if let Some(t) = targets.iter().find(|t| bad(t.as_str())) {
        return Err(if t.starts_with('-') {
            ParseError::Flag(t.clone())
        } else {
            ParseError::BadTarget(t.clone())
        });
    }
    Ok((run, targets))
}

/// The state folder: `REIN_PROJECT_CLEANUP_STATE`, else `~/.config/rein/project-cleanup`.
fn state_dir() -> PathBuf {
    match env::var("REIN_PROJECT_CLEANUP_STATE") {
        Ok(v) if !v.is_empty() => PathBuf::from(v),
        _ => {
            PathBuf::from(env::var("HOME").unwrap_or_default()).join(".config/rein/project-cleanup")
        }
    }
}

/// The checksum of POSIX `cksum`, which names each pick file.
pub fn posix_cksum(data: &[u8]) -> u32 {
    let mut crc = data.iter().fold(0, |crc, &b| crc_step(crc, b));
    // POSIX appends the length in bytes, least significant byte first.
    let mut len = data.len() as u64;
    while len > 0 {
        crc = crc_step(crc, (len & 0xff) as u8);
        len >>= 8;
    }
    !crc
}

/// Feed one byte into the CRC-32 that POSIX `cksum` uses (MSB first, polynomial 0x04C11DB7).
fn crc_step(crc: u32, byte: u8) -> u32 {
    let mut c = crc ^ (u32::from(byte) << 24);
    for _ in 0..8 {
        c = if c & 0x8000_0000 != 0 {
            (c << 1) ^ 0x04C1_1DB7
        } else {
            c << 1
        };
    }
    c
}

#[cfg(test)]
mod tests {
    use super::posix_cksum;

    // Expected values come from `printf '%s\n' ... | cksum` on GNU coreutils.
    #[test]
    fn matches_posix_cksum() {
        assert_eq!(posix_cksum(b"\n"), 3_515_105_045);
        assert_eq!(posix_cksum(b"tupe12334\n"), 547_327_487);
        assert_eq!(posix_cksum(b"fideslayer/web\n"), 2_957_607_307);
        assert_eq!(posix_cksum(b"a\nb\ntupe12334\n"), 1_178_885_493);
    }
}
