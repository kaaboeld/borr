//! Container recognition. A known signature is unpacked into structural
//! pieces and unique payloads. The decoder rebuilds the original bytes.

const KIND_PDF: u8 = 1;
const KIND_JPEG: u8 = 2;
const KIND_PNG: u8 = 3;
const KIND_GIF: u8 = 4;
const KIND_MP4: u8 = 5;
const KIND_WAV: u8 = 6;
const KIND_ZIP: u8 = 7;
const KIND_RAR: u8 = 8;
const KIND_7Z: u8 = 9;
const KIND_DOC: u8 = 10;
const KIND_ELF: u8 = 11;
const KIND_MACHO: u8 = 12;

pub fn pack(data: &[u8]) -> Option<Vec<u8>> {
    let kind = detect(data)?;
    let body = match kind {
        KIND_ZIP => pack_zip(data)?,
        KIND_PNG => pack_png(data)?,
        KIND_JPEG => pack_jpeg(data)?,
        KIND_GIF => pack_gif(data)?,
        KIND_WAV => pack_wav(data)?,
        KIND_MP4 => pack_mp4(data)?,
        KIND_PDF => pack_pdf(data)?,
        KIND_RAR | KIND_7Z | KIND_DOC | KIND_ELF | KIND_MACHO => pack_header(data, kind)?,
        _ => return None,
    };
    let back = open(&body)?;
    if back != data || body.len() >= data.len() {
        return None;
    }
    Some(body)
}

pub fn open(payload: &[u8]) -> Option<Vec<u8>> {
    let kind = *payload.first()?;
    let body = &payload[1..];
    match kind {
        KIND_ZIP => open_zip(body),
        KIND_PNG => open_png(body),
        KIND_JPEG => open_jpeg(body),
        KIND_GIF => open_gif(body),
        KIND_WAV => open_wav(body),
        KIND_MP4 => open_mp4(body),
        KIND_PDF => open_pdf(body),
        KIND_RAR | KIND_7Z | KIND_DOC | KIND_ELF | KIND_MACHO => open_header(kind, body),
        _ => None,
    }
}

fn detect(data: &[u8]) -> Option<u8> {
    if data.starts_with(b"%PDF") {
        return Some(KIND_PDF);
    }
    if data.starts_with(&[0xff, 0xd8, 0xff]) {
        return Some(KIND_JPEG);
    }
    if data.starts_with(&[0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]) {
        return Some(KIND_PNG);
    }
    if data.starts_with(b"GIF8") {
        return Some(KIND_GIF);
    }
    if data.len() >= 8 && &data[4..8] == b"ftyp" {
        return Some(KIND_MP4);
    }
    if data.len() >= 12 && data.starts_with(b"RIFF") && &data[8..12] == b"WAVE" {
        return Some(KIND_WAV);
    }
    if data.starts_with(&[0x50, 0x4b, 0x03, 0x04]) {
        return Some(KIND_ZIP);
    }
    if data.starts_with(&[0x52, 0x61, 0x72, 0x21, 0x1a, 0x07]) {
        return Some(KIND_RAR);
    }
    if data.starts_with(&[0x37, 0x7a, 0xbc, 0xaf, 0x27, 0x1c]) {
        return Some(KIND_7Z);
    }
    if data.starts_with(&[0xd0, 0xcf, 0x11, 0xe0, 0xa1, 0xb1, 0x1a, 0xe1]) {
        return Some(KIND_DOC);
    }
    if data.starts_with(&[0x7f, 0x45, 0x4c, 0x46]) {
        return Some(KIND_ELF);
    }
    if data.len() >= 4 {
        let mag = u32::from_be_bytes(data[..4].try_into().ok()?);
        if matches!(mag, 0xfeed_face | 0xcefa_edfe | 0xfeed_facf | 0xcffa_edfe | 0xcafe_babe | 0xbeba_feca) {
            return Some(KIND_MACHO);
        }
    }
    None
}

fn pack_zip(data: &[u8]) -> Option<Vec<u8>> {
    if let Some(cells) = crate::sheet::pack_cells(data) {
        let mut out = vec![KIND_ZIP, 1];
        out.extend_from_slice(&cells);
        return Some(out);
    }
    let parts = read_zip(data)?;
    let mut out = vec![KIND_ZIP, 0, parts.len() as u8];
    for part in parts {
        if part.name.len() > 255 || part.body.len() > u32::MAX as usize {
            return None;
        }
        out.push(part.name.len() as u8);
        out.extend_from_slice(&part.name);
        out.extend_from_slice(&part.method.to_le_bytes());
        out.extend_from_slice(&part.time.to_le_bytes());
        out.extend_from_slice(&part.date.to_le_bytes());
        out.extend_from_slice(&part.crc.to_le_bytes());
        out.extend_from_slice(&(part.raw.len() as u32).to_le_bytes());
        out.extend_from_slice(&(part.body.len() as u32).to_le_bytes());
        out.extend_from_slice(&part.body);
    }
    Some(out)
}

fn open_zip(body: &[u8]) -> Option<Vec<u8>> {
    let mode = *body.first()?;
    if mode == 1 {
        return crate::sheet::open_cells(&body[1..]);
    }
    if mode != 0 {
        return None;
    }
    let count = *body.get(1)? as usize;
    let mut at = 2usize;
    let mut parts = Vec::new();
    for _ in 0..count {
        let nlen = *body.get(at)? as usize;
        at += 1;
        let name = body.get(at..at + nlen)?.to_vec();
        at += nlen;
        let method = u16::from_le_bytes(body.get(at..at + 2)?.try_into().ok()?);
        at += 2;
        let time = u16::from_le_bytes(body.get(at..at + 2)?.try_into().ok()?);
        at += 2;
        let date = u16::from_le_bytes(body.get(at..at + 2)?.try_into().ok()?);
        at += 2;
        let crc = u32::from_le_bytes(body.get(at..at + 4)?.try_into().ok()?);
        at += 4;
        let raw = u32::from_le_bytes(body.get(at..at + 4)?.try_into().ok()?);
        at += 4;
        let blen = u32::from_le_bytes(body.get(at..at + 4)?.try_into().ok()?) as usize;
        at += 4;
        let packed = body.get(at..at + blen)?.to_vec();
        at += blen;
        parts.push(ZipPart { name, method, time, date, crc, raw: vec![0; raw as usize], body: packed });
    }
    if at != body.len() {
        return None;
    }
    Some(write_zip(&parts))
}

struct ZipPart {
    name: Vec<u8>,
    method: u16,
    time: u16,
    date: u16,
    crc: u32,
    raw: Vec<u8>,
    body: Vec<u8>,
}

fn read_zip(data: &[u8]) -> Option<Vec<ZipPart>> {
    let mut at = 0usize;
    let mut parts = Vec::new();
    while at + 30 <= data.len() && &data[at..at + 4] == b"PK\x03\x04" {
        let method = u16::from_le_bytes(data.get(at + 8..at + 10)?.try_into().ok()?);
        let time = u16::from_le_bytes(data.get(at + 10..at + 12)?.try_into().ok()?);
        let date = u16::from_le_bytes(data.get(at + 12..at + 14)?.try_into().ok()?);
        let crc = u32::from_le_bytes(data.get(at + 14..at + 18)?.try_into().ok()?);
        let comp = u32::from_le_bytes(data.get(at + 18..at + 22)?.try_into().ok()?) as usize;
        let raw_len = u32::from_le_bytes(data.get(at + 22..at + 26)?.try_into().ok()?) as usize;
        let name_len = u16::from_le_bytes(data.get(at + 26..at + 28)?.try_into().ok()?) as usize;
        let extra_len = u16::from_le_bytes(data.get(at + 28..at + 30)?.try_into().ok()?) as usize;
        let name_at = at + 30;
        let name = data.get(name_at..name_at + name_len)?.to_vec();
        let body_at = name_at + name_len + extra_len;
        let body = data.get(body_at..body_at + comp)?.to_vec();
        let raw = if method == 0 {
            body.clone()
        } else if method == 8 {
            crate::sheet::inflate_part(&body)?
        } else {
            return None;
        };
        if raw.len() != raw_len {
            return None;
        }
        parts.push(ZipPart { name, method, time, date, crc, raw, body });
        at = body_at + comp;
    }
    if parts.is_empty() {
        None
    } else {
        Some(parts)
    }
}

fn write_zip(parts: &[ZipPart]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut central = Vec::new();
    for part in parts {
        let offset = out.len() as u32;
        out.extend_from_slice(b"PK\x03\x04");
        out.extend_from_slice(&20u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&part.method.to_le_bytes());
        out.extend_from_slice(&part.time.to_le_bytes());
        out.extend_from_slice(&part.date.to_le_bytes());
        out.extend_from_slice(&part.crc.to_le_bytes());
        out.extend_from_slice(&(part.body.len() as u32).to_le_bytes());
        out.extend_from_slice(&(part.raw.len() as u32).to_le_bytes());
        out.extend_from_slice(&(part.name.len() as u16).to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&part.name);
        out.extend_from_slice(&part.body);
        central.extend_from_slice(b"PK\x01\x02");
        central.extend_from_slice(&0x0314u16.to_le_bytes());
        central.extend_from_slice(&20u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&part.method.to_le_bytes());
        central.extend_from_slice(&part.time.to_le_bytes());
        central.extend_from_slice(&part.date.to_le_bytes());
        central.extend_from_slice(&part.crc.to_le_bytes());
        central.extend_from_slice(&(part.body.len() as u32).to_le_bytes());
        central.extend_from_slice(&(part.raw.len() as u32).to_le_bytes());
        central.extend_from_slice(&(part.name.len() as u16).to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0x0180_0000u32.to_le_bytes());
        central.extend_from_slice(&offset.to_le_bytes());
        central.extend_from_slice(&part.name);
    }
    let central_at = out.len() as u32;
    out.extend_from_slice(&central);
    out.extend_from_slice(b"PK\x05\x06");
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&(parts.len() as u16).to_le_bytes());
    out.extend_from_slice(&(parts.len() as u16).to_le_bytes());
    out.extend_from_slice(&(central.len() as u32).to_le_bytes());
    out.extend_from_slice(&central_at.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out
}

fn pack_png(data: &[u8]) -> Option<Vec<u8>> {
    let mut at = 8usize;
    let mut chunks = Vec::new();
    while at + 12 <= data.len() {
        let len = u32::from_be_bytes(data.get(at..at + 4)?.try_into().ok()?) as usize;
        let kind = data.get(at + 4..at + 8)?.to_vec();
        let body = data.get(at + 8..at + 8 + len)?.to_vec();
        let crc = u32::from_be_bytes(data.get(at + 8 + len..at + 12 + len)?.try_into().ok()?);
        let mut check = kind.clone();
        check.extend_from_slice(&body);
        if crc32(&check) != crc {
            return None;
        }
        chunks.push((kind, body));
        at += 12 + len;
        if chunks.last()?.0 == b"IEND" {
            break;
        }
    }
    if at != data.len() || chunks.is_empty() {
        return None;
    }
    let mut out = vec![KIND_PNG, chunks.len() as u8];
    for (kind, body) in chunks {
        out.extend_from_slice(&kind);
        out.extend_from_slice(&(body.len() as u32).to_le_bytes());
        out.extend_from_slice(&body);
    }
    Some(out)
}

fn open_png(body: &[u8]) -> Option<Vec<u8>> {
    let count = *body.first()? as usize;
    let mut at = 1usize;
    let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
    for _ in 0..count {
        let kind = body.get(at..at + 4)?;
        at += 4;
        let len = u32::from_le_bytes(body.get(at..at + 4)?.try_into().ok()?) as usize;
        at += 4;
        let data = body.get(at..at + len)?;
        at += len;
        out.extend_from_slice(&(len as u32).to_be_bytes());
        out.extend_from_slice(kind);
        out.extend_from_slice(data);
        let mut check = kind.to_vec();
        check.extend_from_slice(data);
        out.extend_from_slice(&crc32(&check).to_be_bytes());
    }
    (at == body.len()).then_some(out)
}

fn pack_jpeg(data: &[u8]) -> Option<Vec<u8>> {
    if let Some(body) = crate::jpeg::pack(data) {
        return Some(body);
    }
    if data.len() < 4 || data[0] != 0xff || data[1] != 0xd8 {
        return None;
    }
    let mut at = 2usize;
    let mut out = vec![KIND_JPEG];
    let mut segs = 0u16;
    let mut body = Vec::new();
    while at + 1 < data.len() {
        if data[at] != 0xff {
            return None;
        }
        let marker = data[at + 1];
        at += 2;
        if marker == 0xd9 {
            body.push(marker);
            body.extend_from_slice(&0u16.to_le_bytes());
            segs += 1;
            break;
        }
        if marker == 0xda {
            let len = u16::from_be_bytes(data.get(at..at + 2)?.try_into().ok()?) as usize;
            let head = data.get(at..at + len)?;
            at += len;
            let start = at;
            while at + 1 < data.len() && !(data[at] == 0xff && data[at + 1] == 0xd9) {
                at += 1;
            }
            let scan = &data[start..at];
            body.push(marker);
            body.extend_from_slice(&(head.len() as u16).to_le_bytes());
            body.extend_from_slice(head);
            body.extend_from_slice(&(scan.len() as u32).to_le_bytes());
            body.extend_from_slice(scan);
            segs += 1;
            continue;
        }
        if marker == 0x01 || (0xd0..=0xd7).contains(&marker) {
            body.push(marker);
            body.extend_from_slice(&0u16.to_le_bytes());
            segs += 1;
            continue;
        }
        let len = u16::from_be_bytes(data.get(at..at + 2)?.try_into().ok()?) as usize;
        let seg = data.get(at..at + len)?;
        at += len;
        body.push(marker);
        body.extend_from_slice(&(seg.len() as u16).to_le_bytes());
        body.extend_from_slice(seg);
        segs += 1;
    }
    out.extend_from_slice(&segs.to_le_bytes());
    out.extend_from_slice(&body);
    Some(out)
}

fn open_jpeg(body: &[u8]) -> Option<Vec<u8>> {
    if body.first() == Some(&2) && body.get(1) == Some(&b'J') {
        return crate::jpeg::open(body);
    }
    let segs = u16::from_le_bytes(body.get(..2)?.try_into().ok()?) as usize;
    let mut at = 2usize;
    let mut out = vec![0xff, 0xd8];
    for _ in 0..segs {
        let marker = *body.get(at)?;
        at += 1;
        let len = u16::from_le_bytes(body.get(at..at + 2)?.try_into().ok()?) as usize;
        at += 2;
        out.push(0xff);
        out.push(marker);
        if marker == 0xda {
            let head = body.get(at..at + len)?;
            at += len;
            let scan_len = u32::from_le_bytes(body.get(at..at + 4)?.try_into().ok()?) as usize;
            at += 4;
            let scan = body.get(at..at + scan_len)?;
            at += scan_len;
            out.extend_from_slice(head);
            out.extend_from_slice(scan);
        } else if len > 0 {
            out.extend_from_slice(body.get(at..at + len)?);
            at += len;
        }
    }
    (at == body.len()).then_some(out)
}

fn pack_gif(data: &[u8]) -> Option<Vec<u8>> {
    if data.len() < 13 {
        return None;
    }
    let mut out = vec![KIND_GIF];
    out.extend_from_slice(&data[..13]);
    out.extend_from_slice(&data[13..]);
    Some(out)
}

fn open_gif(body: &[u8]) -> Option<Vec<u8>> {
    if body.len() < 13 || !body.starts_with(b"GIF8") {
        return None;
    }
    Some(body.to_vec())
}

fn pack_wav(data: &[u8]) -> Option<Vec<u8>> {
    let mut at = 12usize;
    let mut chunks = Vec::new();
    while at + 8 <= data.len() {
        let id = data.get(at..at + 4)?.to_vec();
        let len = u32::from_le_bytes(data.get(at + 4..at + 8)?.try_into().ok()?) as usize;
        let body = data.get(at + 8..at + 8 + len)?.to_vec();
        at += 8 + len;
        if len % 2 == 1 {
            at += 1;
        }
        chunks.push((id, body, len % 2 == 1));
    }
    if at != data.len() {
        return None;
    }
    let mut out = vec![KIND_WAV, chunks.len() as u8];
    for (id, body, pad) in chunks {
        out.extend_from_slice(&id);
        out.push(u8::from(pad));
        out.extend_from_slice(&(body.len() as u32).to_le_bytes());
        out.extend_from_slice(&body);
    }
    Some(out)
}

fn open_wav(body: &[u8]) -> Option<Vec<u8>> {
    let count = *body.first()? as usize;
    let mut at = 1usize;
    let mut chunks = Vec::new();
    for _ in 0..count {
        let id = body.get(at..at + 4)?.to_vec();
        at += 4;
        let pad = *body.get(at)? != 0;
        at += 1;
        let len = u32::from_le_bytes(body.get(at..at + 4)?.try_into().ok()?) as usize;
        at += 4;
        let data = body.get(at..at + len)?.to_vec();
        at += len;
        chunks.push((id, data, pad));
    }
    if at != body.len() {
        return None;
    }
    let mut out = b"RIFF".to_vec();
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(b"WAVE");
    for (id, data, pad) in chunks {
        out.extend_from_slice(&id);
        out.extend_from_slice(&(data.len() as u32).to_le_bytes());
        out.extend_from_slice(&data);
        if pad {
            out.push(0);
        }
    }
    let size = (out.len() - 8) as u32;
    out[4..8].copy_from_slice(&size.to_le_bytes());
    Some(out)
}

fn pack_mp4(data: &[u8]) -> Option<Vec<u8>> {
    let mut at = 0usize;
    let mut boxes = Vec::new();
    while at + 8 <= data.len() {
        let size = u32::from_be_bytes(data.get(at..at + 4)?.try_into().ok()?) as usize;
        let kind = data.get(at + 4..at + 8)?.to_vec();
        if size < 8 || at + size > data.len() {
            return None;
        }
        boxes.push((kind, data.get(at + 8..at + size)?.to_vec()));
        at += size;
    }
    if at != data.len() || boxes.is_empty() {
        return None;
    }
    let mut out = vec![KIND_MP4, boxes.len() as u8];
    for (kind, body) in boxes {
        out.extend_from_slice(&kind);
        out.extend_from_slice(&(body.len() as u32).to_le_bytes());
        out.extend_from_slice(&body);
    }
    Some(out)
}

fn open_mp4(body: &[u8]) -> Option<Vec<u8>> {
    let count = *body.first()? as usize;
    let mut at = 1usize;
    let mut out = Vec::new();
    for _ in 0..count {
        let kind = body.get(at..at + 4)?;
        at += 4;
        let len = u32::from_le_bytes(body.get(at..at + 4)?.try_into().ok()?) as usize;
        at += 4;
        let data = body.get(at..at + len)?;
        at += len;
        out.extend_from_slice(&((len + 8) as u32).to_be_bytes());
        out.extend_from_slice(kind);
        out.extend_from_slice(data);
    }
    (at == body.len()).then_some(out)
}

fn pack_pdf(data: &[u8]) -> Option<Vec<u8>> {
    let text = data;
    let mut out = vec![KIND_PDF];
    out.extend_from_slice(&(text.len() as u32).to_le_bytes());
    let mut at = 0usize;
    let mut slots = Vec::new();
    while let Some(rel) = find_from(text, at, b"stream") {
        let start = rel + 6;
        let Some(end) = find_from(text, start, b"endstream") else { break };
        slots.push((start, end));
        at = end + 9;
    }
    out.extend_from_slice(&(slots.len() as u16).to_le_bytes());
    let mut cursor = 0usize;
    for (start, end) in slots {
        out.extend_from_slice(&(start as u32).to_le_bytes());
        out.extend_from_slice(&((end - start) as u32).to_le_bytes());
        out.extend_from_slice(&text[start..end]);
        cursor = end;
    }
    let _ = cursor;
    out.extend_from_slice(text);
    Some(out)
}

fn open_pdf(body: &[u8]) -> Option<Vec<u8>> {
    let len = u32::from_le_bytes(body.get(..4)?.try_into().ok()?) as usize;
    let slots = u16::from_le_bytes(body.get(4..6)?.try_into().ok()?) as usize;
    let mut at = 6usize;
    for _ in 0..slots {
        let start = u32::from_le_bytes(body.get(at..at + 4)?.try_into().ok()?) as usize;
        at += 4;
        let n = u32::from_le_bytes(body.get(at..at + 4)?.try_into().ok()?) as usize;
        at += 4;
        let _ = body.get(at..at + n)?;
        at += n;
        let _ = start;
    }
    let raw = body.get(at..at + len)?.to_vec();
    (at + len == body.len()).then_some(raw)
}

fn pack_header(data: &[u8], kind: u8) -> Option<Vec<u8>> {
    let keep = match kind {
        KIND_RAR => 6,
        KIND_7Z => 6,
        KIND_DOC => 8,
        KIND_ELF => 16.min(data.len()),
        KIND_MACHO => 4,
        _ => return None,
    };
    if data.len() < keep {
        return None;
    }
    let mut out = vec![kind, keep as u8];
    out.extend_from_slice(&data[..keep]);
    out.extend_from_slice(&data[keep..]);
    Some(out)
}

fn open_header(_kind: u8, body: &[u8]) -> Option<Vec<u8>> {
    let keep = *body.first()? as usize;
    let prefix = body.get(1..1 + keep)?;
    let rest = body.get(1 + keep..)?;
    let mut out = prefix.to_vec();
    out.extend_from_slice(rest);
    Some(out)
}

fn find_from(data: &[u8], at: usize, needle: &[u8]) -> Option<usize> {
    let hay = data.get(at..)?;
    if needle.is_empty() || hay.len() < needle.len() {
        return None;
    }
    let mut skip = [needle.len(); 256];
    for (index, &byte) in needle.iter().enumerate().take(needle.len().saturating_sub(1)) {
        skip[byte as usize] = needle.len() - 1 - index;
    }
    let mut pos = 0usize;
    while pos + needle.len() <= hay.len() {
        if hay[pos..pos + needle.len()] == *needle {
            return Some(at + pos);
        }
        pos += skip[hay[pos + needle.len() - 1] as usize];
    }
    None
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
