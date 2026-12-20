//! AES-256 in CTR mode plus HMAC-SHA256. Encrypt-then-MAC.

use crate::sha256;

const SBOX: [u8; 256] = [
    0x63, 0x7c, 0x77, 0x7b, 0xf2, 0x6b, 0x6f, 0xc5, 0x30, 0x01, 0x67, 0x2b, 0xfe, 0xd7, 0xab, 0x76,
    0xca, 0x82, 0xc9, 0x7d, 0xfa, 0x59, 0x47, 0xf0, 0xad, 0xd4, 0xa2, 0xaf, 0x9c, 0xa4, 0x72, 0xc0,
    0xb7, 0xfd, 0x93, 0x26, 0x36, 0x3f, 0xf7, 0xcc, 0x34, 0xa5, 0xe5, 0xf1, 0x71, 0xd8, 0x31, 0x15,
    0x04, 0xc7, 0x23, 0xc3, 0x18, 0x96, 0x05, 0x9a, 0x07, 0x12, 0x80, 0xe2, 0xeb, 0x27, 0xb2, 0x75,
    0x09, 0x83, 0x2c, 0x1a, 0x1b, 0x6e, 0x5a, 0xa0, 0x52, 0x3b, 0xd6, 0xb3, 0x29, 0xe3, 0x2f, 0x84,
    0x53, 0xd1, 0x00, 0xed, 0x20, 0xfc, 0xb1, 0x5b, 0x6a, 0xcb, 0xbe, 0x39, 0x4a, 0x4c, 0x58, 0xcf,
    0xd0, 0xef, 0xaa, 0xfb, 0x43, 0x4d, 0x33, 0x85, 0x45, 0xf9, 0x02, 0x7f, 0x50, 0x3c, 0x9f, 0xa8,
    0x51, 0xa3, 0x40, 0x8f, 0x92, 0x9d, 0x38, 0xf5, 0xbc, 0xb6, 0xda, 0x21, 0x10, 0xff, 0xf3, 0xd2,
    0xcd, 0x0c, 0x13, 0xec, 0x5f, 0x97, 0x44, 0x17, 0xc4, 0xa7, 0x7e, 0x3d, 0x64, 0x5d, 0x19, 0x73,
    0x60, 0x81, 0x4f, 0xdc, 0x22, 0x2a, 0x90, 0x88, 0x46, 0xee, 0xb8, 0x14, 0xde, 0x5e, 0x0b, 0xdb,
    0xe0, 0x32, 0x3a, 0x0a, 0x49, 0x06, 0x24, 0x5c, 0xc2, 0xd3, 0xac, 0x62, 0x91, 0x95, 0xe4, 0x79,
    0xe7, 0xc8, 0x37, 0x6d, 0x8d, 0xd5, 0x4e, 0xa9, 0x6c, 0x56, 0xf4, 0xea, 0x65, 0x7a, 0xae, 0x08,
    0xba, 0x78, 0x25, 0x2e, 0x1c, 0xa6, 0xb4, 0xc6, 0xe8, 0xdd, 0x74, 0x1f, 0x4b, 0xbd, 0x8b, 0x8a,
    0x70, 0x3e, 0xb5, 0x66, 0x48, 0x03, 0xf6, 0x0e, 0x61, 0x35, 0x57, 0xb9, 0x86, 0xc1, 0x1d, 0x9e,
    0xe1, 0xf8, 0x98, 0x11, 0x69, 0xd9, 0x8e, 0x94, 0x9b, 0x1e, 0x87, 0xe9, 0xce, 0x55, 0x28, 0xdf,
    0x8c, 0xa1, 0x89, 0x0d, 0xbf, 0xe6, 0x42, 0x68, 0x41, 0x99, 0x2d, 0x0f, 0xb0, 0x54, 0xbb, 0x16,
];

const RCON: [u8; 10] = [0x01, 0x02, 0x04, 0x08, 0x10, 0x20, 0x40, 0x80, 0x1b, 0x36];

pub const TAG_LEN: usize = 32;

pub fn seal(enc_key: &[u8; 32], mac_key: &[u8; 32], nonce: &[u8; 12], aad: &[u8], plain: &[u8]) -> Vec<u8> {
    let mut cipher = plain.to_vec();
    ctr(enc_key, nonce, &mut cipher);
    let tag = mac(mac_key, aad, nonce, &cipher);
    cipher.extend_from_slice(&tag);
    cipher
}

pub fn open(
    enc_key: &[u8; 32],
    mac_key: &[u8; 32],
    nonce: &[u8; 12],
    aad: &[u8],
    sealed: &[u8],
) -> Option<Vec<u8>> {
    if sealed.len() < TAG_LEN {
        return None;
    }
    let split = sealed.len() - TAG_LEN;
    let cipher = &sealed[..split];
    let tag = &sealed[split..];
    let expect = mac(mac_key, aad, nonce, cipher);
    if !sha256::tags_equal(tag, &expect) {
        return None;
    }
    let mut plain = cipher.to_vec();
    ctr(enc_key, nonce, &mut plain);
    Some(plain)
}

fn mac(mac_key: &[u8; 32], aad: &[u8], nonce: &[u8; 12], cipher: &[u8]) -> [u8; 32] {
    let mut data = Vec::with_capacity(aad.len() + nonce.len() + cipher.len());
    data.extend_from_slice(aad);
    data.extend_from_slice(nonce);
    data.extend_from_slice(cipher);
    sha256::hmac(mac_key, &data)
}

fn ctr(key: &[u8; 32], nonce: &[u8; 12], data: &mut [u8]) {
    let round_keys = expand(key);
    let mut counter = 1u32;
    let mut offset = 0usize;
    while offset < data.len() {
        let mut block = [0u8; 16];
        block[..12].copy_from_slice(nonce);
        block[12..].copy_from_slice(&counter.to_be_bytes());
        encrypt_block(&round_keys, &mut block);
        let take = (data.len() - offset).min(16);
        for i in 0..take {
            data[offset + i] ^= block[i];
        }
        offset += take;
        counter = counter.wrapping_add(1);
    }
}

fn expand(key: &[u8; 32]) -> [u8; 240] {
    let mut round_keys = [0u8; 240];
    round_keys[..32].copy_from_slice(key);
    let mut bytes = 32usize;
    let mut rcon = 0usize;
    while bytes < 240 {
        let mut temp = [
            round_keys[bytes - 4],
            round_keys[bytes - 3],
            round_keys[bytes - 2],
            round_keys[bytes - 1],
        ];
        if bytes % 32 == 0 {
            temp = [
                SBOX[temp[1] as usize] ^ RCON[rcon],
                SBOX[temp[2] as usize],
                SBOX[temp[3] as usize],
                SBOX[temp[0] as usize],
            ];
            rcon += 1;
        } else if bytes % 32 == 16 {
            temp = [
                SBOX[temp[0] as usize],
                SBOX[temp[1] as usize],
                SBOX[temp[2] as usize],
                SBOX[temp[3] as usize],
            ];
        }
        for i in 0..4 {
            round_keys[bytes] = round_keys[bytes - 32] ^ temp[i];
            bytes += 1;
        }
    }
    round_keys
}

fn encrypt_block(round_keys: &[u8; 240], block: &mut [u8; 16]) {
    add_round_key(block, &round_keys[0..16]);
    for round in 1..14 {
        sub_bytes(block);
        shift_rows(block);
        mix_columns(block);
        add_round_key(block, &round_keys[round * 16..round * 16 + 16]);
    }
    sub_bytes(block);
    shift_rows(block);
    add_round_key(block, &round_keys[224..240]);
}

fn add_round_key(block: &mut [u8; 16], key: &[u8]) {
    for i in 0..16 {
        block[i] ^= key[i];
    }
}

fn sub_bytes(block: &mut [u8; 16]) {
    for byte in block.iter_mut() {
        *byte = SBOX[*byte as usize];
    }
}

fn shift_rows(block: &mut [u8; 16]) {
    let t = *block;
    block[1] = t[5];
    block[5] = t[9];
    block[9] = t[13];
    block[13] = t[1];
    block[2] = t[10];
    block[6] = t[14];
    block[10] = t[2];
    block[14] = t[6];
    block[3] = t[15];
    block[7] = t[3];
    block[11] = t[7];
    block[15] = t[11];
}

fn mix_columns(block: &mut [u8; 16]) {
    for col in 0..4 {
        let i = col * 4;
        let a = block[i];
        let b = block[i + 1];
        let c = block[i + 2];
        let d = block[i + 3];
        block[i] = xtime(a) ^ xtime(b) ^ b ^ c ^ d;
        block[i + 1] = a ^ xtime(b) ^ xtime(c) ^ c ^ d;
        block[i + 2] = a ^ b ^ xtime(c) ^ xtime(d) ^ d;
        block[i + 3] = xtime(a) ^ a ^ b ^ c ^ xtime(d);
    }
}

fn xtime(value: u8) -> u8 {
    let shifted = value << 1;
    if value & 0x80 != 0 {
        shifted ^ 0x1b
    } else {
        shifted
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aes256_fips_block() {
        let mut key = [0u8; 32];
        for i in 0..32 {
            key[i] = i as u8;
        }
        let mut block = [0u8; 16];
        for i in 0..16 {
            block[i] = (i as u8) * 0x11;
        }
        let round_keys = expand(&key);
        encrypt_block(&round_keys, &mut block);
        assert_eq!(
            block,
            [0x8e, 0xa2, 0xb7, 0xca, 0x51, 0x67, 0x45, 0xbf, 0xea, 0xfc, 0x49, 0x90, 0x4b, 0x49, 0x60, 0x89]
        );
    }
}
