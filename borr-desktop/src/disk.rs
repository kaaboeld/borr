//! Disk boundary. The packer writes one archive. The unpacker also writes unpack.log.

use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::seal;
use crate::tree::{self, Member};
use crate::BorrError;

#[derive(Clone)]
pub struct PackReport {
    pub output: PathBuf,
    pub bytes: u64,
    pub lines: Vec<String>,
}

#[derive(Clone)]
pub struct UnpackReport {
    pub output: PathBuf,
    pub log_path: PathBuf,
    pub files: Vec<String>,
}

pub fn pack_path(input: &Path, output: &Path, password: &str) -> Result<PackReport, BorrError> {
    if password.is_empty() {
        return Err(BorrError::Usage("нужен --key".into()));
    }
    if output == input {
        return Err(BorrError::Usage("выход совпадает со входом".into()));
    }
    let members = read_tree(input)?;
    let prepared = seal::prepare(password)?;
    crate::codec::set_alli_seed(Some(prepared.key));
    crate::sense::set_key(Some(password));
    let packed_inner = tree::pack_members(&members);
    crate::sense::set_key(None);
    crate::codec::set_alli_seed(None);
    let (plain, packed) = packed_inner.map_err(BorrError::Format)?;
    let sealed = seal::seal_prepared(&plain, &prepared)?;
    if let Some(parent) = output.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)?;
        }
    }
    fs::write(output, &sealed)?;
    let mut lines = Vec::new();
    for member in &packed {
        lines.push(format!(
            "{}  {}  {} → {} байт",
            member.path, member.codec, member.raw_len, member.stored
        ));
    }
    let (structure, lexical, bytes, stitch) = crate::codec::phlegethon_sizes();
    if structure + lexical + bytes + stitch > 0 {
        lines.push(format!(
            "фокус структура: {structure} байт; лексика: {lexical} байт; байты: {bytes} байт; сшивка: {stitch} байт"
        ));
    }
    let (covered, total) = crate::codec::acheron_cover();
    if total > 0 {
        let percent = covered as f64 * 100.0 / total as f64;
        lines.push(format!(
            "покрытие модели: {covered} из {total} байт ({percent:.1}%)"
        ));
    }
    for (pass, size, hash) in crate::codec::lethe_report() {
        lines.push(format!(
            "проход {pass}: {size} байт  sha256={}",
            hash.iter().map(|byte| format!("{byte:02x}")).collect::<String>()
        ));
    }
    lines.push(format!("архив: {}", output.display()));
    lines.push(format!("размер: {} байт", sealed.len()));
    lines.push("печать: AES-256-CTR и HMAC-SHA256, ключ из PBKDF2".into());
    Ok(PackReport { output: output.to_path_buf(), bytes: sealed.len() as u64, lines })
}

pub fn unpack_path(archive: &Path, dest: &Path, password: &str) -> Result<UnpackReport, BorrError> {
    if password.is_empty() {
        return Err(BorrError::Usage("нужен --key".into()));
    }
    fs::create_dir_all(dest)?;
    let log_path = dest.join("unpack.log");
    let mut log = Log::create(&log_path)?;
    let blob = match fs::read(archive) {
        Ok(blob) => blob,
        Err(err) => {
            log.line("read", &err.to_string());
            return Err(err.into());
        }
    };
    log.line("read", &format!("{} байт  {}", blob.len(), archive.display()));
    let header = match seal::open_header(&blob) {
        Ok(header) => header,
        Err(err) => {
            log.line("header", &err.to_string());
            return Err(err);
        }
    };
    log.line(
        "header",
        &format!(
            "magic=BSE1 version={} salt={} nonce={} cipher={}",
            header.version,
            tree::hex(&header.salt),
            tree::hex(&header.nonce),
            header.cipher_len
        ),
    );
    log.line("kdf", &seal::seal_label());
    let plain = match seal::open(&blob, password) {
        Ok(plain) => plain,
        Err(err) => {
            log.line("decrypt", "отказ: подлинность не сошлась");
            return Err(err);
        }
    };
    log.line("decrypt", &format!("ok  открыто {} байт рецепта", plain.len()));
    let key = match seal::key_from_password(&blob, password) {
        Ok(key) => key,
        Err(err) => {
            log.line("kdf", "отказ");
            return Err(err);
        }
    };
    crate::codec::set_alli_seed(Some(key));
    crate::sense::set_key(Some(password));
    let opened = tree::unpack_members(&plain);
    crate::sense::set_key(None);
    crate::codec::set_alli_seed(None);
    let opened = match opened {
        Ok(opened) => opened,
        Err(err) => {
            log.line("recipe", &err);
            return Err(BorrError::Format(err));
        }
    };
    let mut files = Vec::new();
    for member in &opened.members {
        let path = dest.join(&member.path);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        match member.kind {
            1 => {
                fs::create_dir_all(&path)?;
                set_mode(&path, member.mode)?;
                log.line("entry", &format!("{}  каталог  mode={:04o}", member.path, member.mode));
            }
            2 => {
                write_symlink(&path, &member.bytes)?;
                log.line("entry", &format!("{}  ссылка", member.path));
                files.push(member.path.clone());
            }
            _ => {
                fs::write(&path, &member.bytes)?;
                set_mode(&path, member.mode)?;
                log.line(
                    "entry",
                    &format!("{}  файл  {} байт  mode={:04o}", member.path, member.bytes.len(), member.mode),
                );
                files.push(member.path.clone());
            }
        }
    }
    for check in &opened.checks {
        log.line(
            "checksum",
            &format!("{}  sha256={}  anchor={}", check.path, check.sha256, check.anchor),
        );
    }
    log.line("done", &format!("файлов {}", files.len()));
    Ok(UnpackReport { output: dest.to_path_buf(), log_path, files })
}

struct Log {
    file: File,
}

impl Log {
    fn create(path: &Path) -> Result<Self, BorrError> {
        let mut log = Self { file: File::create(path)? };
        log.line("start", "borr-unpack");
        Ok(log)
    }

    fn line(&mut self, stage: &str, message: &str) {
        let _ = writeln!(self.file, "{}  {stage}  {message}", utc_now());
        let _ = self.file.flush();
    }
}

fn read_tree(input: &Path) -> Result<Vec<Member>, BorrError> {
    let meta = fs::symlink_metadata(input)?;
    if meta.file_type().is_symlink() {
        let target = fs::read_link(input)?;
        return Ok(vec![Member {
            path: file_name(input)?,
            kind: 2,
            mode: mode_of(&meta),
            bytes: target.to_string_lossy().into_owned().into_bytes(),
        }]);
    }
    if meta.is_file() {
        return Ok(vec![Member {
            path: file_name(input)?,
            kind: 0,
            mode: mode_of(&meta),
            bytes: fs::read(input)?,
        }]);
    }
    if !meta.is_dir() {
        return Err(BorrError::Format("вход не файл и не папка".into()));
    }
    let mut members = Vec::new();
    walk(input, input, &mut members)?;
    Ok(members)
}

fn walk(root: &Path, dir: &Path, out: &mut Vec<Member>) -> Result<(), BorrError> {
    let mut names: Vec<_> = fs::read_dir(dir)?.collect::<Result<Vec<_>, _>>()?;
    names.sort_by_key(|entry| entry.file_name());
    let mut dirs = Vec::new();
    for entry in names {
        let path = entry.path();
        let meta = fs::symlink_metadata(&path)?;
        let rel = path.strip_prefix(root).unwrap_or(&path);
        let rel_str = rel.to_string_lossy().replace('\\', "/");
        if meta.file_type().is_symlink() {
            let target = fs::read_link(&path)?;
            out.push(Member {
                path: rel_str,
                kind: 2,
                mode: mode_of(&meta),
                bytes: target.to_string_lossy().into_owned().into_bytes(),
            });
        } else if meta.is_dir() {
            dirs.push(path);
        } else if meta.is_file() {
            out.push(Member {
                path: rel_str,
                kind: 0,
                mode: mode_of(&meta),
                bytes: fs::read(&path)?,
            });
        }
    }
    for path in dirs {
        let rel = path.strip_prefix(root).unwrap_or(&path);
        out.push(Member {
            path: rel.to_string_lossy().replace('\\', "/"),
            kind: 1,
            mode: mode_of(&fs::symlink_metadata(&path)?),
            bytes: Vec::new(),
        });
        walk(root, &path, out)?;
    }
    Ok(())
}

fn file_name(path: &Path) -> Result<String, BorrError> {
    path.file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .ok_or_else(|| BorrError::Format("нет имени файла".into()))
}

fn mode_of(meta: &fs::Metadata) -> u32 {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        meta.permissions().mode() & 0o7777
    }
    #[cfg(not(unix))]
    {
        if meta.is_dir() { 0o755 } else { 0o644 }
    }
}

fn set_mode(path: &Path, mode: u32) -> Result<(), BorrError> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(mode))?;
    }
    #[cfg(not(unix))]
    {
        let _ = (path, mode);
    }
    Ok(())
}

fn write_symlink(path: &Path, target: &[u8]) -> Result<(), BorrError> {
    let target = String::from_utf8_lossy(target);
    #[cfg(unix)]
    {
        use std::os::unix::fs::symlink;
        if path.exists() || path.symlink_metadata().is_ok() {
            let _ = fs::remove_file(path);
        }
        symlink(target.as_ref(), path)?;
    }
    #[cfg(not(unix))]
    {
        fs::write(path, target.as_bytes())?;
    }
    Ok(())
}

fn utc_now() -> String {
    let secs = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let days = (secs / 86_400) as i64;
    let tod = secs % 86_400;
    let (year, month, day) = civil_from_days(days);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        tod / 3600,
        (tod % 3600) / 60,
        tod % 60
    )
}

fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if month <= 2 { y + 1 } else { y };
    (year, month as u32, day as u32)
}
