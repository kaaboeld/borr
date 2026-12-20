//! Full Unicode scalar table, grouped by UTF-8 width.
//! The table lives in the binary. The archive stores only indices.

pub const ESCAPE: u8 = 0xFF;
const CYR_START: u32 = 0x0400;
const CYR_END: u32 = 0x045F;

#[derive(Clone, Copy)]
pub struct UtfRange {
    pub start: u32,
    pub end: u32,
    pub utf8_len: u8,
    pub index_base: u32,
}

/// All valid Unicode scalars, grouped by UTF-8 byte width.
pub const RANGES: &[UtfRange] = &[
    UtfRange {
        start: 0x0000,
        end: 0x007F,
        utf8_len: 1,
        index_base: 0,
    },
    UtfRange {
        start: 0x0080,
        end: 0x07FF,
        utf8_len: 2,
        index_base: 0x80,
    },
    UtfRange {
        start: 0x0800,
        end: 0xD7FF,
        utf8_len: 3,
        index_base: 0x800,
    },
    UtfRange {
        start: 0xE000,
        end: 0xFFFF,
        utf8_len: 3,
        index_base: 0xD800,
    },
    UtfRange {
        start: 0x1_0000,
        end: 0x10_FFFF,
        utf8_len: 4,
        index_base: 0xF800,
    },
];

/// Frequent marks packed into the remaining 1-byte slots 0xE0..=0xFE.
pub const FREQUENT_MARKS: &[u32] = &[
    0x00A0, 0x00AB, 0x00BB, 0x00B0, 0x00B7, 0x2010, 0x2011, 0x2012, 0x2013, 0x2014, 0x2015, 0x2018,
    0x2019, 0x201A, 0x201C, 0x201D, 0x201E, 0x2020, 0x2021, 0x2022, 0x2026, 0x2030, 0x2039, 0x203A,
    0x20AC, 0x2116, 0x2122,
];

pub fn baked_len() -> usize {
    std::mem::size_of_val(RANGES) + std::mem::size_of_val(FREQUENT_MARKS)
}

pub fn range_of(cp: u32) -> Option<&'static UtfRange> {
    RANGES.iter().find(|range| cp >= range.start && cp <= range.end)
}

pub fn index_of(cp: u32) -> Option<u32> {
    let range = range_of(cp)?;
    Some(range.index_base + (cp - range.start))
}

pub fn scalar_of(index: u32) -> Option<u32> {
    for range in RANGES {
        let width = range.end - range.start + 1;
        if index >= range.index_base && index < range.index_base + width {
            return Some(range.start + (index - range.index_base));
        }
    }
    None
}

pub fn decode_at(data: &[u8], pos: usize) -> Option<(u32, usize)> {
    let first = *data.get(pos)?;
    if first < 0x80 {
        return Some((first as u32, 1));
    }
    if first & 0xE0 == 0xC0 {
        let b1 = *data.get(pos + 1)?;
        if b1 & 0xC0 != 0x80 {
            return None;
        }
        let cp = (((first & 0x1F) as u32) << 6) | (b1 & 0x3F) as u32;
        if cp < 0x80 {
            return None;
        }
        return Some((cp, 2));
    }
    if first & 0xF0 == 0xE0 {
        let b1 = *data.get(pos + 1)?;
        let b2 = *data.get(pos + 2)?;
        if b1 & 0xC0 != 0x80 || b2 & 0xC0 != 0x80 {
            return None;
        }
        let cp = (((first & 0x0F) as u32) << 12) | (((b1 & 0x3F) as u32) << 6) | (b2 & 0x3F) as u32;
        if cp < 0x800 || (0xD800..=0xDFFF).contains(&cp) {
            return None;
        }
        return Some((cp, 3));
    }
    if first & 0xF8 == 0xF0 {
        let b1 = *data.get(pos + 1)?;
        let b2 = *data.get(pos + 2)?;
        let b3 = *data.get(pos + 3)?;
        if b1 & 0xC0 != 0x80 || b2 & 0xC0 != 0x80 || b3 & 0xC0 != 0x80 {
            return None;
        }
        let cp = (((first & 0x07) as u32) << 18)
            | (((b1 & 0x3F) as u32) << 12)
            | (((b2 & 0x3F) as u32) << 6)
            | (b3 & 0x3F) as u32;
        if !(0x1_0000..=0x10_FFFF).contains(&cp) {
            return None;
        }
        return Some((cp, 4));
    }
    None
}

pub fn encode_scalar(cp: u32, out: &mut Vec<u8>) -> Option<()> {
    range_of(cp)?;
    if cp <= 0x7F {
        out.push(cp as u8);
    } else if cp <= 0x7FF {
        out.push(0xC0 | ((cp >> 6) as u8));
        out.push(0x80 | ((cp & 0x3F) as u8));
    } else if cp <= 0xFFFF {
        out.push(0xE0 | ((cp >> 12) as u8));
        out.push(0x80 | (((cp >> 6) & 0x3F) as u8));
        out.push(0x80 | ((cp & 0x3F) as u8));
    } else {
        out.push(0xF0 | ((cp >> 18) as u8));
        out.push(0x80 | (((cp >> 12) & 0x3F) as u8));
        out.push(0x80 | (((cp >> 6) & 0x3F) as u8));
        out.push(0x80 | ((cp & 0x3F) as u8));
    }
    Some(())
}

fn frequent_mark(cp: u32) -> Option<u8> {
    match cp {
        0x00A0 => Some(0xE0),
        0x00AB => Some(0xE1),
        0x00BB => Some(0xE2),
        0x00B0 => Some(0xE3),
        0x00B7 => Some(0xE4),
        0x2010 => Some(0xE5),
        0x2011 => Some(0xE6),
        0x2012 => Some(0xE7),
        0x2013 => Some(0xE8),
        0x2014 => Some(0xE9),
        0x2015 => Some(0xEA),
        0x2018 => Some(0xEB),
        0x2019 => Some(0xEC),
        0x201A => Some(0xED),
        0x201C => Some(0xEE),
        0x201D => Some(0xEF),
        0x201E => Some(0xF0),
        0x2020 => Some(0xF1),
        0x2021 => Some(0xF2),
        0x2022 => Some(0xF3),
        0x2026 => Some(0xF4),
        0x2030 => Some(0xF5),
        0x2039 => Some(0xF6),
        0x203A => Some(0xF7),
        0x20AC => Some(0xF8),
        0x2116 => Some(0xF9),
        0x2122 => Some(0xFA),
        _ => None,
    }
}

fn mark_of(code: u8) -> Option<u32> {
    if !(0xE0..=0xFE).contains(&code) {
        return None;
    }
    FREQUENT_MARKS.get((code - 0xE0) as usize).copied()
}

pub fn pack_scalar(cp: u32, out: &mut Vec<u8>) -> Option<()> {
    index_of(cp)?;
    if cp <= 0x7F {
        out.push(cp as u8);
        return Some(());
    }
    if (CYR_START..=CYR_END).contains(&cp) {
        out.push(0x80 + (cp - CYR_START) as u8);
        return Some(());
    }
    if let Some(code) = frequent_mark(cp) {
        out.push(code);
        return Some(());
    }
    let index = index_of(cp)?;
    out.push(ESCAPE);
    out.extend_from_slice(&index.to_le_bytes()[..3]);
    Some(())
}

pub fn unpack_scalar(data: &[u8], pos: usize) -> Option<(u32, usize)> {
    let code = *data.get(pos)?;
    if code <= 0x7F {
        return Some((code as u32, 1));
    }
    if (0x80..=0xDF).contains(&code) {
        return Some((CYR_START + (code - 0x80) as u32, 1));
    }
    if let Some(cp) = mark_of(code) {
        return Some((cp, 1));
    }
    if code != ESCAPE {
        return None;
    }
    let b0 = *data.get(pos + 1)? as u32;
    let b1 = *data.get(pos + 2)? as u32;
    let b2 = *data.get(pos + 3)? as u32;
    let index = b0 | (b1 << 8) | (b2 << 16);
    Some((scalar_of(index)?, 4))
}

pub fn pack_text(data: &[u8]) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(data.len());
    let mut pos = 0usize;
    while pos < data.len() {
        let (cp, width) = decode_at(data, pos)?;
        pack_scalar(cp, &mut out)?;
        pos += width;
    }
    Some(out)
}

pub fn unpack_text(data: &[u8]) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(data.len());
    let mut pos = 0usize;
    while pos < data.len() {
        let (cp, width) = unpack_scalar(data, pos)?;
        encode_scalar(cp, &mut out)?;
        pos += width;
    }
    Some(out)
}
