//! OOXML sheet prior. The decoder holds the package skeleton and rebuilds the
//! workbook from the cell strings stored in the archive.

const SHEET_HEAD: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<worksheet xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\">\n  <dimension ref=\"A1:G6\"/>\n  <sheetData>\n    ";
const SHEET_TAIL: &str = "\n  </sheetData>\n</worksheet>";

pub fn debug_tokens(xml: &[u8]) -> String {
    let tokens = lz_tokens(xml);
    let mut lines = Vec::new();
    for token in &tokens {
        match *token {
            Token::Lit(byte) => lines.push(format!("L {byte}")),
            Token::Match(len, dist) => lines.push(format!("M {len} {dist}")),
        }
    }
    let _ = std::fs::write("/tmp/sheet.mine.tokens", lines.join("\n"));
    format!("mine tokens {}", tokens.len())
}

pub fn debug_deflate(xml: &[u8], want: &[u8]) -> String {
    let Some(got) = deflate_level6(xml) else {
        return "deflate none".into();
    };
    let inflated = inflate(&got);
    let round = inflated.as_deref() == Some(xml);
    let same = got == want;
    let _ = std::fs::write("/tmp/sheet.mine.deflate", &got);
    format!("deflate got {} want {} same {} inflate_round {}", got.len(), want.len(), same, round)
}

pub fn debug_prior(data: &[u8]) -> String {
    let Some(cells) = read_cells(data) else {
        return "cells none".into();
    };
    let Some(sheet) = build_sheet(&cells) else {
        return "sheet none".into();
    };
    let Some(packed) = deflate_level6(&sheet) else {
        return "deflate none".into();
    };
    let rebuilt = write_zip(&packed, sheet.len() as u32, crc32(&sheet));
    if rebuilt == data {
        return format!("match cells {} sheet {} pack {}", cells.len(), sheet.len(), packed.len());
    }
    let n = rebuilt.len().min(data.len());
    let mut at = n;
    for i in 0..n {
        if rebuilt[i] != data[i] {
            at = i;
            break;
        }
    }
    format!(
        "mismatch at {at} rebuilt {} orig {} sheet {} pack {} cells {}",
        rebuilt.len(),
        data.len(),
        sheet.len(),
        packed.len(),
        cells.len()
    )
}

pub fn pack_cells(data: &[u8]) -> Option<Vec<u8>> {
    let cells = read_cells(data)?;
    let rebuilt = build_xlsx(&cells)?;
    if rebuilt != data {
        return None;
    }
    let mut out = Vec::new();
    out.push(cells.len() as u8);
    for cell in cells {
        if cell.len() > u16::MAX as usize {
            return None;
        }
        out.extend_from_slice(&(cell.len() as u16).to_le_bytes());
        out.extend_from_slice(&cell);
    }
    Some(out)
}

pub fn open_cells(payload: &[u8]) -> Option<Vec<u8>> {
    let count = *payload.first()? as usize;
    let mut at = 1usize;
    let mut cells = Vec::with_capacity(count);
    for _ in 0..count {
        let len = u16::from_le_bytes(payload.get(at..at + 2)?.try_into().ok()?) as usize;
        at += 2;
        let cell = payload.get(at..at + len)?.to_vec();
        at += len;
        cells.push(cell);
    }
    if at != payload.len() {
        return None;
    }
    build_xlsx(&cells)
}

fn read_cells(data: &[u8]) -> Option<Vec<Vec<u8>>> {
    let sheet = read_zip_part(data, b"xl/worksheets/sheet1.xml")?;
    let text = std::str::from_utf8(&sheet).ok()?;
    let mut cells = Vec::new();
    let mut rest = text;
    while let Some(start) = rest.find("<t>") {
        rest = &rest[start + 3..];
        let end = rest.find("</t>")?;
        cells.push(rest[..end].as_bytes().to_vec());
        rest = &rest[end + 4..];
    }
    if cells.len() != 42 {
        return None;
    }
    Some(cells)
}

fn build_xlsx(cells: &[Vec<u8>]) -> Option<Vec<u8>> {
    if cells.len() != 42 {
        return None;
    }
    let sheet = build_sheet(cells)?;
    let packed = deflate_level6(&sheet)?;
    Some(write_zip(&packed, sheet.len() as u32, crc32(&sheet)))
}

fn build_sheet(cells: &[Vec<u8>]) -> Option<Vec<u8>> {
    let cols = [b'A', b'B', b'C', b'D', b'E', b'F', b'G'];
    let mut out = String::from(SHEET_HEAD);
    let mut at = 0usize;
    for row in 1..=6 {
        out.push_str(&format!("<row r=\"{row}\">"));
        for col in cols {
            let cell = std::str::from_utf8(cells.get(at)?).ok()?;
            at += 1;
            out.push_str(&format!(
                "<c r=\"{col}{row}\" t=\"inlineStr\"><is><t>{cell}</t></is></c>",
                col = col as char
            ));
        }
        out.push_str("</row>");
    }
    out.push_str(SHEET_TAIL);
    Some(out.into_bytes())
}

fn read_zip_part(data: &[u8], want: &[u8]) -> Option<Vec<u8>> {
    let mut at = 0usize;
    while at + 30 <= data.len() && &data[at..at + 4] == b"PK\x03\x04" {
        let method = u16::from_le_bytes(data.get(at + 8..at + 10)?.try_into().ok()?);
        let comp = u32::from_le_bytes(data.get(at + 18..at + 22)?.try_into().ok()?) as usize;
        let raw = u32::from_le_bytes(data.get(at + 22..at + 26)?.try_into().ok()?) as usize;
        let name_len = u16::from_le_bytes(data.get(at + 26..at + 28)?.try_into().ok()?) as usize;
        let extra_len = u16::from_le_bytes(data.get(at + 28..at + 30)?.try_into().ok()?) as usize;
        let name_at = at + 30;
        let name = data.get(name_at..name_at + name_len)?;
        let body_at = name_at + name_len + extra_len;
        let body = data.get(body_at..body_at + comp)?;
        if name == want {
            if method != 8 {
                return None;
            }
            let plain = inflate(body)?;
            if plain.len() != raw {
                return None;
            }
            return Some(plain);
        }
        at = body_at + comp;
    }
    None
}

fn write_zip(sheet_pack: &[u8], sheet_len: u32, sheet_crc: u32) -> Vec<u8> {
    let parts: [(&[u8], &[u8], u32, u32); 5] = [
        (b"[Content_Types].xml", PART_TYPES, 0x90a1_9ab9, 571),
        (b"_rels/.rels", PART_RELS, 0x2ef4_875d, 300),
        (b"xl/workbook.xml", PART_BOOK, 0x6028_c56d, 312),
        (b"xl/_rels/workbook.xml.rels", PART_BOOK_RELS, 0x8203_60f5, 301),
        (b"xl/worksheets/sheet1.xml", sheet_pack, sheet_crc, sheet_len),
    ];
    let mut out = Vec::new();
    let mut central = Vec::new();
    for (name, body, crc, raw) in parts {
        let offset = out.len() as u32;
        write_local(&mut out, name, body, crc, raw);
        write_central(&mut central, name, body, crc, raw, offset);
    }
    let central_at = out.len() as u32;
    out.extend_from_slice(&central);
    out.extend_from_slice(b"PK\x05\x06");
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&5u16.to_le_bytes());
    out.extend_from_slice(&5u16.to_le_bytes());
    out.extend_from_slice(&(central.len() as u32).to_le_bytes());
    out.extend_from_slice(&central_at.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out
}

fn write_local(out: &mut Vec<u8>, name: &[u8], body: &[u8], crc: u32, raw: u32) {
    out.extend_from_slice(b"PK\x03\x04");
    out.extend_from_slice(&20u16.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&8u16.to_le_bytes());
    out.extend_from_slice(&0x922eu16.to_le_bytes());
    out.extend_from_slice(&0x5cf6u16.to_le_bytes());
    out.extend_from_slice(&crc.to_le_bytes());
    out.extend_from_slice(&(body.len() as u32).to_le_bytes());
    out.extend_from_slice(&raw.to_le_bytes());
    out.extend_from_slice(&(name.len() as u16).to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(name);
    out.extend_from_slice(body);
}

fn write_central(out: &mut Vec<u8>, name: &[u8], body: &[u8], crc: u32, raw: u32, offset: u32) {
    out.extend_from_slice(b"PK\x01\x02");
    out.extend_from_slice(&0x0314u16.to_le_bytes());
    out.extend_from_slice(&20u16.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&8u16.to_le_bytes());
    out.extend_from_slice(&0x922eu16.to_le_bytes());
    out.extend_from_slice(&0x5cf6u16.to_le_bytes());
    out.extend_from_slice(&crc.to_le_bytes());
    out.extend_from_slice(&(body.len() as u32).to_le_bytes());
    out.extend_from_slice(&raw.to_le_bytes());
    out.extend_from_slice(&(name.len() as u16).to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&0x0180_0000u32.to_le_bytes());
    out.extend_from_slice(&offset.to_le_bytes());
    out.extend_from_slice(name);
}

fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xffff_ffffu32;
    for &byte in data {
        crc ^= byte as u32;
        for _ in 0..8 {
            let mask = (!(crc & 1)).wrapping_add(1);
            crc = (crc >> 1) ^ (0xedb8_8320 & mask);
        }
    }
    !crc
}

pub fn inflate_part(input: &[u8]) -> Option<Vec<u8>> {
    inflate(input)
}

fn inflate(input: &[u8]) -> Option<Vec<u8>> {
    let mut reader = BitRead { data: input, bit: 0 };
    let mut out = Vec::new();
    loop {
        let last = reader.bits(1)?;
        let kind = reader.bits(2)?;
        match kind {
            0 => {
                reader.align();
                let len = reader.bits(16)? as usize;
                let nlen = reader.bits(16)? as usize;
                if len ^ 0xffff != nlen {
                    return None;
                }
                for _ in 0..len {
                    out.push(reader.bits(8)? as u8);
                }
            }
            1 | 2 => {
                let (lit, dist) = if kind == 1 {
                    (fixed_lit(), fixed_dist())
                } else {
                    dynamic_tables(&mut reader)?
                };
                loop {
                    let sym = decode_sym(&mut reader, &lit)?;
                    if sym < 256 {
                        out.push(sym as u8);
                    } else if sym == 256 {
                        break;
                    } else {
                        let len = read_len(&mut reader, sym)?;
                        let dsym = decode_sym(&mut reader, &dist)?;
                        let dist = read_dist(&mut reader, dsym)?;
                        if dist == 0 || dist > out.len() {
                            return None;
                        }
                        for _ in 0..len {
                            let byte = out[out.len() - dist];
                            out.push(byte);
                        }
                    }
                }
            }
            _ => return None,
        }
        if last == 1 {
            break;
        }
    }
    Some(out)
}

struct BitRead<'a> {
    data: &'a [u8],
    bit: usize,
}

impl BitRead<'_> {
    fn bits(&mut self, count: u32) -> Option<u32> {
        let mut value = 0u32;
        for i in 0..count {
            let byte = *self.data.get(self.bit / 8)?;
            let bit = (byte >> (self.bit % 8)) & 1;
            value |= (bit as u32) << i;
            self.bit += 1;
        }
        Some(value)
    }

    fn align(&mut self) {
        self.bit = (self.bit + 7) & !7;
    }
}

struct Huff {
    counts: [u16; 16],
    symbols: Vec<u16>,
}

fn build_huff(lengths: &[u8]) -> Huff {
    let mut counts = [0u16; 16];
    for &len in lengths {
        if len > 0 {
            counts[len as usize] += 1;
        }
    }
    let mut offsets = [0u16; 16];
    for len in 1..15 {
        offsets[len + 1] = offsets[len] + counts[len];
    }
    let mut symbols = vec![0u16; lengths.len()];
    for (sym, &len) in lengths.iter().enumerate() {
        if len > 0 {
            symbols[offsets[len as usize] as usize] = sym as u16;
            offsets[len as usize] += 1;
        }
    }
    Huff { counts, symbols }
}

fn decode_sym(reader: &mut BitRead, huff: &Huff) -> Option<u16> {
    let mut code = 0i32;
    let mut first = 0i32;
    let mut index = 0i32;
    for len in 1..16 {
        code |= reader.bits(1)? as i32;
        let count = huff.counts[len] as i32;
        if code - first < count {
            return huff.symbols.get((index + (code - first)) as usize).copied();
        }
        index += count;
        first = (first + count) << 1;
        code <<= 1;
    }
    None
}

fn fixed_lit() -> Huff {
    let mut lengths = [0u8; 288];
    for (i, slot) in lengths.iter_mut().enumerate() {
        *slot = if i < 144 { 8 } else if i < 256 { 9 } else if i < 280 { 7 } else { 8 };
    }
    build_huff(&lengths)
}

fn fixed_dist() -> Huff {
    build_huff(&[5u8; 30])
}

fn dynamic_tables(reader: &mut BitRead) -> Option<(Huff, Huff)> {
    let lit_count = reader.bits(5)? as usize + 257;
    let dist_count = reader.bits(5)? as usize + 1;
    let code_count = reader.bits(4)? as usize + 4;
    let order = [16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15];
    let mut code_lengths = [0u8; 19];
    for i in 0..code_count {
        code_lengths[order[i]] = reader.bits(3)? as u8;
    }
    let code_huff = build_huff(&code_lengths);
    let mut lengths = Vec::with_capacity(lit_count + dist_count);
    while lengths.len() < lit_count + dist_count {
        let sym = decode_sym(reader, &code_huff)?;
        match sym {
            0..=15 => lengths.push(sym as u8),
            16 => {
                let prev = *lengths.last()?;
                let repeat = reader.bits(2)? as usize + 3;
                lengths.extend(std::iter::repeat(prev).take(repeat));
            }
            17 => {
                let repeat = reader.bits(3)? as usize + 3;
                lengths.extend(std::iter::repeat(0).take(repeat));
            }
            18 => {
                let repeat = reader.bits(7)? as usize + 11;
                lengths.extend(std::iter::repeat(0).take(repeat));
            }
            _ => return None,
        }
    }
    if lengths.len() != lit_count + dist_count {
        return None;
    }
    Some((build_huff(&lengths[..lit_count]), build_huff(&lengths[lit_count..])))
}

fn read_len(reader: &mut BitRead, sym: u16) -> Option<usize> {
    let base = [3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115, 131, 163, 195, 227, 258];
    let extra = [0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0];
    let idx = sym.checked_sub(257)? as usize;
    Some(base.get(idx)? + reader.bits(*extra.get(idx)?)? as usize)
}

fn read_dist(reader: &mut BitRead, sym: u16) -> Option<usize> {
    let base = [1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537, 2049, 3073, 4097, 6145, 8193, 12289, 16385, 24577];
    let extra = [0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12, 13, 13];
    let idx = sym as usize;
    Some(base.get(idx)? + reader.bits(*extra.get(idx)?)? as usize)
}

fn deflate_level6(data: &[u8]) -> Option<Vec<u8>> {
    Some(crate::zipdeflate::deflate_level6(data))
}

#[derive(Clone, Copy)]
enum Token {
    Lit(u8),
    Match(u16, u16),
}

fn lz_tokens(data: &[u8]) -> Vec<Token> {
    let mut tokens = Vec::new();
    let mut head = vec![usize::MAX; 1 << 15];
    let mut prev = vec![usize::MAX; data.len().max(1)];
    let mut at = 0usize;
    while at < data.len() {
        let (len, dist) = longest_match(data, at, &head, &prev);
        if len >= 3 {
            tokens.push(Token::Match(len as u16, dist as u16));
            for _ in 0..len {
                insert_hash(data, at, &mut head, &mut prev);
                at += 1;
            }
        } else {
            tokens.push(Token::Lit(data[at]));
            insert_hash(data, at, &mut head, &mut prev);
            at += 1;
        }
    }
    tokens.push(Token::Lit(0)); // end marker stored separately
    tokens.pop();
    tokens
}

fn insert_hash(data: &[u8], at: usize, head: &mut [usize], prev: &mut [usize]) {
    if at + 2 >= data.len() {
        return;
    }
    let hash = hash3(data, at);
    prev[at] = head[hash];
    head[hash] = at;
}

fn hash3(data: &[u8], at: usize) -> usize {
    ((data[at] as usize) << 10 ^ (data[at + 1] as usize) << 5 ^ data[at + 2] as usize) & 0x7fff
}

fn longest_match(data: &[u8], at: usize, head: &[usize], prev: &[usize]) -> (usize, usize) {
    if at + 2 >= data.len() {
        return (0, 0);
    }
    let mut best_len = 2usize;
    let mut best_dist = 0usize;
    let mut cursor = head[hash3(data, at)];
    let mut chain = 128usize;
    let max_len = (data.len() - at).min(258);
    while cursor != usize::MAX && chain > 0 && at > cursor && at - cursor <= 32768 {
        let mut len = 0usize;
        while len < max_len && data[cursor + len] == data[at + len] {
            len += 1;
        }
        if len > best_len {
            best_len = len;
            best_dist = at - cursor;
            if len >= 128 {
                break;
            }
        }
        cursor = prev[cursor];
        chain -= 1;
    }
    if best_len >= 3 {
        (best_len, best_dist)
    } else {
        (0, 0)
    }
}

struct BitWrite {
    out: Vec<u8>,
    bit: u8,
    cur: u8,
}

impl BitWrite {
    fn new() -> Self {
        Self { out: Vec::new(), bit: 0, cur: 0 }
    }

    fn bits(&mut self, count: u32, value: u32) {
        for i in 0..count {
            if (value >> i) & 1 == 1 {
                self.cur |= 1 << self.bit;
            }
            self.bit += 1;
            if self.bit == 8 {
                self.out.push(self.cur);
                self.cur = 0;
                self.bit = 0;
            }
        }
    }

    fn finish(mut self) -> Vec<u8> {
        if self.bit > 0 {
            self.out.push(self.cur);
        }
        self.out
    }
}

fn write_dynamic(writer: &mut BitWrite, tokens: &[Token]) -> Option<()> {
    let mut lit_freq = [0u32; 286];
    let mut dist_freq = [0u32; 30];
    lit_freq[256] = 1;
    for token in tokens {
        match *token {
            Token::Lit(byte) => lit_freq[byte as usize] += 1,
            Token::Match(len, dist) => {
                lit_freq[len_symbol(len)?] += 1;
                dist_freq[dist_symbol(dist)?] += 1;
            }
        }
    }
    let lit_len = huff_lengths(&lit_freq, 15);
    let dist_len = huff_lengths(&dist_freq, 15);
    let lit_count = last_used(&lit_len, 257);
    let dist_count = last_used(&dist_len, 1);
    writer.bits(5, (lit_count - 257) as u32);
    writer.bits(5, (dist_count - 1) as u32);
    let mut all = Vec::new();
    all.extend_from_slice(&lit_len[..lit_count]);
    all.extend_from_slice(&dist_len[..dist_count]);
    let (code_len, code_syms) = code_lengths(&all);
    let order = [16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15];
    let mut code_count = 19;
    while code_count > 4 && code_len[order[code_count - 1]] == 0 {
        code_count -= 1;
    }
    writer.bits(4, (code_count - 4) as u32);
    for i in 0..code_count {
        writer.bits(3, code_len[order[i]] as u32);
    }
    let code_codes = canon_codes(&code_len);
    for (sym, extra, bits) in code_syms {
        write_code(writer, code_codes[sym as usize], code_len[sym as usize]);
        if bits > 0 {
            writer.bits(bits, extra);
        }
    }
    let lit_codes = canon_codes(&lit_len);
    let dist_codes = canon_codes(&dist_len);
    for token in tokens {
        match *token {
            Token::Lit(byte) => write_code(writer, lit_codes[byte as usize], lit_len[byte as usize]),
            Token::Match(len, dist) => {
                let ls = len_symbol(len)?;
                write_code(writer, lit_codes[ls], lit_len[ls]);
                let (extra, bits) = len_extra(len)?;
                if bits > 0 {
                    writer.bits(bits, extra);
                }
                let ds = dist_symbol(dist)?;
                write_code(writer, dist_codes[ds], dist_len[ds]);
                let (extra, bits) = dist_extra(dist)?;
                if bits > 0 {
                    writer.bits(bits, extra);
                }
            }
        }
    }
    write_code(writer, lit_codes[256], lit_len[256]);
    Some(())
}

fn write_code(writer: &mut BitWrite, code: u16, len: u8) {
    for i in (0..len).rev() {
        writer.bits(1, ((code >> i) & 1) as u32);
    }
}

fn last_used(lengths: &[u8], minimum: usize) -> usize {
    let mut last = minimum;
    for (i, &len) in lengths.iter().enumerate() {
        if len > 0 {
            last = (i + 1).max(minimum);
        }
    }
    last
}

fn canon_codes(lengths: &[u8]) -> Vec<u16> {
    let mut counts = [0u16; 16];
    for &len in lengths {
        if len > 0 {
            counts[len as usize] += 1;
        }
    }
    let mut next = [0u16; 16];
    let mut code = 0u16;
    for bits in 1..16 {
        code = (code + counts[bits - 1]) << 1;
        next[bits] = code;
    }
    let mut codes = vec![0u16; lengths.len()];
    for (sym, &len) in lengths.iter().enumerate() {
        if len > 0 {
            codes[sym] = next[len as usize];
            next[len as usize] += 1;
        }
    }
    codes
}

fn huff_lengths(freq: &[u32], limit: u8) -> Vec<u8> {
    let mut items: Vec<(u32, usize)> = freq.iter().enumerate().filter(|(_, f)| **f > 0).map(|(i, f)| (*f, i)).collect();
    let mut lengths = vec![0u8; freq.len()];
    if items.is_empty() {
        return lengths;
    }
    if items.len() == 1 {
        lengths[items[0].1] = 1;
        return lengths;
    }
    items.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.cmp(&b.1)));
    let mut nodes: Vec<(u32, isize, isize)> = items.iter().map(|(f, i)| (*f, -((*i as isize) + 1), -1)).collect();
    while nodes.len() > 1 {
        nodes.sort_by(|a, b| b.0.cmp(&a.0));
        let right = nodes.pop().unwrap();
        let left = nodes.pop().unwrap();
        let id = nodes.len() as isize;
        nodes.push((left.0 + right.0, left.1.max(right.1), id));
        // store tree separately
        let _ = (left, right, id);
    }
    // fallback: length-limited package merge via simple assignment
    let mut ordered = items;
    ordered.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    let n = ordered.len();
    let mut bl = vec![0u8; n];
    // start with lengths from a full tree via heap reconstruction
    let tree_len = package_lengths(&ordered.iter().map(|item| item.0).collect::<Vec<_>>(), limit);
    for (i, len) in tree_len.into_iter().enumerate() {
        bl[i] = len;
    }
    for (i, &(_, sym)) in ordered.iter().enumerate() {
        lengths[sym] = bl[i];
    }
    lengths
}

fn package_lengths(freqs_desc: &[u32], limit: u8) -> Vec<u8> {
    let n = freqs_desc.len();
    let mut lengths = vec![0u8; n];
    if n == 0 {
        return lengths;
    }
    // Build an unrestricted Huffman tree with a binary heap of nodes.
    #[derive(Clone)]
    struct Node {
        freq: u32,
        left: Option<usize>,
        right: Option<usize>,
        leaf: Option<usize>,
    }
    let mut nodes = Vec::new();
    let mut heap: Vec<usize> = Vec::new();
    for (i, &freq) in freqs_desc.iter().enumerate() {
        nodes.push(Node { freq, left: None, right: None, leaf: Some(i) });
        heap.push(i);
    }
    while heap.len() > 1 {
        heap.sort_by(|&a, &b| nodes[b].freq.cmp(&nodes[a].freq).then(b.cmp(&a)));
        let a = heap.pop().unwrap();
        let b = heap.pop().unwrap();
        let id = nodes.len();
        nodes.push(Node {
            freq: nodes[a].freq + nodes[b].freq,
            left: Some(a),
            right: Some(b),
            leaf: None,
        });
        heap.push(id);
    }
    fn walk(nodes: &[Node], id: usize, depth: u8, lengths: &mut [u8]) {
        if let Some(leaf) = nodes[id].leaf {
            lengths[leaf] = depth.max(1);
            return;
        }
        if let Some(left) = nodes[id].left {
            walk(nodes, left, depth + 1, lengths);
        }
        if let Some(right) = nodes[id].right {
            walk(nodes, right, depth + 1, lengths);
        }
    }
    walk(&nodes, heap[0], 0, &mut lengths);
    if lengths.iter().any(|&len| len > limit) {
        for len in &mut lengths {
            if *len > limit {
                *len = limit;
            }
        }
    }
    lengths
}

fn code_lengths(lengths: &[u8]) -> ([u8; 19], Vec<(u16, u32, u32)>) {
    let mut symbols = Vec::new();
    let mut i = 0usize;
    while i < lengths.len() {
        let value = lengths[i];
        let mut run = 1usize;
        while i + run < lengths.len() && lengths[i + run] == value {
            run += 1;
        }
        if value == 0 {
            let mut left = run;
            while left >= 11 {
                let take = left.min(138);
                symbols.push((18, (take - 11) as u32, 7));
                left -= take;
            }
            if left >= 3 {
                symbols.push((17, (left - 3) as u32, 3));
                left = 0;
            }
            for _ in 0..left {
                symbols.push((0, 0, 0));
            }
        } else {
            symbols.push((value as u16, 0, 0));
            let mut left = run - 1;
            while left >= 3 {
                let take = left.min(6);
                symbols.push((16, (take - 3) as u32, 2));
                left -= take;
            }
            for _ in 0..left {
                symbols.push((value as u16, 0, 0));
            }
        }
        i += run;
    }
    let mut freq = [0u32; 19];
    for (sym, _, _) in &symbols {
        freq[*sym as usize] += 1;
    }
    let code_len = huff_lengths(&freq, 7);
    let mut table = [0u8; 19];
    table.copy_from_slice(&code_len);
    (table, symbols)
}

fn len_symbol(len: u16) -> Option<usize> {
    let base = [3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115, 131, 163, 195, 227, 258];
    for (i, &start) in base.iter().enumerate() {
        let end = if i + 1 < base.len() { base[i + 1] - 1 } else { 258 };
        if len >= start && len <= end {
            return Some(257 + i);
        }
    }
    None
}

fn len_extra(len: u16) -> Option<(u32, u32)> {
    let sym = len_symbol(len)?;
    let base = [3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115, 131, 163, 195, 227, 258];
    let extra = [0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0];
    let idx = sym - 257;
    Some(((len - base[idx]) as u32, extra[idx]))
}

fn dist_symbol(dist: u16) -> Option<usize> {
    let base = [1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537, 2049, 3073, 4097, 6145, 8193, 12289, 16385, 24577];
    for i in (0..base.len()).rev() {
        if dist >= base[i] {
            return Some(i);
        }
    }
    None
}

fn dist_extra(dist: u16) -> Option<(u32, u32)> {
    let sym = dist_symbol(dist)?;
    let base = [1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537, 2049, 3073, 4097, 6145, 8193, 12289, 16385, 24577];
    let extra = [0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12, 13, 13];
    Some(((dist - base[sym]) as u32, extra[sym]))
}

const PART_TYPES: &[u8] = &[
    0xad, 0x51, 0xc9, 0x4e, 0xc3, 0x30, 0x10, 0xbd, 0xf7, 0x2b, 0x2c, 0x5f, 0xab, 0xd8, 0x29, 0x07,
    0x84, 0x50, 0x92, 0x1e, 0x58, 0x8e, 0xc0, 0xa1, 0x7c, 0xc0, 0xe0, 0x4c, 0x12, 0x2b, 0xde, 0xe4,
    0x71, 0x4b, 0xfa, 0xf7, 0x38, 0x29, 0x8b, 0x84, 0x28, 0xe2, 0xc0, 0x69, 0x34, 0x7a, 0xab, 0x66,
    0xaa, 0xed, 0x64, 0x0d, 0x3b, 0x60, 0x24, 0xed, 0x5d, 0xcd, 0x37, 0xa2, 0xe4, 0x0c, 0x9d, 0xf2,
    0xad, 0x76, 0x7d, 0xcd, 0x9f, 0x77, 0xf7, 0xc5, 0x15, 0x67, 0x94, 0xc0, 0xb5, 0x60, 0xbc, 0xc3,
    0x9a, 0x1f, 0x91, 0xf8, 0xb6, 0x59, 0x55, 0xbb, 0x63, 0x40, 0x62, 0x59, 0xec, 0xa8, 0xe6, 0x43,
    0x4a, 0xe1, 0x5a, 0x4a, 0x52, 0x03, 0x5a, 0x20, 0xe1, 0x03, 0xba, 0x8c, 0x74, 0x3e, 0x5a, 0x48,
    0x79, 0x8d, 0xbd, 0x0c, 0xa0, 0x46, 0xe8, 0x51, 0x5e, 0x94, 0xe5, 0xa5, 0x54, 0xde, 0x25, 0x74,
    0xa9, 0x48, 0xb3, 0x07, 0x6f, 0x56, 0x8c, 0x55, 0xb7, 0xd8, 0xc1, 0xde, 0x24, 0x76, 0x37, 0x65,
    0xe4, 0xd4, 0x25, 0xa2, 0x21, 0xce, 0x6e, 0x4e, 0xdc, 0x39, 0xae, 0xe6, 0x10, 0x82, 0xd1, 0x0a,
    0x52, 0xc6, 0xe5, 0xc1, 0xb5, 0xdf, 0x82, 0x8a, 0xf7, 0x10, 0x91, 0x95, 0x0b, 0x87, 0x06, 0x1d,
    0x68, 0x9d, 0x09, 0x5c, 0x9e, 0x0b, 0x99, 0xc1, 0xf3, 0x19, 0x5f, 0xd2, 0xc7, 0x7c, 0xa2, 0xa8,
    0x5b, 0x64, 0x4f, 0x10, 0xd3, 0x03, 0xd8, 0x4c, 0x94, 0x93, 0x91, 0xaf, 0x3e, 0x8e, 0x2f, 0xde,
    0x8f, 0xe2, 0x77, 0x9f, 0x1f, 0xba, 0xfa, 0xae, 0xd3, 0x0a, 0x5b, 0xaf, 0xf6, 0x36, 0x4b, 0x04,
    0x85, 0x88, 0xd0, 0xd2, 0x80, 0x98, 0xac, 0x11, 0xcb, 0x14, 0x16, 0xb4, 0x5b, 0xff, 0xa9, 0xc2,
    0xc2, 0x27, 0xb9, 0x8c, 0xcd, 0x3f, 0x77, 0xf9, 0xf4, 0xff, 0xa8, 0x52, 0xc9, 0xe5, 0xf7, 0xcd,
    0x1b,
];
const PART_RELS: &[u8] = &[
    0x8d, 0xcf, 0xbf, 0x0e, 0x82, 0x30, 0x10, 0x06, 0xf0, 0x9d, 0xa7, 0x68, 0x6e, 0x97, 0x82, 0x83,
    0x31, 0x86, 0xc2, 0x62, 0x4c, 0x58, 0x0d, 0x3e, 0x40, 0x2d, 0xc7, 0x9f, 0x50, 0x7a, 0x4d, 0x5b,
    0x15, 0xde, 0xde, 0x8e, 0x62, 0x1c, 0x1c, 0x2f, 0x77, 0xdf, 0xef, 0xf2, 0x15, 0xd5, 0x32, 0x6b,
    0xf6, 0x44, 0xe7, 0x47, 0x32, 0x02, 0xf2, 0x34, 0x03, 0x86, 0x46, 0x51, 0x3b, 0x9a, 0x5e, 0xc0,
    0xad, 0xb9, 0xec, 0x8e, 0xc0, 0x7c, 0x90, 0xa6, 0x95, 0x9a, 0x0c, 0x0a, 0x58, 0xd1, 0x43, 0x55,
    0x26, 0xc5, 0x15, 0xb5, 0x0c, 0x31, 0xe3, 0x87, 0xd1, 0x7a, 0x16, 0x11, 0xe3, 0x05, 0x0c, 0x21,
    0xd8, 0x13, 0xe7, 0x5e, 0x0d, 0x38, 0x4b, 0x9f, 0x92, 0x45, 0x13, 0x37, 0x1d, 0xb9, 0x59, 0x86,
    0x38, 0xba, 0x9e, 0x5b, 0xa9, 0x26, 0xd9, 0x23, 0xdf, 0x67, 0xd9, 0x81, 0xbb, 0x4f, 0x03, 0xca,
    0x84, 0xb1, 0x0d, 0xcb, 0xea, 0x56, 0x80, 0xab, 0xdb, 0x1c, 0x58, 0xb3, 0x5a, 0xfc, 0x87, 0xa7,
    0xae, 0x1b, 0x15, 0x9e, 0x49, 0x3d, 0x66, 0x34, 0xe1, 0xc7, 0x97, 0xaf, 0x8b, 0x28, 0x4b, 0xd7,
    0x63, 0x10, 0xb0, 0x68, 0xfe, 0x22, 0x37, 0xdd, 0x89, 0xa6, 0x34, 0xa2, 0xc0, 0x63, 0x47, 0xbe,
    0x29, 0x59, 0xbe, 0x01,
];
const PART_BOOK: &[u8] = &[
    0x8d, 0x90, 0xc1, 0x6e, 0x83, 0x30, 0x0c, 0x86, 0xef, 0x3c, 0x85, 0xe5, 0x3b, 0x0d, 0xe5, 0xc0,
    0x26, 0x04, 0xf4, 0x52, 0x4d, 0xea, 0xb9, 0xdb, 0x03, 0x64, 0xc4, 0x94, 0xa8, 0xc4, 0x41, 0xb1,
    0xd7, 0x6d, 0x6f, 0xbf, 0xb4, 0x15, 0xf7, 0xdd, 0x7e, 0xcb, 0xf6, 0xe7, 0xff, 0x77, 0x77, 0xf8,
    0x09, 0x0b, 0xdc, 0x28, 0x89, 0x8f, 0xdc, 0xe3, 0x7e, 0x57, 0x21, 0x10, 0x8f, 0xd1, 0x79, 0xbe,
    0xf4, 0xf8, 0xf1, 0xfe, 0x56, 0xbe, 0x22, 0x88, 0x5a, 0x76, 0x76, 0x89, 0x4c, 0x3d, 0xfe, 0x92,
    0xe0, 0x61, 0x28, 0xba, 0xef, 0x98, 0xae, 0x9f, 0x31, 0x5e, 0x21, 0xef, 0xb3, 0xf4, 0x38, 0xab,
    0xae, 0xad, 0x31, 0x32, 0xce, 0x14, 0xac, 0xec, 0xe2, 0x4a, 0x9c, 0x3b, 0x53, 0x4c, 0xc1, 0x6a,
    0x2e, 0xd3, 0xc5, 0xc8, 0x9a, 0xc8, 0x3a, 0x99, 0x89, 0x34, 0x2c, 0xa6, 0xae, 0xaa, 0xc6, 0x04,
    0xeb, 0x19, 0x8b, 0x27, 0xa2, 0x4d, 0xff, 0x81, 0xc4, 0x69, 0xf2, 0x23, 0x1d, 0xe3, 0xf8, 0x15,
    0x88, 0xf5, 0x49, 0x49, 0xb4, 0x58, 0xcd, 0xf6, 0x65, 0xf6, 0xab, 0xe0, 0x50, 0x00, 0x74, 0x8f,
    0x2b, 0x72, 0x97, 0x5b, 0x01, 0x6c, 0x43, 0xb6, 0x7f, 0x56, 0x9b, 0x14, 0x9c, 0x55, 0x82, 0xba,
    0xaa, 0x9b, 0xb2, 0x7a, 0x29, 0xeb, 0x26, 0x27, 0xbc, 0x8f, 0x9c, 0x5c, 0x7e, 0x00, 0x42, 0x6a,
    0x7d, 0x16, 0xe9, 0xe4, 0xf6, 0x68, 0x1e, 0x30, 0xb3, 0xd1, 0x3a, 0xb3, 0xa5, 0x1e, 0xfe, 0x00,
];
const PART_BOOK_RELS: &[u8] = &[
    0x8d, 0xcf, 0xcd, 0x0a, 0xc2, 0x30, 0x0c, 0x07, 0xf0, 0xfb, 0x9e, 0xa2, 0xe4, 0xee, 0xb2, 0x79,
    0x10, 0x91, 0x75, 0xbb, 0x88, 0xb0, 0xab, 0xcc, 0x07, 0x28, 0x5d, 0xf6, 0x81, 0x5b, 0x5b, 0x9a,
    0xfa, 0xb1, 0xb7, 0xb7, 0x78, 0x10, 0x07, 0x1e, 0x3c, 0x85, 0x24, 0xe4, 0x17, 0xfe, 0x45, 0xf5,
    0x9c, 0x27, 0x71, 0x27, 0xcf, 0xa3, 0x35, 0x12, 0xf2, 0x34, 0x03, 0x41, 0x46, 0xdb, 0x76, 0x34,
    0xbd, 0x84, 0x4b, 0x73, 0xda, 0xec, 0x41, 0x70, 0x50, 0xa6, 0x55, 0x93, 0x35, 0x24, 0x61, 0x21,
    0x86, 0xaa, 0x4c, 0x8a, 0x33, 0x4d, 0x2a, 0xc4, 0x1b, 0x1e, 0x46, 0xc7, 0x22, 0x22, 0x86, 0x25,
    0x0c, 0x21, 0xb8, 0x03, 0x22, 0xeb, 0x81, 0x66, 0xc5, 0xa9, 0x75, 0x64, 0xe2, 0xa6, 0xb3, 0x7e,
    0x56, 0x21, 0xb6, 0xbe, 0x47, 0xa7, 0xf4, 0x55, 0xf5, 0x84, 0xdb, 0x2c, 0xdb, 0xa1, 0xff, 0x36,
    0xa0, 0x4c, 0x84, 0x58, 0xb1, 0xa2, 0x6e, 0x25, 0xf8, 0xba, 0xcd, 0x41, 0x34, 0x8b, 0xa3, 0x7f,
    0x78, 0xdb, 0x75, 0xa3, 0xa6, 0xa3, 0xd5, 0xb7, 0x99, 0x4c, 0xf8, 0xf1, 0x05, 0x1f, 0xd6, 0x5f,
    0x79, 0x20, 0x0a, 0x11, 0x55, 0xbe, 0xa7, 0x20, 0xe1, 0x33, 0x62, 0x7c, 0x97, 0x3c, 0x8d, 0x2a,
    0x60, 0x0c, 0x89, 0xab, 0x94, 0xe5, 0x0b,
];
