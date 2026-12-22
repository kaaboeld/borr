//! In-tree WebP: VP8L encode/decode and VP8 keyframe decode.

use crate::vp8_tables::{AC_Q, COEFF_UPDATE_PROBS, DC_Q, DEFAULT_COEFF_PROBS, KF_BMODE_PROBS};

pub fn decode(data: &[u8]) -> Option<(u32, u32, u8, Vec<u8>)> {
    if data.len() < 16 || !data.starts_with(b"RIFF") || &data[8..12] != b"WEBP" {
        return None;
    }
    let mut at = 12usize;
    let mut alpha = None;
    let mut canvas = None;
    while at + 8 <= data.len() {
        let kind = &data[at..at + 4];
        let len = u32::from_le_bytes(data[at + 4..at + 8].try_into().ok()?) as usize;
        let body = data.get(at + 8..at + 8 + len)?;
        if kind == b"VP8X" && body.len() >= 10 {
            let w = 1 + u32::from_le_bytes([body[4], body[5], body[6], 0]);
            let h = 1 + u32::from_le_bytes([body[7], body[8], body[9], 0]);
            canvas = Some((w, h));
        } else if kind == b"ALPH" {
            alpha = Some(body.to_vec());
        } else if kind == b"VP8L" {
            return decode_vp8l(body);
        } else if kind == b"VP8 " {
            let (w, h, mut rgb) = decode_vp8(body)?;
            if let Some(a) = alpha {
                let plane = decode_alph(&a, w, h)?;
                let mut rgba = Vec::with_capacity((w * h * 4) as usize);
                for i in 0..(w * h) as usize {
                    rgba.extend_from_slice(&rgb[i * 3..i * 3 + 3]);
                    rgba.push(plane[i]);
                }
                return Some((w, h, 4, rgba));
            }
            let _ = canvas;
            return Some((w, h, 3, rgb));
        }
        at += 8 + len + (len & 1);
    }
    None
}

pub fn encode(pixels: &[u8], width: u32, height: u32, channels: u8) -> Option<Vec<u8>> {
    let payload = encode_vp8l(pixels, width, height, channels)?;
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

fn decode_alph(data: &[u8], width: u32, height: u32) -> Option<Vec<u8>> {
    if data.is_empty() {
        return None;
    }
    let method = data[0] & 3;
    let n = (width * height) as usize;
    if method == 0 {
        let raw = data.get(1..1 + n)?;
        return Some(raw.to_vec());
    }
    None
}

// --- VP8L ---

struct BitReader<'a> {
    data: &'a [u8],
    at: usize,
    bit: u8,
}

impl<'a> BitReader<'a> {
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

struct BitWriter {
    out: Vec<u8>,
    acc: u32,
    nbit: u8,
}

impl BitWriter {
    fn new() -> Self {
        Self { out: Vec::new(), acc: 0, nbit: 0 }
    }
    fn put(&mut self, value: u32, n: u8) {
        self.acc |= value << self.nbit;
        self.nbit += n;
        while self.nbit >= 8 {
            self.out.push((self.acc & 255) as u8);
            self.acc >>= 8;
            self.nbit -= 8;
        }
    }
    fn finish(mut self) -> Vec<u8> {
        if self.nbit > 0 {
            self.out.push(self.acc as u8);
        }
        self.out
    }
}

struct Huff {
    map: Vec<(u8, u16)>,
}

impl Huff {
    fn from_lengths(lengths: &[u8]) -> Option<Self> {
        let max = *lengths.iter().max().unwrap_or(&0);
        if max == 0 {
            return Some(Self { map: vec![(0, 0)] });
        }
        if max > 15 {
            return None;
        }
        let mut bl_count = [0u16; 16];
        for &len in lengths {
            if len > 0 {
                bl_count[len as usize] += 1;
            }
        }
        let mut next = [0u16; 16];
        let mut code = 0u16;
        for bits in 1..=15 {
            code = (code + bl_count[bits - 1]) << 1;
            next[bits] = code;
        }
        let size = 1usize << max;
        let mut map = vec![(0u8, 0u16); size];
        let mut used = 0usize;
        for (sym, &len) in lengths.iter().enumerate() {
            if len == 0 {
                continue;
            }
            used += 1;
            let mut c = next[len as usize];
            next[len as usize] += 1;
            let mut rev = 0u16;
            for _ in 0..len {
                rev = (rev << 1) | (c & 1);
                c >>= 1;
            }
            let step = 1usize << len;
            let mut i = rev as usize;
            while i < size {
                map[i] = (len, sym as u16);
                i += step;
            }
        }
        if used == 0 {
            return Some(Self { map: vec![(0, 0)] });
        }
        if used == 1 {
            let sym = lengths.iter().position(|&l| l > 0).unwrap_or(0) as u16;
            return Some(Self { map: vec![(0, sym)] });
        }
        Some(Self { map })
    }

    fn decode(&self, bits: &mut BitReader) -> Option<u16> {
        if self.map.len() == 1 && self.map[0].0 == 0 {
            return Some(self.map[0].1);
        }
        let mut idx = 0usize;
        for len in 1..=15 {
            idx |= (bits.get(1)? as usize) << (len - 1);
            if idx < self.map.len() && self.map[idx].0 == len {
                return Some(self.map[idx].1);
            }
        }
        None
    }
}

fn read_huff(bits: &mut BitReader, alphabet: usize) -> Option<Huff> {
    let mut lengths = vec![0u8; alphabet];
    let simple = bits.get(1)?;
    if simple == 1 {
        let num = bits.get(1)? + 1;
        let first8 = bits.get(1)?;
        let s0 = bits.get(if first8 == 1 { 8 } else { 1 })? as usize;
        if s0 >= alphabet {
            return None;
        }
        lengths[s0] = 1;
        if num == 2 {
            let s1 = bits.get(8)? as usize;
            if s1 >= alphabet {
                return None;
            }
            lengths[s1] = 1;
        }
        return Huff::from_lengths(&lengths);
    }
    const ORDER: [usize; 19] = [17, 18, 0, 1, 2, 3, 4, 5, 16, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15];
    let num_code = 4 + bits.get(4)? as usize;
    let mut clen = [0u8; 19];
    for i in 0..num_code {
        clen[ORDER[i]] = bits.get(3)? as u8;
    }
    let cl_huff = Huff::from_lengths(&clen)?;
    let mut max_symbol = alphabet;
    if bits.get(1)? == 1 {
        let nbits = 2 + 2 * bits.get(3)?;
        max_symbol = 2 + bits.get(nbits as u8)? as usize;
    }
    if max_symbol > alphabet {
        return None;
    }
    let mut i = 0usize;
    let mut prev = 8u8;
    while i < max_symbol {
        let sym = cl_huff.decode(bits)?;
        match sym {
            0..=15 => {
                lengths[i] = sym as u8;
                if sym != 0 {
                    prev = sym as u8;
                }
                i += 1;
            }
            16 => {
                let rep = 3 + bits.get(2)? as usize;
                if i + rep > alphabet {
                    return None;
                }
                for _ in 0..rep {
                    lengths[i] = prev;
                    i += 1;
                }
            }
            17 => {
                let rep = 3 + bits.get(3)? as usize;
                if i + rep > alphabet {
                    return None;
                }
                i += rep;
            }
            18 => {
                let extra = bits.get(7)?;
                let rep = 11 + extra as usize;
                if i + rep > alphabet {
                    return None;
                }
                i += rep;
            }
            _ => return None,
        }
    }
    Huff::from_lengths(&lengths)
}

struct PrefixGroup {
    green: Huff,
    red: Huff,
    blue: Huff,
    alpha: Huff,
    dist: Huff,
}

fn read_prefix_group(bits: &mut BitReader, cache_bits: u8) -> Option<PrefixGroup> {
    let green_alpha = 256 + 24 + if cache_bits > 0 { 1usize << cache_bits } else { 0 };
    Some(PrefixGroup {
        green: read_huff(bits, green_alpha)?,
        red: read_huff(bits, 256)?,
        blue: read_huff(bits, 256)?,
        alpha: read_huff(bits, 256)?,
        dist: read_huff(bits, 40)?,
    })
}

fn prefix_value(code: u16, bits: &mut BitReader) -> Option<u32> {
    if code < 4 {
        return Some(code as u32 + 1);
    }
    let extra = ((code - 2) >> 1) as u8;
    let offset = (2 + (code & 1) as u32) << extra;
    Some(offset + bits.get(extra)? + 1)
}

const DIST_MAP: [(i8, i8); 120] = [
    (0, 1), (1, 0), (1, 1), (-1, 1), (0, 2), (2, 0), (1, 2), (-1, 2), (2, 1), (-2, 1),
    (2, 2), (-2, 2), (0, 3), (3, 0), (1, 3), (-1, 3), (3, 1), (-3, 1), (2, 3), (-2, 3),
    (3, 2), (-3, 2), (0, 4), (4, 0), (1, 4), (-1, 4), (4, 1), (-4, 1), (3, 3), (-3, 3),
    (2, 4), (-2, 4), (4, 2), (-4, 2), (0, 5), (3, 4), (-3, 4), (4, 3), (-4, 3), (5, 0),
    (1, 5), (-1, 5), (5, 1), (-5, 1), (2, 5), (-2, 5), (5, 2), (-5, 2), (4, 4), (-4, 4),
    (3, 5), (-3, 5), (5, 3), (-5, 3), (0, 6), (6, 0), (1, 6), (-1, 6), (6, 1), (-6, 1),
    (2, 6), (-2, 6), (6, 2), (-6, 2), (4, 5), (-4, 5), (5, 4), (-5, 4), (3, 6), (-3, 6),
    (6, 3), (-6, 3), (0, 7), (7, 0), (1, 7), (-1, 7), (5, 5), (-5, 5), (7, 1), (-7, 1),
    (4, 6), (-4, 6), (6, 4), (-6, 4), (2, 7), (-2, 7), (7, 2), (-7, 2), (3, 7), (-3, 7),
    (7, 3), (-7, 3), (5, 6), (-5, 6), (6, 5), (-6, 5), (8, 0), (4, 7), (-4, 7), (7, 4),
    (-7, 4), (8, 1), (8, 2), (6, 6), (-6, 6), (8, 3), (5, 7), (-5, 7), (7, 5), (-7, 5),
    (8, 4), (6, 7), (-6, 7), (7, 6), (-7, 6), (8, 5), (7, 7), (-7, 7), (8, 6), (8, 7),
];

fn dist_to_plane(code: u32, width: u32) -> u32 {
    if code > 120 {
        code - 120
    } else {
        let (x, y) = DIST_MAP[(code - 1) as usize];
        let dist = x as i32 + y as i32 * width as i32;
        if dist < 1 { 1 } else { dist as u32 }
    }
}

fn decode_image(bits: &mut BitReader, width: u32, height: u32, allow_meta: bool) -> Option<Vec<u32>> {
    let mut cache_bits = 0u8;
    if bits.get(1)? == 1 {
        cache_bits = bits.get(4)? as u8;
        if cache_bits == 0 || cache_bits > 11 {
            return None;
        }
    }
    let mut prefix_bits = 0u32;
    let mut meta = vec![0u16];
    if allow_meta && bits.get(1)? == 1 {
        prefix_bits = bits.get(3)? + 2;
        let mw = div_up(width, 1 << prefix_bits);
        let mh = div_up(height, 1 << prefix_bits);
        let img = decode_image(bits, mw, mh, false)?;
        meta = img.iter().map(|p| ((p >> 8) & 0xffff) as u16).collect();
    }
    let groups_n = meta.iter().copied().max().unwrap_or(0) as usize + 1;
    let mut groups = Vec::with_capacity(groups_n);
    for _gi in 0..groups_n {
        let g = read_prefix_group(bits, cache_bits)?;
        groups.push(g);
    }
    let n = (width * height) as usize;
    let mut out = vec![0u32; n];
    let mut cache = if cache_bits > 0 { vec![0u32; 1 << cache_bits] } else { Vec::new() };
    let mut i = 0usize;
    while i < n {
        let x = (i as u32) % width;
        let y = (i as u32) / width;
        let gi = if prefix_bits == 0 {
            0
        } else {
            let mw = div_up(width, 1 << prefix_bits);
            meta[((y >> prefix_bits) * mw + (x >> prefix_bits)) as usize] as usize
        };
        let g = groups.get(gi)?;
        let sym = g.green.decode(bits)?;
        if sym < 256 {
            let green = sym as u32;
            let red = g.red.decode(bits)?;
            let blue = g.blue.decode(bits)?;
            let alpha = g.alpha.decode(bits)?;
            let red = red as u32;
            let blue = blue as u32;
            let alpha = alpha as u32;
            let pix = (alpha << 24) | (red << 16) | (green << 8) | blue;
            out[i] = pix;
            insert_cache(&mut cache, cache_bits, pix);
            i += 1;
        } else if sym < 280 {
            let len = prefix_value(sym - 256, bits)? as usize;
            let dcode = prefix_value(g.dist.decode(bits)?, bits)?;
            let dist = dist_to_plane(dcode, width) as usize;
            if dist == 0 || dist > i || i + len > n {
                return None;
            }
            for k in 0..len {
                let pix = out[i + k - dist];
                out[i + k] = pix;
                insert_cache(&mut cache, cache_bits, pix);
            }
            i += len;
        } else {
            if cache_bits == 0 {
                return None;
            }
            let idx = (sym - 280) as usize;
            let pix = *cache.get(idx)?;
            out[i] = pix;
            insert_cache(&mut cache, cache_bits, pix);
            i += 1;
        }
    }
    Some(out)
}

fn insert_cache(cache: &mut [u32], bits: u8, color: u32) {
    if bits == 0 {
        return;
    }
    let idx = (0x1e35a7bdu32.wrapping_mul(color) >> (32 - bits)) as usize;
    cache[idx] = color;
}

fn div_up(n: u32, d: u32) -> u32 {
    (n + d - 1) / d
}

enum Transform {
    Predict { bits: u32, modes: Vec<u32> },
    Color { bits: u32, data: Vec<u32> },
    SubGreen,
    Palette { table: Vec<u32>, width_bits: u32, orig_w: u32 },
}

fn decode_vp8l(data: &[u8]) -> Option<(u32, u32, u8, Vec<u8>)> {
    if data.first()? != &0x2f {
        return None;
    }
    let mut bits = BitReader::new(&data[1..]);
    let mut width = bits.get(14)? + 1;
    let height = bits.get(14)? + 1;
    let _alpha = bits.get(1)?;
    if bits.get(3)? != 0 {
        return None;
    }
    let orig_w = width;
    let mut transforms = Vec::new();
    while bits.get(1)? == 1 {
        match bits.get(2)? {
            0 => {
                let size_bits = bits.get(3)? + 2;
                let tw = div_up(width, 1 << size_bits);
                let th = div_up(height, 1 << size_bits);
                let modes = decode_image(&mut bits, tw, th, false)?;
                transforms.push(Transform::Predict { bits: size_bits, modes });
            }
            1 => {
                let size_bits = bits.get(3)? + 2;
                let tw = div_up(width, 1 << size_bits);
                let th = div_up(height, 1 << size_bits);
                let data = decode_image(&mut bits, tw, th, false)?;
                transforms.push(Transform::Color { bits: size_bits, data });
            }
            2 => transforms.push(Transform::SubGreen),
            3 => {
                let n = bits.get(8)? + 1;
                let table_raw = decode_image(&mut bits, n, 1, false)?;
                let mut table = table_raw;
                for i in 1..table.len() {
                    table[i] = add_pixel(table[i], table[i - 1]);
                }
                let width_bits = if n <= 2 { 3 } else if n <= 4 { 2 } else if n <= 16 { 1 } else { 0 };
                transforms.push(Transform::Palette { table, width_bits, orig_w: width });
                width = div_up(width, 1 << width_bits);
            }
            _ => return None,
        }
    }
    let mut pixels = decode_image(&mut bits, width, height, true)?;
    for transform in transforms.iter().rev() {
        match transform {
            Transform::SubGreen => {
                for p in &mut pixels {
                    let g = (*p >> 8) & 255;
                    let r = (((*p >> 16) & 255) + g) & 255;
                    let b = ((*p & 255) + g) & 255;
                    *p = (*p & 0xff00ff00) | (r << 16) | b;
                }
            }
            Transform::Color { bits: size_bits, data } => {
                let tw = div_up(width, 1 << size_bits);
                for y in 0..height {
                    for x in 0..width {
                        let cte = data[((y >> size_bits) * tw + (x >> size_bits)) as usize];
                        let i = (y * width + x) as usize;
                        pixels[i] = inverse_color(pixels[i], cte);
                    }
                }
            }
            Transform::Predict { bits: size_bits, modes } => {
                inverse_predict(&mut pixels, width, height, *size_bits, modes);
            }
            Transform::Palette { table, width_bits, orig_w } => {
                pixels = expand_palette(&pixels, width, height, *orig_w, *width_bits, table);
                width = *orig_w;
            }
        }
    }
    let mut rgba = Vec::with_capacity(pixels.len() * 4);
    let mut has_alpha = false;
    for p in pixels {
        let a = ((p >> 24) & 255) as u8;
        if a != 255 {
            has_alpha = true;
        }
        rgba.extend_from_slice(&[((p >> 16) & 255) as u8, ((p >> 8) & 255) as u8, (p & 255) as u8, a]);
    }
    if has_alpha {
        Some((orig_w, height, 4, rgba))
    } else {
        let mut rgb = Vec::with_capacity(rgba.len() / 4 * 3);
        for px in rgba.chunks_exact(4) {
            rgb.extend_from_slice(&px[..3]);
        }
        Some((orig_w, height, 3, rgb))
    }
}

fn add_pixel(a: u32, b: u32) -> u32 {
    let mut out = 0u32;
    for shift in [0, 8, 16, 24] {
        out |= ((((a >> shift) & 255) + ((b >> shift) & 255)) & 255) << shift;
    }
    out
}

fn color_delta(t: u8, c: u8) -> i32 {
    ((t as i8 as i32) * (c as i8 as i32)) >> 5
}

fn inverse_color(p: u32, cte: u32) -> u32 {
    let g = ((p >> 8) & 255) as u8;
    let mut r = ((p >> 16) & 255) as i32;
    let mut b = (p & 255) as i32;
    let gtr = (cte & 255) as u8;
    let gtb = ((cte >> 8) & 255) as u8;
    let rtb = ((cte >> 16) & 255) as u8;
    r = (r + color_delta(gtr, g)) & 255;
    b = (b + color_delta(gtb, g)) & 255;
    b = (b + color_delta(rtb, r as u8)) & 255;
    (p & 0xff00ff00) | ((r as u32) << 16) | (b as u32)
}

fn avg2(a: u32, b: u32) -> u32 {
    let mut out = 0u32;
    for shift in [0, 8, 16, 24] {
        out |= ((((a >> shift) & 255) + ((b >> shift) & 255)) / 2) << shift;
    }
    out
}

fn clamp_add(a: u32, b: u32, c: u32) -> u32 {
    let mut out = 0u32;
    for shift in [0, 8, 16, 24] {
        let v = ((a >> shift) & 255) as i32 + ((b >> shift) & 255) as i32 - ((c >> shift) & 255) as i32;
        out |= (v.clamp(0, 255) as u32) << shift;
    }
    out
}

fn select_px(l: u32, t: u32, tl: u32) -> u32 {
    let mut pl = 0i32;
    let mut pt = 0i32;
    for shift in [0, 8, 16, 24] {
        let est = ((l >> shift) & 255) as i32 + ((t >> shift) & 255) as i32 - ((tl >> shift) & 255) as i32;
        pl += (est - ((l >> shift) & 255) as i32).abs();
        pt += (est - ((t >> shift) & 255) as i32).abs();
    }
    if pl < pt { l } else { t }
}

fn predict_one(mode: u32, l: u32, t: u32, tl: u32, tr: u32) -> u32 {
    match mode {
        0 => 0xff000000,
        1 => l,
        2 => t,
        3 => tr,
        4 => tl,
        5 => avg2(avg2(l, tr), t),
        6 => avg2(l, tl),
        7 => avg2(l, t),
        8 => avg2(tl, t),
        9 => avg2(t, tr),
        10 => avg2(avg2(l, tl), avg2(t, tr)),
        11 => select_px(l, t, tl),
        12 => clamp_add(l, t, tl),
        13 => {
            let a = avg2(l, t);
            let mut out = 0u32;
            for shift in [0, 8, 16, 24] {
                let v = ((a >> shift) & 255) as i32 + ((((a >> shift) & 255) as i32 - ((tl >> shift) & 255) as i32) / 2);
                out |= (v.clamp(0, 255) as u32) << shift;
            }
            out
        }
        _ => 0xff000000,
    }
}

fn inverse_predict(pixels: &mut [u32], width: u32, height: u32, size_bits: u32, modes: &[u32]) {
    let tw = div_up(width, 1 << size_bits);
    for y in 0..height {
        for x in 0..width {
            let i = (y * width + x) as usize;
            let pred = if x == 0 && y == 0 {
                0xff000000
            } else if y == 0 {
                pixels[i - 1]
            } else if x == 0 {
                pixels[i - width as usize]
            } else {
                let mode = (modes[((y >> size_bits) * tw + (x >> size_bits)) as usize] >> 8) & 255;
                let l = pixels[i - 1];
                let t = pixels[i - width as usize];
                let tl = pixels[i - width as usize - 1];
                let tr = if x + 1 < width { pixels[i - width as usize + 1] } else { pixels[(y * width) as usize] };
                predict_one(mode, l, t, tl, tr)
            };
            pixels[i] = add_pixel(pixels[i], pred);
        }
    }
}

fn expand_palette(pixels: &[u32], width: u32, height: u32, orig_w: u32, width_bits: u32, table: &[u32]) -> Vec<u32> {
    let mut out = vec![0u32; (orig_w * height) as usize];
    if width_bits == 0 {
        for y in 0..height {
            for x in 0..orig_w {
                let idx = ((pixels[(y * width + x) as usize] >> 8) & 255) as usize;
                out[(y * orig_w + x) as usize] = *table.get(idx).unwrap_or(&0);
            }
        }
        return out;
    }
    let pack = 1u32 << width_bits;
    let mask = (1u32 << (8 / pack)) - 1;
    for y in 0..height {
        for x in 0..orig_w {
            let src = pixels[(y * width + (x >> width_bits)) as usize];
            let shift = (x & (pack - 1)) * (8 / pack);
            let idx = (((src >> 8) >> shift) & mask) as usize;
            out[(y * orig_w + x) as usize] = *table.get(idx).unwrap_or(&0);
        }
    }
    out
}

fn encode_vp8l(pixels: &[u8], width: u32, height: u32, channels: u8) -> Option<Vec<u8>> {
    if width == 0 || height == 0 || width > 16384 || height > 16384 {
        return None;
    }
    let n = (width * height) as usize;
    if pixels.len() != n * channels as usize {
        return None;
    }
    let mut argb = Vec::with_capacity(n);
    let mut has_alpha = false;
    for i in 0..n {
        let (r, g, b, a) = match channels {
            1 => (pixels[i], pixels[i], pixels[i], 255),
            2 => (pixels[i * 2], pixels[i * 2], pixels[i * 2], pixels[i * 2 + 1]),
            3 => (pixels[i * 3], pixels[i * 3 + 1], pixels[i * 3 + 2], 255),
            4 => (pixels[i * 4], pixels[i * 4 + 1], pixels[i * 4 + 2], pixels[i * 4 + 3]),
            _ => return None,
        };
        if a != 255 {
            has_alpha = true;
        }
        argb.push(((a as u32) << 24) | ((r as u32) << 16) | ((g as u32) << 8) | b as u32);
    }
    let mut wr = BitWriter::new();
    wr.put(width - 1, 14);
    wr.put(height - 1, 14);
    wr.put(if has_alpha { 1 } else { 0 }, 1);
    wr.put(0, 3);
    wr.put(0, 1); // no transform
    wr.put(0, 1); // no cache
    wr.put(0, 1); // no meta
    let mut gfreq = [0u32; 256];
    let mut rfreq = [0u32; 256];
    let mut bfreq = [0u32; 256];
    let mut afreq = [0u32; 256];
    for p in &argb {
        gfreq[((p >> 8) & 255) as usize] += 1;
        rfreq[((p >> 16) & 255) as usize] += 1;
        bfreq[(p & 255) as usize] += 1;
        afreq[((p >> 24) & 255) as usize] += 1;
    }
    let gcode = build_huff(&gfreq);
    let rcode = build_huff(&rfreq);
    let bcode = build_huff(&bfreq);
    let acode = build_huff(&afreq);
    let dcode = build_huff(&[1u32; 40]);
    let mut glens = gcode.lens.clone();
    glens.resize(280, 0);
    write_huff_table(&mut wr, &glens);
    write_huff_table(&mut wr, &rcode.lens);
    write_huff_table(&mut wr, &bcode.lens);
    write_huff_table(&mut wr, &acode.lens);
    write_huff_table(&mut wr, &dcode.lens);
    for p in &argb {
        write_sym(&mut wr, &gcode, ((p >> 8) & 255) as usize);
        write_sym(&mut wr, &rcode, ((p >> 16) & 255) as usize);
        write_sym(&mut wr, &bcode, (p & 255) as usize);
        write_sym(&mut wr, &acode, ((p >> 24) & 255) as usize);
    }
    let mut out = vec![0x2f];
    out.extend_from_slice(&wr.finish());
    Some(out)
}

struct EncHuff {
    lens: Vec<u8>,
    codes: Vec<u16>,
}

fn build_huff(freq: &[u32]) -> EncHuff {
    let n = freq.len();
    let mut lens = vec![0u8; n];
    let used: Vec<usize> = freq.iter().enumerate().filter(|(_, f)| **f > 0).map(|(i, _)| i).collect();
    if used.is_empty() {
        lens[0] = 1;
        return canon_codes(lens);
    }
    if used.len() == 1 {
        lens[used[0]] = 1;
        return canon_codes(lens);
    }
    // Package-merge / length-limited Huffman, max 15.
    let mut nodes: Vec<(u32, Vec<usize>)> = used.iter().map(|&i| (freq[i], vec![i])).collect();
    nodes.sort_by_key(|n| n.0);
    let mut lists: Vec<Vec<(u32, Vec<usize>)>> = vec![nodes];
    for _ in 1..15 {
        let prev = lists.last().unwrap().clone();
        let mut packaged = Vec::new();
        let mut i = 0;
        while i + 1 < prev.len() {
            let mut syms = prev[i].1.clone();
            syms.extend_from_slice(&prev[i + 1].1);
            packaged.push((prev[i].0 + prev[i + 1].0, syms));
            i += 2;
        }
        let mut merged = lists[0].clone();
        merged.extend(packaged);
        merged.sort_by_key(|n| n.0);
        lists.push(merged);
    }
    let take = 2 * used.len() - 2;
    let last = lists.last().unwrap();
    for item in last.iter().take(take) {
        for &s in &item.1 {
            lens[s] += 1;
        }
    }
    canon_codes(lens)
}

fn canon_codes(lens: Vec<u8>) -> EncHuff {
    let mut bl_count = [0u16; 16];
    for &len in &lens {
        if len > 0 {
            bl_count[len as usize] += 1;
        }
    }
    let mut next = [0u16; 16];
    let mut code = 0u16;
    for bits in 1..=15 {
        code = (code + bl_count[bits - 1]) << 1;
        next[bits] = code;
    }
    let mut codes = vec![0u16; lens.len()];
    for (sym, &len) in lens.iter().enumerate() {
        if len == 0 {
            continue;
        }
        let mut c = next[len as usize];
        next[len as usize] += 1;
        let mut rev = 0u16;
        for _ in 0..len {
            rev = (rev << 1) | (c & 1);
            c >>= 1;
        }
        codes[sym] = rev;
    }
    EncHuff { lens, codes }
}

fn write_sym(wr: &mut BitWriter, h: &EncHuff, sym: usize) {
    let len = h.lens[sym];
    if len == 0 {
        return;
    }
    if h.lens.iter().filter(|&&l| l > 0).count() <= 1 {
        return;
    }
    wr.put(h.codes[sym] as u32, len);
}

fn write_huff_table(wr: &mut BitWriter, lens: &[u8]) {
    let used: Vec<usize> = lens.iter().enumerate().filter(|(_, l)| **l > 0).map(|(i, _)| i).collect();
    if used.len() <= 2 && used.iter().all(|&s| s < 256) {
        wr.put(1, 1);
        wr.put((used.len().max(1) - 1) as u32, 1);
        let s0 = *used.first().unwrap_or(&0);
        if s0 < 2 {
            wr.put(0, 1);
            wr.put(s0 as u32, 1);
        } else {
            wr.put(1, 1);
            wr.put(s0 as u32, 8);
        }
        if used.len() == 2 {
            wr.put(used[1] as u32, 8);
        }
        return;
    }
    wr.put(0, 1);
    // Store literal lengths with a simple code-length Huffman.
    let mut tokens = Vec::new();
    let mut i = 0usize;
    while i < lens.len() {
        let v = lens[i];
        let mut run = 1usize;
        while i + run < lens.len() && lens[i + run] == v {
            run += 1;
        }
        if v == 0 {
            while run >= 11 {
                let take = run.min(138);
                tokens.push((18u8, (take - 11) as u8, 7u8));
                run -= take;
                i += take;
            }
            while run >= 3 {
                let take = run.min(10);
                tokens.push((17u8, (take - 3) as u8, 3u8));
                run -= take;
                i += take;
            }
            while run > 0 {
                tokens.push((0u8, 0, 0));
                run -= 1;
                i += 1;
            }
        } else {
            tokens.push((v, 0, 0));
            i += 1;
            run -= 1;
            while run >= 3 {
                let take = run.min(6);
                tokens.push((16u8, (take - 3) as u8, 2u8));
                run -= take;
                i += take;
            }
            while run > 0 {
                tokens.push((v, 0, 0));
                run -= 1;
                i += 1;
            }
        }
    }
    let mut freq = [0u32; 19];
    for (sym, _, _) in &tokens {
        freq[*sym as usize] += 1;
    }
    let cl = build_huff(&freq);
    const ORDER: [usize; 19] = [17, 18, 0, 1, 2, 3, 4, 5, 16, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15];
    let mut num_code = 19;
    while num_code > 4 && cl.lens[ORDER[num_code - 1]] == 0 {
        num_code -= 1;
    }
    wr.put((num_code - 4) as u32, 4);
    for i in 0..num_code {
        wr.put(cl.lens[ORDER[i]] as u32, 3);
    }
    wr.put(0, 1); // max_symbol = alphabet
    for (sym, extra, n) in tokens {
        write_sym(wr, &cl, sym as usize);
        if n > 0 {
            wr.put(extra as u32, n);
        }
    }
}

// --- VP8 keyframe ---

struct BoolDec<'a> {
    data: &'a [u8],
    at: usize,
    range: u32,
    value: u32,
    bit_count: i32,
}

impl<'a> BoolDec<'a> {
    fn new(data: &'a [u8]) -> Self {
        let mut d = Self { data, at: 0, range: 255, value: 0, bit_count: 0 };
        if data.len() >= 2 {
            d.value = ((data[0] as u32) << 8) | data[1] as u32;
            d.at = 2;
        }
        d
    }
    fn get(&mut self, prob: u8) -> u32 {
        let split = 1 + (((self.range - 1) * prob as u32) >> 8);
        let big = split << 8;
        let bit = if self.value >= big {
            self.range -= split;
            self.value -= big;
            1
        } else {
            self.range = split;
            0
        };
        while self.range < 128 {
            self.value <<= 1;
            self.range <<= 1;
            self.bit_count += 1;
            if self.bit_count == 8 {
                self.bit_count = 0;
                if self.at < self.data.len() {
                    self.value |= self.data[self.at] as u32;
                    self.at += 1;
                }
            }
        }
        bit
    }
    fn bit(&mut self) -> u32 {
        self.get(128)
    }
    fn uint(&mut self, n: u32) -> u32 {
        let mut z = 0;
        for bit in (0..n).rev() {
            z |= self.bit() << bit;
        }
        z
    }
    fn sint(&mut self, n: u32) -> i32 {
        let z = self.uint(n) as i32;
        if self.bit() == 1 { -z } else { z }
    }
    fn maybe(&mut self, n: u32) -> i32 {
        if self.bit() == 1 { self.sint(n) } else { 0 }
    }
    fn tree(&mut self, tree: &[i8], probs: &[u8]) -> i8 {
        let mut i = 0i8;
        loop {
            let p = probs[(i as usize) >> 1];
            i = tree[(i as usize) + self.get(p) as usize];
            if i <= 0 {
                return -i;
            }
        }
    }
}

const KF_YMODE_TREE: [i8; 8] = [-4, 2, 4, 6, -0, -1, -2, -3];
const KF_YMODE_PROBS: [u8; 4] = [145, 156, 163, 128];
const UV_TREE: [i8; 6] = [-0, 2, -1, 4, -2, -3];
const KF_UV_PROBS: [u8; 3] = [142, 114, 183];
const BMODE_TREE: [i8; 18] = [-0, 2, -1, 4, -2, 6, 8, 12, -3, 10, -5, -6, -4, 14, -7, 16, -8, -9];
const ZIGZAG4: [usize; 16] = [0, 1, 4, 8, 5, 2, 3, 6, 9, 12, 13, 10, 7, 11, 14, 15];
const BANDS: [usize; 16] = [0, 1, 2, 3, 6, 4, 5, 6, 6, 6, 6, 6, 6, 6, 6, 7];

#[derive(Clone, Copy, Default)]
struct Mb {
    y_mode: u8,
    uv_mode: u8,
    segment: u8,
    skip: bool,
    eob: u32,
    bmodes: [u8; 16],
}

fn decode_vp8(data: &[u8]) -> Option<(u32, u32, Vec<u8>)> {
    if data.len() < 10 {
        return None;
    }
    let tag = u32::from_le_bytes([data[0], data[1], data[2], 0]);
    if tag & 1 != 0 {
        return None;
    }
    let part0 = (tag >> 5) as usize;
    if data[3..6] != [0x9d, 0x01, 0x2a] {
        return None;
    }
    let width = (u16::from_le_bytes(data[6..8].try_into().ok()?) & 0x3fff) as u32;
    let height = (u16::from_le_bytes(data[8..10].try_into().ok()?) & 0x3fff) as u32;
    if width == 0 || height == 0 || 10 + part0 > data.len() {
        return None;
    }
    let mut hdr = BoolDec::new(&data[10..10 + part0]);
    let _ = hdr.uint(2);
    let mut seg_enabled = false;
    let mut seg_abs = false;
    let mut seg_update_map = false;
    let mut seg_tree = [255u8; 3];
    let mut seg_q = [0i32; 4];
    let mut seg_lf = [0i32; 4];
    if hdr.bit() == 1 {
        seg_enabled = true;
        seg_update_map = hdr.bit() == 1;
        if hdr.bit() == 1 {
            seg_abs = hdr.bit() == 1;
            for i in 0..4 {
                seg_q[i] = hdr.maybe(7);
            }
            for i in 0..4 {
                seg_lf[i] = hdr.maybe(6);
            }
        }
        if seg_update_map {
            for i in 0..3 {
                seg_tree[i] = if hdr.bit() == 1 { hdr.uint(8) as u8 } else { 255 };
            }
        }
    }
    let use_simple = hdr.bit() == 1;
    let filter_level = hdr.uint(6);
    let sharpness = hdr.uint(3);
    let mut delta_enabled = false;
    let mut ref_delta = [0i32; 4];
    let mut mode_delta = [0i32; 4];
    if hdr.bit() == 1 {
        delta_enabled = true;
        if hdr.bit() == 1 {
            for i in 0..4 {
                ref_delta[i] = hdr.maybe(6);
            }
            for i in 0..4 {
                mode_delta[i] = hdr.maybe(6);
            }
        }
    }
    let partitions = 1usize << hdr.uint(2);
    let mut token_data = &data[10 + part0..];
    let mut parts = Vec::new();
    for i in 0..partitions {
        let sz = if i + 1 < partitions {
            if token_data.len() < 3 {
                return None;
            }
            let n = u32::from_le_bytes([token_data[0], token_data[1], token_data[2], 0]) as usize;
            token_data = &token_data[3..];
            n
        } else {
            token_data.len()
        };
        if token_data.len() < sz {
            return None;
        }
        parts.push(BoolDec::new(&token_data[..sz]));
        token_data = &token_data[sz..];
    }
    let q_index = hdr.uint(7) as i32;
    let y1_dc = hdr.maybe(4);
    let y2_dc = hdr.maybe(4);
    let y2_ac = hdr.maybe(4);
    let uv_dc = hdr.maybe(4);
    let uv_ac = hdr.maybe(4);
    let _refresh = hdr.bit();
    let mut coeff_probs = DEFAULT_COEFF_PROBS;
    for i in 0..1056 {
        if hdr.get(COEFF_UPDATE_PROBS[i]) == 1 {
            coeff_probs[i] = hdr.uint(8) as u8;
        }
    }
    let skip_enabled = hdr.bit() == 1;
    let skip_prob = if skip_enabled { hdr.uint(8) as u8 } else { 0 };

    let mb_cols = ((width + 15) / 16) as usize;
    let mb_rows = ((height + 15) / 16) as usize;
    let y_stride = mb_cols * 16 + 32;
    let uv_stride = mb_cols * 8 + 16;
    let mut yplane = vec![0u8; y_stride * (mb_rows * 16 + 32)];
    let mut uplane = vec![0u8; uv_stride * (mb_rows * 8 + 16)];
    let mut vplane = vec![0u8; uv_stride * (mb_rows * 8 + 16)];
    let y_off = 16 * y_stride + 16;
    let uv_off = 8 * uv_stride + 8;
    let mut mbs = vec![Mb::default(); mb_cols * mb_rows];
    let mut left_tok = [0u8; 9];
    let mut above_tok = vec![[0u8; 9]; mb_cols];
    let mut part = 0usize;

    for row in 0..mb_rows {
        left_tok = [0; 9];
        for col in 0..mb_cols {
            let mut mb = Mb::default();
            if seg_enabled && seg_update_map {
                mb.segment = read_seg(&mut hdr, &seg_tree);
            }
            if skip_enabled {
                mb.skip = hdr.get(skip_prob) == 1;
            }
            mb.y_mode = hdr.tree(&KF_YMODE_TREE, &KF_YMODE_PROBS) as u8;
            if mb.y_mode == 4 {
                for i in 0..16 {
                    let a = above_bmode(&mbs, mb_cols, row, col, i, &mb);
                    let l = left_bmode(&mbs, mb_cols, row, col, i, &mb);
                    let probs = &KF_BMODE_PROBS[(a as usize * 10 + l as usize) * 9..][..9];
                    mb.bmodes[i] = hdr.tree(&BMODE_TREE, probs) as u8;
                }
            }
            mb.uv_mode = hdr.tree(&UV_TREE, &KF_UV_PROBS) as u8;
            let mut q = q_index;
            if seg_enabled {
                q = if seg_abs { seg_q[mb.segment as usize] } else { q + seg_q[mb.segment as usize] };
            }
            let y1dc = dc_q(q + y1_dc);
            let y1ac = ac_q(q);
            let y2dc = dc_q(q + y2_dc) * 2;
            let mut y2ac = ac_q(q + y2_ac) * 155 / 100;
            if y2ac < 8 {
                y2ac = 8;
            }
            let mut uvdc = dc_q(q + uv_dc);
            if uvdc > 132 {
                uvdc = 132;
            }
            let uvac = ac_q(q + uv_ac);
            let mut coeffs = [0i16; 25 * 16];
            if mb.skip {
                reset_mb_tok(&mut left_tok, &mut above_tok[col], mb.y_mode);
                mb.eob = 0;
            } else {
                mb.eob = decode_mb_tokens(
                    &mut parts[part],
                    &mut left_tok,
                    &mut above_tok[col],
                    &mut coeffs,
                    mb.y_mode,
                    &coeff_probs,
                    y1dc, y1ac, y2dc, y2ac, uvdc, uvac,
                );
            }
            reconstruct_mb(
                &mut yplane, y_stride, y_off, &mut uplane, &mut vplane, uv_stride, uv_off,
                row, col, &mb, &coeffs,
            );
            mbs[row * mb_cols + col] = mb;
        }
        if filter_level > 0 && row > 0 {
            loopfilter_row(
                &mut yplane, y_stride, y_off, &mut uplane, &mut vplane, uv_stride, uv_off,
                &mbs, mb_cols, row - 1, use_simple, filter_level as i32, sharpness as i32,
                delta_enabled, &ref_delta, &mode_delta, seg_enabled, seg_abs, &seg_lf,
            );
        }
        part = (part + 1) % partitions;
    }
    if filter_level > 0 {
        loopfilter_row(
            &mut yplane, y_stride, y_off, &mut uplane, &mut vplane, uv_stride, uv_off,
            &mbs, mb_cols, mb_rows - 1, use_simple, filter_level as i32, sharpness as i32,
            delta_enabled, &ref_delta, &mode_delta, seg_enabled, seg_abs, &seg_lf,
        );
    }
    let mut rgb = vec![0u8; (width * height * 3) as usize];
    for y in 0..height as usize {
        for x in 0..width as usize {
            let yy = yplane[y_off + y * y_stride + x] as i32 - 16;
            let u = uplane[uv_off + (y / 2) * uv_stride + x / 2] as i32 - 128;
            let v = vplane[uv_off + (y / 2) * uv_stride + x / 2] as i32 - 128;
            let r = ((298 * yy + 409 * v + 128) >> 8).clamp(0, 255) as u8;
            let g = ((298 * yy - 100 * u - 208 * v + 128) >> 8).clamp(0, 255) as u8;
            let b = ((298 * yy + 516 * u + 128) >> 8).clamp(0, 255) as u8;
            let i = (y * width as usize + x) * 3;
            rgb[i] = r;
            rgb[i + 1] = g;
            rgb[i + 2] = b;
        }
    }
    Some((width, height, rgb))
}

fn dc_q(q: i32) -> i16 {
    DC_Q[q.clamp(0, 127) as usize]
}
fn ac_q(q: i32) -> i16 {
    AC_Q[q.clamp(0, 127) as usize]
}

fn read_seg(hdr: &mut BoolDec, tree: &[u8; 3]) -> u8 {
    if hdr.get(tree[0]) == 0 {
        hdr.get(tree[1]) as u8
    } else {
        2 + hdr.get(tree[2]) as u8
    }
}

fn above_bmode(mbs: &[Mb], cols: usize, row: usize, col: usize, i: usize, cur: &Mb) -> u8 {
    if i < 4 {
        if row == 0 {
            return 0;
        }
        let above = mbs[(row - 1) * cols + col];
        match above.y_mode {
            0 => 0,
            1 => 2,
            2 => 3,
            3 => 1,
            4 => above.bmodes[i + 12],
            _ => 0,
        }
    } else {
        cur.bmodes[i - 4]
    }
}

fn left_bmode(mbs: &[Mb], cols: usize, row: usize, col: usize, i: usize, cur: &Mb) -> u8 {
    if i & 3 == 0 {
        if col == 0 {
            return 0;
        }
        let left = mbs[row * cols + col - 1];
        match left.y_mode {
            0 => 0,
            1 => 2,
            2 => 3,
            3 => 1,
            4 => left.bmodes[i + 3],
            _ => 0,
        }
    } else {
        cur.bmodes[i - 1]
    }
}

fn reset_mb_tok(left: &mut [u8; 9], above: &mut [u8; 9], mode: u8) {
    for i in 0..8 {
        left[i] = 0;
        above[i] = 0;
    }
    if mode != 4 {
        left[8] = 0;
        above[8] = 0;
    }
}

fn coeff_prob<'a>(probs: &'a [u8], typ: usize, band: usize, ctx: usize) -> &'a [u8] {
    let i = (((typ * 8 + band) * 3 + ctx) * 11) as usize;
    &probs[i..i + 11]
}

fn decode_mb_tokens(
    br: &mut BoolDec,
    left: &mut [u8; 9],
    above: &mut [u8; 9],
    coeffs: &mut [i16; 400],
    mode: u8,
    probs: &[u8],
    y1dc: i16, y1ac: i16, y2dc: i16, y2ac: i16, uvdc: i16, uvac: i16,
) -> u32 {
    let left_idx = [0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8];
    let above_idx = [0, 1, 2, 3, 0, 1, 2, 3, 0, 1, 2, 3, 0, 1, 2, 3, 4, 5, 4, 5, 6, 7, 6, 7, 8];
    let mut eob_mask = 0u32;
    let mut order: Vec<(usize, usize)> = Vec::new();
    if mode != 4 {
        order.push((24, 1));
        for i in 0..16 {
            order.push((i, 0));
        }
    } else {
        for i in 0..16 {
            order.push((i, 3));
        }
    }
    for i in 16..24 {
        order.push((i, 2));
    }
    for (i, typ) in order {
        let ctx0 = (left[left_idx[i]] + above[above_idx[i]]) as usize;
        let mut c = if typ == 0 { 1 } else { 0 };
        let (dc, ac) = match typ {
            1 => (y2dc, y2ac),
            2 => (uvdc, uvac),
            _ => (y1dc, y1ac),
        };
        let first = c;
        let mut ctx = ctx0;
        let mut last_c = c;
        let mut prev_zero = false;
        loop {
            if c > 15 {
                break;
            }
            let p = coeff_prob(probs, typ, BANDS[c], ctx);
            if !prev_zero && br.get(p[0]) == 0 {
                break;
            }
            if br.get(p[1]) == 0 {
                c += 1;
                ctx = 0;
                prev_zero = true;
                continue;
            }
            prev_zero = false;
            let val = if br.get(p[2]) == 0 {
                ctx = 1;
                1
            } else {
                ctx = 2;
                if br.get(p[3]) == 0 {
                    if br.get(p[4]) == 0 {
                        2
                    } else if br.get(p[5]) == 0 {
                        3
                    } else {
                        4
                    }
                } else if br.get(p[6]) == 0 {
                    if br.get(p[7]) == 0 {
                        5 + br.get(159) as i32
                    } else {
                        7 + cat(br, &[165, 145])
                    }
                } else if br.get(p[8]) == 0 {
                    if br.get(p[9]) == 0 {
                        11 + cat(br, &[173, 148, 140])
                    } else {
                        19 + cat(br, &[176, 155, 140, 135])
                    }
                } else if br.get(p[10]) == 0 {
                    35 + cat(br, &[180, 157, 141, 134, 130])
                } else {
                    67 + cat(br, &[254, 254, 243, 230, 196, 177, 153, 140, 133, 130, 129])
                }
            };
            let signed = if br.bit() == 1 { -val } else { val };
            let q = if c == 0 { dc } else { ac };
            coeffs[i * 16 + ZIGZAG4[c]] = (signed as i16).saturating_mul(q);
            last_c = c + 1;
            c += 1;
        }
        if last_c > first {
            eob_mask |= 1 << i.min(30);
        }
        let any = (0..16).any(|k| coeffs[i * 16 + k] != 0);
        if any {
            eob_mask |= 1 << 31;
        }
        let t = if any { 1 } else { 0 };
        left[left_idx[i]] = t;
        above[above_idx[i]] = t;
    }
    eob_mask
}

fn cat(br: &mut BoolDec, probs: &[u8]) -> i32 {
    let mut v = 0;
    for (i, p) in probs.iter().enumerate() {
        v += (br.get(*p) as i32) << (probs.len() - 1 - i);
    }
    v
}

fn reconstruct_mb(
    y: &mut [u8], ys: usize, yo: usize,
    u: &mut [u8], v: &mut [u8], uvs: usize, uvo: usize,
    row: usize, col: usize, mb: &Mb, coeffs: &[i16; 400],
) {
    let yptr = yo + row * 16 * ys + col * 16;
    let uptr = uvo + row * 8 * uvs + col * 8;
    fill_border(y, ys, yptr, 16, row, col);
    fill_border(u, uvs, uptr, 8, row, col);
    fill_border(v, uvs, uptr, 8, row, col);
    if mb.y_mode == 4 {
        copy_above_right(y, ys, yptr);
        let mut local = coeffs.clone();
        for i in 0..16 {
            let bx = (i & 3) * 4;
            let by = (i >> 2) * 4;
            let p = yptr + by * ys + bx;
            predict_b(y, ys, p, mb.bmodes[i], row, col, i);
            idct_add(y, ys, p, &local[i * 16..i * 16 + 16]);
        }
    } else {
        predict_16(y, ys, yptr, mb.y_mode, row, col);
        let mut y2 = [0i16; 16];
        walsh(&coeffs[24 * 16..24 * 16 + 16], &mut y2);
        for i in 0..16 {
            let bx = (i & 3) * 4;
            let by = (i >> 2) * 4;
            let p = yptr + by * ys + bx;
            let mut block = [0i16; 16];
            block.copy_from_slice(&coeffs[i * 16..i * 16 + 16]);
            block[0] = y2[i];
            idct_add(y, ys, p, &block);
        }
    }
    predict_8(u, uvs, uptr, mb.uv_mode, row, col);
    predict_8(v, uvs, uptr, mb.uv_mode, row, col);
    for i in 0..4 {
        let bx = (i & 1) * 4;
        let by = (i >> 1) * 4;
        idct_add(u, uvs, uptr + by * uvs + bx, &coeffs[(16 + i) * 16..(17 + i) * 16]);
        idct_add(v, uvs, uptr + by * uvs + bx, &coeffs[(20 + i) * 16..(21 + i) * 16]);
    }
}

fn fill_border(plane: &mut [u8], stride: usize, ptr: usize, n: usize, row: usize, col: usize) {
    if col == 0 {
        let fill = if row == 0 { 129 } else { 129 };
        for i in 0..n {
            plane[ptr + i * stride - 1] = fill;
        }
        if row > 0 && n > 0 {
            // DC special handled in predictors via above/left values already reconstructed
        }
        plane[ptr - stride - 1] = if row == 0 { 127 } else { plane[ptr - stride - 1] };
    }
    if row == 0 {
        for i in 0..n + 4 {
            if ptr >= stride {
                plane[ptr - stride + i] = 127;
            }
        }
        if ptr >= stride {
            plane[ptr - stride - 1] = 127;
        }
    }
}

fn copy_above_right(plane: &mut [u8], stride: usize, ptr: usize) {
    if ptr < stride {
        return;
    }
    let mut tmp = [0u8; 4];
    tmp.copy_from_slice(&plane[ptr - stride + 16..ptr - stride + 20]);
    for k in 1..4 {
        let dst = ptr + k * 4 * stride - stride + 16;
        if dst + 4 <= plane.len() {
            plane[dst..dst + 4].copy_from_slice(&tmp);
        }
    }
}

fn predict_16(plane: &mut [u8], stride: usize, ptr: usize, mode: u8, row: usize, col: usize) {
    predict_n(plane, stride, ptr, 16, mode, row, col);
}
fn predict_8(plane: &mut [u8], stride: usize, ptr: usize, mode: u8, row: usize, col: usize) {
    predict_n(plane, stride, ptr, 8, mode, row, col);
}

fn predict_n(plane: &mut [u8], stride: usize, ptr: usize, n: usize, mode: u8, row: usize, col: usize) {
    match mode {
        1 => {
            for y in 0..n {
                for x in 0..n {
                    plane[ptr + y * stride + x] = plane[ptr - stride + x];
                }
            }
        }
        2 => {
            for y in 0..n {
                let v = if col == 0 { 129 } else { plane[ptr + y * stride - 1] };
                for x in 0..n {
                    plane[ptr + y * stride + x] = v;
                }
            }
        }
        3 => {
            let p = plane[ptr - stride - 1];
            for y in 0..n {
                let left = if col == 0 { 129 } else { plane[ptr + y * stride - 1] };
                for x in 0..n {
                    plane[ptr + y * stride + x] = clamp255(left as i32 + plane[ptr - stride + x] as i32 - p as i32);
                }
            }
        }
        _ => {
            let mut dc = 0i32;
            if row > 0 {
                for x in 0..n {
                    dc += plane[ptr - stride + x] as i32;
                }
            }
            if col > 0 {
                for y in 0..n {
                    dc += plane[ptr + y * stride - 1] as i32;
                }
            }
            let v = if row == 0 && col == 0 {
                128
            } else if row == 0 {
                ((dc + (n as i32 / 2)) / n as i32) as u8
            } else if col == 0 {
                ((dc + (n as i32 / 2)) / n as i32) as u8
            } else {
                ((dc + n as i32) / (2 * n as i32)) as u8
            };
            for y in 0..n {
                for x in 0..n {
                    plane[ptr + y * stride + x] = v;
                }
            }
        }
    }
}

fn predict_b(plane: &mut [u8], stride: usize, ptr: usize, mode: u8, _row: usize, _col: usize, _i: usize) {
    let mut above = [0u8; 8];
    let mut left = [0u8; 4];
    for k in 0..8 {
        above[k] = plane[ptr - stride + k];
    }
    for k in 0..4 {
        left[k] = plane[ptr + k * stride - 1];
    }
    let a = |k: isize| above[k as usize];
    let l = |k: isize| left[k as usize];
    let p = plane[ptr - stride - 1];
    match mode {
        0 => {
            let mut dc = 0;
            for k in 0..4 {
                dc += a(k) as i32 + l(k) as i32;
            }
            let v = ((dc + 4) >> 3) as u8;
            fill4(plane, stride, ptr, v);
        }
        1 => {
            for y in 0..4 {
                for x in 0..4 {
                    plane[ptr + y * stride + x] = clamp255(l(y as isize) as i32 + a(x as isize) as i32 - p as i32);
                }
            }
        }
        2 => {
            let v = [
                avg3(p, a(0), a(1)),
                avg3(a(0), a(1), a(2)),
                avg3(a(1), a(2), a(3)),
                avg3(a(2), a(3), a(4)),
            ];
            for y in 0..4 {
                plane[ptr + y * stride..ptr + y * stride + 4].copy_from_slice(&v);
            }
        }
        3 => {
            for y in 0..4 {
                let v = if y == 0 { avg3(p, l(0), l(1)) } else if y == 3 { avg3(l(2), l(3), l(3)) } else { avg3(l(y as isize - 1), l(y as isize), l(y as isize + 1)) };
                for x in 0..4 {
                    plane[ptr + y * stride + x] = v;
                }
            }
        }
        4 => { // LD
            let p0 = avg3(a(0), a(1), a(2));
            let p1 = avg3(a(1), a(2), a(3));
            let p2 = avg3(a(2), a(3), a(4));
            let p3 = avg3(a(3), a(4), a(5));
            let p4 = avg3(a(4), a(5), a(6));
            let p5 = avg3(a(5), a(6), a(7));
            let p6 = avg3(a(6), a(7), a(7));
            let rows = [[p0, p1, p2, p3], [p1, p2, p3, p4], [p2, p3, p4, p5], [p3, p4, p5, p6]];
            put4(plane, stride, ptr, &rows);
        }
        5 => { // RD
            let rows = [
                [avg3(l(0), p, a(0)), avg3(p, a(0), a(1)), avg3(a(0), a(1), a(2)), avg3(a(1), a(2), a(3))],
                [avg3(l(1), l(0), p), avg3(l(0), p, a(0)), avg3(p, a(0), a(1)), avg3(a(0), a(1), a(2))],
                [avg3(l(2), l(1), l(0)), avg3(l(1), l(0), p), avg3(l(0), p, a(0)), avg3(p, a(0), a(1))],
                [avg3(l(3), l(2), l(1)), avg3(l(2), l(1), l(0)), avg3(l(1), l(0), p), avg3(l(0), p, a(0))],
            ];
            put4(plane, stride, ptr, &rows);
        }
        6 => { // VR
            let rows = [
                [avg2u(p, a(0)), avg2u(a(0), a(1)), avg2u(a(1), a(2)), avg2u(a(2), a(3))],
                [avg3(l(0), p, a(0)), avg3(p, a(0), a(1)), avg3(a(0), a(1), a(2)), avg3(a(1), a(2), a(3))],
                [avg3(l(1), l(0), p), avg2u(p, a(0)), avg2u(a(0), a(1)), avg2u(a(1), a(2))],
                [avg3(l(2), l(1), l(0)), avg3(l(0), p, a(0)), avg3(p, a(0), a(1)), avg3(a(0), a(1), a(2))],
            ];
            put4(plane, stride, ptr, &rows);
        }
        7 => { // VL
            let rows = [
                [avg2u(a(0), a(1)), avg2u(a(1), a(2)), avg2u(a(2), a(3)), avg2u(a(3), a(4))],
                [avg3(a(0), a(1), a(2)), avg3(a(1), a(2), a(3)), avg3(a(2), a(3), a(4)), avg3(a(3), a(4), a(5))],
                [avg2u(a(1), a(2)), avg2u(a(2), a(3)), avg2u(a(3), a(4)), avg3(a(4), a(5), a(6))],
                [avg3(a(1), a(2), a(3)), avg3(a(2), a(3), a(4)), avg3(a(3), a(4), a(5)), avg3(a(5), a(6), a(7))],
            ];
            put4(plane, stride, ptr, &rows);
        }
        8 => { // HD
            let rows = [
                [avg2u(l(0), p), avg3(l(0), p, a(0)), avg3(p, a(0), a(1)), avg3(a(0), a(1), a(2))],
                [avg2u(l(1), l(0)), avg3(l(1), l(0), p), avg2u(l(0), p), avg3(l(0), p, a(0))],
                [avg2u(l(2), l(1)), avg3(l(2), l(1), l(0)), avg2u(l(1), l(0)), avg3(l(1), l(0), p)],
                [avg2u(l(3), l(2)), avg3(l(3), l(2), l(1)), avg2u(l(2), l(1)), avg3(l(2), l(1), l(0))],
            ];
            put4(plane, stride, ptr, &rows);
        }
        _ => { // HU
            let rows = [
                [avg2u(l(0), l(1)), avg3(l(0), l(1), l(2)), avg2u(l(1), l(2)), avg3(l(1), l(2), l(3))],
                [avg2u(l(1), l(2)), avg3(l(1), l(2), l(3)), avg2u(l(2), l(3)), avg3(l(2), l(3), l(3))],
                [avg2u(l(2), l(3)), avg3(l(2), l(3), l(3)), l(3), l(3)],
                [l(3), l(3), l(3), l(3)],
            ];
            put4(plane, stride, ptr, &rows);
        }
    }
}

fn fill4(plane: &mut [u8], stride: usize, ptr: usize, v: u8) {
    for y in 0..4 {
        for x in 0..4 {
            plane[ptr + y * stride + x] = v;
        }
    }
}
fn put4(plane: &mut [u8], stride: usize, ptr: usize, rows: &[[u8; 4]; 4]) {
    for y in 0..4 {
        plane[ptr + y * stride..ptr + y * stride + 4].copy_from_slice(&rows[y]);
    }
}
fn avg3(a: u8, b: u8, c: u8) -> u8 {
    ((a as u16 + 2 * b as u16 + c as u16 + 2) >> 2) as u8
}
fn avg2u(a: u8, b: u8) -> u8 {
    ((a as u16 + b as u16 + 1) >> 1) as u8
}
fn clamp255(v: i32) -> u8 {
    v.clamp(0, 255) as u8
}

fn walsh(input: &[i16], output: &mut [i16; 16]) {
    let mut tmp = [0i32; 16];
    for i in 0..4 {
        let a1 = input[i] as i32 + input[12 + i] as i32;
        let b1 = input[4 + i] as i32 + input[8 + i] as i32;
        let c1 = input[4 + i] as i32 - input[8 + i] as i32;
        let d1 = input[i] as i32 - input[12 + i] as i32;
        tmp[i] = a1 + b1;
        tmp[4 + i] = c1 + d1;
        tmp[8 + i] = a1 - b1;
        tmp[12 + i] = d1 - c1;
    }
    for i in 0..4 {
        let a1 = tmp[i * 4] + tmp[i * 4 + 3];
        let b1 = tmp[i * 4 + 1] + tmp[i * 4 + 2];
        let c1 = tmp[i * 4 + 1] - tmp[i * 4 + 2];
        let d1 = tmp[i * 4] - tmp[i * 4 + 3];
        output[i * 4] = ((a1 + b1 + 3) >> 3) as i16;
        output[i * 4 + 1] = ((c1 + d1 + 3) >> 3) as i16;
        output[i * 4 + 2] = ((a1 - b1 + 3) >> 3) as i16;
        output[i * 4 + 3] = ((d1 - c1 + 3) >> 3) as i16;
    }
}

fn idct_add(plane: &mut [u8], stride: usize, ptr: usize, coeffs: &[i16]) {
    let mut tmp = [0i32; 16];
    for i in 0..4 {
        let a1 = coeffs[i] as i32 + coeffs[8 + i] as i32;
        let b1 = coeffs[i] as i32 - coeffs[8 + i] as i32;
        let temp1 = (coeffs[4 + i] as i32 * 35468) >> 16;
        let temp2 = coeffs[12 + i] as i32 + ((coeffs[12 + i] as i32 * 20091) >> 16);
        let c1 = temp1 - temp2;
        let temp1 = coeffs[4 + i] as i32 + ((coeffs[4 + i] as i32 * 20091) >> 16);
        let temp2 = (coeffs[12 + i] as i32 * 35468) >> 16;
        let d1 = temp1 + temp2;
        tmp[i] = a1 + d1;
        tmp[12 + i] = a1 - d1;
        tmp[4 + i] = b1 + c1;
        tmp[8 + i] = b1 - c1;
    }
    for i in 0..4 {
        let a1 = tmp[i * 4] + tmp[i * 4 + 2];
        let b1 = tmp[i * 4] - tmp[i * 4 + 2];
        let temp1 = (tmp[i * 4 + 1] * 35468) >> 16;
        let temp2 = tmp[i * 4 + 3] + ((tmp[i * 4 + 3] * 20091) >> 16);
        let c1 = temp1 - temp2;
        let temp1 = tmp[i * 4 + 1] + ((tmp[i * 4 + 1] * 20091) >> 16);
        let temp2 = (tmp[i * 4 + 3] * 35468) >> 16;
        let d1 = temp1 + temp2;
        plane[ptr + i * stride] = clamp255(plane[ptr + i * stride] as i32 + ((a1 + d1 + 4) >> 3));
        plane[ptr + i * stride + 3] = clamp255(plane[ptr + i * stride + 3] as i32 + ((a1 - d1 + 4) >> 3));
        plane[ptr + i * stride + 1] = clamp255(plane[ptr + i * stride + 1] as i32 + ((b1 + c1 + 4) >> 3));
        plane[ptr + i * stride + 2] = clamp255(plane[ptr + i * stride + 2] as i32 + ((b1 - c1 + 4) >> 3));
    }
}

fn loopfilter_row(
    y: &mut [u8], ys: usize, yo: usize,
    u: &mut [u8], v: &mut [u8], uvs: usize, uvo: usize,
    mbs: &[Mb], cols: usize, row: usize,
    simple: bool, level: i32, sharpness: i32,
    delta_enabled: bool, ref_delta: &[i32; 4], mode_delta: &[i32; 4],
    seg_enabled: bool, seg_abs: bool, seg_lf: &[i32; 4],
) {
    for col in 0..cols {
        let mb = mbs[row * cols + col];
        let mut fl = level;
        if seg_enabled {
            fl = if seg_abs { seg_lf[mb.segment as usize] } else { fl + seg_lf[mb.segment as usize] };
        }
        fl = fl.clamp(0, 63);
        if delta_enabled {
            fl += ref_delta[0];
            if mb.y_mode == 4 {
                fl += mode_delta[0];
            }
        }
        fl = fl.clamp(0, 63);
        if fl == 0 {
            continue;
        }
        let mut interior = fl;
        if sharpness > 0 {
            interior >>= if sharpness > 4 { 2 } else { 1 };
            if interior > 9 - sharpness {
                interior = 9 - sharpness;
            }
        }
        if interior < 1 {
            interior = 1;
        }
        let mut hev = if fl >= 15 { 1 } else { 0 };
        if fl >= 40 {
            hev += 1;
        }
        let yptr = yo + row * 16 * ys + col * 16;
        let uptr = uvo + row * 8 * uvs + col * 8;
        let sub = mb.eob != 0 || mb.y_mode == 4;
        if simple {
            let mb_limit = (fl + 2) * 2 + interior;
            let b_limit = fl * 2 + interior;
            if col > 0 {
                filter_simple(y, ys, yptr, 1, mb_limit, 16);
            }
            if sub {
                filter_simple(y, ys, yptr + 4, 1, b_limit, 16);
                filter_simple(y, ys, yptr + 8, 1, b_limit, 16);
                filter_simple(y, ys, yptr + 12, 1, b_limit, 16);
            }
            if row > 0 {
                filter_simple(y, ys, yptr, ys, mb_limit, 16);
            }
            if sub {
                filter_simple(y, ys, yptr + 4 * ys, ys, b_limit, 16);
                filter_simple(y, ys, yptr + 8 * ys, ys, b_limit, 16);
                filter_simple(y, ys, yptr + 12 * ys, ys, b_limit, 16);
            }
        } else {
            if col > 0 {
                filter_mb_edge(y, ys, yptr, 1, fl + 2, interior, hev, 16);
                filter_mb_edge(u, uvs, uptr, 1, fl + 2, interior, hev, 8);
                filter_mb_edge(v, uvs, uptr, 1, fl + 2, interior, hev, 8);
            }
            if sub {
                filter_sub_edge(y, ys, yptr + 4, 1, fl, interior, hev, 16);
                filter_sub_edge(y, ys, yptr + 8, 1, fl, interior, hev, 16);
                filter_sub_edge(y, ys, yptr + 12, 1, fl, interior, hev, 16);
                filter_sub_edge(u, uvs, uptr + 4, 1, fl, interior, hev, 8);
                filter_sub_edge(v, uvs, uptr + 4, 1, fl, interior, hev, 8);
            }
            if row > 0 {
                filter_mb_edge(y, ys, yptr, ys, fl + 2, interior, hev, 16);
                filter_mb_edge(u, uvs, uptr, uvs, fl + 2, interior, hev, 8);
                filter_mb_edge(v, uvs, uptr, uvs, fl + 2, interior, hev, 8);
            }
            if sub {
                filter_sub_edge(y, ys, yptr + 4 * ys, ys, fl, interior, hev, 16);
                filter_sub_edge(y, ys, yptr + 8 * ys, ys, fl, interior, hev, 16);
                filter_sub_edge(y, ys, yptr + 12 * ys, ys, fl, interior, hev, 16);
                filter_sub_edge(u, uvs, uptr + 4 * uvs, uvs, fl, interior, hev, 8);
                filter_sub_edge(v, uvs, uptr + 4 * uvs, uvs, fl, interior, hev, 8);
            }
        }
    }
}

fn filter_simple(plane: &mut [u8], stride: usize, ptr: usize, step: usize, limit: i32, n: usize) {
    for i in 0..n {
        let p = ptr + i * if step == 1 { stride } else { 1 };
        let p1 = plane[p - 2 * step] as i32;
        let p0 = plane[p - step] as i32;
        let q0 = plane[p] as i32;
        let q1 = plane[p + step] as i32;
        if (p0 - q0).abs() * 2 + ((p1 - q1).abs() >> 1) <= limit {
            filter_common(plane, p, step, true);
        }
    }
}

fn filter_mb_edge(plane: &mut [u8], stride: usize, ptr: usize, step: usize, edge: i32, interior: i32, hev: i32, n: usize) {
    for i in 0..n {
        let p = ptr + i * if step == 1 { stride } else { 1 };
        if normal_thresh(plane, p, step, edge, interior) {
            if high_hev(plane, p, step, hev) {
                filter_common(plane, p, step, true);
            } else {
                filter_wide(plane, p, step);
            }
        }
    }
}

fn filter_sub_edge(plane: &mut [u8], stride: usize, ptr: usize, step: usize, edge: i32, interior: i32, hev: i32, n: usize) {
    for i in 0..n {
        let p = ptr + i * if step == 1 { stride } else { 1 };
        if normal_thresh(plane, p, step, edge, interior) {
            filter_common(plane, p, step, high_hev(plane, p, step, hev));
        }
    }
}

fn normal_thresh(plane: &[u8], p: usize, step: usize, edge: i32, interior: i32) -> bool {
    let g = |k: isize| plane[(p as isize + k * step as isize) as usize] as i32;
    let p3 = g(-4); let p2 = g(-3); let p1 = g(-2); let p0 = g(-1);
    let q0 = g(0); let q1 = g(1); let q2 = g(2); let q3 = g(3);
    (p0 - q0).abs() * 2 + ((p1 - q1).abs() >> 1) <= 2 * edge + interior
        && (p3 - p2).abs() <= interior && (p2 - p1).abs() <= interior && (p1 - p0).abs() <= interior
        && (q3 - q2).abs() <= interior && (q2 - q1).abs() <= interior && (q1 - q0).abs() <= interior
}

fn high_hev(plane: &[u8], p: usize, step: usize, hev: i32) -> bool {
    let p1 = plane[p - 2 * step] as i32;
    let p0 = plane[p - step] as i32;
    let q0 = plane[p] as i32;
    let q1 = plane[p + step] as i32;
    (p1 - p0).abs() > hev || (q1 - q0).abs() > hev
}

fn sat8(x: i32) -> i32 { x.clamp(-128, 127) }

fn filter_common(plane: &mut [u8], p: usize, step: usize, outer: bool) {
    let p1 = plane[p - 2 * step] as i32;
    let mut p0 = plane[p - step] as i32;
    let mut q0 = plane[p] as i32;
    let q1 = plane[p + step] as i32;
    let mut a = 3 * (q0 - p0);
    if outer {
        a += sat8(p1 - q1);
    }
    a = sat8(a);
    let f1 = ((if a + 4 > 127 { 127 } else { a + 4 }) >> 3);
    let f2 = ((if a + 3 > 127 { 127 } else { a + 3 }) >> 3);
    p0 = (p0 + f2).clamp(0, 255);
    q0 = (q0 - f1).clamp(0, 255);
    plane[p - step] = p0 as u8;
    plane[p] = q0 as u8;
    if !outer {
        let a = (f1 + 1) >> 1;
        plane[p - 2 * step] = (p1 + a).clamp(0, 255) as u8;
        plane[p + step] = (q1 - a).clamp(0, 255) as u8;
    }
}

fn filter_wide(plane: &mut [u8], p: usize, step: usize) {
    let p2 = plane[p - 3 * step] as i32;
    let p1 = plane[p - 2 * step] as i32;
    let p0 = plane[p - step] as i32;
    let q0 = plane[p] as i32;
    let q1 = plane[p + step] as i32;
    let q2 = plane[p + 2 * step] as i32;
    let w = sat8(sat8(p1 - q1) + 3 * (q0 - p0));
    let a = (27 * w + 63) >> 7;
    plane[p - step] = (p0 + a).clamp(0, 255) as u8;
    plane[p] = (q0 - a).clamp(0, 255) as u8;
    let a = (18 * w + 63) >> 7;
    plane[p - 2 * step] = (p1 + a).clamp(0, 255) as u8;
    plane[p + step] = (q1 - a).clamp(0, 255) as u8;
    let a = (9 * w + 63) >> 7;
    plane[p - 3 * step] = (p2 + a).clamp(0, 255) as u8;
    plane[p + 2 * step] = (q2 - a).clamp(0, 255) as u8;
}
