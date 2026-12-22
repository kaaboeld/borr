//! Inner container. It is never stored in the clear: the seal wraps the whole blob.

use std::path::{Component, Path};

use crate::codec::{decode_bytes, encode_bytes_mode, EncodeMode};

const MAGIC: &[u8; 4] = b"BORR";
const VERSION: u8 = 5;
const VERSION_SET: u8 = 6;
const VERSION_PREFIX: u8 = 7;
const MODE_PRIOR: u32 = 0o644;

#[derive(Clone)]
pub struct Member {
    pub path: String,
    pub kind: u8,
    pub mode: u32,
    pub bytes: Vec<u8>,
}

pub struct PackedMember {
    pub path: String,
    pub codec: &'static str,
    pub raw_len: u64,
    pub stored: u64,
}

pub fn pack_members(members: &[Member]) -> Result<(Vec<u8>, Vec<PackedMember>), String> {
    pack_members_with(members, EncodeMode::Auto)
}

pub(crate) fn pack_members_with(members: &[Member], mode: EncodeMode) -> Result<(Vec<u8>, Vec<PackedMember>), String> {
    let key = crate::sense::current_key();
    let mut ordered = Vec::with_capacity(members.len());
    for member in members {
        let mut stored = member.clone();
        if member.kind == 0 {
            if crate::sense::text_progressive() {
                if let Some((blob, _)) = crate::sense::pack_text(&member.bytes, &key) {
                    stored.bytes = blob;
                } else if let Some(blob) = crate::geryon::pack(&member.bytes) {
                    stored.bytes = blob;
                } else if let Some(blob) = crate::reel::pack(&member.bytes) {
                    stored.bytes = blob;
                }
            } else if let Some(blob) = crate::geryon::pack(&member.bytes) {
                stored.bytes = blob;
            } else if let Some(blob) = crate::reel::pack(&member.bytes) {
                stored.bytes = blob;
            }
        }
        ordered.push(stored);
    }
    ordered.sort_by(|a, b| a.path.cmp(&b.path));
    let mut body = Vec::new();
    let mut previous = Vec::new();
    let mut report = Vec::new();
    let mut encoded = Vec::new();
    for member in &ordered {
        if member.path.is_empty() || member.path.split('/').any(|part| part.is_empty() || part == "." || part == "..") {
            return Err(format!("плохой путь {}", member.path));
        }
        let path = member.path.as_bytes();
        let keep = previous.iter().zip(path).take_while(|(a, b)| a == b).count();
        let suffix = &path[keep..];
        let material = member.bytes.clone();
        let video_deflate = member.kind == 0
            && (material.starts_with(b"VDF1")
                || material.starts_with(b"VQL1")
                || (material.starts_with(b"VRL1") && matches!(material.get(4), Some(&3) | Some(&4))));
        let (mut codec, mut pred, mut stride, mut bias, mut payload, name) = if video_deflate {
            (0, 0, 0, 0, material.clone(), "store")
        } else if member.kind == 0 {
            encode_bytes_mode(&material, mode)
        } else {
            (0, 0, 0, 0, if member.kind == 2 { member.bytes.clone() } else { Vec::new() }, "dir")
        };
        if member.kind == 0 && !video_deflate && payload.len() > material.len() {
            codec = 0;
            pred = 0;
            stride = 0;
            bias = 0;
            payload = material.clone();
        }
        let raw_len = material.len();
        body.extend_from_slice(&((member.mode ^ MODE_PRIOR) as u16).to_be_bytes());
        body.push(member.kind);
        body.push(codec);
        body.extend_from_slice(&(keep as u16).to_be_bytes());
        body.extend_from_slice(&(suffix.len() as u16).to_be_bytes());
        body.push(pred);
        body.extend_from_slice(&stride.to_be_bytes());
        body.push(bias);
        body.push(0);
        body.extend_from_slice(&(raw_len as u32).to_be_bytes());
        body.extend_from_slice(&(payload.len() as u32).to_be_bytes());
        body.extend_from_slice(suffix);
        body.extend_from_slice(&payload);
        previous = path.to_vec();
        report.push(PackedMember {
            path: member.path.clone(),
            codec: if member.kind == 0 { name } else if member.kind == 2 { "link" } else { "dir" },
            raw_len: raw_len as u64,
            stored: payload.len() as u64,
        });
        encoded.push((codec, payload, material, member.kind));
    }
    let mut manifest = b"MEM1".to_vec();
    manifest.extend_from_slice(&(ordered.len() as u16).to_be_bytes());
    for (_codec, payload, bytes, kind) in &encoded {
        let _ = payload;
        let layers: &[u8] = &[1];
        let hard = if *kind == 0 {
            sha256(bytes)
        } else {
            sha256(b"")
        };
        manifest.push(0);
        manifest.push(layers.len() as u8);
        manifest.extend_from_slice(layers);
        manifest.extend_from_slice(&0u16.to_be_bytes());
        manifest.extend_from_slice(&hard);
        manifest.extend_from_slice(&hard);
    }
    let mut blob = Vec::new();
    blob.extend_from_slice(MAGIC);
    blob.push(VERSION);
    blob.extend_from_slice(&(ordered.len() as u16).to_be_bytes());
    blob.extend_from_slice(&body);
    blob.extend_from_slice(&manifest);
    if let Some(set_blob) = pack_set(&ordered) {
        if set_blob.len() < blob.len() {
            blob = set_blob;
        }
    }
    if let Some(prefix_blob) = pack_prefix(&ordered) {
        if prefix_blob.len() < blob.len() {
            blob = prefix_blob;
        }
    }
    // Данте на готовом рецепте: если остаток короче, рецепт заменяется им.
    if let Some(normed) = crate::codec::norm_wrap(&blob) {
        if normed.len() < blob.len() {
            blob = normed;
        }
    }
    Ok((blob, report))
}

fn is_word_piece(piece: &[u8]) -> bool {
    piece.len() > 1 || is_word_byte(piece[0])
}

fn pack_prefix(members: &[Member]) -> Option<Vec<u8>> {
    let mut unique: Vec<Vec<u8>> = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for member in members {
        if member.kind != 0 {
            return None;
        }
        for piece in pieces(&member.bytes) {
            if is_word_piece(piece) && seen.insert(piece.to_vec()) {
                unique.push(piece.to_vec());
            }
        }
    }
    let mut prefix_count = std::collections::HashMap::<Vec<u8>, u16>::new();
    for word in &unique {
        for len in 2..word.len() {
            let slot = prefix_count.entry(word[..len].to_vec()).or_insert(0);
            *slot = slot.saturating_add(1);
        }
    }
    let mut prefixes: Vec<Vec<u8>> = prefix_count
        .into_iter()
        .filter(|(prefix, count)| {
            let count = *count as usize;
            count >= 2 && (count - 1) * prefix.len() > prefix.len() + 4
        })
        .map(|(prefix, _)| prefix)
        .collect();
    prefixes.sort();
    if prefixes.len() > u16::MAX as usize {
        return None;
    }
    let mut prefix_index = std::collections::HashMap::<&[u8], u16>::with_capacity(prefixes.len());
    for (index, prefix) in prefixes.iter().enumerate() {
        prefix_index.insert(prefix.as_slice(), index as u16);
    }
    let mut choice = std::collections::HashMap::<Vec<u8>, Option<(u16, Vec<u8>)>>::new();
    for word in &unique {
        let mut best: Option<(u16, Vec<u8>)> = None;
        if word.len() > 2 {
            for len in (2..word.len()).rev() {
                if let Some(&index) = prefix_index.get(&word[..len]) {
                    best = Some((index, word[len..].to_vec()));
                    break;
                }
            }
        }
        choice.insert(word.clone(), best);
    }
    let mut blob = Vec::new();
    blob.extend_from_slice(MAGIC);
    blob.push(VERSION_PREFIX);
    blob.extend_from_slice(&(members.len() as u16).to_be_bytes());
    blob.extend_from_slice(&(prefixes.len() as u16).to_be_bytes());
    for prefix in &prefixes {
        if prefix.len() > u16::MAX as usize {
            return None;
        }
        blob.extend_from_slice(&(prefix.len() as u16).to_be_bytes());
        blob.extend_from_slice(prefix);
    }
    for member in members {
        let path = member.path.as_bytes();
        if path.len() > u16::MAX as usize {
            return None;
        }
        let parts = pieces(&member.bytes);
        blob.extend_from_slice(&((member.mode ^ MODE_PRIOR) as u16).to_be_bytes());
        blob.push(member.kind);
        blob.extend_from_slice(&(path.len() as u16).to_be_bytes());
        blob.extend_from_slice(path);
        blob.extend_from_slice(&(member.bytes.len() as u32).to_be_bytes());
        blob.extend_from_slice(&(parts.len() as u32).to_be_bytes());
        let mut flags = vec![0u8; parts.len().div_ceil(8)];
        for (i, piece) in parts.iter().enumerate() {
            if is_word_piece(piece) {
                flags[i / 8] |= 1 << (i % 8);
            }
        }
        blob.extend_from_slice(&flags);
        for piece in parts {
            if !is_word_piece(piece) {
                blob.push(piece[0]);
                continue;
            }
            match choice.get(piece).and_then(|item| item.as_ref()) {
                Some((id, suffix)) => {
                    if suffix.len() > u16::MAX as usize {
                        return None;
                    }
                    blob.push(1);
                    blob.extend_from_slice(&id.to_be_bytes());
                    blob.extend_from_slice(&(suffix.len() as u16).to_be_bytes());
                    blob.extend_from_slice(suffix);
                }
                None => {
                    if piece.len() > u16::MAX as usize {
                        return None;
                    }
                    blob.push(0);
                    blob.extend_from_slice(&(piece.len() as u16).to_be_bytes());
                    blob.extend_from_slice(piece);
                }
            }
        }
    }
    let mut manifest = b"MEM1".to_vec();
    manifest.extend_from_slice(&(members.len() as u16).to_be_bytes());
    for member in members {
        let hard = sha256(&member.bytes);
        manifest.push(0);
        manifest.push(1);
        manifest.push(1);
        manifest.extend_from_slice(&0u16.to_be_bytes());
        manifest.extend_from_slice(&hard);
        manifest.extend_from_slice(&hard);
    }
    blob.extend_from_slice(&manifest);
    Some(blob)
}

fn unpack_prefix(blob: &[u8]) -> Result<Opened, String> {
    if blob.len() < 7 || &blob[..4] != MAGIC || blob[4] != VERSION_PREFIX {
        return Err("внутри печати нет рецепта BORR".into());
    }
    let count = u16::from_be_bytes(blob[5..7].try_into().unwrap()) as usize;
    let prefix_count = u16::from_be_bytes(blob.get(7..9).ok_or("обрезанное дерево")?.try_into().unwrap()) as usize;
    let mut pos = 9usize;
    let mut prefixes = Vec::with_capacity(prefix_count);
    for _ in 0..prefix_count {
        let len = u16::from_be_bytes(blob.get(pos..pos + 2).ok_or("обрезанное дерево")?.try_into().unwrap()) as usize;
        pos += 2;
        prefixes.push(blob.get(pos..pos + len).ok_or("обрезанное дерево")?.to_vec());
        pos += len;
    }
    let mut members = Vec::with_capacity(count);
    for _ in 0..count {
        let mode = u16::from_be_bytes(blob.get(pos..pos + 2).ok_or("обрезанный рецепт")?.try_into().unwrap()) as u32 ^ MODE_PRIOR;
        let kind = *blob.get(pos + 2).ok_or("обрезанный рецепт")?;
        let path_len = u16::from_be_bytes(blob.get(pos + 3..pos + 5).ok_or("обрезанный путь")?.try_into().unwrap()) as usize;
        pos += 5;
        let path = String::from_utf8(blob.get(pos..pos + path_len).ok_or("обрезанный путь")?.to_vec()).map_err(|_| "путь не utf-8")?;
        pos += path_len;
        safe_relative(&path)?;
        let raw_len = u32::from_be_bytes(blob.get(pos..pos + 4).ok_or("обрезанный рецепт")?.try_into().unwrap()) as usize;
        let piece_count = u32::from_be_bytes(blob.get(pos + 4..pos + 8).ok_or("обрезанный рецепт")?.try_into().unwrap()) as usize;
        pos += 8;
        let flag_len = piece_count.div_ceil(8);
        let flags = blob.get(pos..pos + flag_len).ok_or("обрезанные флаги")?.to_vec();
        pos += flag_len;
        let mut bytes = Vec::with_capacity(raw_len);
        for i in 0..piece_count {
            let word = flags[i / 8] & (1 << (i % 8)) != 0;
            if !word {
                bytes.push(*blob.get(pos).ok_or("обрезанный разделитель")?);
                pos += 1;
                continue;
            }
            let mark = *blob.get(pos).ok_or("обрезанный фрагмент")?;
            pos += 1;
            if mark == 1 {
                let id = u16::from_be_bytes(blob.get(pos..pos + 2).ok_or("обрезанный префикс")?.try_into().unwrap()) as usize;
                pos += 2;
                let len = u16::from_be_bytes(blob.get(pos..pos + 2).ok_or("обрезанный хвост")?.try_into().unwrap()) as usize;
                pos += 2;
                let suffix = blob.get(pos..pos + len).ok_or("обрезанный хвост")?;
                pos += len;
                bytes.extend_from_slice(prefixes.get(id).ok_or("битый префикс")?);
                bytes.extend_from_slice(suffix);
            } else if mark == 0 {
                let len = u16::from_be_bytes(blob.get(pos..pos + 2).ok_or("обрезанный фрагмент")?.try_into().unwrap()) as usize;
                pos += 2;
                bytes.extend_from_slice(blob.get(pos..pos + len).ok_or("обрезанный фрагмент")?);
                pos += len;
            } else {
                return Err("битый фрагмент".into());
            }
        }
        if bytes.len() != raw_len || kind != 0 {
            return Err(format!("рецепт не собрал {path}"));
        }
        members.push(Member { path, kind, mode, bytes });
    }
    let mut opened = read_checks(blob, pos, members)?;
    expand_sense(&mut opened.members);
    Ok(opened)
}

fn pieces(data: &[u8]) -> Vec<&[u8]> {
    let mut out = Vec::new();
    let mut at = 0usize;
    while at < data.len() {
        let byte = data[at];
        if is_word_byte(byte) {
            let mut end = at + 1;
            while end < data.len() && is_word_byte(data[end]) {
                end += 1;
            }
            out.push(&data[at..end]);
            at = end;
        } else {
            out.push(&data[at..at + 1]);
            at += 1;
        }
    }
    out
}

fn is_word_byte(byte: u8) -> bool {
    byte >= 0x80 || byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_'
}

fn pack_set(members: &[Member]) -> Option<Vec<u8>> {
    let mut dict: Vec<Vec<u8>> = Vec::new();
    let mut index_of = std::collections::HashMap::new();
    let mut lists: Vec<Vec<u16>> = Vec::new();
    for member in members {
        if member.kind != 0 {
            return None;
        }
        let mut list = Vec::new();
        for piece in pieces(&member.bytes) {
            let idx = if let Some(found) = index_of.get(piece) {
                *found
            } else {
                if dict.len() >= u16::MAX as usize || piece.len() > u16::MAX as usize {
                    return None;
                }
                let idx = dict.len() as u16;
                dict.push(piece.to_vec());
                index_of.insert(piece.to_vec(), idx);
                idx
            };
            list.push(idx);
        }
        lists.push(list);
    }
    if dict.is_empty() {
        return None;
    }
    let width = index_width(dict.len());
    let mut blob = Vec::new();
    blob.extend_from_slice(MAGIC);
    blob.push(VERSION_SET);
    blob.extend_from_slice(&(members.len() as u16).to_be_bytes());
    blob.extend_from_slice(&(dict.len() as u16).to_be_bytes());
    blob.push(width);
    for piece in &dict {
        blob.extend_from_slice(&(piece.len() as u16).to_be_bytes());
        blob.extend_from_slice(piece);
    }
    for (member, list) in members.iter().zip(lists.iter()) {
        let path = member.path.as_bytes();
        if path.len() > u16::MAX as usize {
            return None;
        }
        blob.extend_from_slice(&((member.mode ^ MODE_PRIOR) as u16).to_be_bytes());
        blob.push(member.kind);
        blob.extend_from_slice(&(path.len() as u16).to_be_bytes());
        blob.extend_from_slice(path);
        blob.extend_from_slice(&(member.bytes.len() as u32).to_be_bytes());
        blob.extend_from_slice(&(list.len() as u32).to_be_bytes());
        blob.extend_from_slice(&pack_indices(list, width));
    }
    let mut manifest = b"MEM1".to_vec();
    manifest.extend_from_slice(&(members.len() as u16).to_be_bytes());
    for member in members {
        let hard = sha256(&member.bytes);
        manifest.push(0);
        manifest.push(1);
        manifest.push(1);
        manifest.extend_from_slice(&0u16.to_be_bytes());
        manifest.extend_from_slice(&hard);
        manifest.extend_from_slice(&hard);
    }
    blob.extend_from_slice(&manifest);
    Some(blob)
}

fn index_width(count: usize) -> u8 {
    let mut width = 1u8;
    let mut span = 1usize;
    while span < count && width < 16 {
        span <<= 1;
        width += 1;
    }
    width
}

fn pack_indices(list: &[u16], width: u8) -> Vec<u8> {
    let mut out = Vec::new();
    let mut acc = 0u32;
    let mut bits = 0u8;
    for &idx in list {
        acc = (acc << width) | idx as u32;
        bits += width;
        while bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
            acc &= (1 << bits) - 1;
        }
    }
    if bits > 0 {
        out.push((acc << (8 - bits)) as u8);
    }
    out
}

fn unpack_indices(data: &[u8], count: usize, width: u8) -> Option<Vec<u16>> {
    let mut out = Vec::with_capacity(count);
    let mut acc = 0u32;
    let mut bits = 0u8;
    let mut at = 0usize;
    let mask = (1u32 << width) - 1;
    for _ in 0..count {
        while bits < width {
            let byte = *data.get(at)?;
            at += 1;
            acc = (acc << 8) | byte as u32;
            bits += 8;
        }
        bits -= width;
        out.push(((acc >> bits) & mask) as u16);
        acc &= (1 << bits) - 1;
    }
    Some(out)
}

fn unpack_set(blob: &[u8]) -> Result<Opened, String> {
    if blob.len() < 8 || &blob[..4] != MAGIC || blob[4] != VERSION_SET {
        return Err("внутри печати нет рецепта BORR".into());
    }
    let count = u16::from_be_bytes(blob[5..7].try_into().unwrap()) as usize;
    let dict_len = u16::from_be_bytes(blob[7..9].try_into().map_err(|_| "обрезанный словарь")?) as usize;
    let width = *blob.get(9).ok_or("обрезанный словарь")?;
    if width == 0 || width > 16 || dict_len == 0 {
        return Err("битый словарь".into());
    }
    let mut pos = 10usize;
    let mut dict = Vec::with_capacity(dict_len);
    for _ in 0..dict_len {
        let len = u16::from_be_bytes(blob.get(pos..pos + 2).ok_or("обрезанный словарь")?.try_into().unwrap()) as usize;
        pos += 2;
        let piece = blob.get(pos..pos + len).ok_or("обрезанный словарь")?;
        pos += len;
        dict.push(piece.to_vec());
    }
    let mut members = Vec::with_capacity(count);
    for _ in 0..count {
        let mode = u16::from_be_bytes(blob.get(pos..pos + 2).ok_or("обрезанный рецепт")?.try_into().unwrap()) as u32 ^ MODE_PRIOR;
        let kind = *blob.get(pos + 2).ok_or("обрезанный рецепт")?;
        let path_len = u16::from_be_bytes(blob.get(pos + 3..pos + 5).ok_or("обрезанный путь")?.try_into().unwrap()) as usize;
        pos += 5;
        let path = String::from_utf8(blob.get(pos..pos + path_len).ok_or("обрезанный путь")?.to_vec()).map_err(|_| "путь не utf-8")?;
        pos += path_len;
        safe_relative(&path)?;
        let raw_len = u32::from_be_bytes(blob.get(pos..pos + 4).ok_or("обрезанный рецепт")?.try_into().unwrap()) as usize;
        let index_count = u32::from_be_bytes(blob.get(pos + 4..pos + 8).ok_or("обрезанный рецепт")?.try_into().unwrap()) as usize;
        pos += 8;
        let packed_len = (index_count * width as usize).div_ceil(8);
        let packed = blob.get(pos..pos + packed_len).ok_or("обрезанный список")?;
        pos += packed_len;
        let indices = unpack_indices(packed, index_count, width).ok_or("битый список")?;
        let mut bytes = Vec::with_capacity(raw_len);
        for idx in indices {
            let piece = dict.get(idx as usize).ok_or("битый индекс")?;
            bytes.extend_from_slice(piece);
        }
        if bytes.len() != raw_len || kind != 0 {
            return Err(format!("рецепт не собрал {path}"));
        }
        members.push(Member { path, kind, mode, bytes });
    }
    let mut opened = read_checks(blob, pos, members)?;
    expand_sense(&mut opened.members);
    Ok(opened)
}

pub struct Opened {
    pub members: Vec<Member>,
    pub checks: Vec<Check>,
}

pub struct Check {
    pub path: String,
    pub sha256: String,
    pub anchor: &'static str,
}

pub fn unpack_members(blob: &[u8]) -> Result<Opened, String> {
    if blob.starts_with(b"NRM1") {
        let plain = crate::codec::norm_unwrap(blob).ok_or("нормализация не собрала рецепт")?;
        return unpack_members(&plain);
    }
    if blob.len() >= 5 && blob.get(..4) == Some(MAGIC) && blob[4] == VERSION_SET {
        return unpack_set(blob);
    }
    if blob.len() >= 5 && blob.get(..4) == Some(MAGIC) && blob[4] == VERSION_PREFIX {
        return unpack_prefix(blob);
    }
    if blob.len() < 7 || &blob[..4] != MAGIC || blob[4] != VERSION {
        return Err("внутри печати нет рецепта BORR".into());
    }
    let count = u16::from_be_bytes(blob[5..7].try_into().unwrap()) as usize;
    let mut pos = 7;
    let mut previous: Vec<u8> = Vec::new();
    let mut members = Vec::with_capacity(count);
    for _ in 0..count {
        if pos + 21 > blob.len() {
            return Err("обрезанный рецепт".into());
        }
        let mode = u16::from_be_bytes(blob[pos..pos + 2].try_into().unwrap()) as u32 ^ MODE_PRIOR;
        let kind = blob[pos + 2];
        let codec = blob[pos + 3];
        let keep = u16::from_be_bytes(blob[pos + 4..pos + 6].try_into().unwrap()) as usize;
        let suffix_len = u16::from_be_bytes(blob[pos + 6..pos + 8].try_into().unwrap()) as usize;
        let pred = blob[pos + 8];
        let stride = u16::from_be_bytes(blob[pos + 9..pos + 11].try_into().unwrap());
        let bias = blob[pos + 11];
        let raw_len = u32::from_be_bytes(blob[pos + 13..pos + 17].try_into().unwrap()) as usize;
        let pay_len = u32::from_be_bytes(blob[pos + 17..pos + 21].try_into().unwrap()) as usize;
        pos += 21;
        let suffix = blob.get(pos..pos + suffix_len).ok_or("обрезанный путь")?;
        pos += suffix_len;
        let payload = blob.get(pos..pos + pay_len).ok_or("обрезанный остаток")?;
        pos += pay_len;
        if keep > previous.len() {
            return Err("битый префикс пути".into());
        }
        let mut path = previous[..keep].to_vec();
        path.extend_from_slice(suffix);
        previous = path.clone();
        let path = String::from_utf8(path).map_err(|_| "путь не utf-8")?;
        safe_relative(&path)?;
        let bytes = if kind == 1 {
            Vec::new()
        } else if kind == 2 {
            payload.to_vec()
        } else if kind == 0 {
            decode_bytes(codec, pred, stride, bias, payload, raw_len).ok_or_else(|| format!("рецепт не собрал {path}"))?
        } else {
            return Err(format!("неизвестный вид записи {kind}"));
        };
        members.push(Member { path, kind, mode, bytes });
    }
    let mut opened = read_checks(blob, pos, members)?;
    expand_sense(&mut opened.members);
    Ok(opened)
}

fn expand_sense(members: &mut [Member]) {
    let key = crate::sense::current_key();
    for member in members {
        if member.kind == 0 && crate::sense::is_archive(&member.bytes) {
            if let Some(text) = crate::sense::unpack_text(&member.bytes, &key) {
                member.bytes = text;
            }
        } else if member.kind == 0 && crate::geryon::is_archive(&member.bytes) {
            if let Some(bytes) = crate::geryon::unpack(&member.bytes) {
                member.bytes = bytes;
            }
        } else if member.kind == 0 && crate::reel::is_archive(&member.bytes) {
            if let Some(bytes) = crate::reel::unpack(&member.bytes) {
                member.bytes = bytes;
            }
        }
    }
}

fn read_checks(blob: &[u8], mut pos: usize, members: Vec<Member>) -> Result<Opened, String> {
    let mut checks = Vec::new();
    if blob.get(pos..pos + 4) == Some(b"MEM1") {
        pos += 4;
        let records = u16::from_be_bytes(blob.get(pos..pos + 2).ok_or("обрезанный MEM1")?.try_into().unwrap()) as usize;
        pos += 2;
        if records != members.len() {
            return Err("число якорей не сходится".into());
        }
        for member in &members {
            let contract = *blob.get(pos).ok_or("обрезанный якорь")?;
            let nlayers = *blob.get(pos + 1).ok_or("обрезанный якорь")? as usize;
            pos += 2 + nlayers;
            pos += 2;
            let hard = blob.get(pos..pos + 32).ok_or("обрезанный якорь")?;
            pos += 64;
            let actual = if member.kind == 0 { sha256(&member.bytes) } else { sha256(b"") };
            let anchor = if contract == 0 && hard == actual.as_slice() {
                "match"
            } else {
                "mismatch"
            };
            checks.push(Check {
                path: member.path.clone(),
                sha256: hex(&actual),
                anchor,
            });
            if anchor != "match" {
                return Err(format!("контрольная сумма не сошлась: {}", member.path));
            }
        }
    }
    Ok(Opened { members, checks })
}

fn safe_relative(path: &str) -> Result<(), String> {
    let p = Path::new(path);
    if p.is_absolute() {
        return Err(format!("абсолютный путь {path}"));
    }
    if p.components().any(|part| matches!(part, Component::ParentDir | Component::RootDir)) {
        return Err(format!("путь выходит из папки {path}"));
    }
    Ok(())
}

pub fn sha256(data: &[u8]) -> [u8; 32] {
    crate::sha256::digest(data)
}

pub fn hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        out.push(HEX[(byte >> 4) as usize] as char);
        out.push(HEX[(byte & 0xf) as usize] as char);
    }
    out
}
