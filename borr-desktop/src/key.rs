//! A new random key for an archive packed without `--key`.

use std::fs::File;
use std::io::{self, Read};

/// 32 symbols, five bits each. No I, L, O, or U.
const ALPHABET: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";
const GROUPS: usize = 8;
const GROUP_LEN: usize = 4;

/// Eight groups of four symbols, 160 random bits. The app uses the same form.
pub fn generate() -> io::Result<String> {
    let mut random = [0u8; GROUPS * GROUP_LEN];
    File::open("/dev/urandom")?.read_exact(&mut random)?;
    Ok(format(&random))
}

fn format(random: &[u8]) -> String {
    random
        .chunks(GROUP_LEN)
        .map(|group| group.iter().map(|byte| ALPHABET[(byte & 31) as usize] as char).collect::<String>())
        .collect::<Vec<_>>()
        .join("-")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn key_has_eight_groups_and_changes() {
        let first = generate().unwrap();
        let second = generate().unwrap();
        assert_ne!(first, second);
        let groups: Vec<&str> = first.split('-').collect();
        assert_eq!(groups.len(), GROUPS);
        assert!(groups.iter().all(|group| group.len() == GROUP_LEN && group.bytes().all(|b| ALPHABET.contains(&b))));
    }
}
