//! Outer seal. The header is public. The procedural container is ciphertext.

use std::fs::File;
use std::io::Read;

use crate::aes;
use crate::sha256;
use crate::BorrError;

pub const MAGIC: &[u8; 4] = b"BSE1";
pub const VERSION: u8 = 1;
pub const KDF_PBKDF2: u8 = 2;
pub const AEAD_AES256_CTR_HMAC: u8 = 2;
pub const SALT_LEN: usize = 16;
pub const NONCE_LEN: usize = 12;
pub const HEADER_LEN: usize = 44;
const TAG_LEN: usize = aes::TAG_LEN;
const PBKDF2_ITERS: u32 = 100_000;

pub struct PublicHeader {
    pub version: u8,
    pub salt: [u8; SALT_LEN],
    pub nonce: [u8; NONCE_LEN],
    pub cipher_len: u64,
}

pub(crate) struct PreparedSeal {
    pub salt: [u8; SALT_LEN],
    pub nonce: [u8; NONCE_LEN],
    pub key: [u8; 32],
}

pub fn seal(plain: &[u8], password: &str) -> Result<Vec<u8>, BorrError> {
    let prepared = prepare(password)?;
    seal_prepared(plain, &prepared)
}

pub(crate) fn prepare(password: &str) -> Result<PreparedSeal, BorrError> {
    require_password(password)?;
    let salt = random_array::<SALT_LEN>()?;
    let nonce = random_array::<NONCE_LEN>()?;
    let key = derive_key(password.as_bytes(), &salt)?;
    Ok(PreparedSeal { salt, nonce, key })
}

pub(crate) fn seal_prepared(plain: &[u8], prepared: &PreparedSeal) -> Result<Vec<u8>, BorrError> {
    let cipher_len = (plain.len() + TAG_LEN) as u64;
    let header = header_bytes(prepared.salt, prepared.nonce, cipher_len);
    let (enc_key, mac_key) = split_keys(&prepared.key, &prepared.salt);
    let ct = aes::seal(&enc_key, &mac_key, &prepared.nonce, &header, plain);
    if ct.len() as u64 != cipher_len {
        return Err(BorrError::Format("ciphertext size does not match".into()));
    }
    let mut out = header;
    out.extend_from_slice(&ct);
    Ok(out)
}

pub(crate) fn key_from_password(blob: &[u8], password: &str) -> Result<[u8; 32], BorrError> {
    require_password(password)?;
    let header = open_header(blob)?;
    derive_key(password.as_bytes(), &header.salt)
}

pub fn open_header(blob: &[u8]) -> Result<PublicHeader, BorrError> {
    if blob.len() < HEADER_LEN || &blob[..4] != MAGIC {
        return Err(BorrError::Format("this is not a sealed .borr archive".into()));
    }
    if blob[4] != VERSION || blob[5] != KDF_PBKDF2 || blob[6] != AEAD_AES256_CTR_HMAC {
        return Err(BorrError::Format("unknown seal version".into()));
    }
    let mut salt = [0u8; SALT_LEN];
    let mut nonce = [0u8; NONCE_LEN];
    salt.copy_from_slice(&blob[8..24]);
    nonce.copy_from_slice(&blob[24..36]);
    let cipher_len = u64::from_be_bytes(blob[36..44].try_into().unwrap());
    if blob.len() as u64 != HEADER_LEN as u64 + cipher_len {
        return Err(BorrError::Format("archive size does not match the header".into()));
    }
    Ok(PublicHeader { version: blob[4], salt, nonce, cipher_len })
}

pub fn open(blob: &[u8], password: &str) -> Result<Vec<u8>, BorrError> {
    require_password(password)?;
    let header = open_header(blob)?;
    let key = derive_key(password.as_bytes(), &header.salt)?;
    let (enc_key, mac_key) = split_keys(&key, &header.salt);
    let ct = &blob[HEADER_LEN..];
    aes::open(&enc_key, &mac_key, &header.nonce, &blob[..HEADER_LEN], ct).ok_or(BorrError::BadKey)
}

fn require_password(password: &str) -> Result<(), BorrError> {
    if password.is_empty() {
        Err(BorrError::Usage("need --key".into()))
    } else {
        Ok(())
    }
}

fn derive_key(password: &[u8], salt: &[u8]) -> Result<[u8; 32], BorrError> {
    let mut key = [0u8; 32];
    sha256::pbkdf2(password, salt, PBKDF2_ITERS, &mut key);
    Ok(key)
}

fn split_keys(key: &[u8; 32], salt: &[u8; SALT_LEN]) -> ([u8; 32], [u8; 32]) {
    let mut material = [0u8; 64];
    sha256::pbkdf2(key, salt, 1, &mut material);
    let mut enc_key = [0u8; 32];
    let mut mac_key = [0u8; 32];
    enc_key.copy_from_slice(&material[..32]);
    mac_key.copy_from_slice(&material[32..]);
    (enc_key, mac_key)
}

fn header_bytes(salt: [u8; SALT_LEN], nonce: [u8; NONCE_LEN], cipher_len: u64) -> Vec<u8> {
    let mut header = Vec::with_capacity(HEADER_LEN);
    header.extend_from_slice(MAGIC);
    header.push(VERSION);
    header.push(KDF_PBKDF2);
    header.push(AEAD_AES256_CTR_HMAC);
    header.push(0);
    header.extend_from_slice(&salt);
    header.extend_from_slice(&nonce);
    header.extend_from_slice(&cipher_len.to_be_bytes());
    header
}

fn random_array<const N: usize>() -> Result<[u8; N], BorrError> {
    let mut buf = [0u8; N];
    let mut file = File::open("/dev/urandom").map_err(BorrError::Io)?;
    file.read_exact(&mut buf).map_err(BorrError::Io)?;
    Ok(buf)
}

pub fn seal_label() -> String {
    format!("pbkdf2-hmac-sha256 i={PBKDF2_ITERS} aes-256-ctr hmac-sha256")
}
