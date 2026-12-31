//! Print the path of the pick file for these targets. It replaces rein pr-pick's `scripts/pick-file.sh`.

use std::{env, fs, path::PathBuf, process::ExitCode};

const USAGE: &str = "usage: mark-pr-as-locally-selected-for-work [--run <id>] <owner|owner/repo>...";

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let Some((run, targets)) = parse(&args) else {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    };
    let dir = state_dir();
    if let Err(e) = fs::create_dir_all(&dir) {
        eprintln!("mark-pr-as-locally-selected-for-work: {}: {e}", dir.display());
        return ExitCode::from(1);
    }
    // Without --run: one line per target, the same bytes that `printf '%s\n' "$@"` writes.
    // With --run: a `run <id>` line, then the targets sorted byte-wise.
    let mut sorted: Vec<&String> = targets.iter().collect();
    if run.is_some() {
        sorted.sort();
    }
    let mut input = run.map(|id| format!("run {id}\n")).unwrap_or_default();
    for t in sorted {
        input.push_str(t);
        input.push('\n');
    }
    println!("{}", dir.join(format!("pick-{}.json", posix_cksum(input.as_bytes()))).display());
    ExitCode::SUCCESS
}

/// Split the arguments into the optional `--run` id and the targets. None on a usage error.
fn parse(args: &[String]) -> Option<(Option<&str>, &[String])> {
    let (run, targets) = match args.first() {
        Some(first) if first == "--run" => (Some(args.get(1)?.as_str()), &args[2..]),
        _ => (None, args),
    };
    // Flags are rejected as targets too, so a repeated or non-leading `--run` fails here.
    let bad = |s: &str| s.is_empty() || s.starts_with('-') || s.chars().any(char::is_whitespace);
    if run.is_some_and(bad) || targets.is_empty() || targets.iter().any(|t| bad(t.as_str())) {
        return None;
    }
    Some((run, targets))
}

/// The state folder: `REIN_PROJECT_CLEANUP_STATE`, else `~/.config/rein/project-cleanup`.
fn state_dir() -> PathBuf {
    match env::var("REIN_PROJECT_CLEANUP_STATE") {
        Ok(v) if !v.is_empty() => PathBuf::from(v),
        _ => PathBuf::from(env::var("HOME").unwrap_or_default()).join(".config/rein/project-cleanup"),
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
        c = if c & 0x8000_0000 != 0 { (c << 1) ^ 0x04C1_1DB7 } else { c << 1 };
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
