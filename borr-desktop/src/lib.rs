//! Procedural archive with a sealed container. The packer never writes a log.

mod aes;
mod card_book;
mod container;
mod card_model;
mod codec;
mod utf_table;
mod jpeg;
mod geryon;
mod webp;
mod vp8_tables;
mod windowpack;
mod disk;
mod seal;
mod sha256;
mod key;
mod sheet;
mod tree;
mod sense;
mod zipdeflate;
mod h264;
mod h264_tables;
mod reel;

use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

const WALL_LIMIT: Duration = Duration::from_secs(3600);

fn run_with_wall_limit<T>(work: impl FnOnce() -> T) -> Result<T, String> {
    let start = Instant::now();
    let finished = Arc::new(AtomicBool::new(false));
    let flag = Arc::clone(&finished);
    thread::spawn(move || {
        thread::sleep(WALL_LIMIT);
        if !flag.load(Ordering::SeqCst) {
            eprintln!("stopped after 1 hour");
            std::process::exit(1);
        }
    });
    let result = work();
    finished.store(true, Ordering::SeqCst);
    if start.elapsed() > WALL_LIMIT {
        return Err("stopped after 1 hour".into());
    }
    Ok(result)
}

pub use disk::{PackReport, UnpackReport};

#[derive(Debug)]
pub enum BorrError {
    Usage(String),
    BadKey,
    Format(String),
    Io(std::io::Error),
}

impl std::fmt::Display for BorrError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BorrError::Usage(text) | BorrError::Format(text) => f.write_str(text),
            BorrError::BadKey => f.write_str("wrong key"),
            BorrError::Io(err) => write!(f, "{err}"),
        }
    }
}

impl From<std::io::Error> for BorrError {
    fn from(err: std::io::Error) -> Self {
        BorrError::Io(err)
    }
}

pub fn pack_path(input: &Path, output: &Path, password: &str) -> Result<PackReport, BorrError> {
    disk::pack_path(input, output, password)
}

pub fn unpack_path(archive: &Path, dest: &Path, password: &str) -> Result<UnpackReport, BorrError> {
    disk::unpack_path(archive, dest, password)
}

pub fn borr_cli(args: &[String]) -> ExitCode {
    if args.is_empty() {
        eprintln!("need arguments: borr pack <path> [--key <password>]");
        eprintln!("or: borr unpack <file.borr> --key <password>");
        return ExitCode::from(2);
    }
    match args[0].as_str() {
        "--help" | "-h" => {
            println!("{BORR_HELP}");
            ExitCode::SUCCESS
        }
        "--version" | "-V" => {
            println!("borr {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        "pack" => {
            if args.len() == 1 {
                eprintln!("need arguments: borr pack <path> [--key <password>]");
                return ExitCode::from(2);
            }
            pack_cli(&args[1..])
        }
        "unpack" => {
            if args.len() == 1 {
                eprintln!("need arguments: borr unpack <file.borr> --key <password>");
                return ExitCode::from(2);
            }
            unpack_cli(&args[1..])
        }
        other => {
            eprintln!("unknown command {other}\n{BORR_HELP}");
            ExitCode::from(2)
        }
    }
}

pub fn pack_cli(args: &[String]) -> ExitCode {
    if wants_help(args) {
        println!("{PACK_HELP}");
        return ExitCode::SUCCESS;
    }
    if wants_version(args) {
        println!("borr {}", env!("CARGO_PKG_VERSION"));
        return ExitCode::SUCCESS;
    }
    match parse_pack(args) {
        Ok(job) => {
            reel::set_video_level(job.video);
            sense::set_text_meaning(job.text_meaning);
            match run_with_wall_limit(|| pack_path(&job.input, &job.output, &job.key)) {
                Ok(Ok(report)) => {
                    for line in report.lines {
                        println!("{line}");
                    }
                    if job.key_is_new {
                        println!("key: {}", job.key);
                        println!("BORR does not keep the key and will not show it again. Without it the archive cannot be opened.");
                    }
                    ExitCode::SUCCESS
                }
                Ok(Err(err)) => {
                    eprintln!("{err}");
                    ExitCode::from(1)
                }
                Err(message) => {
                    eprintln!("{message}");
                    ExitCode::from(1)
                }
            }
        }
        Err(message) => {
            eprintln!("{message}");
            ExitCode::from(2)
        }
    }
}

pub fn unpack_cli(args: &[String]) -> ExitCode {
    if wants_help(args) {
        println!("{UNPACK_HELP}");
        return ExitCode::SUCCESS;
    }
    if wants_version(args) {
        println!("borr {}", env!("CARGO_PKG_VERSION"));
        return ExitCode::SUCCESS;
    }
    match parse_unpack(args) {
        Ok(job) => match run_with_wall_limit(|| unpack_path(&job.archive, &job.output, &job.key)) {
            Ok(Ok(report)) => {
                println!("folder: {}", report.output.display());
                println!("log: {}", report.log_path.display());
                for file in report.files {
                    println!("{file}");
                }
                ExitCode::SUCCESS
            }
            Ok(Err(err)) => {
                eprintln!("{err}");
                ExitCode::from(1)
            }
            Err(message) => {
                eprintln!("{message}");
                ExitCode::from(1)
            }
        },
        Err(message) => {
            eprintln!("{message}");
            ExitCode::from(2)
        }
    }
}

struct PackJob {
    input: PathBuf,
    output: PathBuf,
    key: String,
    key_is_new: bool,
    video: u8,
    text_meaning: bool,
}

struct UnpackJob {
    archive: PathBuf,
    output: PathBuf,
    key: String,
}

fn wants_help(args: &[String]) -> bool {
    args.iter().any(|arg| arg == "--help" || arg == "-h")
}

fn wants_version(args: &[String]) -> bool {
    args.iter().any(|arg| arg == "--version" || arg == "-V")
}

fn parse_pack(args: &[String]) -> Result<PackJob, String> {
    let mut input: Option<PathBuf> = None;
    let mut output: Option<PathBuf> = None;
    let mut key: Option<String> = None;
    let mut video = 0u8;
    let mut text_meaning = false;
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--out" => output = Some(PathBuf::from(need(&mut iter, "--out")?)),
            "--key" => key = Some(need(&mut iter, "--key")?),
            "--video" => video = parse_video(&need(&mut iter, "--video")?)?,
            "--text" => text_meaning = parse_text(&need(&mut iter, "--text")?)?,
            other if other.starts_with("--out=") => output = Some(PathBuf::from(&other[6..])),
            other if other.starts_with("--key=") => key = Some(other[6..].to_string()),
            other if other.starts_with("--video=") => video = parse_video(&other[8..])?,
            other if other.starts_with("--text=") => text_meaning = parse_text(&other[7..])?,
            other if other.starts_with('-') => return Err(format!("unknown flag {other}\n{PACK_HELP}")),
            other if input.is_none() => input = Some(PathBuf::from(other)),
            other => return Err(format!("extra argument {other}\n{PACK_HELP}")),
        }
    }
    let input = input.ok_or_else(|| format!("need a path\n{PACK_HELP}"))?;
    let key_is_new = key.is_none();
    let key = match key {
        Some(value) if value.is_empty() => return Err(format!("the key in --key is empty\n{PACK_HELP}")),
        Some(value) => value,
        None => key::generate().map_err(|err| format!("could not create a key: {err}"))?,
    };
    let output = output.unwrap_or_else(|| default_archive(&input));
    Ok(PackJob { input, output, key, key_is_new, video, text_meaning })
}

fn parse_text(value: &str) -> Result<bool, String> {
    match value {
        "meaning" | "progressive" | "on" => Ok(true),
        "exact" | "asis" | "as-is" | "original" | "off" => Ok(false),
        _ => Err(format!("--text expects exact or meaning\n{PACK_HELP}")),
    }
}

fn parse_video(value: &str) -> Result<u8, String> {
    if value == "original" || value == "0" {
        return Ok(0);
    }
    match value.parse::<u8>() {
        Ok(level) if (1..=9).contains(&level) => Ok(level),
        _ => Err(format!("--video expects original or a number from 1 to 9\n{PACK_HELP}")),
    }
}

fn parse_unpack(args: &[String]) -> Result<UnpackJob, String> {
    let mut archive: Option<PathBuf> = None;
    let mut output: Option<PathBuf> = None;
    let mut key: Option<String> = None;
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--out" => output = Some(PathBuf::from(need(&mut iter, "--out")?)),
            "--key" => key = Some(need(&mut iter, "--key")?),
            other if other.starts_with("--out=") => output = Some(PathBuf::from(&other[6..])),
            other if other.starts_with("--key=") => key = Some(other[6..].to_string()),
            other if other.starts_with('-') => return Err(format!("unknown flag {other}\n{UNPACK_HELP}")),
            other if archive.is_none() => archive = Some(PathBuf::from(other)),
            other => return Err(format!("extra argument {other}\n{UNPACK_HELP}")),
        }
    }
    let archive = archive.ok_or_else(|| format!("need an archive\n{UNPACK_HELP}"))?;
    let key = key.filter(|value| !value.is_empty()).ok_or_else(|| format!("need --key\n{UNPACK_HELP}"))?;
    let output = output.unwrap_or_else(|| default_dest(&archive));
    Ok(UnpackJob { archive, output, key })
}

fn need(iter: &mut std::slice::Iter<String>, flag: &str) -> Result<String, String> {
    iter.next().cloned().ok_or_else(|| format!("{flag} needs a value"))
}

fn default_archive(input: &Path) -> PathBuf {
    let name = input.file_name().and_then(|n| n.to_str()).unwrap_or("archive");
    let file = format!("{name}.borr");
    match input.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent.join(file),
        _ => PathBuf::from(file),
    }
}

fn default_dest(archive: &Path) -> PathBuf {
    let stem = archive.file_stem().and_then(|n| n.to_str()).unwrap_or("unpacked");
    let dir = format!("{stem}-unpacked");
    match archive.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent.join(dir),
        _ => PathBuf::from(dir),
    }
}

const BORR_HELP: &str = "\
borr pack <path> [--key <password>] [--out file.borr] [--video original|1-9] [--text exact|meaning]
borr unpack <file.borr> --key <password> [--out folder]

Without --key, pack makes a new key and shows it once. unpack requires --key.
Exact mode is the default and returns the original bytes. --text meaning rewrites text.
--video original keeps the source video. 1 is lighter compression, 9 is stronger.
pack writes only the .borr archive. unpack writes unpack.log.
--help and --version print help and the version.";

const PACK_HELP: &str = "\
borr pack <path> [--key <password>] [--out file.borr] [--video original|1-9] [--text exact|meaning]

Without --key a new key is made and shown once. Only the .borr archive is written.
Exact mode is the default and returns the original bytes. --text meaning rewrites text.
--video original keeps the source video. 1 is lighter compression, 9 is stronger.
--help and --version print help and the version.";

const UNPACK_HELP: &str = "\
borr unpack <file.borr> --key <password> [--out folder]

--key is required. unpack.log is written in the output folder.
--help and --version print help and the version.";

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn exact_roundtrip_keeps_source_bytes() {
        let dir = std::env::temp_dir().join("borr-exact-roundtrip");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("tmp");
        let src = dir.join("note.txt");
        fs::write(&src, b"Keep every original byte.\n").expect("src");
        let archive = dir.join("note.borr");
        sense::set_text_meaning(false);
        reel::set_video_level(0);
        pack_path(&src, &archive, "roundtrip-key").expect("pack");
        let dest = dir.join("out");
        unpack_path(&archive, &dest, "roundtrip-key").expect("unpack");
        let restored = fs::read(dest.join("note.txt")).expect("restored");
        assert_eq!(restored, b"Keep every original byte.\n");
        let _ = fs::remove_dir_all(&dir);
    }
}
