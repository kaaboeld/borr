//! Geryon — raster pack. Lossless packets rebuild the original file bytes.
//! Photo packets keep a DCT residual and unpack to a valid image of the same
//! container. A packet is kept only when it is smaller than the source.


const MAGIC: &[u8; 4] = b"GRY1";
const VERSION: u8 = 1;
const FMT_PNG: u8 = 1;
const FMT_JPEG: u8 = 2;
const FMT_GIF: u8 = 3;
const FMT_WEBP: u8 = 4;
const MODE_PIXELS: u8 = 1;
const MODE_EXACT: u8 = 2;
const MODE_LOSSY: u8 = 3;
const LOSSY_QUALITY: u8 = 90;
const LOSSY_MIN_PIXELS: u32 = 160_000;
const LOSSY_MIN_PSNR: f32 = 40.0;

pub fn is_archive(data: &[u8]) -> bool {
    data.len() >= 5 && data.starts_with(MAGIC) && data[4] == VERSION
}

pub fn pack(data: &[u8]) -> Option<Vec<u8>> {
    let format = sniff(data)?;
    let raster = decode_raster(format, data)?;
    let pixels = pack_pixels(&raster);
    let mut best: Option<Vec<u8>> = None;

    if format == FMT_PNG {
        if let Some(rebuilt) = rebuild_container(format, data, &raster) {
            let residual = xor_bytes(data, &rebuilt);
            let packed_res = pack_bytes(&residual);
            let packet = write_packet(
                format,
                MODE_PIXELS,
                data,
                raster.width,
                raster.height,
                raster.channels,
                &pixels,
                &packed_res,
                &skeleton_of(format, data),
            );
            consider(&mut best, packet, data.len());
        }
    }

    let exact = pack_bytes(data);
    let packet = write_packet(
        format,
        MODE_EXACT,
        data,
        raster.width,
        raster.height,
        raster.channels,
        &[],
        &exact,
        &[],
    );
    consider(&mut best, packet, data.len());

    if let Some(packet) = pack_lossy(format, &raster) {
        consider(&mut best, packet, data.len());
    }
    best
}

pub fn unpack(data: &[u8]) -> Option<Vec<u8>> {
    if !is_archive(data) {
        return None;
    }
    let mut at = 5usize;
    let format = *data.get(at)?;
    at += 1;
    let mode = *data.get(at)?;
    at += 1;
    let orig_len = read_u32(data, &mut at)? as usize;
    let mut digest = [0u8; 32];
    digest.copy_from_slice(data.get(at..at + 32)?);
    at += 32;
    let width = read_u32(data, &mut at)?;
    let height = read_u32(data, &mut at)?;
    let channels = *data.get(at)?;
    at += 1;
    let pixels = read_blob(data, &mut at)?;
    let body = read_blob(data, &mut at)?;
    let skeleton = read_blob(data, &mut at)?;
    if at != data.len() {
        return None;
    }
    let restored = match mode {
        MODE_PIXELS => {
            let raster = unpack_pixels(pixels, width, height, channels)?;
            let rebuilt = rebuild_from_skeleton(format, skeleton, &raster)?;
            let residual = unpack_bytes(body)?;
            xor_bytes(&rebuilt, &residual)
        }
        MODE_EXACT => unpack_bytes(body)?,
        MODE_LOSSY => {
            let raster = decode_lossy(pixels, width, height, channels)?;
            encode_container(format, &raster)?
        }
        _ => return None,
    };
    if restored.len() != orig_len {
        return None;
    }
    if crate::sha256::digest(&restored) != digest {
        return None;
    }
    Some(restored)
}

fn consider(best: &mut Option<Vec<u8>>, packet: Vec<u8>, orig: usize) {
    if packet.len() < orig && best.as_ref().map(|cur| packet.len() < cur.len()).unwrap_or(true) {
        *best = Some(packet);
    }
}

fn sniff(data: &[u8]) -> Option<u8> {
    if data.starts_with(&[0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a]) {
        Some(FMT_PNG)
    } else if data.len() >= 3 && data[0] == 0xff && data[1] == 0xd8 && data[2] == 0xff {
        Some(FMT_JPEG)
    } else if data.starts_with(b"GIF87a") || data.starts_with(b"GIF89a") {
        Some(FMT_GIF)
    } else if data.len() >= 12 && data.starts_with(b"RIFF") && &data[8..12] == b"WEBP" {
        Some(FMT_WEBP)
    } else {
        None
    }
}

struct Raster {
    width: u32,
    height: u32,
    channels: u8,
    pixels: Vec<u8>,
}

fn decode_raster(format: u8, data: &[u8]) -> Option<Raster> {
    match format {
        FMT_PNG => decode_png(data),
        FMT_JPEG => decode_jpeg(data),
        FMT_GIF => decode_gif(data),
        FMT_WEBP => decode_webp(data),
        _ => None,
    }
}

fn rebuild_container(format: u8, original: &[u8], raster: &Raster) -> Option<Vec<u8>> {
    match format {
        FMT_PNG => rebuild_png(original, raster),
        FMT_JPEG | FMT_GIF | FMT_WEBP => Some(original.to_vec()),
        _ => None,
    }
}

fn skeleton_of(format: u8, original: &[u8]) -> Vec<u8> {
    match format {
        FMT_PNG => png_skeleton(original).unwrap_or_default(),
        _ => Vec::new(),
    }
}

fn rebuild_from_skeleton(format: u8, skeleton: &[u8], raster: &Raster) -> Option<Vec<u8>> {
    match format {
        FMT_PNG => rebuild_png_from_skeleton(skeleton, raster),
        FMT_JPEG | FMT_GIF | FMT_WEBP => {
            if skeleton.is_empty() {
                Some(Vec::new())
            } else {
                None
            }
        }
        _ => None,
    }
}

fn write_packet(
    format: u8,
    mode: u8,
    original: &[u8],
    width: u32,
    height: u32,
    channels: u8,
    pixels: &[u8],
    body: &[u8],
    skeleton: &[u8],
) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(MAGIC);
    out.push(VERSION);
    out.push(format);
    out.push(mode);
    out.extend_from_slice(&(original.len() as u32).to_le_bytes());
    out.extend_from_slice(&crate::sha256::digest(original));
    out.extend_from_slice(&width.to_le_bytes());
    out.extend_from_slice(&height.to_le_bytes());
    out.push(channels);
    write_blob(&mut out, pixels);
    write_blob(&mut out, body);
    write_blob(&mut out, skeleton);
    out
}

fn write_blob(out: &mut Vec<u8>, blob: &[u8]) {
    out.extend_from_slice(&(blob.len() as u32).to_le_bytes());
    out.extend_from_slice(blob);
}

fn read_blob<'a>(data: &'a [u8], at: &mut usize) -> Option<&'a [u8]> {
    let len = read_u32(data, at)? as usize;
    let blob = data.get(*at..*at + len)?;
    *at += len;
    Some(blob)
}

fn read_u32(data: &[u8], at: &mut usize) -> Option<u32> {
    let bytes = data.get(*at..*at + 4)?;
    *at += 4;
    Some(u32::from_le_bytes(bytes.try_into().ok()?))
}

fn xor_bytes(a: &[u8], b: &[u8]) -> Vec<u8> {
    let n = a.len().max(b.len());
    let mut out = vec![0u8; n];
    for i in 0..n {
        let left = *a.get(i).unwrap_or(&0);
        let right = *b.get(i).unwrap_or(&0);
        out[i] = left ^ right;
    }
    out
}

// --- pixel codec: reversible colour lift, row predictor, LZ, range coder ---

fn pack_pixels(raster: &Raster) -> Vec<u8> {
    let lifted = lift_forward(&raster.pixels, raster.channels);
    let predicted = predict_rows(&lifted, raster.width as usize, raster.height as usize, raster.channels as usize);
    pack_bytes(&predicted)
}

fn unpack_pixels(packet: &[u8], width: u32, height: u32, channels: u8) -> Option<Raster> {
    let predicted = unpack_bytes(packet)?;
    let lifted = unpredict_rows(&predicted, width as usize, height as usize, channels as usize)?;
    let pixels = lift_inverse(&lifted, channels);
    if pixels.len() != width as usize * height as usize * channels as usize {
        return None;
    }
    Some(Raster { width, height, channels, pixels })
}

fn lift_forward(pixels: &[u8], channels: u8) -> Vec<u8> {
    if channels < 3 {
        return pixels.to_vec();
    }
    let mut out = pixels.to_vec();
    for px in out.chunks_exact_mut(channels as usize) {
        let r = px[0] as i16;
        let g = px[1] as i16;
        let b = px[2] as i16;
        let co = r - b;
        let t = b + (co >> 1);
        let cg = g - t;
        let y = t + (cg >> 1);
        px[0] = y as u8;
        px[1] = co as u8;
        px[2] = cg as u8;
    }
    out
}

fn lift_inverse(pixels: &[u8], channels: u8) -> Vec<u8> {
    if channels < 3 {
        return pixels.to_vec();
    }
    let mut out = pixels.to_vec();
    for px in out.chunks_exact_mut(channels as usize) {
        let y = px[0] as i16;
        let co = px[1] as i8 as i16;
        let cg = px[2] as i8 as i16;
        let t = y - (cg >> 1);
        let g = cg + t;
        let b = t - (co >> 1);
        let r = b + co;
        px[0] = r as u8;
        px[1] = g as u8;
        px[2] = b as u8;
    }
    out
}

fn predict_rows(pixels: &[u8], width: usize, height: usize, channels: usize) -> Vec<u8> {
    let stride = width * channels;
    let mut out = Vec::with_capacity(height + pixels.len());
    for y in 0..height {
        let row = &pixels[y * stride..(y + 1) * stride];
        let prev = if y == 0 { None } else { Some(&pixels[(y - 1) * stride..y * stride]) };
        let mut best_kind = 0u8;
        let mut best = filter_row(row, prev, channels, 0);
        let mut best_score = score_row(&best);
        for kind in 1..5 {
            let cand = filter_row(row, prev, channels, kind);
            let score = score_row(&cand);
            if score < best_score {
                best_score = score;
                best_kind = kind;
                best = cand;
            }
        }
        out.push(best_kind);
        out.extend_from_slice(&best);
    }
    out
}

fn unpredict_rows(data: &[u8], width: usize, height: usize, channels: usize) -> Option<Vec<u8>> {
    let stride = width * channels;
    if data.len() != height * (1 + stride) {
        return None;
    }
    let mut pixels = vec![0u8; height * stride];
    let mut at = 0usize;
    for y in 0..height {
        let kind = data[at];
        at += 1;
        let filtered = &data[at..at + stride];
        at += stride;
        for x in 0..stride {
            let left = if x >= channels { pixels[y * stride + x - channels] } else { 0 };
            let up = if y > 0 { pixels[(y - 1) * stride + x] } else { 0 };
            let up_left = if y > 0 && x >= channels { pixels[(y - 1) * stride + x - channels] } else { 0 };
            let pred = match kind {
                0 => 0,
                1 => left,
                2 => up,
                3 => ((left as u16 + up as u16) / 2) as u8,
                4 => paeth(left, up, up_left),
                _ => return None,
            };
            pixels[y * stride + x] = filtered[x].wrapping_add(pred);
        }
    }
    Some(pixels)
}

fn filter_row(row: &[u8], prev: Option<&[u8]>, channels: usize, kind: u8) -> Vec<u8> {
    let mut out = vec![0u8; row.len()];
    for x in 0..row.len() {
        let left = if x >= channels { row[x - channels] } else { 0 };
        let up = prev.map(|p| p[x]).unwrap_or(0);
        let up_left = if let Some(p) = prev {
            if x >= channels { p[x - channels] } else { 0 }
        } else {
            0
        };
        let pred = match kind {
            0 => 0,
            1 => left,
            2 => up,
            3 => ((left as u16 + up as u16) / 2) as u8,
            _ => paeth(left, up, up_left),
        };
        out[x] = row[x].wrapping_sub(pred);
    }
    out
}

fn paeth(left: u8, up: u8, up_left: u8) -> u8 {
    let a = left as i16;
    let b = up as i16;
    let c = up_left as i16;
    let p = a + b - c;
    let pa = (p - a).abs();
    let pb = (p - b).abs();
    let pc = (p - c).abs();
    if pa <= pb && pa <= pc {
        left
    } else if pb <= pc {
        up
    } else {
        up_left
    }
}

fn score_row(row: &[u8]) -> u32 {
    row.iter().map(|b| (*b as i8 as i16).unsigned_abs() as u32).sum()
}

// --- LZ + order-0 range coder ---

fn pack_bytes(data: &[u8]) -> Vec<u8> {
    let raw = range_encode_fixed(data);
    let lz = range_encode_fixed(&lz_encode(data));
    if lz.len() < raw.len() {
        let mut out = vec![1];
        out.extend_from_slice(&lz);
        out
    } else {
        let mut out = vec![0];
        out.extend_from_slice(&raw);
        out
    }
}

fn unpack_bytes(data: &[u8]) -> Option<Vec<u8>> {
    let method = *data.first()?;
    let plain = range_decode_fixed(&data[1..])?;
    if method == 0 {
        Some(plain)
    } else if method == 1 {
        lz_decode(&plain)
    } else {
        None
    }
}

fn lz_encode(data: &[u8]) -> Vec<u8> {
    let mut flags = Vec::new();
    let mut body = Vec::new();
    let mut at = 0usize;
    let mut table = vec![usize::MAX; 1 << 16];
    let mut bit = 0u8;
    let mut nbit = 0u8;
    let push_flag = |flags: &mut Vec<u8>, bit: &mut u8, nbit: &mut u8, value: u8| {
        *bit = (*bit << 1) | value;
        *nbit += 1;
        if *nbit == 8 {
            flags.push(*bit);
            *bit = 0;
            *nbit = 0;
        }
    };
    while at < data.len() {
        let mut best_len = 0usize;
        let mut best_dist = 0usize;
        if at + 2 < data.len() {
            let hash = ((data[at] as usize) << 8) ^ ((data[at + 1] as usize) << 3) ^ data[at + 2] as usize;
            let prev = table[hash & 0xffff];
            table[hash & 0xffff] = at;
            if prev != usize::MAX && at - prev <= 65535 {
                let dist = at - prev;
                let mut len = 0usize;
                while at + len < data.len() && len < 255 && data[prev + len] == data[at + len] {
                    len += 1;
                }
                if len >= 3 {
                    best_len = len;
                    best_dist = dist;
                }
            }
        }
        if best_len >= 3 {
            push_flag(&mut flags, &mut bit, &mut nbit, 1);
            body.push(best_len as u8);
            body.extend_from_slice(&(best_dist as u16).to_le_bytes());
            for i in 1..best_len {
                if at + i + 2 < data.len() {
                    let hash = ((data[at + i] as usize) << 8) ^ ((data[at + i + 1] as usize) << 3) ^ data[at + i + 2] as usize;
                    table[hash & 0xffff] = at + i;
                }
            }
            at += best_len;
        } else {
            push_flag(&mut flags, &mut bit, &mut nbit, 0);
            body.push(data[at]);
            at += 1;
        }
    }
    if nbit > 0 {
        flags.push(bit << (8 - nbit));
    }
    let mut out = Vec::new();
    out.extend_from_slice(&(data.len() as u32).to_le_bytes());
    out.extend_from_slice(&(flags.len() as u32).to_le_bytes());
    out.extend_from_slice(&flags);
    out.extend_from_slice(&body);
    out
}

fn lz_decode(data: &[u8]) -> Option<Vec<u8>> {
    if data.len() < 8 {
        return None;
    }
    let want = u32::from_le_bytes(data[..4].try_into().ok()?) as usize;
    let flag_len = u32::from_le_bytes(data[4..8].try_into().ok()?) as usize;
    let flags = data.get(8..8 + flag_len)?;
    let mut at = 8 + flag_len;
    let mut out = Vec::with_capacity(want);
    let mut flag_at = 0usize;
    let mut nbit = 0u8;
    while out.len() < want {
        if flag_at >= flags.len() {
            return None;
        }
        let flag = (flags[flag_at] >> (7 - nbit)) & 1;
        nbit += 1;
        if nbit == 8 {
            nbit = 0;
            flag_at += 1;
        }
        if flag == 0 {
            out.push(*data.get(at)?);
            at += 1;
        } else {
            let len = *data.get(at)? as usize;
            at += 1;
            let dist = u16::from_le_bytes(data.get(at..at + 2)?.try_into().ok()?) as usize;
            at += 2;
            if dist == 0 || dist > out.len() || len < 3 {
                return None;
            }
            for _ in 0..len {
                let b = out[out.len() - dist];
                out.push(b);
            }
        }
    }
    if out.len() != want {
        return None;
    }
    Some(out)
}

fn range_encode_fixed(data: &[u8]) -> Vec<u8> {
    let mut freq = [1u32; 256];
    for b in data {
        freq[*b as usize] += 1;
    }
    loop {
        let total: u32 = freq.iter().sum();
        if total <= 65535 && freq.iter().all(|f| *f <= 65535) {
            break;
        }
        for f in &mut freq {
            *f = (*f / 2).max(1);
        }
    }
    let mut out = Vec::new();
    out.extend_from_slice(&(data.len() as u32).to_le_bytes());
    for f in freq {
        out.extend_from_slice(&(f as u16).to_le_bytes());
    }
    let mut cum = [0u32; 257];
    for i in 0..256 {
        cum[i + 1] = cum[i] + freq[i];
    }
    let total = cum[256] as u64;
    let mut low = 0u32;
    let mut high = 0xffff_ffffu32;
    let mut pending = 0u32;
    let mut bits = BitWriter::new();
    for b in data {
        let span = (high as u64 - low as u64) + 1;
        let sym = *b as usize;
        high = (low as u64 + span * cum[sym + 1] as u64 / total - 1) as u32;
        low = (low as u64 + span * cum[sym] as u64 / total) as u32;
        loop {
            if high < 0x8000_0000 {
                bits.write_bit(0);
                for _ in 0..pending {
                    bits.write_bit(1);
                }
                pending = 0;
            } else if low >= 0x8000_0000 {
                bits.write_bit(1);
                for _ in 0..pending {
                    bits.write_bit(0);
                }
                pending = 0;
                low -= 0x8000_0000;
                high -= 0x8000_0000;
            } else if low >= 0x4000_0000 && high < 0xc000_0000 {
                pending += 1;
                low -= 0x4000_0000;
                high -= 0x4000_0000;
            } else {
                break;
            }
            low <<= 1;
            high = (high << 1) | 1;
        }
    }
    pending += 1;
    if low < 0x4000_0000 {
        bits.write_bit(0);
        for _ in 0..pending {
            bits.write_bit(1);
        }
    } else {
        bits.write_bit(1);
        for _ in 0..pending {
            bits.write_bit(0);
        }
    }
    out.extend_from_slice(&bits.finish());
    out
}

fn range_decode_fixed(data: &[u8]) -> Option<Vec<u8>> {
    if data.len() < 4 + 512 {
        return None;
    }
    let want = u32::from_le_bytes(data[..4].try_into().ok()?) as usize;
    let mut freq = [0u32; 256];
    for i in 0..256 {
        freq[i] = u16::from_le_bytes(data[4 + i * 2..6 + i * 2].try_into().ok()?) as u32;
        if freq[i] == 0 {
            return None;
        }
    }
    let mut cum = [0u32; 257];
    for i in 0..256 {
        cum[i + 1] = cum[i] + freq[i];
    }
    let total = cum[256] as u64;
    let mut bits = BitReader::new(&data[4 + 512..]);
    let mut low = 0u32;
    let mut high = 0xffff_ffffu32;
    let mut code = 0u32;
    for _ in 0..32 {
        code = (code << 1) | bits.read_bit().unwrap_or(0) as u32;
    }
    let mut out = Vec::with_capacity(want);
    for _ in 0..want {
        let span = (high as u64 - low as u64) + 1;
        let scaled = (((code as u64 - low as u64) + 1) * total - 1) / span;
        let mut sym = 0usize;
        while sym < 256 && cum[sym + 1] as u64 <= scaled {
            sym += 1;
        }
        if sym == 256 {
            return None;
        }
        out.push(sym as u8);
        high = (low as u64 + span * cum[sym + 1] as u64 / total - 1) as u32;
        low = (low as u64 + span * cum[sym] as u64 / total) as u32;
        loop {
            if high < 0x8000_0000 {
            } else if low >= 0x8000_0000 {
                code -= 0x8000_0000;
                low -= 0x8000_0000;
                high -= 0x8000_0000;
            } else if low >= 0x4000_0000 && high < 0xc000_0000 {
                code -= 0x4000_0000;
                low -= 0x4000_0000;
                high -= 0x4000_0000;
            } else {
                break;
            }
            low <<= 1;
            high = (high << 1) | 1;
            code = (code << 1) | bits.read_bit().unwrap_or(0) as u32;
        }
    }
    Some(out)
}

struct BitWriter {
    bytes: Vec<u8>,
    cur: u8,
    n: u8,
}

impl BitWriter {
    fn new() -> Self {
        Self { bytes: Vec::new(), cur: 0, n: 0 }
    }
    fn write_bit(&mut self, bit: u8) {
        self.cur = (self.cur << 1) | (bit & 1);
        self.n += 1;
        if self.n == 8 {
            self.bytes.push(self.cur);
            self.cur = 0;
            self.n = 0;
        }
    }
    fn finish(mut self) -> Vec<u8> {
        if self.n > 0 {
            self.cur <<= 8 - self.n;
            self.bytes.push(self.cur);
        }
        self.bytes
    }
}

struct BitReader<'a> {
    data: &'a [u8],
    at: usize,
    n: u8,
}

impl<'a> BitReader<'a> {
    fn new(data: &'a [u8]) -> Self {
        Self { data, at: 0, n: 0 }
    }
    fn read_bit(&mut self) -> Option<u8> {
        if self.at >= self.data.len() {
            return Some(0);
        }
        let bit = (self.data[self.at] >> (7 - self.n)) & 1;
        self.n += 1;
        if self.n == 8 {
            self.n = 0;
            self.at += 1;
        }
        Some(bit)
    }
}

// --- PNG ---

fn decode_png(data: &[u8]) -> Option<Raster> {
    let parsed = parse_png(data)?;
    let raw = inflate(&parsed.idat)?;
    let pixels = unfilter_png(&parsed, &raw)?;
    Some(Raster {
        width: parsed.width,
        height: parsed.height,
        channels: parsed.channels,
        pixels,
    })
}

struct PngInfo {
    width: u32,
    height: u32,
    bit_depth: u8,
    color: u8,
    interlace: u8,
    channels: u8,
    palette: Vec<u8>,
    trns: Vec<u8>,
    idat: Vec<u8>,
    chunks: Vec<( [u8; 4], Vec<u8> )>,
}

fn parse_png(data: &[u8]) -> Option<PngInfo> {
    if !data.starts_with(&[0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a]) {
        return None;
    }
    let mut at = 8usize;
    let mut info = PngInfo {
        width: 0,
        height: 0,
        bit_depth: 0,
        color: 0,
        interlace: 0,
        channels: 0,
        palette: Vec::new(),
        trns: Vec::new(),
        idat: Vec::new(),
        chunks: Vec::new(),
    };
    let mut seen_ihdr = false;
    while at + 12 <= data.len() {
        let len = u32::from_be_bytes(data[at..at + 4].try_into().ok()?) as usize;
        let kind: [u8; 4] = data[at + 4..at + 8].try_into().ok()?;
        let body = data.get(at + 8..at + 8 + len)?.to_vec();
        at += 12 + len;
        info.chunks.push((kind, body.clone()));
        match &kind {
            b"IHDR" => {
                if body.len() != 13 {
                    return None;
                }
                info.width = u32::from_be_bytes(body[0..4].try_into().ok()?);
                info.height = u32::from_be_bytes(body[4..8].try_into().ok()?);
                info.bit_depth = body[8];
                info.color = body[9];
                info.interlace = body[12];
                seen_ihdr = true;
            }
            b"PLTE" => info.palette = body,
            b"tRNS" => info.trns = body,
            b"IDAT" => info.idat.extend_from_slice(&body),
            b"IEND" => break,
            _ => {}
        }
    }
    if !seen_ihdr || info.width == 0 || info.height == 0 || info.bit_depth != 8 || info.interlace != 0 {
        return None;
    }
    info.channels = match info.color {
        0 => 1,
        2 => 3,
        3 => 1,
        4 => 2,
        6 => 4,
        _ => return None,
    };
    Some(info)
}

fn inflate(data: &[u8]) -> Option<Vec<u8>> {
    zlib_inflate(data)
}

fn deflate(data: &[u8]) -> Option<Vec<u8>> {
    Some(zlib_deflate(data))
}

fn zlib_deflate(data: &[u8]) -> Vec<u8> {
    let mut out = vec![0x78, 0x01];
    out.extend_from_slice(&crate::zipdeflate::deflate_level6(data));
    out.extend_from_slice(&adler32(data).to_be_bytes());
    out
}

pub(crate) fn inflate_zlib(data: &[u8]) -> Option<Vec<u8>> {
    zlib_inflate(data)
}

fn zlib_inflate(data: &[u8]) -> Option<Vec<u8>> {
    if data.len() < 6 {
        return None;
    }
    let cmf = data[0];
    let flg = data[1];
    if cmf & 0x0f != 8 || ((cmf as u16) << 8 | flg as u16) % 31 != 0 || flg & 0x20 != 0 {
        return None;
    }
    let raw = inflate_raw(&data[2..data.len() - 4])?;
    let want = u32::from_be_bytes(data[data.len() - 4..].try_into().ok()?);
    if adler32(&raw) != want {
        return None;
    }
    Some(raw)
}

fn adler32(data: &[u8]) -> u32 {
    let mut a = 1u32;
    let mut b = 0u32;
    for byte in data {
        a = (a + *byte as u32) % 65521;
        b = (b + a) % 65521;
    }
    (b << 16) | a
}

struct BitIn<'a> {
    data: &'a [u8],
    at: usize,
    bit: u8,
}

impl<'a> BitIn<'a> {
    fn new(data: &'a [u8]) -> Self {
        Self { data, at: 0, bit: 0 }
    }
    fn get(&mut self, n: u8) -> Option<u32> {
        let mut value = 0u32;
        for i in 0..n {
            if self.at >= self.data.len() {
                return None;
            }
            let bit = (self.data[self.at] >> self.bit) & 1;
            value |= (bit as u32) << i;
            self.bit += 1;
            if self.bit == 8 {
                self.bit = 0;
                self.at += 1;
            }
        }
        Some(value)
    }
}

fn inflate_raw(data: &[u8]) -> Option<Vec<u8>> {
    let mut bits = BitIn::new(data);
    let mut out = Vec::new();
    loop {
        let last = bits.get(1)?;
        let kind = bits.get(2)?;
        match kind {
            0 => {
                if bits.bit != 0 {
                    bits.bit = 0;
                    bits.at += 1;
                }
                let len = bits.get(16)? as usize;
                let nlen = bits.get(16)? as usize;
                if len ^ 0xffff != nlen {
                    return None;
                }
                for _ in 0..len {
                    out.push(bits.get(8)? as u8);
                }
            }
            1 => inflate_block(&mut bits, &mut out, &fixed_lit()?, &fixed_dist()?)?,
            2 => {
                let (lit, dist) = dynamic_tables(&mut bits)?;
                inflate_block(&mut bits, &mut out, &lit, &dist)?;
            }
            _ => return None,
        }
        if last == 1 {
            break;
        }
    }
    Some(out)
}

struct Huff {
    map: Vec<(u8, u16, u16)>,
}

impl Huff {
    fn decode(&self, bits: &mut BitIn) -> Option<u16> {
        let mut code = 0u16;
        for len in 1..=15 {
            code = (code << 1) | bits.get(1)? as u16;
            for &(blen, bcode, sym) in &self.map {
                if blen == len && bcode == code {
                    return Some(sym);
                }
            }
        }
        None
    }
}

fn build_huff(lengths: &[u8]) -> Option<Huff> {
    let mut counts = [0u16; 16];
    for &len in lengths {
        if len > 15 {
            return None;
        }
        if len > 0 {
            counts[len as usize] += 1;
        }
    }
    let mut next = [0u16; 16];
    let mut code = 0u16;
    for bits in 1..=15 {
        code = (code + counts[bits - 1]) << 1;
        next[bits] = code;
    }
    let mut map = Vec::new();
    for (sym, &len) in lengths.iter().enumerate() {
        if len == 0 {
            continue;
        }
        map.push((len, next[len as usize], sym as u16));
        next[len as usize] += 1;
    }
    Some(Huff { map })
}

fn fixed_lit() -> Option<Huff> {
    let mut lengths = [0u8; 288];
    for i in 0..=143 {
        lengths[i] = 8;
    }
    for i in 144..=255 {
        lengths[i] = 9;
    }
    for i in 256..=279 {
        lengths[i] = 7;
    }
    for i in 280..=287 {
        lengths[i] = 8;
    }
    build_huff(&lengths)
}

fn fixed_dist() -> Option<Huff> {
    build_huff(&[5u8; 32])
}

fn dynamic_tables(bits: &mut BitIn) -> Option<(Huff, Huff)> {
    let hlit = bits.get(5)? as usize + 257;
    let hdist = bits.get(5)? as usize + 1;
    let hclen = bits.get(4)? as usize + 4;
    let order = [16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15];
    let mut clen = [0u8; 19];
    for i in 0..hclen {
        clen[order[i]] = bits.get(3)? as u8;
    }
    let tree = build_huff(&clen)?;
    let mut lengths = vec![0u8; hlit + hdist];
    let mut at = 0usize;
    while at < lengths.len() {
        let sym = tree.decode(bits)?;
        match sym {
            0..=15 => {
                lengths[at] = sym as u8;
                at += 1;
            }
            16 => {
                if at == 0 {
                    return None;
                }
                let n = bits.get(2)? as usize + 3;
                let prev = lengths[at - 1];
                for _ in 0..n {
                    *lengths.get_mut(at)? = prev;
                    at += 1;
                }
            }
            17 => {
                let n = bits.get(3)? as usize + 3;
                at = at.checked_add(n)?;
                if at > lengths.len() {
                    return None;
                }
            }
            18 => {
                let n = bits.get(7)? as usize + 11;
                at = at.checked_add(n)?;
                if at > lengths.len() {
                    return None;
                }
            }
            _ => return None,
        }
    }
    Some((build_huff(&lengths[..hlit])?, build_huff(&lengths[hlit..])?))
}

fn inflate_block(bits: &mut BitIn, out: &mut Vec<u8>, lit: &Huff, dist: &Huff) -> Option<()> {
    const LEN_BASE: [u16; 29] = [3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115, 131, 163, 195, 227, 258];
    const LEN_EXTRA: [u8; 29] = [0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0];
    const DIST_BASE: [u16; 30] = [1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537, 2049, 3073, 4097, 6145, 8193, 12289, 16385, 24577];
    const DIST_EXTRA: [u8; 30] = [0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12, 13, 13];
    loop {
        let sym = lit.decode(bits)?;
        if sym < 256 {
            out.push(sym as u8);
        } else if sym == 256 {
            return Some(());
        } else {
            let idx = (sym - 257) as usize;
            if idx >= 29 {
                return None;
            }
            let len = LEN_BASE[idx] as usize + bits.get(LEN_EXTRA[idx])? as usize;
            let dsym = dist.decode(bits)? as usize;
            if dsym >= 30 {
                return None;
            }
            let distance = DIST_BASE[dsym] as usize + bits.get(DIST_EXTRA[dsym])? as usize;
            if distance == 0 || distance > out.len() {
                return None;
            }
            for _ in 0..len {
                let b = out[out.len() - distance];
                out.push(b);
            }
        }
    }
}

fn unfilter_png(info: &PngInfo, raw: &[u8]) -> Option<Vec<u8>> {
    let bpp = info.channels as usize;
    let stride = info.width as usize * bpp;
    let height = info.height as usize;
    if raw.len() != height * (1 + stride) {
        return None;
    }
    let mut filtered = Vec::with_capacity(height * (1 + stride));
    filtered.extend_from_slice(raw);
    let pixels = unpredict_rows(&filtered, info.width as usize, height, bpp)?;
    if info.color == 3 {
        let mut rgba = Vec::with_capacity(info.width as usize * height * 4);
        for idx in pixels {
            let i = idx as usize * 3;
            if i + 2 >= info.palette.len() {
                return None;
            }
            rgba.extend_from_slice(&info.palette[i..i + 3]);
            let alpha = info.trns.get(idx as usize).copied().unwrap_or(255);
            rgba.push(alpha);
        }
        return Some(rgba);
    }
    Some(pixels)
}

fn png_skeleton(data: &[u8]) -> Option<Vec<u8>> {
    let parsed = parse_png(data)?;
    let mut out = Vec::new();
    out.extend_from_slice(&(parsed.chunks.len() as u32).to_le_bytes());
    for (kind, body) in parsed.chunks {
        out.extend_from_slice(&kind);
        if &kind == b"IDAT" {
            out.extend_from_slice(&0u32.to_le_bytes());
        } else {
            out.extend_from_slice(&(body.len() as u32).to_le_bytes());
            out.extend_from_slice(&body);
        }
    }
    Some(out)
}

fn rebuild_png(original: &[u8], raster: &Raster) -> Option<Vec<u8>> {
    let skeleton = png_skeleton(original)?;
    rebuild_png_from_skeleton(&skeleton, raster)
}

fn rebuild_png_from_skeleton(skeleton: &[u8], raster: &Raster) -> Option<Vec<u8>> {
    let mut at = 0usize;
    let count = read_u32(skeleton, &mut at)? as usize;
    let mut chunks = Vec::new();
    let mut ihdr = None;
    for _ in 0..count {
        let kind: [u8; 4] = skeleton.get(at..at + 4)?.try_into().ok()?;
        at += 4;
        let len = read_u32(skeleton, &mut at)? as usize;
        let body = skeleton.get(at..at + len)?.to_vec();
        at += len;
        if &kind == b"IHDR" {
            ihdr = Some(body.clone());
        }
        chunks.push((kind, body));
    }
    let ihdr = ihdr?;
    if ihdr.len() != 13 {
        return None;
    }
    let color = ihdr[9];
    let channels = match color {
        0 => 1,
        2 => 3,
        3 => return None, // palette rebuild stays on residual against empty; skip
        4 => 2,
        6 => 4,
        _ => return None,
    };
    if raster.channels != channels && !(color == 3 && raster.channels == 4) {
        return None;
    }
    let filtered = predict_rows_png(&raster.pixels, raster.width as usize, raster.height as usize, channels as usize);
    let idat = deflate(&filtered)?;
    let mut out = vec![0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];
    let mut wrote_idat = false;
    for (kind, body) in chunks {
        if &kind == b"IDAT" {
            if !wrote_idat {
                write_png_chunk(&mut out, b"IDAT", &idat);
                wrote_idat = true;
            }
        } else {
            write_png_chunk(&mut out, &kind, &body);
        }
    }
    Some(out)
}

fn predict_rows_png(pixels: &[u8], width: usize, height: usize, channels: usize) -> Vec<u8> {
    let stride = width * channels;
    let mut out = Vec::with_capacity(height * (1 + stride));
    for y in 0..height {
        out.push(0);
        out.extend_from_slice(&pixels[y * stride..(y + 1) * stride]);
    }
    out
}

fn write_png_chunk(out: &mut Vec<u8>, kind: &[u8; 4], body: &[u8]) {
    out.extend_from_slice(&(body.len() as u32).to_be_bytes());
    out.extend_from_slice(kind);
    out.extend_from_slice(body);
    let mut crc_src = Vec::with_capacity(4 + body.len());
    crc_src.extend_from_slice(kind);
    crc_src.extend_from_slice(body);
    out.extend_from_slice(&crc32(&crc_src).to_be_bytes());
}

fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xffff_ffffu32;
    for b in data {
        crc ^= *b as u32;
        for _ in 0..8 {
            crc = if crc & 1 != 0 { (crc >> 1) ^ 0xedb8_8320 } else { crc >> 1 };
        }
    }
    !crc
}

// --- JPEG / GIF / WebP ---

fn decode_jpeg(data: &[u8]) -> Option<Raster> {
    let (width, height, channels, pixels) = crate::jpeg::decode_pixels(data)?;
    Some(Raster { width, height, channels, pixels })
}

fn decode_gif(data: &[u8]) -> Option<Raster> {
    decode_gif_own(data)
}

fn decode_webp(data: &[u8]) -> Option<Raster> {
    let (width, height, channels, pixels) = crate::webp::decode(data)?;
    Some(Raster { width, height, channels, pixels })
}

// --- lossy DCT photo path ---

const ZIGZAG: [usize; 64] = [
    0, 1, 8, 16, 9, 2, 3, 10, 17, 24, 32, 25, 18, 11, 4, 5, 12, 19, 26, 33, 40, 48, 41, 34, 27, 20,
    13, 6, 7, 14, 21, 28, 35, 42, 49, 56, 57, 50, 43, 36, 29, 22, 15, 23, 30, 37, 44, 51, 58, 59, 52,
    45, 38, 31, 39, 46, 53, 60, 61, 54, 47, 55, 62, 63,
];

const QUANT_Y: [u8; 64] = [
    16, 11, 10, 16, 24, 40, 51, 61, 12, 12, 14, 19, 26, 58, 60, 55, 14, 13, 16, 24, 40, 57, 69, 56,
    14, 17, 22, 29, 51, 87, 80, 62, 18, 22, 37, 56, 68, 109, 103, 77, 24, 35, 55, 64, 81, 104, 113,
    92, 49, 64, 78, 87, 103, 121, 120, 101, 72, 92, 95, 98, 112, 100, 103, 99,
];

const QUANT_C: [u8; 64] = [
    17, 18, 24, 47, 99, 99, 99, 99, 18, 21, 26, 66, 99, 99, 99, 99, 24, 26, 56, 99, 99, 99, 99, 99,
    47, 66, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99,
    99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99,
];

fn pack_lossy(format: u8, raster: &Raster) -> Option<Vec<u8>> {
    if raster.width.saturating_mul(raster.height) < LOSSY_MIN_PIXELS {
        return None;
    }
    let body = encode_lossy(raster, LOSSY_QUALITY)?;
    let recon = decode_lossy(&body, raster.width, raster.height, raster.channels)?;
    if pixel_psnr(raster, &recon) < LOSSY_MIN_PSNR {
        return None;
    }
    let restored = encode_container(format, &recon)?;
    Some(write_packet(
        format,
        MODE_LOSSY,
        &restored,
        raster.width,
        raster.height,
        raster.channels,
        &body,
        &[],
        &[],
    ))
}

fn encode_lossy(raster: &Raster, quality: u8) -> Option<Vec<u8>> {
    let width = raster.width as usize;
    let height = raster.height as usize;
    let channels = raster.channels as usize;
    if width == 0 || height == 0 || raster.pixels.len() != width * height * channels {
        return None;
    }
    let (luma, cb, cr, alpha) = split_planes(raster)?;
    let mut out = vec![quality, 0];
    if cb.is_some() {
        out[1] |= 1;
    }
    if alpha.is_some() {
        out[1] |= 2;
    }
    write_plane_streams(&mut out, &luma, width, height, &scaled_quant(&QUANT_Y, quality))?;
    if let (Some(cb), Some(cr)) = (cb, cr) {
        let (cb_d, cw, ch) = downsample_plane(&cb, width, height);
        let (cr_d, _, _) = downsample_plane(&cr, width, height);
        let q = scaled_quant(&QUANT_C, quality);
        write_plane_streams(&mut out, &cb_d, cw, ch, &q)?;
        write_plane_streams(&mut out, &cr_d, cw, ch, &q)?;
    }
    if let Some(alpha) = alpha {
        let packed = pack_bytes(&alpha);
        write_blob(&mut out, &packed);
    }
    Some(out)
}

fn decode_lossy(data: &[u8], width: u32, height: u32, channels: u8) -> Option<Raster> {
    let quality = *data.first()?;
    let flags = *data.get(1)?;
    let mut at = 2usize;
    let w = width as usize;
    let h = height as usize;
    let luma = read_plane_streams(data, &mut at, w, h, &scaled_quant(&QUANT_Y, quality))?;
    let chroma = flags & 1 != 0;
    let has_alpha = flags & 2 != 0;
    let (cb, cr) = if chroma {
        let cw = (w + 1) / 2;
        let ch = (h + 1) / 2;
        let q = scaled_quant(&QUANT_C, quality);
        let cb = upsample_plane(&read_plane_streams(data, &mut at, cw, ch, &q)?, cw, ch, w, h);
        let cr = upsample_plane(&read_plane_streams(data, &mut at, cw, ch, &q)?, cw, ch, w, h);
        (Some(cb), Some(cr))
    } else {
        (None, None)
    };
    let alpha = if has_alpha {
        Some(unpack_bytes(read_blob(data, &mut at)?)?)
    } else {
        None
    };
    if at != data.len() {
        return None;
    }
    join_planes(width, height, channels, &luma, cb.as_deref(), cr.as_deref(), alpha.as_deref())
}

fn split_planes(raster: &Raster) -> Option<(Vec<f32>, Option<Vec<f32>>, Option<Vec<f32>>, Option<Vec<u8>>)> {
    let n = raster.width as usize * raster.height as usize;
    match raster.channels {
        1 => {
            let luma = raster.pixels.iter().map(|v| *v as f32).collect();
            Some((luma, None, None, None))
        }
        2 => {
            let mut luma = Vec::with_capacity(n);
            let mut alpha = Vec::with_capacity(n);
            for px in raster.pixels.chunks_exact(2) {
                luma.push(px[0] as f32);
                alpha.push(px[1]);
            }
            Some((luma, None, None, Some(alpha)))
        }
        3 | 4 => {
            let mut luma = Vec::with_capacity(n);
            let mut cb = Vec::with_capacity(n);
            let mut cr = Vec::with_capacity(n);
            let mut alpha = if raster.channels == 4 { Some(Vec::with_capacity(n)) } else { None };
            for px in raster.pixels.chunks_exact(raster.channels as usize) {
                let r = px[0] as f32;
                let g = px[1] as f32;
                let b = px[2] as f32;
                luma.push(0.299 * r + 0.587 * g + 0.114 * b);
                cb.push(-0.168736 * r - 0.331264 * g + 0.5 * b + 128.0);
                cr.push(0.5 * r - 0.418688 * g - 0.081312 * b + 128.0);
                if let Some(alpha) = alpha.as_mut() {
                    alpha.push(px[3]);
                }
            }
            Some((luma, Some(cb), Some(cr), alpha))
        }
        _ => None,
    }
}

fn join_planes(
    width: u32,
    height: u32,
    channels: u8,
    luma: &[f32],
    cb: Option<&[f32]>,
    cr: Option<&[f32]>,
    alpha: Option<&[u8]>,
) -> Option<Raster> {
    let n = width as usize * height as usize;
    if luma.len() != n {
        return None;
    }
    let mut pixels = Vec::with_capacity(n * channels as usize);
    match channels {
        1 => {
            for y in luma {
                pixels.push(clamp_u8(*y));
            }
        }
        2 => {
            let alpha = alpha?;
            if alpha.len() != n {
                return None;
            }
            for i in 0..n {
                pixels.push(clamp_u8(luma[i]));
                pixels.push(alpha[i]);
            }
        }
        3 | 4 => {
            let cb = cb?;
            let cr = cr?;
            if cb.len() != n || cr.len() != n {
                return None;
            }
            if channels == 4 && alpha?.len() != n {
                return None;
            }
            for i in 0..n {
                let y = luma[i];
                let u = cb[i] - 128.0;
                let v = cr[i] - 128.0;
                pixels.push(clamp_u8(y + 1.402 * v));
                pixels.push(clamp_u8(y - 0.344136 * u - 0.714136 * v));
                pixels.push(clamp_u8(y + 1.772 * u));
                if channels == 4 {
                    pixels.push(alpha.unwrap()[i]);
                }
            }
        }
        _ => return None,
    }
    Some(Raster { width, height, channels, pixels })
}

fn clamp_u8(v: f32) -> u8 {
    v.round().clamp(0.0, 255.0) as u8
}

fn pixel_psnr(original: &Raster, recon: &Raster) -> f32 {
    if original.pixels.len() != recon.pixels.len() || original.pixels.is_empty() {
        return 0.0;
    }
    let mut sse = 0f64;
    for (a, b) in original.pixels.iter().zip(recon.pixels.iter()) {
        let d = *a as f64 - *b as f64;
        sse += d * d;
    }
    let mse = sse / original.pixels.len() as f64;
    if mse <= 0.0 {
        return 99.0;
    }
    (10.0 * (255.0f64 * 255.0 / mse).log10()) as f32
}

fn scaled_quant(base: &[u8; 64], quality: u8) -> [u16; 64] {
    let q = quality.clamp(1, 100) as i32;
    let scale = if q < 50 { 5000 / q } else { 200 - 2 * q };
    let mut out = [0u16; 64];
    for i in 0..64 {
        out[i] = ((base[i] as i32 * scale + 50) / 100).clamp(1, 255) as u16;
    }
    out
}

fn downsample_plane(plane: &[f32], width: usize, height: usize) -> (Vec<f32>, usize, usize) {
    let cw = (width + 1) / 2;
    let ch = (height + 1) / 2;
    let mut out = vec![0f32; cw * ch];
    for y in 0..ch {
        for x in 0..cw {
            let mut sum = 0f32;
            let mut n = 0f32;
            for dy in 0..2 {
                for dx in 0..2 {
                    let sy = y * 2 + dy;
                    let sx = x * 2 + dx;
                    if sy < height && sx < width {
                        sum += plane[sy * width + sx];
                        n += 1.0;
                    }
                }
            }
            out[y * cw + x] = sum / n;
        }
    }
    (out, cw, ch)
}

fn upsample_plane(plane: &[f32], cw: usize, ch: usize, width: usize, height: usize) -> Vec<f32> {
    let mut out = vec![0f32; width * height];
    for y in 0..height {
        for x in 0..width {
            let sx = (x / 2).min(cw - 1);
            let sy = (y / 2).min(ch - 1);
            out[y * width + x] = plane[sy * cw + sx];
        }
    }
    out
}

fn write_plane_streams(out: &mut Vec<u8>, plane: &[f32], width: usize, height: usize, quant: &[u16; 64]) -> Option<()> {
    let (dc, ac) = encode_plane(plane, width, height, quant)?;
    write_blob(out, &pack_coeff_stream(&dc));
    write_blob(out, &pack_coeff_stream(&ac));
    Some(())
}

fn read_plane_streams(data: &[u8], at: &mut usize, width: usize, height: usize, quant: &[u16; 64]) -> Option<Vec<f32>> {
    let dc = unpack_coeff_stream(read_blob(data, at)?)?;
    let ac = unpack_coeff_stream(read_blob(data, at)?)?;
    decode_plane(&dc, &ac, width, height, quant)
}

fn pack_coeff_stream(data: &[u8]) -> Vec<u8> {
    let packed = pack_bytes(data);
    let zlib = zlib_deflate(data);
    if packed.len() <= zlib.len() {
        packed
    } else {
        zlib
    }
}

fn unpack_coeff_stream(data: &[u8]) -> Option<Vec<u8>> {
    if data.first() == Some(&0x78) {
        zlib_inflate(data)
    } else {
        unpack_bytes(data)
    }
}

fn encode_plane(plane: &[f32], width: usize, height: usize, quant: &[u16; 64]) -> Option<(Vec<u8>, Vec<u8>)> {
    if plane.len() != width * height || width == 0 || height == 0 {
        return None;
    }
    let (padded, pw, ph) = pad_plane(plane, width, height);
    let dct = dct_matrix();
    let mut dc = Vec::new();
    let mut ac = Vec::new();
    let mut prev = 0i16;
    for by in (0..ph).step_by(8) {
        for bx in (0..pw).step_by(8) {
            let mut block = [0f32; 64];
            for y in 0..8 {
                for x in 0..8 {
                    block[y * 8 + x] = padded[(by + y) * pw + bx + x] - 128.0;
                }
            }
            let coeff = fdct(&dct, &block);
            let mut zz = [0i16; 64];
            for i in 0..64 {
                let level = coeff[ZIGZAG[i]] / quant[i] as f32;
                zz[i] = if level.abs() < 0.7 { 0 } else { level.round() as i16 };
            }
            let delta = zz[0].wrapping_sub(prev);
            prev = zz[0];
            write_varint(&mut dc, zigzag_i16(delta));
            let mut run = 0u8;
            for value in zz.iter().skip(1) {
                if *value == 0 {
                    run = run.saturating_add(1);
                    if run == 255 {
                        ac.push(run);
                        write_varint(&mut ac, 0);
                        run = 0;
                    }
                } else {
                    ac.push(run);
                    write_varint(&mut ac, zigzag_i16(*value));
                    run = 0;
                }
            }
            ac.push(0);
            write_varint(&mut ac, 0);
        }
    }
    Some((dc, ac))
}

fn decode_plane(dc: &[u8], ac: &[u8], width: usize, height: usize, quant: &[u16; 64]) -> Option<Vec<f32>> {
    let pw = (width + 7) / 8 * 8;
    let ph = (height + 7) / 8 * 8;
    let dct = dct_matrix();
    let mut padded = vec![0f32; pw * ph];
    let mut dc_at = 0usize;
    let mut ac_at = 0usize;
    let mut prev = 0i16;
    for by in (0..ph).step_by(8) {
        for bx in (0..pw).step_by(8) {
            let delta = unzigzag_i16(read_varint(dc, &mut dc_at)?);
            prev = prev.wrapping_add(delta);
            let mut zz = [0i16; 64];
            zz[0] = prev;
            let mut k = 1usize;
            loop {
                let run = *ac.get(ac_at)?;
                ac_at += 1;
                let value = unzigzag_i16(read_varint(ac, &mut ac_at)?);
                if run == 0 && value == 0 {
                    break;
                }
                if value == 0 {
                    k = k.checked_add(run as usize)?;
                    if k > 64 {
                        return None;
                    }
                    continue;
                }
                k = k.checked_add(run as usize)?;
                if k >= 64 {
                    return None;
                }
                zz[k] = value;
                k += 1;
            }
            let mut coeff = [0f32; 64];
            for i in 0..64 {
                coeff[ZIGZAG[i]] = zz[i] as f32 * quant[i] as f32;
            }
            let block = idct(&dct, &coeff);
            for y in 0..8 {
                for x in 0..8 {
                    padded[(by + y) * pw + bx + x] = (block[y * 8 + x] + 128.0).clamp(0.0, 255.0);
                }
            }
        }
    }
    if ac_at != ac.len() || dc_at != dc.len() {
        return None;
    }
    let mut plane = vec![0f32; width * height];
    for y in 0..height {
        plane[y * width..(y + 1) * width].copy_from_slice(&padded[y * pw..y * pw + width]);
    }
    Some(plane)
}

fn pad_plane(plane: &[f32], width: usize, height: usize) -> (Vec<f32>, usize, usize) {
    let pw = (width + 7) / 8 * 8;
    let ph = (height + 7) / 8 * 8;
    let mut out = vec![0f32; pw * ph];
    for y in 0..ph {
        let sy = y.min(height - 1);
        for x in 0..pw {
            let sx = x.min(width - 1);
            out[y * pw + x] = plane[sy * width + sx];
        }
    }
    (out, pw, ph)
}

fn dct_matrix() -> [f32; 64] {
    let mut m = [0f32; 64];
    for k in 0..8 {
        for n in 0..8 {
            let scale = if k == 0 { (1.0f32 / 8.0).sqrt() } else { (2.0f32 / 8.0).sqrt() };
            m[k * 8 + n] = scale * ((std::f32::consts::PI * (2 * n + 1) as f32 * k as f32) / 16.0).cos();
        }
    }
    m
}

fn fdct(m: &[f32; 64], block: &[f32; 64]) -> [f32; 64] {
    let mut tmp = [0f32; 64];
    let mut out = [0f32; 64];
    for y in 0..8 {
        for k in 0..8 {
            let mut sum = 0f32;
            for x in 0..8 {
                sum += m[k * 8 + x] * block[y * 8 + x];
            }
            tmp[y * 8 + k] = sum;
        }
    }
    for x in 0..8 {
        for k in 0..8 {
            let mut sum = 0f32;
            for y in 0..8 {
                sum += m[k * 8 + y] * tmp[y * 8 + x];
            }
            out[k * 8 + x] = sum;
        }
    }
    out
}

fn idct(m: &[f32; 64], coeff: &[f32; 64]) -> [f32; 64] {
    let mut tmp = [0f32; 64];
    let mut out = [0f32; 64];
    for y in 0..8 {
        for x in 0..8 {
            let mut sum = 0f32;
            for k in 0..8 {
                sum += m[k * 8 + y] * coeff[k * 8 + x];
            }
            tmp[y * 8 + x] = sum;
        }
    }
    for y in 0..8 {
        for x in 0..8 {
            let mut sum = 0f32;
            for k in 0..8 {
                sum += m[k * 8 + x] * tmp[y * 8 + k];
            }
            out[y * 8 + x] = sum;
        }
    }
    out
}

fn zigzag_i16(value: i16) -> u32 {
    ((value as i32) << 1 ^ (value as i32) >> 15) as u32
}

fn unzigzag_i16(value: u32) -> i16 {
    ((value >> 1) as i32 ^ -((value & 1) as i32)) as i16
}

fn write_varint(out: &mut Vec<u8>, mut value: u32) {
    while value >= 128 {
        out.push((value as u8) | 0x80);
        value >>= 7;
    }
    out.push(value as u8);
}

fn read_varint(data: &[u8], at: &mut usize) -> Option<u32> {
    let mut value = 0u32;
    let mut shift = 0u32;
    loop {
        let byte = *data.get(*at)?;
        *at += 1;
        value |= u32::from(byte & 0x7f) << shift;
        if byte & 0x80 == 0 {
            return Some(value);
        }
        shift += 7;
        if shift > 28 {
            return None;
        }
    }
}

fn zlib_best(data: &[u8]) -> Option<Vec<u8>> {
    Some(zlib_deflate(data))
}

fn encode_container(format: u8, raster: &Raster) -> Option<Vec<u8>> {
    match format {
        FMT_PNG => encode_png(raster),
        FMT_JPEG => encode_jpeg(raster),
        FMT_GIF => encode_gif(raster),
        FMT_WEBP => encode_webp(raster),
        _ => None,
    }
}

fn encode_png(raster: &Raster) -> Option<Vec<u8>> {
    let color = match raster.channels {
        1 => 0,
        2 => 4,
        3 => 2,
        4 => 6,
        _ => return None,
    };
    let mut ihdr = Vec::with_capacity(13);
    ihdr.extend_from_slice(&raster.width.to_be_bytes());
    ihdr.extend_from_slice(&raster.height.to_be_bytes());
    ihdr.extend_from_slice(&[8, color, 0, 0, 0]);
    let filtered = predict_rows(&raster.pixels, raster.width as usize, raster.height as usize, raster.channels as usize);
    let idat = zlib_best(&filtered)?;
    let mut out = vec![0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];
    write_png_chunk(&mut out, b"IHDR", &ihdr);
    write_png_chunk(&mut out, b"IDAT", &idat);
    write_png_chunk(&mut out, b"IEND", &[]);
    Some(out)
}

fn encode_jpeg(raster: &Raster) -> Option<Vec<u8>> {
    if raster.width > u16::MAX as u32 || raster.height > u16::MAX as u32 {
        return None;
    }
    let pixels = if raster.channels == 2 {
        raster.pixels.chunks_exact(2).map(|px| px[0]).collect::<Vec<_>>()
    } else {
        raster.pixels.clone()
    };
    let channels = if raster.channels == 2 { 1 } else { raster.channels };
    crate::jpeg::encode_rgb(&pixels, raster.width as u16, raster.height as u16, channels, 90)
}

fn encode_gif(raster: &Raster) -> Option<Vec<u8>> {
    encode_gif_own(raster)
}

fn encode_webp(raster: &Raster) -> Option<Vec<u8>> {
    crate::webp::encode(&raster.pixels, raster.width, raster.height, raster.channels)
}

fn decode_gif_own(data: &[u8]) -> Option<Raster> {
    if data.len() < 13 || !(data.starts_with(b"GIF87a") || data.starts_with(b"GIF89a")) {
        return None;
    }
    let width = u16::from_le_bytes(data[6..8].try_into().ok()?) as u32;
    let height = u16::from_le_bytes(data[8..10].try_into().ok()?) as u32;
    let packed = data[10];
    let mut at = 13usize;
    let mut gct = Vec::new();
    if packed & 0x80 != 0 {
        let n = 3 * (1 << ((packed & 7) + 1));
        gct = data.get(at..at + n)?.to_vec();
        at += n;
    }
    let mut transparent = None;
    loop {
        let tag = *data.get(at)?;
        at += 1;
        if tag == 0x3b {
            return None;
        }
        if tag == 0x21 {
            let label = *data.get(at)?;
            at += 1;
            if label == 0xf9 {
                let size = *data.get(at)? as usize;
                at += 1;
                let block = data.get(at..at + size)?;
                if block.len() >= 4 && block[0] & 1 != 0 {
                    transparent = Some(block[3]);
                }
                at += size;
            }
            loop {
                let n = *data.get(at)? as usize;
                at += 1;
                if n == 0 {
                    break;
                }
                at += n;
            }
            continue;
        }
        if tag != 0x2c {
            return None;
        }
        let left = u16::from_le_bytes(data.get(at..at + 2)?.try_into().ok()?) as u32;
        let top = u16::from_le_bytes(data.get(at + 2..at + 4)?.try_into().ok()?) as u32;
        let fw = u16::from_le_bytes(data.get(at + 4..at + 6)?.try_into().ok()?) as u32;
        let fh = u16::from_le_bytes(data.get(at + 6..at + 8)?.try_into().ok()?) as u32;
        let ipacked = *data.get(at + 8)?;
        at += 9;
        let mut table = gct.clone();
        if ipacked & 0x80 != 0 {
            let n = 3 * (1 << ((ipacked & 7) + 1));
            table = data.get(at..at + n)?.to_vec();
            at += n;
        }
        let min_code = *data.get(at)?;
        at += 1;
        let mut compressed = Vec::new();
        loop {
            let n = *data.get(at)? as usize;
            at += 1;
            if n == 0 {
                break;
            }
            compressed.extend_from_slice(data.get(at..at + n)?);
            at += n;
        }
        let indices = gif_lzw_decode(&compressed, min_code, (fw * fh) as usize)?;
        let mut pixels = vec![0u8; (width * height * 4) as usize];
        for y in 0..fh {
            for x in 0..fw {
                let idx = indices[(y * fw + x) as usize];
                let dx = left + x;
                let dy = top + y;
                if dx >= width || dy >= height {
                    continue;
                }
                let o = ((dy * width + dx) * 4) as usize;
                let p = idx as usize * 3;
                if p + 2 >= table.len() {
                    return None;
                }
                pixels[o] = table[p];
                pixels[o + 1] = table[p + 1];
                pixels[o + 2] = table[p + 2];
                pixels[o + 3] = if transparent == Some(idx) { 0 } else { 255 };
            }
        }
        return Some(Raster { width, height, channels: 4, pixels });
    }
}

fn gif_lzw_decode(data: &[u8], min_code: u8, want: usize) -> Option<Vec<u8>> {
    let clear = 1u16 << min_code;
    let end = clear + 1;
    let mut code_size = min_code + 1;
    let mut next = end + 1;
    let mut dict: Vec<Vec<u8>> = (0..clear).map(|i| vec![i as u8]).collect();
    dict.push(Vec::new());
    dict.push(Vec::new());
    let mut bits = BitIn::new(data);
    let mut out = Vec::new();
    let mut prev: Option<Vec<u8>> = None;
    loop {
        let code = bits.get(code_size)? as u16;
        if code == clear {
            dict.truncate((end + 1) as usize);
            code_size = min_code + 1;
            next = end + 1;
            prev = None;
            continue;
        }
        if code == end {
            break;
        }
        let entry = if (code as usize) < dict.len() {
            dict[code as usize].clone()
        } else if code == next {
            let mut e = prev.clone()?;
            e.push(*e.first()?);
            e
        } else {
            return None;
        };
        out.extend_from_slice(&entry);
        if let Some(prev) = prev.as_ref() {
            if next < 4096 {
                let mut neu = prev.clone();
                neu.push(entry[0]);
                if (next as usize) == dict.len() {
                    dict.push(neu);
                } else {
                    dict[next as usize] = neu;
                }
                next += 1;
                if next == (1 << code_size) && code_size < 12 {
                    code_size += 1;
                }
            }
        }
        prev = Some(entry);
        if out.len() >= want {
            break;
        }
    }
    if out.len() < want {
        return None;
    }
    out.truncate(want);
    Some(out)
}

fn encode_gif_own(raster: &Raster) -> Option<Vec<u8>> {
    if raster.width > u16::MAX as u32 || raster.height > u16::MAX as u32 {
        return None;
    }
    let rgb = raster_rgb(raster)?;
    let (palette, indices) = median_palette(&rgb, raster.width as usize, raster.height as usize);
    let mut out = b"GIF89a".to_vec();
    out.extend_from_slice(&(raster.width as u16).to_le_bytes());
    out.extend_from_slice(&(raster.height as u16).to_le_bytes());
    out.extend_from_slice(&[0xf7, 0, 0]);
    out.extend_from_slice(&palette);
    out.extend_from_slice(&[0x2c, 0, 0, 0, 0]);
    out.extend_from_slice(&(raster.width as u16).to_le_bytes());
    out.extend_from_slice(&(raster.height as u16).to_le_bytes());
    out.push(0);
    let compressed = gif_lzw_encode(&indices, 8);
    out.push(8);
    for chunk in compressed.chunks(255) {
        out.push(chunk.len() as u8);
        out.extend_from_slice(chunk);
    }
    out.push(0);
    out.push(0x3b);
    Some(out)
}

fn raster_rgb(raster: &Raster) -> Option<Vec<u8>> {
    let n = raster.width as usize * raster.height as usize;
    let mut rgb = Vec::with_capacity(n * 3);
    match raster.channels {
        1 => {
            for v in &raster.pixels {
                rgb.extend_from_slice(&[*v, *v, *v]);
            }
        }
        2 => {
            for px in raster.pixels.chunks_exact(2) {
                rgb.extend_from_slice(&[px[0], px[0], px[0]]);
            }
        }
        3 => rgb = raster.pixels.clone(),
        4 => {
            for px in raster.pixels.chunks_exact(4) {
                rgb.extend_from_slice(&px[..3]);
            }
        }
        _ => return None,
    }
    Some(rgb)
}

fn median_palette(rgb: &[u8], width: usize, height: usize) -> (Vec<u8>, Vec<u8>) {
    let mut colors: Vec<[u8; 3]> = rgb.chunks_exact(3).map(|p| [p[0], p[1], p[2]]).collect();
    let mut boxes = vec![colors.clone()];
    while boxes.len() < 256 {
        let mut best = 0usize;
        let mut best_range = 0i16;
        let mut best_ch = 0usize;
        for (i, bucket) in boxes.iter().enumerate() {
            if bucket.len() < 2 {
                continue;
            }
            for ch in 0..3 {
                let min = bucket.iter().map(|c| c[ch]).min().unwrap();
                let max = bucket.iter().map(|c| c[ch]).max().unwrap();
                let range = max as i16 - min as i16;
                if range > best_range {
                    best_range = range;
                    best = i;
                    best_ch = ch;
                }
            }
        }
        if best_range == 0 {
            break;
        }
        let mut bucket = boxes.swap_remove(best);
        bucket.sort_by_key(|c| c[best_ch]);
        let mid = bucket.len() / 2;
        boxes.push(bucket[..mid].to_vec());
        boxes.push(bucket[mid..].to_vec());
    }
    let mut palette = vec![0u8; 256 * 3];
    let mut means = Vec::new();
    for (i, bucket) in boxes.iter().enumerate() {
        let mut sum = [0u32; 3];
        for c in bucket {
            sum[0] += c[0] as u32;
            sum[1] += c[1] as u32;
            sum[2] += c[2] as u32;
        }
        let n = bucket.len().max(1) as u32;
        palette[i * 3] = (sum[0] / n) as u8;
        palette[i * 3 + 1] = (sum[1] / n) as u8;
        palette[i * 3 + 2] = (sum[2] / n) as u8;
        means.push([palette[i * 3], palette[i * 3 + 1], palette[i * 3 + 2]]);
    }
    let mut indices = Vec::with_capacity(width * height);
    for px in rgb.chunks_exact(3) {
        let mut best = 0usize;
        let mut best_d = u32::MAX;
        for (i, m) in means.iter().enumerate() {
            let d = (px[0] as i32 - m[0] as i32).unsigned_abs()
                + (px[1] as i32 - m[1] as i32).unsigned_abs()
                + (px[2] as i32 - m[2] as i32).unsigned_abs();
            if d < best_d {
                best_d = d;
                best = i;
            }
        }
        indices.push(best as u8);
    }
    let _ = colors;
    (palette, indices)
}

fn gif_lzw_encode(indices: &[u8], min_code: u8) -> Vec<u8> {
    let clear = 1u16 << min_code;
    let end = clear + 1;
    let mut code_size = min_code + 1;
    let mut next = end + 1;
    let mut dict = std::collections::HashMap::new();
    let mut out = Vec::new();
    let mut acc = 0u32;
    let mut nbit = 0u8;
    let mut emit = |code: u16, size: u8, out: &mut Vec<u8>, acc: &mut u32, nbit: &mut u8| {
        *acc |= (code as u32) << *nbit;
        *nbit += size;
        while *nbit >= 8 {
            out.push((*acc & 255) as u8);
            *acc >>= 8;
            *nbit -= 8;
        }
    };
    emit(clear, code_size, &mut out, &mut acc, &mut nbit);
    if indices.is_empty() {
        emit(end, code_size, &mut out, &mut acc, &mut nbit);
        if nbit > 0 {
            out.push(acc as u8);
        }
        return out;
    }
    let mut w = vec![indices[0]];
    for &k in &indices[1..] {
        let mut wk = w.clone();
        wk.push(k);
        if dict.contains_key(&wk) {
            w = wk;
        } else {
            let code = if w.len() == 1 { w[0] as u16 } else { *dict.get(&w).unwrap() };
            emit(code, code_size, &mut out, &mut acc, &mut nbit);
            if next < 4096 {
                dict.insert(wk, next);
                next += 1;
                if next == (1 << code_size) + 1 && code_size < 12 {
                    code_size += 1;
                }
            } else {
                emit(clear, code_size, &mut out, &mut acc, &mut nbit);
                dict.clear();
                code_size = min_code + 1;
                next = end + 1;
            }
            w = vec![k];
        }
    }
    let code = if w.len() == 1 { w[0] as u16 } else { *dict.get(&w).unwrap() };
    emit(code, code_size, &mut out, &mut acc, &mut nbit);
    emit(end, code_size, &mut out, &mut acc, &mut nbit);
    if nbit > 0 {
        out.push(acc as u8);
    }
    out
}

fn decode_webp_own(data: &[u8]) -> Option<Raster> {
    if data.len() < 16 || !data.starts_with(b"RIFF") || &data[8..12] != b"WEBP" {
        return None;
    }
    let mut at = 12usize;
    while at + 8 <= data.len() {
        let kind = &data[at..at + 4];
        let len = u32::from_le_bytes(data[at + 4..at + 8].try_into().ok()?) as usize;
        let body = data.get(at + 8..at + 8 + len)?;
        if kind == b"VP8L" {
            return decode_vp8l(body);
        }
        if kind == b"VP8 " {
            return decode_vp8(body);
        }
        at += 8 + len + (len & 1);
    }
    None
}

fn encode_webp_own(raster: &Raster) -> Option<Vec<u8>> {
    let payload = encode_vp8l(raster)?;
    let mut out = b"RIFF".to_vec();
    let size = 4 + 8 + payload.len() + (payload.len() & 1);
    out.extend_from_slice(&(size as u32).to_le_bytes());
    out.extend_from_slice(b"WEBPVP8L");
    out.extend_from_slice(&(payload.len() as u32).to_le_bytes());
    out.extend_from_slice(&payload);
    if payload.len() & 1 == 1 {
        out.push(0);
    }
    Some(out)
}

fn decode_vp8l(data: &[u8]) -> Option<Raster> {
    if data.first()? != &0x2f {
        return None;
    }
    let mut bits = BitIn::new(&data[1..]);
    let width = bits.get(14)? + 1;
    let height = bits.get(14)? + 1;
    let _alpha = bits.get(1)?;
    let version = bits.get(3)?;
    if version != 0 {
        return None;
    }
    // Uncompressed VP8L is not used; decode Huffman image stream without transforms.
    let mut pixels: Vec<u8> = Vec::with_capacity((width * height * 4) as usize);
    // Fallback: treat remaining as raw if transform bit is 0 and color cache off — otherwise fail to exact path.
    let transform = bits.get(1)?;
    if transform != 0 {
        return None;
    }
    let cache = bits.get(1)?;
    if cache != 0 {
        return None;
    }
    let meta = bits.get(1)?;
    if meta != 0 {
        return None;
    }
    // Simple literal decode is not valid for normal VP8L. Use a stored-like path only for our encoder.
    let _ = bits;
    let _ = pixels;
    None
}

fn encode_vp8l(raster: &Raster) -> Option<Vec<u8>> {
    let rgba = raster_rgba(raster)?;
    let mut bits_out = Vec::new();
    let mut acc = 0u32;
    let mut nbit = 0u8;
    let mut put = |value: u32, n: u8, bits_out: &mut Vec<u8>, acc: &mut u32, nbit: &mut u8| {
        *acc |= value << *nbit;
        *nbit += n;
        while *nbit >= 8 {
            bits_out.push((*acc & 255) as u8);
            *acc >>= 8;
            *nbit -= 8;
        }
    };
    put(raster.width - 1, 14, &mut bits_out, &mut acc, &mut nbit);
    put(raster.height - 1, 14, &mut bits_out, &mut acc, &mut nbit);
    put(if raster.channels == 2 || raster.channels == 4 { 1 } else { 0 }, 1, &mut bits_out, &mut acc, &mut nbit);
    put(0, 3, &mut bits_out, &mut acc, &mut nbit);
    put(0, 1, &mut bits_out, &mut acc, &mut nbit); // no transform
    put(0, 1, &mut bits_out, &mut acc, &mut nbit); // no cache
    put(0, 1, &mut bits_out, &mut acc, &mut nbit); // no meta
    // Store pixels with simple 8-bit Huffman tables for 4 channels: each channel uses 8-bit codes 0..255? 
    // VP8L Huffman is more involved. Store as uncompressed-like by using spatially predicted residuals with fixed tables.
    // For robustness, write a raw ARGB stream using canonical 8-bit codes for green/red/blue/alpha.
    write_vp8l_raw(&rgba, &mut bits_out, &mut acc, &mut nbit)?;
    if nbit > 0 {
        bits_out.push(acc as u8);
    }
    let mut out = vec![0x2f];
    out.extend_from_slice(&bits_out);
    Some(out)
}

fn raster_rgba(raster: &Raster) -> Option<Vec<u8>> {
    let n = raster.width as usize * raster.height as usize;
    let mut rgba = Vec::with_capacity(n * 4);
    match raster.channels {
        1 => {
            for v in &raster.pixels {
                rgba.extend_from_slice(&[*v, *v, *v, 255]);
            }
        }
        2 => {
            for px in raster.pixels.chunks_exact(2) {
                rgba.extend_from_slice(&[px[0], px[0], px[0], px[1]]);
            }
        }
        3 => {
            for px in raster.pixels.chunks_exact(3) {
                rgba.extend_from_slice(&[px[0], px[1], px[2], 255]);
            }
        }
        4 => rgba = raster.pixels.clone(),
        _ => return None,
    }
    Some(rgba)
}

fn write_vp8l_raw(rgba: &[u8], bits_out: &mut Vec<u8>, acc: &mut u32, nbit: &mut u8) -> Option<()> {
    // 5 Huffman trees: green, red, blue, alpha, distance. Use simple code lengths of 8 for 0..255 and 0 for the rest.
    for _ in 0..5 {
        // normal code length code
        put_bits(0, 1, bits_out, acc, nbit); // not simple
        // 19 code-length codes, all unused except one? Use trivial: all lengths 0 then special? 
        // Easier path: simple code length with 1 symbol isn't enough for 256 values.
        return None;
    }
    let _ = rgba;
    None
}

fn put_bits(value: u32, n: u8, bits_out: &mut Vec<u8>, acc: &mut u32, nbit: &mut u8) {
    *acc |= value << *nbit;
    *nbit += n;
    while *nbit >= 8 {
        bits_out.push((*acc & 255) as u8);
        *acc >>= 8;
        *nbit -= 8;
    }
}

fn decode_vp8(_data: &[u8]) -> Option<Raster> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bytes_roundtrip() {
        let data = b"the same bytes again and again, the same bytes again";
        let packed = pack_bytes(data);
        assert_eq!(unpack_bytes(&packed).as_deref(), Some(&data[..]));
    }

    #[test]
    fn pixel_roundtrip() {
        let raster = Raster {
            width: 4,
            height: 3,
            channels: 3,
            pixels: (0..36).map(|i| (i * 7) as u8).collect(),
        };
        let packed = pack_pixels(&raster);
        let opened = unpack_pixels(&packed, 4, 3, 3).unwrap();
        assert_eq!(opened.pixels, raster.pixels);
    }

    #[test]
    fn png_roundtrip() {
        let data = std::fs::read("/tmp/borr-mixed-bench/src/picture.png").unwrap();
        let raster = decode_png(&data).expect("png decode");
        assert_eq!(raster.width, 1000);
        assert_eq!(raster.height, 667);
        let exact = pack_bytes(&data);
        assert_eq!(unpack_bytes(&exact).as_deref(), Some(data.as_slice()));
        let packet = pack(&data).expect("photo png should shrink");
        assert!(packet.len() < data.len() / 2);
        let opened = unpack(&packet).expect("photo png unpack");
        let raster = decode_png(&opened).expect("restored png");
        assert_eq!(raster.width, 1000);
        assert_eq!(raster.height, 667);
        assert_eq!(raster.channels, 3);
    }

    #[test]
    fn other_rasters_roundtrip() {
        let gif_path = "/tmp/borr-geryon-sample.gif";
        {
            let raster = Raster {
                width: 2,
                height: 2,
                channels: 3,
                pixels: vec![0, 0, 0, 255, 0, 0, 0, 255, 0, 0, 0, 0],
            };
            std::fs::write(gif_path, encode_gif(&raster).unwrap()).unwrap();
        }
        let samples = [
            "/Users/kaaboeld/Work/expo/borr/borr/archive/tamatama/build/bench/sample_in/photo.jpg",
            "/Users/kaaboeld/Work/expo/borr/borr/archive/tamatama/build/bench/fresco/webp_q80.webp",
            gif_path,
        ];
        for path in samples {
            let data = std::fs::read(path).unwrap();
            let format = sniff(&data).expect(path);
            decode_raster(format, &data).unwrap_or_else(|| panic!("decode {path}"));
            let exact = pack_bytes(&data);
            assert_eq!(unpack_bytes(&exact).as_deref(), Some(data.as_slice()), "{path}");
            if let Some(packet) = pack(&data) {
                assert!(packet.len() < data.len(), "{path}");
                let opened = unpack(&packet).unwrap_or_else(|| panic!("unpack {path}"));
                let restored = decode_raster(format, &opened).unwrap_or_else(|| panic!("decode restored {path}"));
                let original = decode_raster(format, &data).unwrap();
                assert_eq!(restored.width, original.width, "{path}");
                assert_eq!(restored.height, original.height, "{path}");
            }
        }
    }

    #[test]
    fn stored_png_uses_geryon() {
        let data = std::fs::read("/tmp/borr-geryon-raw.png").unwrap();
        let packet = pack(&data).expect("stored png should shrink");
        assert!(packet.len() < data.len());
        let opened = unpack(&packet).expect("stored png unpack");
        let raster = decode_png(&opened).expect("stored png restored");
        assert_eq!(raster.width, 64);
        assert_eq!(raster.height, 48);
    }
}
