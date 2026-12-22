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
pub mod crystal;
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
            eprintln!("превышен лимит 1 ч");
            std::process::exit(1);
        }
    });
    let result = work();
    finished.store(true, Ordering::SeqCst);
    if start.elapsed() > WALL_LIMIT {
        return Err("превышен лимит 1 ч".into());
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
            BorrError::BadKey => f.write_str("неверный ключ"),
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
        eprintln!("нужны аргументы: borr pack <путь> [--key <пароль>]");
        eprintln!("или: borr unpack <файл.borr> --key <пароль>");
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
                eprintln!("нужны аргументы: borr pack <путь> [--key <пароль>]");
                return ExitCode::from(2);
            }
            pack_cli(&args[1..])
        }
        "unpack" => {
            if args.len() == 1 {
                eprintln!("нужны аргументы: borr unpack <файл.borr> --key <пароль>");
                return ExitCode::from(2);
            }
            unpack_cli(&args[1..])
        }
        other => {
            eprintln!("неизвестная команда {other}\n{BORR_HELP}");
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
            codec::reset_fn_timers();
            reel::set_video_level(job.video);
            sense::set_text_progressive(job.text_progressive);
            match run_with_wall_limit(|| pack_path(&job.input, &job.output, &job.key)) {
                Ok(Ok(report)) => {
                    for line in report.lines {
                        println!("{line}");
                    }
                    if job.key_is_new {
                        println!("ключ: {}", job.key);
                        println!("BORR не хранит ключ и больше его не покажет. Без него архив не открыть.");
                    }
                    codec::dump_fn_timers();
                    ExitCode::SUCCESS
                }
                Ok(Err(err)) => {
                    eprintln!("{err}");
                    codec::dump_fn_timers();
                    ExitCode::from(1)
                }
                Err(message) => {
                    eprintln!("{message}");
                    codec::dump_fn_timers();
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
                println!("папка: {}", report.output.display());
                println!("журнал: {}", report.log_path.display());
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
    text_progressive: bool,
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
    let mut text_progressive = true;
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--out" => output = Some(PathBuf::from(need(&mut iter, "--out")?)),
            "--key" => key = Some(need(&mut iter, "--key")?),
            "--video" => video = parse_video(&need(&mut iter, "--video")?)?,
            "--text" => text_progressive = parse_text(&need(&mut iter, "--text")?)?,
            other if other.starts_with("--out=") => output = Some(PathBuf::from(&other[6..])),
            other if other.starts_with("--key=") => key = Some(other[6..].to_string()),
            other if other.starts_with("--video=") => video = parse_video(&other[8..])?,
            other if other.starts_with("--text=") => text_progressive = parse_text(&other[7..])?,
            other if other.starts_with('-') => return Err(format!("неизвестный флаг {other}\n{PACK_HELP}")),
            other if input.is_none() => input = Some(PathBuf::from(other)),
            other => return Err(format!("лишний аргумент {other}\n{PACK_HELP}")),
        }
    }
    let input = input.ok_or_else(|| format!("нужен путь\n{PACK_HELP}"))?;
    let key_is_new = key.is_none();
    let key = match key {
        Some(value) if value.is_empty() => return Err(format!("ключ в --key пустой\n{PACK_HELP}")),
        Some(value) => value,
        None => key::generate().map_err(|err| format!("не удалось создать ключ: {err}"))?,
    };
    let output = output.unwrap_or_else(|| default_archive(&input));
    Ok(PackJob { input, output, key, key_is_new, video, text_progressive })
}

fn parse_text(value: &str) -> Result<bool, String> {
    match value {
        "progressive" | "on" => Ok(true),
        "asis" | "as-is" | "original" | "off" => Ok(false),
        _ => Err(format!("--text ждёт progressive или asis\n{PACK_HELP}")),
    }
}

fn parse_video(value: &str) -> Result<u8, String> {
    if value == "original" || value == "0" {
        return Ok(0);
    }
    match value.parse::<u8>() {
        Ok(level) if (1..=9).contains(&level) => Ok(level),
        _ => Err(format!("--video ждёт original или число от 1 до 9\n{PACK_HELP}")),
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
            other if other.starts_with('-') => return Err(format!("неизвестный флаг {other}\n{UNPACK_HELP}")),
            other if archive.is_none() => archive = Some(PathBuf::from(other)),
            other => return Err(format!("лишний аргумент {other}\n{UNPACK_HELP}")),
        }
    }
    let archive = archive.ok_or_else(|| format!("нужен архив\n{UNPACK_HELP}"))?;
    let key = key.filter(|value| !value.is_empty()).ok_or_else(|| format!("нужен --key\n{UNPACK_HELP}"))?;
    let output = output.unwrap_or_else(|| default_dest(&archive));
    Ok(UnpackJob { archive, output, key })
}

fn need(iter: &mut std::slice::Iter<String>, flag: &str) -> Result<String, String> {
    iter.next().cloned().ok_or_else(|| format!("после {flag} нужно значение"))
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
borr pack <путь> [--key <пароль>] [--out файл.borr] [--video original|1-9] [--text progressive|asis]
borr unpack <файл.borr> --key <пароль> [--out папка]

Без --key команда pack создаёт новый ключ и показывает его один раз. Для unpack --key обязателен.
pack пишет только архив .borr. unpack создаёт unpack.log.
--video original оставляет исходное видео. 1 слабее сжимает, 9 сильнее.
--text progressive сжимает смысл текста и стоит по умолчанию. --text asis хранит текст как есть.
--help и --version печатают справку и номер версии.";

const PACK_HELP: &str = "\
borr pack <путь> [--key <пароль>] [--out файл.borr] [--video original|1-9] [--text progressive|asis]

Без --key создаётся новый ключ и показывается один раз. На диск пишется только архив .borr.
--video original оставляет исходное видео. 1 слабее сжимает, 9 сильнее.
--text progressive сжимает смысл текста и стоит по умолчанию. --text asis хранит текст как есть.
--help и --version печатают справку и номер версии.";

const UNPACK_HELP: &str = "\
borr unpack <файл.borr> --key <пароль> [--out папка]

--key обязателен. В папке результата создаётся unpack.log.
--help и --version печатают справку и номер версии.";

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::process::Command;

    #[test]
    fn chunk_archive_size_versus_seven() {
        let corpus = Path::new("/tmp/corpora/silesia/dickens");
        let raw = fs::read(corpus).expect("нужен /tmp/corpora/silesia/dickens");
        assert!(raw.len() >= 2_097_152, "dickens короче 2 МБ");
        let chunk = &raw[..2_097_152];

        let dir = Path::new("/tmp/text-chunk");
        fs::create_dir_all(dir).expect("tmp");
        let src = dir.join("freq-2mb");
        fs::write(&src, chunk).expect("chunk");

        let archive = dir.join("freq-2mb-size.borr");
        let _ = fs::remove_file(&archive);
        let report = pack_path(&src, &archive, "sizebench").expect("pack");
        let borr = report.bytes;

        let seven_path = dir.join("freq-2mb-size.7z");
        let _ = fs::remove_file(&seven_path);
        let seven_status = Command::new("7z")
            .args(["a", "-t7z", "-mx=9", "-bd", "-y"])
            .arg(&seven_path)
            .arg(&src)
            .status()
            .expect("7z");
        assert!(seven_status.success(), "7z");
        let seven = fs::metadata(&seven_path).expect("7z size").len();

        println!("chunk raw={}", chunk.len());
        println!("BORR {borr}");
        println!("7-zip {seven}");
        if borr < seven {
            println!("BORR меньше 7-zip на {}", seven - borr);
        } else if borr > seven {
            println!("BORR больше 7-zip на {}", borr - seven);
        } else {
            println!("BORR равен 7-zip");
        }
    }
}
