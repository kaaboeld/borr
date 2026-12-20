//! Crystal output. The sealed BORR container is written as a map of points.
//! Each point has five values: x, y, z, orientation, and size.
//! This layer does not replace the archive. It only prepares a write map.

use crate::sha256;

const MAGIC: &[u8; 4] = b"CRY5";
const VERSION: u8 = 1;
const PLANE: u32 = 256;
const PITCH_UM: u32 = 1;
const HEADER_LEN: usize = 4 + 1 + 4 + 32;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Spot {
    pub x: u32,
    pub y: u32,
    pub z: u32,
    pub orientation: u8,
    pub size: u8,
}

pub struct CrystalMap {
    pub payload_len: u32,
    pub spots: Vec<Spot>,
}

pub fn encode(archive: &[u8]) -> CrystalMap {
    let mut blob = Vec::with_capacity(HEADER_LEN + archive.len());
    blob.extend_from_slice(MAGIC);
    blob.push(VERSION);
    blob.extend_from_slice(&(archive.len() as u32).to_be_bytes());
    blob.extend_from_slice(&sha256::digest(archive));
    blob.extend_from_slice(archive);

    let mut spots = Vec::new();
    let mut acc = 0u16;
    let mut bits = 0u8;
    for byte in blob {
        acc = (acc << 8) | byte as u16;
        bits += 8;
        while bits >= 5 {
            bits -= 5;
            let symbol = ((acc >> bits) & 0x1f) as u8;
            spots.push(spot_at(spots.len(), symbol));
        }
    }
    if bits > 0 {
        let symbol = ((acc << (5 - bits)) & 0x1f) as u8;
        spots.push(spot_at(spots.len(), symbol));
    }
    CrystalMap {
        payload_len: archive.len() as u32,
        spots,
    }
}

pub fn decode(map: &CrystalMap) -> Option<Vec<u8>> {
    let mut bytes = Vec::new();
    let mut acc = 0u16;
    let mut bits = 0u8;
    for spot in &map.spots {
        if spot.orientation > 7 || spot.size > 3 {
            return None;
        }
        let symbol = spot.orientation | (spot.size << 3);
        acc = (acc << 5) | symbol as u16;
        bits += 5;
        while bits >= 8 {
            bits -= 8;
            bytes.push(((acc >> bits) & 0xff) as u8);
        }
    }
    if bytes.len() < HEADER_LEN || &bytes[..4] != MAGIC || bytes[4] != VERSION {
        return None;
    }
    let payload_len = u32::from_be_bytes(bytes[5..9].try_into().ok()?) as usize;
    if payload_len != map.payload_len as usize || bytes.len() < HEADER_LEN + payload_len {
        return None;
    }
    let payload = bytes[HEADER_LEN..HEADER_LEN + payload_len].to_vec();
    let digest = sha256::digest(&payload);
    if digest.as_slice() != &bytes[9..HEADER_LEN] {
        return None;
    }
    Some(payload)
}

pub fn write_map(map: &CrystalMap) -> String {
    let mut out = String::new();
    out.push_str("BORR-CRYSTAL 1\n");
    out.push_str(&format!("pitch_um {PITCH_UM}\n"));
    out.push_str(&format!("plane {PLANE}\n"));
    out.push_str(&format!("spots {}\n", map.spots.len()));
    out.push_str(&format!("payload_len {}\n", map.payload_len));
    out.push_str("# x y z orientation_deg size\n");
    for spot in &map.spots {
        out.push_str(&format!(
            "{} {} {} {:.1} {}\n",
            spot.x,
            spot.y,
            spot.z,
            orientation_deg(spot.orientation),
            spot.size
        ));
    }
    out
}

pub fn read_map(text: &str) -> Option<CrystalMap> {
    let mut payload_len = None;
    let mut spots = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with("BORR-CRYSTAL") {
            continue;
        }
        if let Some(value) = line.strip_prefix("payload_len ") {
            payload_len = value.parse().ok();
            continue;
        }
        if line.starts_with("pitch_um ") || line.starts_with("plane ") || line.starts_with("spots ") {
            continue;
        }
        let mut parts = line.split_whitespace();
        let x = parts.next()?.parse().ok()?;
        let y = parts.next()?.parse().ok()?;
        let z = parts.next()?.parse().ok()?;
        let degrees: f32 = parts.next()?.parse().ok()?;
        let size = parts.next()?.parse().ok()?;
        let orientation = orientation_code(degrees)?;
        spots.push(Spot { x, y, z, orientation, size });
    }
    Some(CrystalMap {
        payload_len: payload_len?,
        spots,
    })
}

fn spot_at(index: usize, symbol: u8) -> Spot {
    let index = index as u32;
    Spot {
        x: index % PLANE,
        y: (index / PLANE) % PLANE,
        z: index / (PLANE * PLANE),
        orientation: symbol & 7,
        size: symbol >> 3,
    }
}

fn orientation_deg(code: u8) -> f32 {
    code as f32 * 22.5
}

fn orientation_code(degrees: f32) -> Option<u8> {
    let code = (degrees / 22.5).round() as i32;
    if (0..8).contains(&code) && (orientation_deg(code as u8) - degrees).abs() < 0.05 {
        Some(code as u8)
    } else {
        None
    }
}
