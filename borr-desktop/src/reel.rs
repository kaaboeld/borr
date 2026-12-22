//! Reel — video pack. The default stores the MP4 without downscale or quantization.
//! A chosen video degree writes a lossy packet. Unpack follows the packet.

use std::cell::Cell;

use crate::h264::{self, Frame};
use crate::zipdeflate::deflate_level6;

#[path = "reel_quality.rs"]
mod quality;

thread_local! {
    static VIDEO_LEVEL: Cell<u8> = const { Cell::new(0) };
    static WRITER_QP_NOW: Cell<i32> = const { Cell::new(WRITER_QP) };
}

/// 0 keeps the original MP4 bytes. 1 is the mildest loss, 9 the strongest.
pub fn set_video_level(level: u8) {
    VIDEO_LEVEL.with(|slot| slot.set(level.min(9)));
}

fn video_level() -> u8 {
    VIDEO_LEVEL.with(|slot| slot.get())
}

fn writer_qp() -> i32 {
    WRITER_QP_NOW.with(|slot| slot.get())
}

fn with_writer_qp<T>(qp: i32, work: impl FnOnce() -> T) -> T {
    let previous = writer_qp();
    WRITER_QP_NOW.with(|slot| slot.set(qp.clamp(0, 51)));
    let result = work();
    WRITER_QP_NOW.with(|slot| slot.set(previous));
    result
}

const MAGIC: &[u8; 4] = b"VRL1";
const VERSION: u8 = 2;
const VERSION_PRED: u8 = 4;
const PRED_SCALE: u8 = 4;
const DEFLATE_MAGIC: &[u8; 4] = b"VDF1";
const GOP: usize = 25;
const QUANT: u8 = 20;
const PRED_GOP: usize = 30;
const PRED_QUANT: u8 = 24;
const PRED_SEARCH: i32 = 4;

pub fn is_archive(data: &[u8]) -> bool {
    is_reel(data) || is_deflate_archive(data) || quality::is_archive(data)
}

fn is_reel(data: &[u8]) -> bool {
    data.len() >= 5 && data.starts_with(MAGIC) && (data[4] == VERSION || data[4] == VERSION_PRED)
}

fn is_deflate_archive(data: &[u8]) -> bool {
    data.len() >= 8 && data.starts_with(DEFLATE_MAGIC)
}

pub fn pack(data: &[u8]) -> Option<Vec<u8>> {
    if data.len() < 12 || &data[4..8] != b"ftyp" {
        return None;
    }
    let original = pack_mp4_deflate(data)?;
    let level = video_level();
    if level == 0 {
        return Some(original);
    }
    match quality::pack(data, level) {
        Some(lossy) if lossy.len() < original.len() => Some(lossy),
        _ => Some(original),
    }
}

fn pack_reel(data: &[u8]) -> Option<Vec<u8>> {
    let video = h264::decode_mp4(data)?;
    if video.frames.is_empty() || video.width < 16 || video.height < 16 {
        return None;
    }
    let scale = choose_scale(video.width, video.height);
    let (fps_num, fps_den) = read_fps(data, video.frames.len()).unwrap_or((25, 1));
    let payload = encode_payload(&video.frames, video.width, video.height, scale, QUANT)?;
    let packed = deflate_stored(&payload);
    let mut out = Vec::with_capacity(packed.len() + 32);
    out.extend_from_slice(MAGIC);
    out.push(VERSION);
    out.extend_from_slice(&(video.width as u16).to_be_bytes());
    out.extend_from_slice(&(video.height as u16).to_be_bytes());
    out.push(scale);
    out.push(QUANT);
    out.extend_from_slice(&(fps_num as u16).to_be_bytes());
    out.extend_from_slice(&(fps_den as u16).to_be_bytes());
    out.extend_from_slice(&(video.frames.len() as u32).to_be_bytes());
    out.extend_from_slice(&(packed.len() as u32).to_be_bytes());
    out.extend_from_slice(&packed);
    if out.len() < data.len() {
        Some(out)
    } else {
        None
    }
}

fn pack_mp4_deflate(data: &[u8]) -> Option<Vec<u8>> {
    let packed = deflate_stored(data);
    let mut out = Vec::with_capacity(packed.len() + 8);
    out.extend_from_slice(DEFLATE_MAGIC);
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    out.extend_from_slice(&packed);
    Some(out)
}

fn unpack_mp4_deflate(data: &[u8]) -> Option<Vec<u8>> {
    let raw_len = u32::from_be_bytes(data.get(4..8)?.try_into().ok()?) as usize;
    let raw = inflate_stored(data.get(8..)?)?;
    (raw.len() == raw_len && raw.len() >= 12 && &raw[4..8] == b"ftyp").then_some(raw)
}

pub fn unpack(data: &[u8]) -> Option<Vec<u8>> {
    if is_deflate_archive(data) {
        return unpack_mp4_deflate(data);
    }
    if quality::is_archive(data) {
        return quality::unpack(data);
    }
    if data.len() >= 5 && data.starts_with(MAGIC) && data[4] == VERSION_PRED {
        return unpack_predicted(data);
    }
    if !is_reel(data) {
        return None;
    }
    let width = u16::from_be_bytes(data.get(5..7)?.try_into().ok()?) as usize;
    let height = u16::from_be_bytes(data.get(7..9)?.try_into().ok()?) as usize;
    let scale = *data.get(9)? as usize;
    let quant = *data.get(10)? as i32;
    let fps_num = u16::from_be_bytes(data.get(11..13)?.try_into().ok()?) as u32;
    let fps_den = u16::from_be_bytes(data.get(13..15)?.try_into().ok()?) as u32;
    let frames = u32::from_be_bytes(data.get(15..19)?.try_into().ok()?) as usize;
    let blob_len = u32::from_be_bytes(data.get(19..23)?.try_into().ok()?) as usize;
    let blob = data.get(23..23 + blob_len)?;
    if 23 + blob_len != data.len() || width == 0 || height == 0 || frames == 0 || fps_den == 0 || scale == 0 || quant <= 0 {
        return None;
    }
    let payload = inflate_stored(blob)?;
    let pics = decode_payload(&payload, width, height, frames, scale, quant)?;
    encode_mp4(&pics, width, height, fps_num.max(1), fps_den)
}

fn choose_scale(width: usize, height: usize) -> u8 {
    if width >= 320 && height >= 180 {
        2
    } else {
        1
    }
}

fn deflate_stored(data: &[u8]) -> Vec<u8> {
    let mut out = vec![0x78, 0x01];
    out.extend_from_slice(&deflate_level6(data));
    out.extend_from_slice(&adler32(data).to_be_bytes());
    out
}

fn inflate_stored(data: &[u8]) -> Option<Vec<u8>> {
    crate::geryon::inflate_zlib(data)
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

fn pack_predicted(data: &[u8]) -> Option<Vec<u8>> {
    let video = h264::decode_mp4(data)?;
    if video.frames.is_empty() || video.width < 16 || video.height < 16 {
        return None;
    }
    let scale = PRED_SCALE as usize;
    if video.width % scale != 0 || video.height % scale != 0 {
        return None;
    }
    let coded_w = video.width / scale;
    let coded_h = video.height / scale;
    let frames: Vec<Frame> = video.frames.iter().map(|frame| downscale_frame(frame, video.width, video.height, scale)).collect();
    let (fps_num, fps_den) = read_fps(data, video.frames.len()).unwrap_or((30, 1));
    let payload = encode_predicted(&frames, coded_w, coded_h, PRED_QUANT)?;
    let decoded = decode_predicted(&payload, coded_w, coded_h, frames.len(), PRED_QUANT)?;
    if decoded.len() != frames.len() {
        return None;
    }
    let audio = extract_aac(data);
    let mut out = Vec::new();
    out.extend_from_slice(MAGIC);
    out.push(VERSION_PRED);
    out.extend_from_slice(&(coded_w as u16).to_be_bytes());
    out.extend_from_slice(&(coded_h as u16).to_be_bytes());
    out.push(PRED_QUANT);
    out.push(PRED_SCALE);
    out.extend_from_slice(&(video.width as u16).to_be_bytes());
    out.extend_from_slice(&(video.height as u16).to_be_bytes());
    out.extend_from_slice(&(fps_num as u16).to_be_bytes());
    out.extend_from_slice(&(fps_den as u16).to_be_bytes());
    out.extend_from_slice(&(video.frames.len() as u32).to_be_bytes());
    out.extend_from_slice(&(payload.len() as u32).to_be_bytes());
    out.extend_from_slice(&payload);
    match audio {
        Some(audio) => {
            out.push(1);
            out.extend_from_slice(&audio.timescale.to_be_bytes());
            out.extend_from_slice(&audio.channels.to_be_bytes());
            out.extend_from_slice(&(audio.config.len() as u16).to_be_bytes());
            out.extend_from_slice(&audio.config);
            out.extend_from_slice(&(audio.samples.len() as u32).to_be_bytes());
            for sample in &audio.samples {
                out.extend_from_slice(&(sample.len() as u32).to_be_bytes());
                out.extend_from_slice(sample);
            }
        }
        None => out.push(0),
    }
    (out.len() < data.len()).then_some(out)
}

fn unpack_predicted(data: &[u8]) -> Option<Vec<u8>> {
    let width = u16::from_be_bytes(data.get(5..7)?.try_into().ok()?) as usize;
    let height = u16::from_be_bytes(data.get(7..9)?.try_into().ok()?) as usize;
    let quant = *data.get(9)?;
    let scale = *data.get(10)? as usize;
    let orig_w = u16::from_be_bytes(data.get(11..13)?.try_into().ok()?) as usize;
    let orig_h = u16::from_be_bytes(data.get(13..15)?.try_into().ok()?) as usize;
    let fps_num = u16::from_be_bytes(data.get(15..17)?.try_into().ok()?) as u32;
    let fps_den = u16::from_be_bytes(data.get(17..19)?.try_into().ok()?) as u32;
    let frames = u32::from_be_bytes(data.get(19..23)?.try_into().ok()?) as usize;
    let payload_len = u32::from_be_bytes(data.get(23..27)?.try_into().ok()?) as usize;
    let payload = data.get(27..27 + payload_len)?;
    if width == 0 || height == 0 || frames == 0 || fps_den == 0 || quant == 0 || scale == 0 {
        return None;
    }
    if orig_w != width * scale || orig_h != height * scale {
        return None;
    }
    let pics = decode_predicted(payload, width, height, frames, quant)?;
    let pics: Vec<Frame> = pics.iter().map(|frame| upscale_frame(frame, width, height, scale)).collect();
    let mut at = 27 + payload_len;
    let audio_flag = *data.get(at)?;
    at += 1;
    let audio = if audio_flag == 1 {
        let timescale = u32::from_be_bytes(data.get(at..at + 4)?.try_into().ok()?);
        at += 4;
        let channels = u16::from_be_bytes(data.get(at..at + 2)?.try_into().ok()?);
        at += 2;
        let config_len = u16::from_be_bytes(data.get(at..at + 2)?.try_into().ok()?) as usize;
        at += 2;
        let config = data.get(at..at + config_len)?.to_vec();
        at += config_len;
        let count = u32::from_be_bytes(data.get(at..at + 4)?.try_into().ok()?) as usize;
        at += 4;
        let mut samples = Vec::with_capacity(count);
        for _ in 0..count {
            let size = u32::from_be_bytes(data.get(at..at + 4)?.try_into().ok()?) as usize;
            at += 4;
            samples.push(data.get(at..at + size)?.to_vec());
            at += size;
        }
        Some(AacTrack {
            timescale,
            channels,
            config,
            samples,
        })
    } else if audio_flag == 0 {
        None
    } else {
        return None;
    };
    if at != data.len() {
        return None;
    }
    encode_mp4_av(&pics, orig_w, orig_h, fps_num.max(1), fps_den, audio.as_ref())
}

struct AacTrack {
    timescale: u32,
    channels: u16,
    config: Vec<u8>,
    samples: Vec<Vec<u8>>,
}

struct Model {
    freq: Vec<u32>,
    total: u32,
}

impl Model {
    fn new(symbols: usize) -> Self {
        Self {
            freq: vec![1; symbols],
            total: symbols as u32,
        }
    }

    fn observe(&mut self, symbol: usize) {
        self.freq[symbol] += 8;
        self.total += 8;
        if self.total > 1 << 15 {
            self.total = 0;
            for freq in &mut self.freq {
                *freq = (*freq >> 1).max(1);
                self.total += *freq;
            }
        }
    }

    fn span(&self, symbol: usize) -> (u32, u32) {
        let mut cum = 0u32;
        for freq in self.freq.iter().take(symbol) {
            cum += *freq;
        }
        (cum, self.freq[symbol])
    }

    fn symbol_at(&self, target: u32) -> Option<(usize, u32, u32)> {
        let mut cum = 0u32;
        for (symbol, freq) in self.freq.iter().enumerate() {
            if target < cum + *freq {
                return Some((symbol, cum, *freq));
            }
            cum += *freq;
        }
        None
    }
}

struct RangeEnc {
    low: u64,
    high: u64,
    pending: u32,
    bit: u8,
    bits: u8,
    out: Vec<u8>,
}

impl RangeEnc {
    fn new() -> Self {
        Self {
            low: 0,
            high: 0xffff_ffff,
            pending: 0,
            bit: 0,
            bits: 0,
            out: Vec::new(),
        }
    }

    fn put(&mut self, bit: u8) {
        self.bit = (self.bit << 1) | bit;
        self.bits += 1;
        if self.bits == 8 {
            self.out.push(self.bit);
            self.bit = 0;
            self.bits = 0;
        }
    }

    fn emit(&mut self, bit: u8) {
        self.put(bit);
        let fill = if bit == 0 { 1 } else { 0 };
        for _ in 0..self.pending {
            self.put(fill);
        }
        self.pending = 0;
    }

    fn encode(&mut self, cum: u32, freq: u32, total: u32) {
        let span = self.high - self.low + 1;
        self.high = self.low + span * u64::from(cum + freq) / u64::from(total) - 1;
        self.low += span * u64::from(cum) / u64::from(total);
        loop {
            if self.high < 0x8000_0000 {
                self.emit(0);
            } else if self.low >= 0x8000_0000 {
                self.emit(1);
                self.low -= 0x8000_0000;
                self.high -= 0x8000_0000;
            } else if self.low >= 0x4000_0000 && self.high < 0xc000_0000 {
                self.pending += 1;
                self.low -= 0x4000_0000;
                self.high -= 0x4000_0000;
            } else {
                break;
            }
            self.low <<= 1;
            self.high = (self.high << 1) | 1;
        }
    }

    fn symbol(&mut self, model: &mut Model, symbol: usize) {
        let (cum, freq) = model.span(symbol);
        self.encode(cum, freq, model.total);
        model.observe(symbol);
    }

    fn finish(mut self) -> Vec<u8> {
        self.pending += 1;
        if self.low < 0x4000_0000 {
            self.emit(0);
        } else {
            self.emit(1);
        }
        if self.bits > 0 {
            self.out.push(self.bit << (8 - self.bits));
        }
        self.out
    }
}

struct RangeDec<'a> {
    data: &'a [u8],
    bit_at: usize,
    low: u64,
    high: u64,
    code: u64,
}

impl<'a> RangeDec<'a> {
    fn new(data: &'a [u8]) -> Option<Self> {
        let mut dec = Self {
            data,
            bit_at: 0,
            low: 0,
            high: 0xffff_ffff,
            code: 0,
        };
        for _ in 0..32 {
            dec.code = (dec.code << 1) | u64::from(dec.take_bit());
        }
        Some(dec)
    }

    fn take_bit(&mut self) -> u8 {
        let byte = self.bit_at / 8;
        let bit = if byte < self.data.len() {
            (self.data[byte] >> (7 - (self.bit_at % 8))) & 1
        } else {
            0
        };
        self.bit_at += 1;
        bit
    }

    fn symbol(&mut self, model: &mut Model) -> Option<usize> {
        let span = self.high - self.low + 1;
        let total = u64::from(model.total);
        let target = (((self.code - self.low + 1) * total - 1) / span) as u32;
        let (symbol, cum, freq) = model.symbol_at(target.min(model.total - 1))?;
        self.high = self.low + span * u64::from(cum + freq) / total - 1;
        self.low += span * u64::from(cum) / total;
        loop {
            if self.high < 0x8000_0000 {
            } else if self.low >= 0x8000_0000 {
                self.low -= 0x8000_0000;
                self.high -= 0x8000_0000;
                self.code -= 0x8000_0000;
            } else if self.low >= 0x4000_0000 && self.high < 0xc000_0000 {
                self.low -= 0x4000_0000;
                self.high -= 0x4000_0000;
                self.code -= 0x4000_0000;
            } else {
                break;
            }
            self.low <<= 1;
            self.high = (self.high << 1) | 1;
            self.code = (self.code << 1) | u64::from(self.take_bit());
        }
        model.observe(symbol);
        Some(symbol)
    }
}

fn encode_predicted(frames: &[Frame], width: usize, height: usize, quant: u8) -> Option<Vec<u8>> {
    let mut enc = RangeEnc::new();
    let mut residual = Model::new(256);
    let mut motion = Model::new((PRED_SEARCH * 2 + 1) as usize);
    let mut skip = Model::new(2);
    let mut run = Model::new(257);
    let mut prev_y = vec![128u8; width * height];
    let mut prev_u = vec![128u8; (width / 2) * (height / 2)];
    let mut prev_v = vec![128u8; (width / 2) * (height / 2)];
    for (index, frame) in frames.iter().enumerate() {
        if frame.y.len() != width * height
            || frame.u.len() != (width / 2) * (height / 2)
            || frame.v.len() != (width / 2) * (height / 2)
        {
            return None;
        }
        let key = index % PRED_GOP == 0;
        let mut recon_y = prev_y.clone();
        let mut recon_u = prev_u.clone();
        let mut recon_v = prev_v.clone();
        encode_plane_pred(
            &mut enc,
            &mut residual,
            &mut motion,
            &mut skip,
            &mut run,
            &frame.y,
            &mut recon_y,
            width,
            height,
            16,
            key,
            &prev_y,
            quant,
        );
        encode_plane_pred(
            &mut enc,
            &mut residual,
            &mut motion,
            &mut skip,
            &mut run,
            &frame.u,
            &mut recon_u,
            width / 2,
            height / 2,
            8,
            key,
            &prev_u,
            quant,
        );
        encode_plane_pred(
            &mut enc,
            &mut residual,
            &mut motion,
            &mut skip,
            &mut run,
            &frame.v,
            &mut recon_v,
            width / 2,
            height / 2,
            8,
            key,
            &prev_v,
            quant,
        );
        prev_y = recon_y;
        prev_u = recon_u;
        prev_v = recon_v;
    }
    Some(enc.finish())
}

fn decode_predicted(data: &[u8], width: usize, height: usize, frames: usize, quant: u8) -> Option<Vec<Frame>> {
    let mut dec = RangeDec::new(data)?;
    let mut residual = Model::new(256);
    let mut motion = Model::new((PRED_SEARCH * 2 + 1) as usize);
    let mut skip = Model::new(2);
    let mut run = Model::new(257);
    let mut prev_y = vec![128u8; width * height];
    let mut prev_u = vec![128u8; (width / 2) * (height / 2)];
    let mut prev_v = vec![128u8; (width / 2) * (height / 2)];
    let mut out = Vec::with_capacity(frames);
    for index in 0..frames {
        let key = index % PRED_GOP == 0;
        let mut recon_y = prev_y.clone();
        let mut recon_u = prev_u.clone();
        let mut recon_v = prev_v.clone();
        decode_plane_pred(&mut dec, &mut residual, &mut motion, &mut skip, &mut run, &mut recon_y, width, height, 16, key, &prev_y, quant)?;
        decode_plane_pred(&mut dec, &mut residual, &mut motion, &mut skip, &mut run, &mut recon_u, width / 2, height / 2, 8, key, &prev_u, quant)?;
        decode_plane_pred(&mut dec, &mut residual, &mut motion, &mut skip, &mut run, &mut recon_v, width / 2, height / 2, 8, key, &prev_v, quant)?;
        out.push(Frame {
            y: recon_y.clone(),
            u: recon_u.clone(),
            v: recon_v.clone(),
        });
        prev_y = recon_y;
        prev_u = recon_u;
        prev_v = recon_v;
    }
    Some(out)
}

fn encode_plane_pred(
    enc: &mut RangeEnc,
    residual: &mut Model,
    motion: &mut Model,
    skip: &mut Model,
    run: &mut Model,
    src: &[u8],
    recon: &mut [u8],
    width: usize,
    height: usize,
    block: usize,
    key: bool,
    refer: &[u8],
    quant: u8,
) {
    for by in (0..height).step_by(block) {
        for bx in (0..width).step_by(block) {
            let bw = block.min(width - bx);
            let bh = block.min(height - by);
            if block_skippable(src, recon, refer, width, height, bx, by, bw, bh, key, quant) {
                enc.symbol(skip, 1);
                write_skip_block(recon, refer, width, height, bx, by, bw, bh, key);
                continue;
            }
            enc.symbol(skip, 0);
            let (dx, dy) = if key {
                (0, 0)
            } else {
                best_motion(src, refer, width, height, bx, by, block)
            };
            if !key {
                enc.symbol(motion, (dx + PRED_SEARCH) as usize);
                enc.symbol(motion, (dy + PRED_SEARCH) as usize);
            }
            let mut coded = Vec::with_capacity(bw * bh);
            for y in 0..bh {
                for x in 0..bw {
                    let px = bx + x;
                    let py = by + y;
                    let pred = predict_sample(recon, refer, width, height, px, py, dx, dy, key);
                    let delta = src[py * width + px] as i32 - pred;
                    let q = div_round(delta, quant as i32).clamp(-128, 127);
                    coded.push(q);
                    recon[py * width + px] = clip(pred + q * quant as i32);
                }
            }
            write_runs(enc, run, residual, &coded);
        }
    }
}

fn decode_plane_pred(
    dec: &mut RangeDec<'_>,
    residual: &mut Model,
    motion: &mut Model,
    skip: &mut Model,
    run: &mut Model,
    recon: &mut [u8],
    width: usize,
    height: usize,
    block: usize,
    key: bool,
    refer: &[u8],
    quant: u8,
) -> Option<()> {
    for by in (0..height).step_by(block) {
        for bx in (0..width).step_by(block) {
            let bw = block.min(width - bx);
            let bh = block.min(height - by);
            if dec.symbol(skip)? == 1 {
                write_skip_block(recon, refer, width, height, bx, by, bw, bh, key);
                continue;
            }
            let (dx, dy) = if key {
                (0, 0)
            } else {
                let dx = dec.symbol(motion)? as i32 - PRED_SEARCH;
                let dy = dec.symbol(motion)? as i32 - PRED_SEARCH;
                (dx, dy)
            };
            let coded = read_runs(dec, run, residual, bw * bh)?;
            let mut at = 0usize;
            for y in 0..bh {
                for x in 0..bw {
                    let px = bx + x;
                    let py = by + y;
                    let pred = predict_sample(recon, refer, width, height, px, py, dx, dy, key);
                    let q = coded[at];
                    at += 1;
                    recon[py * width + px] = clip(pred + q * quant as i32);
                }
            }
        }
    }
    Some(())
}

fn downscale_frame(frame: &Frame, width: usize, height: usize, scale: usize) -> Frame {
    Frame {
        y: downscale_plane(&frame.y, width, height, scale),
        u: downscale_plane(&frame.u, width / 2, height / 2, scale),
        v: downscale_plane(&frame.v, width / 2, height / 2, scale),
    }
}

fn downscale_plane(src: &[u8], width: usize, height: usize, scale: usize) -> Vec<u8> {
    let out_w = width / scale;
    let out_h = height / scale;
    let mut out = vec![0u8; out_w * out_h];
    for y in 0..out_h {
        for x in 0..out_w {
            let mut sum = 0u32;
            for dy in 0..scale {
                for dx in 0..scale {
                    sum += src[(y * scale + dy) * width + x * scale + dx] as u32;
                }
            }
            out[y * out_w + x] = (sum / (scale * scale) as u32) as u8;
        }
    }
    out
}

fn upscale_frame(frame: &Frame, width: usize, height: usize, scale: usize) -> Frame {
    Frame {
        y: upscale_plane(&frame.y, width, height, scale),
        u: upscale_plane(&frame.u, width / 2, height / 2, scale),
        v: upscale_plane(&frame.v, width / 2, height / 2, scale),
    }
}

fn upscale_plane(src: &[u8], width: usize, height: usize, scale: usize) -> Vec<u8> {
    let out_w = width * scale;
    let out_h = height * scale;
    let mut out = vec![0u8; out_w * out_h];
    for y in 0..out_h {
        for x in 0..out_w {
            out[y * out_w + x] = src[(y / scale) * width + x / scale];
        }
    }
    out
}

fn write_runs(enc: &mut RangeEnc, run: &mut Model, residual: &mut Model, coded: &[i32]) {
    let mut at = 0usize;
    loop {
        let mut zeros = 0usize;
        while at < coded.len() && coded[at] == 0 {
            zeros += 1;
            at += 1;
        }
        enc.symbol(run, zeros);
        if at == coded.len() {
            break;
        }
        enc.symbol(residual, (coded[at] + 128) as usize);
        at += 1;
    }
}

fn read_runs(dec: &mut RangeDec<'_>, run: &mut Model, residual: &mut Model, count: usize) -> Option<Vec<i32>> {
    let mut coded = Vec::with_capacity(count);
    loop {
        let zeros = dec.symbol(run)?;
        if zeros > count - coded.len() {
            return None;
        }
        coded.resize(coded.len() + zeros, 0);
        if coded.len() == count {
            break;
        }
        let q = dec.symbol(residual)? as i32 - 128;
        if q == 0 {
            return None;
        }
        coded.push(q);
    }
    Some(coded)
}

fn block_skippable(
    src: &[u8],
    recon: &[u8],
    refer: &[u8],
    width: usize,
    height: usize,
    bx: usize,
    by: usize,
    bw: usize,
    bh: usize,
    key: bool,
    quant: u8,
) -> bool {
    let mut local = vec![0u8; bw * bh];
    for y in 0..bh {
        for x in 0..bw {
            let px = bx + x;
            let py = by + y;
            let pred = if key {
                let left = if x > 0 {
                    local[y * bw + x - 1] as i32
                } else if px > 0 {
                    recon[py * width + px - 1] as i32
                } else {
                    128
                };
                let up = if y > 0 {
                    local[(y - 1) * bw + x] as i32
                } else if py > 0 {
                    recon[(py - 1) * width + px] as i32
                } else {
                    left
                };
                (left + up) / 2
            } else {
                predict_sample(recon, refer, width, height, px, py, 0, 0, false)
            };
            let delta = src[py * width + px] as i32 - pred;
            let q = div_round(delta, quant as i32).clamp(-128, 127);
            if q != 0 {
                return false;
            }
            local[y * bw + x] = clip(pred);
        }
    }
    true
}

fn write_skip_block(
    recon: &mut [u8],
    refer: &[u8],
    width: usize,
    height: usize,
    bx: usize,
    by: usize,
    bw: usize,
    bh: usize,
    key: bool,
) {
    for y in 0..bh {
        for x in 0..bw {
            let px = bx + x;
            let py = by + y;
            let pred = predict_sample(recon, refer, width, height, px, py, 0, 0, key);
            recon[py * width + px] = clip(pred);
        }
    }
}

fn predict_sample(
    recon: &[u8],
    refer: &[u8],
    width: usize,
    height: usize,
    x: usize,
    y: usize,
    dx: i32,
    dy: i32,
    key: bool,
) -> i32 {
    if key {
        let left = if x > 0 { recon[y * width + x - 1] as i32 } else { 128 };
        let up = if y > 0 { recon[(y - 1) * width + x] as i32 } else { left };
        return (left + up) / 2;
    }
    let sx = (x as i32 + dx).clamp(0, width as i32 - 1) as usize;
    let sy = (y as i32 + dy).clamp(0, height as i32 - 1) as usize;
    refer[sy * width + sx] as i32
}

fn best_motion(src: &[u8], refer: &[u8], width: usize, height: usize, bx: usize, by: usize, block: usize) -> (i32, i32) {
    let bw = block.min(width - bx);
    let bh = block.min(height - by);
    let mut best = (0i32, 0i32);
    let mut best_sad = u32::MAX;
    for dy in -PRED_SEARCH..=PRED_SEARCH {
        for dx in -PRED_SEARCH..=PRED_SEARCH {
            let mut sad = 0u32;
            for y in 0..bh {
                for x in 0..bw {
                    let sx = (bx as i32 + x as i32 + dx).clamp(0, width as i32 - 1) as usize;
                    let sy = (by as i32 + y as i32 + dy).clamp(0, height as i32 - 1) as usize;
                    sad += src[(by + y) * width + bx + x].abs_diff(refer[sy * width + sx]) as u32;
                }
            }
            if sad < best_sad {
                best_sad = sad;
                best = (dx, dy);
            }
        }
    }
    best
}

fn extract_aac(data: &[u8]) -> Option<AacTrack> {
    let moov = find_box_body_local(data, b"moov")?;
    let mut found = None;
    walk(moov, 0, moov.len(), &mut |kind, body| {
        if kind == b"trak" && found.is_none() {
            if let Some(track) = parse_aac_trak(data, body) {
                found = Some(track);
            }
        }
        Some(())
    })?;
    found
}

fn find_box_body_local<'a>(data: &'a [u8], kind: &[u8; 4]) -> Option<&'a [u8]> {
    let at = find_box(data, kind)?;
    let size = u32::from_be_bytes(data.get(at..at + 4)?.try_into().ok()?) as usize;
    data.get(at + 8..at + size)
}

fn parse_aac_trak(file: &[u8], trak: &[u8]) -> Option<AacTrack> {
    let hdlr = find_box_body_local(trak, b"hdlr")?;
    if hdlr.get(8..12)? != b"soun" {
        return None;
    }
    let mdhd = find_box_body_local(trak, b"mdhd")?;
    let timescale = u32::from_be_bytes(mdhd.get(12..16)?.try_into().ok()?);
    let stsd = find_box_body_local(trak, b"stsd")?;
    let mp4a = find_box_body_local(stsd.get(8..)?, b"mp4a")?;
    let channels = u16::from_be_bytes(mp4a.get(16..18)?.try_into().ok()?);
    let esds = find_box_body_local(mp4a.get(28..)?, b"esds")?.to_vec();
    let stsz = find_box_body_local(trak, b"stsz")?;
    let stco = find_box_body_local(trak, b"stco")?;
    let stsc = find_box_body_local(trak, b"stsc")?;
    let count = u32::from_be_bytes(stsz.get(8..12)?.try_into().ok()?) as usize;
    let default = u32::from_be_bytes(stsz.get(4..8)?.try_into().ok()?);
    let mut sizes = Vec::with_capacity(count);
    if default != 0 {
        sizes.resize(count, default as usize);
    } else {
        for i in 0..count {
            let at = 12 + i * 4;
            sizes.push(u32::from_be_bytes(stsz.get(at..at + 4)?.try_into().ok()?) as usize);
        }
    }
    let nco = u32::from_be_bytes(stco.get(4..8)?.try_into().ok()?) as usize;
    let mut chunks = Vec::new();
    for i in 0..nco {
        let at = 8 + i * 4;
        chunks.push(u32::from_be_bytes(stco.get(at..at + 4)?.try_into().ok()?) as usize);
    }
    let nstsc = u32::from_be_bytes(stsc.get(4..8)?.try_into().ok()?) as usize;
    let mut rows = Vec::new();
    for i in 0..nstsc {
        let at = 8 + i * 12;
        rows.push((
            u32::from_be_bytes(stsc.get(at..at + 4)?.try_into().ok()?) as usize,
            u32::from_be_bytes(stsc.get(at + 4..at + 8)?.try_into().ok()?) as usize,
        ));
    }
    let mut samples = Vec::new();
    let mut sample_i = 0usize;
    for (chunk_i, &chunk_off) in chunks.iter().enumerate() {
        let chunk_no = chunk_i + 1;
        let mut per = rows.first().map(|row| row.1).unwrap_or(1);
        for &(first, count) in &rows {
            if chunk_no >= first {
                per = count;
            }
        }
        let mut off = chunk_off;
        for _ in 0..per {
            let size = *sizes.get(sample_i)?;
            samples.push(file.get(off..off + size)?.to_vec());
            off += size;
            sample_i += 1;
        }
    }
    if sample_i != sizes.len() || samples.is_empty() {
        return None;
    }
    Some(AacTrack {
        timescale: timescale.max(1),
        channels: channels.max(1),
        config: esds,
        samples,
    })
}

struct Plane {
    px: Vec<u8>,
    w: usize,
    h: usize,
    cw: usize,
    ch: usize,
}

fn encode_payload(frames: &[Frame], width: usize, height: usize, scale: u8, quant: u8) -> Option<Vec<u8>> {
    let mut prev: Option<Vec<Plane>> = None;
    let mut out = Vec::new();
    for (index, frame) in frames.iter().enumerate() {
        if frame.y.len() != width * height {
            return None;
        }
        let planes = split_scaled(frame, width, height, scale as usize);
        let key = index % GOP == 0 || prev.is_none();
        out.push(key as u8);
        let mut recon = Vec::new();
        for (pi, plane) in planes.iter().enumerate() {
            let refer = if key { None } else { Some(&prev.as_ref()?[pi]) };
            recon.push(encode_plane(plane, refer, quant as i32, &mut out));
        }
        prev = Some(recon);
    }
    Some(out)
}

fn decode_payload(data: &[u8], width: usize, height: usize, frames: usize, scale: usize, quant: i32) -> Option<Vec<Frame>> {
    let mut at = 0usize;
    let mut prev: Option<Vec<Plane>> = None;
    let mut out = Vec::with_capacity(frames);
    for index in 0..frames {
        let key = *data.get(at)? != 0;
        at += 1;
        let dims = coded_dims(width, height, scale);
        let mut recon = Vec::new();
        for (w, h) in dims {
            let refer = if key || index == 0 { None } else { Some(&prev.as_ref()?[recon.len()]) };
            recon.push(decode_plane(data, &mut at, w, h, refer, quant)?);
        }
        let frame = join_upscale(&recon, width, height);
        prev = Some(recon);
        out.push(frame);
    }
    if at != data.len() {
        return None;
    }
    Some(out)
}

fn coded_dims(width: usize, height: usize, scale: usize) -> [(usize, usize); 3] {
    let cw = width.div_ceil(scale).max(1);
    let ch = height.div_ceil(scale).max(1);
    let uw = (width / 2).div_ceil(scale).max(1);
    let uh = (height / 2).div_ceil(scale).max(1);
    [(cw, ch), (uw, uh), (uw, uh)]
}

fn split_scaled(frame: &Frame, width: usize, height: usize, scale: usize) -> Vec<Plane> {
    let dims = coded_dims(width, height, scale);
    let src = [
        (&frame.y, width, height),
        (&frame.u, width / 2, height / 2),
        (&frame.v, width / 2, height / 2),
    ];
    let mut out = Vec::new();
    for (i, (plane, w, h)) in src.into_iter().enumerate() {
        let (cw, ch) = dims[i];
        out.push(down_pad(plane, w, h, cw, ch));
    }
    out
}

fn down_pad(src: &[u8], w: usize, h: usize, cw: usize, ch: usize) -> Plane {
    let pw = (cw + 3) & !3;
    let ph = (ch + 3) & !3;
    let mut px = vec![128u8; pw * ph];
    for y in 0..ch {
        let y0 = y * h / ch;
        let y1 = ((y + 1) * h / ch).max(y0 + 1).min(h);
        for x in 0..cw {
            let x0 = x * w / cw;
            let x1 = ((x + 1) * w / cw).max(x0 + 1).min(w);
            let mut sum = 0u32;
            let mut n = 0u32;
            for yy in y0..y1 {
                for xx in x0..x1 {
                    sum += src[yy * w + xx] as u32;
                    n += 1;
                }
            }
            px[y * pw + x] = (sum / n.max(1)) as u8;
        }
        for x in cw..pw {
            px[y * pw + x] = px[y * pw + cw - 1];
        }
    }
    for y in ch..ph {
        let src_row = (ch - 1) * pw;
        for x in 0..pw {
            px[y * pw + x] = px[src_row + x];
        }
    }
    Plane { px, w: pw, h: ph, cw, ch }
}

fn encode_plane(plane: &Plane, refer: Option<&Plane>, quant: i32, out: &mut Vec<u8>) -> Plane {
    let mut recon = Plane {
        px: vec![128u8; plane.px.len()],
        w: plane.w,
        h: plane.h,
        cw: plane.cw,
        ch: plane.ch,
    };
    for by in (0..plane.h).step_by(4) {
        for bx in (0..plane.w).step_by(4) {
            let mut sum = 0i32;
            for y in 0..4 {
                for x in 0..4 {
                    let i = (by + y) * plane.w + bx + x;
                    let pred = refer.map(|r| r.px[i] as i32).unwrap_or(128);
                    sum += plane.px[i] as i32 - pred;
                }
            }
            let dc = div_round(sum, 16);
            let qd = div_round(dc, quant).clamp(-128, 127) as i8;
            out.push(qd as u8);
            let add = qd as i32 * quant;
            for y in 0..4 {
                for x in 0..4 {
                    let i = (by + y) * plane.w + bx + x;
                    let pred = refer.map(|r| r.px[i] as i32).unwrap_or(128);
                    recon.px[i] = clip(pred + add);
                }
            }
        }
    }
    recon
}

fn decode_plane(data: &[u8], at: &mut usize, cw: usize, ch: usize, refer: Option<&Plane>, quant: i32) -> Option<Plane> {
    let pw = (cw + 3) & !3;
    let ph = (ch + 3) & !3;
    let mut recon = Plane {
        px: vec![128u8; pw * ph],
        w: pw,
        h: ph,
        cw,
        ch,
    };
    for by in (0..ph).step_by(4) {
        for bx in (0..pw).step_by(4) {
            let qd = *data.get(*at)? as i8;
            *at += 1;
            let add = qd as i32 * quant;
            for y in 0..4 {
                for x in 0..4 {
                    let i = (by + y) * pw + bx + x;
                    let pred = refer.map(|r| r.px[i] as i32).unwrap_or(128);
                    recon.px[i] = clip(pred + add);
                }
            }
        }
    }
    Some(recon)
}

fn join_upscale(planes: &[Plane], width: usize, height: usize) -> Frame {
    Frame {
        y: upscale(&planes[0], width, height),
        u: upscale(&planes[1], width / 2, height / 2),
        v: upscale(&planes[2], width / 2, height / 2),
    }
}

fn upscale(plane: &Plane, width: usize, height: usize) -> Vec<u8> {
    let mut out = vec![0u8; width * height];
    if plane.cw == 0 || plane.ch == 0 {
        return out;
    }
    for y in 0..height {
        let fy = if height == 1 { 0.0 } else { y as f32 * (plane.ch - 1) as f32 / (height - 1) as f32 };
        let y0 = fy.floor() as usize;
        let y1 = (y0 + 1).min(plane.ch - 1);
        let wy = fy - y0 as f32;
        for x in 0..width {
            let fx = if width == 1 { 0.0 } else { x as f32 * (plane.cw - 1) as f32 / (width - 1) as f32 };
            let x0 = fx.floor() as usize;
            let x1 = (x0 + 1).min(plane.cw - 1);
            let wx = fx - x0 as f32;
            let p00 = plane.px[y0 * plane.w + x0] as f32;
            let p10 = plane.px[y0 * plane.w + x1] as f32;
            let p01 = plane.px[y1 * plane.w + x0] as f32;
            let p11 = plane.px[y1 * plane.w + x1] as f32;
            let top = p00 + (p10 - p00) * wx;
            let bot = p01 + (p11 - p01) * wx;
            out[y * width + x] = (top + (bot - top) * wy).round().clamp(0.0, 255.0) as u8;
        }
    }
    out
}

fn div_round(v: i32, d: i32) -> i32 {
    if v >= 0 {
        (v + d / 2) / d
    } else {
        -((-v + d / 2) / d)
    }
}

fn clip(v: i32) -> u8 {
    v.clamp(0, 255) as u8
}

fn read_fps(data: &[u8], frames: usize) -> Option<(u32, u32)> {
    let moov = find_box_body_local(data, b"moov")?;
    let mut found = None;
    walk(moov, 0, moov.len(), &mut |kind, body| {
        if kind == b"trak" && found.is_none() {
            let hdlr = find_box_body_local(body, b"hdlr");
            let mdhd = find_box_body_local(body, b"mdhd");
            if let (Some(hdlr), Some(mdhd)) = (hdlr, mdhd) {
                if hdlr.get(8..12) == Some(b"vide") && mdhd.len() >= 24 {
                    let version = mdhd[0];
                    let (scale, duration) = if version == 1 && mdhd.len() >= 32 {
                        (
                            u32::from_be_bytes(mdhd[20..24].try_into().unwrap()),
                            u64::from_be_bytes(mdhd[24..32].try_into().unwrap()),
                        )
                    } else {
                        (
                            u32::from_be_bytes(mdhd[12..16].try_into().unwrap()),
                            u32::from_be_bytes(mdhd[16..20].try_into().unwrap()) as u64,
                        )
                    };
                    if scale > 0 && duration > 0 {
                        found = Some((scale, duration));
                    }
                }
            }
        }
        Some(())
    })?;
    let (scale, duration) = found?;
    let frames = frames.max(1) as u64;
    let fps_den = ((duration + frames / 2) / frames) as u32;
    if fps_den == 0 || scale > u16::MAX as u32 || fps_den > u16::MAX as u32 {
        None
    } else {
        Some((scale, fps_den.max(1)))
    }
}

fn walk(data: &[u8], mut at: usize, end: usize, f: &mut dyn FnMut(&[u8], &[u8]) -> Option<()>) -> Option<()> {
    while at + 8 <= end {
        let mut size = u32::from_be_bytes(data[at..at + 4].try_into().ok()?) as usize;
        let kind = &data[at + 4..at + 8];
        let mut header = 8usize;
        if size == 1 {
            size = u64::from_be_bytes(data.get(at + 8..at + 16)?.try_into().ok()?) as usize;
            header = 16;
        }
        if size < header || at + size > end {
            return None;
        }
        let body = &data[at + header..at + size];
        f(kind, body)?;
        if matches!(kind, b"moov" | b"trak" | b"mdia" | b"minf" | b"stbl") {
            walk(data, at + header, at + size, f)?;
        }
        at += size;
    }
    Some(())
}


// --- baseline H.264 writer used only to turn reconstructed frames into MP4 ---

fn encode_mp4(frames: &[Frame], width: usize, height: usize, fps_num: u32, fps_den: u32) -> Option<Vec<u8>> {
    let mb_w = (width + 15) / 16;
    let mb_h = (height + 15) / 16;
    let coded_h = mb_h * 16;
    let sps = write_sps(mb_w, mb_h, coded_h - height);
    let pps = write_pps();
    let mut samples = Vec::new();
    let mut prev: Option<Pad> = None;
    let mut frame_num = 0u32;
    for (i, frame) in frames.iter().enumerate() {
        let pad = pad_frame(frame, width, height, mb_w * 16, coded_h);
        let key = i % GOP == 0 || prev.is_none();
        let (nal, recon) = if key {
            frame_num = 0;
            encode_idr_cavlc(&pad, mb_w, mb_h)
        } else {
            frame_num = frame_num.wrapping_add(1);
            encode_p(&pad, prev.as_ref().unwrap(), mb_w, mb_h, frame_num)
        };
        let mut sample = Vec::new();
        if i == 0 {
            push_nal(&mut sample, &sps);
            push_nal(&mut sample, &pps);
        }
        push_nal(&mut sample, &nal);
        samples.push(sample);
        prev = Some(recon);
    }
    Some(mux_mp4(&samples, &sps, &pps, width, height, fps_num, fps_den))
}

struct Pad {
    y: Vec<u8>,
    u: Vec<u8>,
    v: Vec<u8>,
    stride: usize,
    height: usize,
}

fn pad_frame(frame: &Frame, width: usize, height: usize, stride: usize, coded_h: usize) -> Pad {
    let mut y = vec![0u8; stride * coded_h];
    for row in 0..coded_h {
        let src_row = row.min(height - 1);
        for x in 0..stride {
            let sx = x.min(width - 1);
            y[row * stride + x] = frame.y[src_row * width + sx];
        }
    }
    let cw = stride / 2;
    let ch = coded_h / 2;
    let mut u = vec![128u8; cw * ch];
    let mut v = vec![128u8; cw * ch];
    let src_cw = width / 2;
    let src_ch = height / 2;
    for row in 0..ch {
        let src_row = row.min(src_ch - 1);
        for x in 0..cw {
            let sx = x.min(src_cw - 1);
            u[row * cw + x] = frame.u[src_row * src_cw + sx];
            v[row * cw + x] = frame.v[src_row * src_cw + sx];
        }
    }
    Pad { y, u, v, stride, height: coded_h }
}

fn write_sps(mb_w: usize, mb_h: usize, crop_bottom: usize) -> Vec<u8> {
    let mut b = Bits::new();
    b.bits(66, 8); // baseline
    b.bits(0xC0, 8);
    b.bits(30, 8);
    b.ue(0);
    b.ue(4); // log2_max_frame_num_minus4 => 8 bits
    b.ue(2); // poc type 2
    b.ue(1); // max refs
    b.bit(0);
    b.ue((mb_w - 1) as u32);
    b.ue((mb_h - 1) as u32);
    b.bit(1); // frame_mbs_only
    b.bit(1); // direct_8x8
    if crop_bottom > 0 {
        b.bit(1);
        b.ue(0);
        b.ue(0);
        b.ue(0);
        b.ue((crop_bottom / 2) as u32);
    } else {
        b.bit(0);
    }
    b.bit(0); // vui
    b.trailing();
    let mut nal = vec![0x67];
    nal.extend(b.finish());
    nal
}

fn write_pps() -> Vec<u8> {
    let mut b = Bits::new();
    b.ue(0);
    b.ue(0);
    b.bit(0); // cavlc
    b.bit(0);
    b.ue(0);
    b.ue(0);
    b.ue(0);
    b.bit(0);
    b.bits(0, 2);
    b.se(0); // pic_init_qp_minus26
    b.se(0);
    b.se(0);
    b.bit(1); // deblock control
    b.bit(0);
    b.bit(0);
    b.trailing();
    let mut nal = vec![0x68];
    nal.extend(b.finish());
    nal
}

fn encode_idr(frame: &Pad, mb_w: usize, mb_h: usize) -> Vec<u8> {
    let mut b = Bits::new();
    b.ue(0);
    b.ue(7); // I slice
    b.ue(0);
    b.bits(0, 8); // frame_num
    b.ue(0); // idr_pic_id
    b.bit(0);
    b.bit(0);
    b.se(writer_qp() - 26);
    b.ue(1); // disable deblock
    for my in 0..mb_h {
        for mx in 0..mb_w {
            encode_pcm_mb(&mut b, frame, mx, my);
        }
    }
    b.trailing();
    let mut nal = vec![0x65];
    nal.extend(b.finish());
    nal
}

fn encode_idr_cavlc(frame: &Pad, mb_w: usize, mb_h: usize) -> (Vec<u8>, Pad) {
    let mut b = Bits::new();
    b.ue(0);
    b.ue(7); // I slice
    b.ue(0);
    b.bits(0, 8); // frame_num
    b.ue(0); // idr_pic_id
    b.bit(0);
    b.bit(0);
    b.se(writer_qp() - 26);
    b.ue(1); // disable deblock
    let mut nnz = vec![0u8; mb_w * 4 * mb_h * 4];
    let mut nnz_c = vec![0u8; mb_w * 2 * mb_h * 2 * 2];
    let mut recon = blank_pad(frame);
    for my in 0..mb_h {
        for mx in 0..mb_w {
            encode_i_mb(&mut b, frame, &mut recon, mb_w, mx, my, &mut nnz, &mut nnz_c);
        }
    }
    b.trailing();
    let mut nal = vec![0x65];
    nal.extend(b.finish());
    (nal, recon)
}

fn encode_p(frame: &Pad, prev: &Pad, mb_w: usize, mb_h: usize, frame_num: u32) -> (Vec<u8>, Pad) {
    let mut b = Bits::new();
    b.ue(0);
    b.ue(5); // P slice
    b.ue(0);
    b.bits(frame_num & 0xff, 8);
    b.bit(0); // no ref override
    b.bit(0); // no list mod
    b.bit(0); // adaptive marking
    b.se(writer_qp() - 26);
    b.ue(1);
    let mut nnz = vec![0u8; mb_w * 4 * mb_h * 4];
    let mut nnz_c = vec![0u8; mb_w * 2 * mb_h * 2 * 2];
    let mut recon = blank_pad(frame);
    let mut mvs = vec![[0i16; 2]; mb_w * mb_h];
    for my in 0..mb_h {
        for mx in 0..mb_w {
            b.ue(0); // every macroblock is coded
            let mv = encode_p_mb(&mut b, frame, prev, &mut recon, mb_w, mx, my, &mvs, &mut nnz, &mut nnz_c);
            mvs[my * mb_w + mx] = mv;
        }
    }
    b.trailing();
    let mut nal = vec![0x41];
    nal.extend(b.finish());
    (nal, recon)
}

fn blank_pad(frame: &Pad) -> Pad {
    Pad {
        y: vec![0u8; frame.y.len()],
        u: vec![0u8; frame.u.len()],
        v: vec![0u8; frame.v.len()],
        stride: frame.stride,
        height: frame.height,
    }
}

const WRITER_QP: i32 = 28;
const MF4: [[i32; 3]; 6] = [
    [13107, 5243, 8066],
    [11916, 4660, 7490],
    [10082, 4194, 6554],
    [9362, 3647, 5825],
    [8192, 3355, 5243],
    [7282, 2893, 4559],
];

fn quant_class(i: usize, j: usize) -> usize {
    if i % 2 == 0 && j % 2 == 0 {
        0
    } else if i % 2 == 1 && j % 2 == 1 {
        1
    } else {
        2
    }
}

fn quant_block(coeff: &[i32; 16], qp: i32, intra: bool, skip_dc: bool) -> [i32; 16] {
    let qbits = 15 + qp / 6;
    let dead = (1 << qbits) / if intra { 3 } else { 6 };
    let mut out = [0i32; 16];
    for i in 0..4 {
        for j in 0..4 {
            if skip_dc && i == 0 && j == 0 {
                continue;
            }
            let w = coeff[i * 4 + j];
            let mf = MF4[(qp % 6) as usize][quant_class(i, j)];
            let level = (w.abs() * mf + dead) >> qbits;
            out[i * 4 + j] = if w < 0 { -level } else { level };
        }
    }
    out
}

fn luma_dc_step() -> i32 {
    match writer_qp() {
        28 => 256,
        qp => match qp {
            0..=5 => 48,
            6..=9 => 90,
            10..=13 => 160,
            14..=17 => 256,
            18..=21 => 360,
            22..=25 => 560,
            26..=31 => 900,
            _ => 1280,
        },
    }
}

fn chroma_dc_step() -> i32 {
    match writer_qp() {
        28 => 128,
        qp => match qp {
            0..=5 => 28,
            6..=9 => 48,
            10..=13 => 80,
            14..=17 => 128,
            18..=21 => 180,
            22..=25 => 280,
            26..=31 => 450,
            _ => 640,
        },
    }
}

fn quant_div(v: i32, step: i32) -> i32 {
    if v >= 0 {
        (v + step / 2) / step
    } else {
        -((-v + step / 2) / step)
    }
}

fn hadamard4(c: &[i32; 16]) -> [i32; 16] {
    let mut f = [0i32; 16];
    for i in 0..4 {
        let a0 = c[i * 4] + c[i * 4 + 2];
        let a1 = c[i * 4] - c[i * 4 + 2];
        let a2 = c[i * 4 + 1] - c[i * 4 + 3];
        let a3 = c[i * 4 + 1] + c[i * 4 + 3];
        f[i * 4] = a0 + a3;
        f[i * 4 + 1] = a1 + a2;
        f[i * 4 + 2] = a1 - a2;
        f[i * 4 + 3] = a0 - a3;
    }
    let mut g = [0i32; 16];
    for j in 0..4 {
        let a0 = f[j] + f[8 + j];
        let a1 = f[j] - f[8 + j];
        let a2 = f[4 + j] - f[12 + j];
        let a3 = f[4 + j] + f[12 + j];
        g[j] = a0 + a3;
        g[4 + j] = a1 + a2;
        g[8 + j] = a1 - a2;
        g[12 + j] = a0 - a3;
    }
    g
}

fn clip_u8(v: i32) -> u8 {
    v.clamp(0, 255) as u8
}

fn p_skip(frame: &Pad, prev: &Pad, mx: usize, my: usize) -> bool {
    let mut sad = 0u32;
    for y in 0..16 {
        for x in 0..16 {
            let px = mx * 16 + x;
            let py = my * 16 + y;
            sad += frame.y[py * frame.stride + px].abs_diff(prev.y[py * prev.stride + px]) as u32;
        }
    }
    sad <= 16 * 8
}

fn encode_pcm_mb(b: &mut Bits, frame: &Pad, mx: usize, my: usize) {
    b.ue(25); // I_PCM
    b.align();
    for y in 0..16 {
        for x in 0..16 {
            b.bits(frame.y[(my * 16 + y) * frame.stride + mx * 16 + x] as u32, 8);
        }
    }
    let stride = frame.stride / 2;
    for plane in [&frame.u, &frame.v] {
        for y in 0..8 {
            for x in 0..8 {
                b.bits(plane[(my * 8 + y) * stride + mx * 8 + x] as u32, 8);
            }
        }
    }
}

fn encode_i_mb(b: &mut Bits, frame: &Pad, recon: &mut Pad, mb_w: usize, mx: usize, my: usize, nnz: &mut [u8], nnz_c: &mut [u8]) {
    let pred = intra16(recon, mx, my);
    let mut levels = [[0i32; 16]; 16];
    let mut dc = [0i32; 16];
    for i4 in 0..16 {
        let (bx, by) = blk_xy(i4);
        let mut block = [0i32; 16];
        for y in 0..4 {
            for x in 0..4 {
                let px = mx * 16 + bx * 4 + x;
                let py = my * 16 + by * 4 + y;
                block[y * 4 + x] = frame.y[py * frame.stride + px] as i32 - pred as i32;
            }
        }
        let coeff = fdct_block(&block);
        dc[by * 4 + bx] = coeff[0];
        levels[i4] = quant_block(&coeff, writer_qp(), true, true);
    }
    let dc_h = hadamard4(&dc);
    let mut dc_lev = [0i32; 16];
    for i in 0..16 {
        dc_lev[i] = quant_div(dc_h[i], luma_dc_step());
    }
    let mut cbp_l = 0u8;
    if levels.iter().flatten().any(|&v| v != 0) {
        cbp_l = 15;
    }
    let (cdc_u, cac_u, cbp_cu) = chroma_intra(frame, recon, mx, my, true);
    let (cdc_v, cac_v, cbp_cv) = chroma_intra(frame, recon, mx, my, false);
    let cbp_c = if cbp_cu == 2 || cbp_cv == 2 { 2 } else if cbp_cu != 0 || cbp_cv != 0 { 1 } else { 0 };
    let mb_type = 1 + 2 + 4 * cbp_c + if cbp_l != 0 { 12 } else { 0 };
    b.ue(mb_type);
    b.ue(0);
    b.se(0);
    let dc_scan = scan4(&dc_lev);
    cavlc_block(b, &dc_scan, nc_luma(nnz, mb_w, mx, my, 0), 16);
    if cbp_l != 0 {
        for i4 in 0..16 {
            let nc = nc_luma(nnz, mb_w, mx, my, i4);
            let n = cavlc_block(b, &scan4_ac(&levels[i4]), nc, 15);
            set_nnz(nnz, mb_w, mx, my, i4, n);
        }
    } else {
        for i4 in 0..16 {
            set_nnz(nnz, mb_w, mx, my, i4, 0);
        }
    }
    write_chroma(b, &cdc_u, &cac_u, &cdc_v, &cac_v, cbp_c as u8, nnz_c, mb_w, mx, my);
    recon_i16(recon, mx, my, pred, &dc_lev, &levels, &cdc_u, &cac_u, &cdc_v, &cac_v, cbp_c as u8);
}

fn encode_p_mb(
    b: &mut Bits,
    frame: &Pad,
    prev: &Pad,
    recon: &mut Pad,
    mb_w: usize,
    mx: usize,
    my: usize,
    mvs: &[[i16; 2]],
    nnz: &mut [u8],
    nnz_c: &mut [u8],
) -> [i16; 2] {
    let (dx, dy) = p_mv(frame, prev, mx, my);
    let mv = [dx as i16 * 4, dy as i16 * 4];
    let pred_mv = predict_mv_p(mvs, mb_w, mx, my);
    b.ue(0);
    b.se((mv[0] - pred_mv[0]) as i32);
    b.se((mv[1] - pred_mv[1]) as i32);
    let mut cbp_l = 0u8;
    let mut levels = [[0i32; 16]; 16];
    for i4 in 0..16 {
        let (bx, by) = blk_xy(i4);
        let mut block = [0i32; 16];
        for y in 0..4 {
            for x in 0..4 {
                let px = mx * 16 + bx * 4 + x;
                let py = my * 16 + by * 4 + y;
                let sx = (px as i32 + dx).clamp(0, frame.stride as i32 - 1) as usize;
                let sy = (py as i32 + dy).clamp(0, frame.height as i32 - 1) as usize;
                block[y * 4 + x] = frame.y[py * frame.stride + px] as i32 - prev.y[sy * prev.stride + sx] as i32;
            }
        }
        levels[i4] = quant_block(&fdct_block(&block), writer_qp(), false, false);
        if levels[i4].iter().any(|&v| v != 0) {
            cbp_l |= 1 << ((by / 2) * 2 + bx / 2);
        }
    }
    let (cdc_u, cac_u, cbp_cu) = chroma_inter(frame, prev, mx, my, dx, dy, true);
    let (cdc_v, cac_v, cbp_cv) = chroma_inter(frame, prev, mx, my, dx, dy, false);
    let cbp_c = if cbp_cu == 2 || cbp_cv == 2 { 2 } else if cbp_cu != 0 || cbp_cv != 0 { 1 } else { 0 };
    b.ue(cbp_inter_code(cbp_l, cbp_c));
    if cbp_l != 0 || cbp_c != 0 {
        b.se(0);
    }
    if cbp_l != 0 {
        for g in 0..4 {
            if cbp_l & (1 << g) == 0 {
                for i in 0..4 {
                    set_nnz(nnz, mb_w, mx, my, group_i4(g, i), 0);
                }
                continue;
            }
            for i in 0..4 {
                let i4 = group_i4(g, i);
                let nc = nc_luma(nnz, mb_w, mx, my, i4);
                let n = cavlc_block(b, &scan4(&levels[i4]), nc, 16);
                set_nnz(nnz, mb_w, mx, my, i4, n);
            }
        }
    } else {
        for i4 in 0..16 {
            set_nnz(nnz, mb_w, mx, my, i4, 0);
        }
    }
    write_chroma(b, &cdc_u, &cac_u, &cdc_v, &cac_v, cbp_c as u8, nnz_c, mb_w, mx, my);
    recon_p(recon, prev, mx, my, dx, dy, &levels, cbp_l, &cdc_u, &cac_u, &cdc_v, &cac_v, cbp_c as u8);
    mv
}

fn fdct_block(block: &[i32; 16]) -> [i32; 16] {
    let mut c = *block;
    fdct4(&mut c);
    c
}

fn predict_mv_p(mvs: &[[i16; 2]], mb_w: usize, mx: usize, my: usize) -> [i16; 2] {
    let left = mx > 0;
    let up = my > 0;
    let a = if left { mvs[my * mb_w + mx - 1] } else { [0, 0] };
    let mut b = if up { mvs[(my - 1) * mb_w + mx] } else { [0, 0] };
    let c_ok = up && mx + 1 < mb_w;
    let d_ok = up && left;
    let mut c = if c_ok {
        mvs[(my - 1) * mb_w + mx + 1]
    } else if d_ok {
        mvs[(my - 1) * mb_w + mx - 1]
    } else {
        [0, 0]
    };
    let b_available = up;
    let c_after = c_ok || d_ok;
    if !b_available && !c_after && left {
        b = a;
        c = a;
    }
    let refs = [if left { 0 } else { -1 }, if up { 0 } else { -1 }, if c_ok || d_ok { 0 } else { -1 }];
    let list = [a, b, c];
    let matches = refs.iter().filter(|&&r| r == 0).count();
    if matches == 1 {
        let i = refs.iter().position(|&r| r == 0).unwrap();
        return list[i];
    }
    [
        median3(list[0][0] as i32, list[1][0] as i32, list[2][0] as i32) as i16,
        median3(list[0][1] as i32, list[1][1] as i32, list[2][1] as i32) as i16,
    ]
}

fn median3(a: i32, b: i32, c: i32) -> i32 {
    a + b + c - a.min(b).min(c) - a.max(b).max(c)
}

fn recon_i16(
    recon: &mut Pad,
    mx: usize,
    my: usize,
    pred: u8,
    dc_lev: &[i32; 16],
    levels: &[[i32; 16]; 16],
    dc_u: &[i32; 4],
    ac_u: &[[i32; 16]; 4],
    dc_v: &[i32; 4],
    ac_v: &[[i32; 16]; 4],
    cbp_c: u8,
) {
    let dc = crate::h264::hadamard_luma_dc(dc_lev, writer_qp());
    for i4 in 0..16 {
        let (bx, by) = blk_xy(i4);
        let mut block = levels[i4];
        block[0] = dc[by * 4 + bx];
        let res = crate::h264::transform4(&block, writer_qp(), true);
        for y in 0..4 {
            for x in 0..4 {
                let px = mx * 16 + bx * 4 + x;
                let py = my * 16 + by * 4 + y;
                recon.y[py * recon.stride + px] = clip_u8(pred as i32 + res[y * 4 + x]);
            }
        }
    }
    recon_chroma(recon, mx, my, true, dc_u, ac_u, cbp_c, None);
    recon_chroma(recon, mx, my, false, dc_v, ac_v, cbp_c, None);
}

fn recon_p(
    recon: &mut Pad,
    prev: &Pad,
    mx: usize,
    my: usize,
    dx: i32,
    dy: i32,
    levels: &[[i32; 16]; 16],
    cbp_l: u8,
    dc_u: &[i32; 4],
    ac_u: &[[i32; 16]; 4],
    dc_v: &[i32; 4],
    ac_v: &[[i32; 16]; 4],
    cbp_c: u8,
) {
    for y in 0..16 {
        for x in 0..16 {
            let px = mx * 16 + x;
            let py = my * 16 + y;
            let sx = (px as i32 + dx).clamp(0, prev.stride as i32 - 1) as usize;
            let sy = (py as i32 + dy).clamp(0, prev.height as i32 - 1) as usize;
            recon.y[py * recon.stride + px] = prev.y[sy * prev.stride + sx];
        }
    }
    if cbp_l != 0 {
        for i4 in 0..16 {
            let (bx, by) = blk_xy(i4);
            let g = (by / 2) * 2 + bx / 2;
            if cbp_l & (1 << g) == 0 {
                continue;
            }
            let res = crate::h264::transform4(&levels[i4], writer_qp(), false);
            for y in 0..4 {
                for x in 0..4 {
                    let px = mx * 16 + bx * 4 + x;
                    let py = my * 16 + by * 4 + y;
                    let at = py * recon.stride + px;
                    recon.y[at] = clip_u8(recon.y[at] as i32 + res[y * 4 + x]);
                }
            }
        }
    }
    recon_chroma(recon, mx, my, true, dc_u, ac_u, cbp_c, Some((prev, dx, dy)));
    recon_chroma(recon, mx, my, false, dc_v, ac_v, cbp_c, Some((prev, dx, dy)));
}

fn recon_chroma(
    recon: &mut Pad,
    mx: usize,
    my: usize,
    u: bool,
    dc_lev: &[i32; 4],
    ac: &[[i32; 16]; 4],
    cbp_c: u8,
    inter: Option<(&Pad, i32, i32)>,
) {
    let stride = recon.stride / 2;
    let dc = if cbp_c != 0 { crate::h264::chroma_dc(dc_lev, writer_qp()) } else { [0; 4] };
    for i4 in 0..4 {
        let bx = i4 % 2;
        let by = i4 / 2;
        let mut block = ac[i4];
        block[0] = dc[i4];
        let res = if cbp_c != 0 {
            crate::h264::transform4(&block, writer_qp(), true)
        } else {
            [0; 16]
        };
        let pred = if let Some((prev, dx, dy)) = inter {
            None
        } else {
            Some(chroma_dc_block(recon, mx, my, u, bx, by))
        };
        for y in 0..4 {
            for x in 0..4 {
                let px = mx * 8 + bx * 4 + x;
                let py = my * 8 + by * 4 + y;
                let base = if let Some((prev, dx, dy)) = inter {
                    let sx = (px as i32 + dx / 2).clamp(0, stride as i32 - 1) as usize;
                    let sy = (py as i32 + dy / 2).clamp(0, (prev.height / 2) as i32 - 1) as usize;
                    let plane = if u { &prev.u } else { &prev.v };
                    plane[sy * stride + sx] as i32
                } else {
                    pred.unwrap() as i32
                };
                let plane = if u { &mut recon.u } else { &mut recon.v };
                plane[py * stride + px] = clip_u8(base + res[y * 4 + x]);
            }
        }
    }
}

fn group_i4(g: usize, i: usize) -> usize {
    let bx = (g % 2) * 2 + (i % 2);
    let by = (g / 2) * 2 + (i / 2);
    // inverse of blk scan: find i4 whose blk_xy matches
    (0..16).find(|&i4| blk_xy(i4) == (bx, by)).unwrap_or(0)
}

fn blk_xy(i4: usize) -> (usize, usize) {
    const T: [(usize, usize); 16] = [
        (0, 0), (1, 0), (0, 1), (1, 1),
        (2, 0), (3, 0), (2, 1), (3, 1),
        (0, 2), (1, 2), (0, 3), (1, 3),
        (2, 2), (3, 2), (2, 3), (3, 3),
    ];
    T[i4]
}

fn intra16(frame: &Pad, mx: usize, my: usize) -> u8 {
    let mut sum = 0u32;
    let mut n = 0u32;
    if mx > 0 {
        for y in 0..16 {
            sum += frame.y[(my * 16 + y) * frame.stride + mx * 16 - 1] as u32;
            n += 1;
        }
    }
    if my > 0 {
        for x in 0..16 {
            sum += frame.y[(my * 16 - 1) * frame.stride + mx * 16 + x] as u32;
            n += 1;
        }
    }
    if n == 0 { 128 } else { ((sum + n / 2) / n) as u8 }
}

fn p_mv(frame: &Pad, prev: &Pad, mx: usize, my: usize) -> (i32, i32) {
    let mut best = (0, 0);
    let mut best_sad = u32::MAX;
    for dy in (-8..=8).step_by(2) {
        for dx in (-8..=8).step_by(2) {
            let mut sad = 0u32;
            for y in 0..16 {
                for x in 0..16 {
                    let px = mx * 16 + x;
                    let py = my * 16 + y;
                    let sx = (px as i32 + dx).clamp(0, frame.stride as i32 - 1) as usize;
                    let sy = (py as i32 + dy).clamp(0, frame.height as i32 - 1) as usize;
                    sad += frame.y[py * frame.stride + px].abs_diff(prev.y[sy * prev.stride + sx]) as u32;
                }
            }
            if sad < best_sad {
                best_sad = sad;
                best = (dx, dy);
            }
        }
    }
    best
}

fn chroma_levels(blocks: &[[i32; 16]; 4], intra: bool) -> ([i32; 4], [[i32; 16]; 4], u8) {
    let mut ac = [[0i32; 16]; 4];
    let mut dc = [0i32; 4];
    let mut any_ac = false;
    for i in 0..4 {
        let coeff = fdct_block(&blocks[i]);
        dc[i] = coeff[0];
        ac[i] = quant_block(&coeff, writer_qp(), intra, true);
        if ac[i].iter().any(|&v| v != 0) {
            any_ac = true;
        }
    }
    let had = [
        dc[0] + dc[1] + dc[2] + dc[3],
        dc[0] - dc[1] + dc[2] - dc[3],
        dc[0] + dc[1] - dc[2] - dc[3],
        dc[0] - dc[1] - dc[2] + dc[3],
    ];
    let mut lev = [0i32; 4];
    for i in 0..4 {
        lev[i] = quant_div(had[i], chroma_dc_step());
    }
    let cbp = if any_ac { 2 } else if lev.iter().any(|&v| v != 0) { 1 } else { 0 };
    (lev, ac, cbp)
}

fn chroma_intra(frame: &Pad, recon: &Pad, mx: usize, my: usize, u: bool) -> ([i32; 4], [[i32; 16]; 4], u8) {
    let plane = if u { &frame.u } else { &frame.v };
    let stride = frame.stride / 2;
    let mut blocks = [[0i32; 16]; 4];
    for by in 0..2 {
        for bx in 0..2 {
            let pred = chroma_dc_block(recon, mx, my, u, bx, by);
            let i = by * 2 + bx;
            for y in 0..4 {
                for x in 0..4 {
                    let px = mx * 8 + bx * 4 + x;
                    let py = my * 8 + by * 4 + y;
                    blocks[i][y * 4 + x] = plane[py * stride + px] as i32 - pred as i32;
                }
            }
        }
    }
    chroma_levels(&blocks, true)
}

fn chroma_inter(frame: &Pad, prev: &Pad, mx: usize, my: usize, dx: i32, dy: i32, u: bool) -> ([i32; 4], [[i32; 16]; 4], u8) {
    let plane = if u { &frame.u } else { &frame.v };
    let pref = if u { &prev.u } else { &prev.v };
    let stride = frame.stride / 2;
    let height = frame.height / 2;
    let mut blocks = [[0i32; 16]; 4];
    for by in 0..2 {
        for bx in 0..2 {
            let i = by * 2 + bx;
            for y in 0..4 {
                for x in 0..4 {
                    let px = mx * 8 + bx * 4 + x;
                    let py = my * 8 + by * 4 + y;
                    let sx = (px as i32 + dx / 2).clamp(0, stride as i32 - 1) as usize;
                    let sy = (py as i32 + dy / 2).clamp(0, height as i32 - 1) as usize;
                    blocks[i][y * 4 + x] = plane[py * stride + px] as i32 - pref[sy * stride + sx] as i32;
                }
            }
        }
    }
    chroma_levels(&blocks, false)
}

fn chroma_dc_block(recon: &Pad, mx: usize, my: usize, u: bool, bx: usize, by: usize) -> u8 {
    let plane = if u { &recon.u } else { &recon.v };
    let stride = recon.stride / 2;
    let mb_x = mx * 8;
    let mb_y = my * 8;
    let x_o = bx * 4;
    let y_o = by * 4;
    let top_ok = mb_y > 0;
    let left_ok = mb_x > 0;
    let mut top = 0i32;
    let mut left = 0i32;
    if top_ok {
        for x in 0..4 {
            top += plane[(mb_y - 1) * stride + mb_x + x_o + x] as i32;
        }
    }
    if left_ok {
        for y in 0..4 {
            left += plane[(mb_y + y_o + y) * stride + mb_x - 1] as i32;
        }
    }
    let prefer_top = x_o > 0 && y_o == 0;
    let prefer_left = x_o == 0 && y_o > 0;
    if prefer_top {
        if top_ok { ((top + 2) >> 2) as u8 } else if left_ok { ((left + 2) >> 2) as u8 } else { 128 }
    } else if prefer_left {
        if left_ok { ((left + 2) >> 2) as u8 } else if top_ok { ((top + 2) >> 2) as u8 } else { 128 }
    } else if top_ok && left_ok {
        ((top + left + 4) >> 3) as u8
    } else if left_ok {
        ((left + 2) >> 2) as u8
    } else if top_ok {
        ((top + 2) >> 2) as u8
    } else {
        128
    }
}

fn chroma_dc_pred(plane: &[u8], stride: usize, mx: usize, my: usize, _u: bool) -> u8 {
    let mut sum = 0u32;
    let mut n = 0u32;
    if mx > 0 {
        for y in 0..8 {
            sum += plane[(my * 8 + y) * stride + mx * 8 - 1] as u32;
            n += 1;
        }
    }
    if my > 0 {
        for x in 0..8 {
            sum += plane[(my * 8 - 1) * stride + mx * 8 + x] as u32;
            n += 1;
        }
    }
    if n == 0 { 128 } else { (sum / n) as u8 }
}

fn write_chroma(
    b: &mut Bits,
    dc_u: &[i32; 4],
    ac_u: &[[i32; 16]; 4],
    dc_v: &[i32; 4],
    ac_v: &[[i32; 16]; 4],
    cbp_c: u8,
    nnz_c: &mut [u8],
    mb_w: usize,
    mx: usize,
    my: usize,
) {
    if cbp_c != 0 {
        cavlc_block(b, dc_u, -1, 4);
        cavlc_block(b, dc_v, -1, 4);
    }
    if cbp_c == 2 {
        for i in 0..4 {
            let nc = nc_chroma(nnz_c, mb_w, mx, my, 0, i);
            let n = cavlc_block(b, &scan4_ac(&ac_u[i]), nc, 15);
            set_nnz_c(nnz_c, mb_w, mx, my, 0, i, n);
        }
        for i in 0..4 {
            let nc = nc_chroma(nnz_c, mb_w, mx, my, 1, i);
            let n = cavlc_block(b, &scan4_ac(&ac_v[i]), nc, 15);
            set_nnz_c(nnz_c, mb_w, mx, my, 1, i, n);
        }
    } else {
        for p in 0..2 {
            for i in 0..4 {
                set_nnz_c(nnz_c, mb_w, mx, my, p, i, 0);
            }
        }
    }
}

fn fdct4(b: &mut [i32; 16]) {
    let mut tmp = [0i32; 16];
    for i in 0..4 {
        let s0 = b[i * 4] + b[i * 4 + 3];
        let s1 = b[i * 4 + 1] + b[i * 4 + 2];
        let s2 = b[i * 4 + 1] - b[i * 4 + 2];
        let s3 = b[i * 4] - b[i * 4 + 3];
        tmp[i * 4] = s0 + s1;
        tmp[i * 4 + 2] = s0 - s1;
        tmp[i * 4 + 1] = 2 * s3 + s2;
        tmp[i * 4 + 3] = s3 - 2 * s2;
    }
    for i in 0..4 {
        let s0 = tmp[i] + tmp[12 + i];
        let s1 = tmp[4 + i] + tmp[8 + i];
        let s2 = tmp[4 + i] - tmp[8 + i];
        let s3 = tmp[i] - tmp[12 + i];
        b[i] = s0 + s1;
        b[8 + i] = s0 - s1;
        b[4 + i] = 2 * s3 + s2;
        b[12 + i] = s3 - 2 * s2;
    }
}

fn h264_quant4(block: &[i32; 16], qp: i32) -> [i32; 16] {
    let mut c = *block;
    // forward core, then quantize with a flat step derived from qp
    fdct4(&mut c);
    let step = 1 + qp / 6;
    let mut q = [0i32; 16];
    for i in 0..16 {
        let v = c[i];
        let aq = (v.abs() + step / 2) / step.max(1);
        q[i] = if v < 0 { -aq } else { aq };
    }
    // H.264 coefficient order is raster in our scan4 helper input; keep raster here.
    let _ = qp;
    q
}

fn hadamard_dc(dc: &mut [i32; 16]) {
    let mut tmp = [0i32; 16];
    for y in 0..4 {
        let a = dc[y * 4] + dc[y * 4 + 2];
        let b = dc[y * 4 + 1] + dc[y * 4 + 3];
        let c = dc[y * 4] - dc[y * 4 + 2];
        let d = dc[y * 4 + 1] - dc[y * 4 + 3];
        tmp[y * 4] = a + b;
        tmp[y * 4 + 1] = c + d;
        tmp[y * 4 + 2] = a - b;
        tmp[y * 4 + 3] = c - d;
    }
    for x in 0..4 {
        let a = tmp[x] + tmp[8 + x];
        let b = tmp[4 + x] + tmp[12 + x];
        let c = tmp[x] - tmp[8 + x];
        let d = tmp[4 + x] - tmp[12 + x];
        dc[x] = (a + b + 1) >> 1;
        dc[4 + x] = (c + d + 1) >> 1;
        dc[8 + x] = (a - b + 1) >> 1;
        dc[12 + x] = (c - d + 1) >> 1;
    }
}

fn hadamard_dc2(dc: &mut [i32; 4]) {
    let a = dc[0] + dc[2];
    let b = dc[1] + dc[3];
    let c = dc[0] - dc[2];
    let d = dc[1] - dc[3];
    dc[0] = a + b;
    dc[1] = c + d;
    dc[2] = a - b;
    dc[3] = c - d;
}

fn scan4(c: &[i32; 16]) -> [i32; 16] {
    const Z: [usize; 16] = [0, 1, 4, 8, 5, 2, 3, 6, 9, 12, 13, 10, 7, 11, 14, 15];
    let mut o = [0i32; 16];
    for i in 0..16 {
        o[i] = c[Z[i]];
    }
    o
}

fn scan4_ac(c: &[i32; 16]) -> [i32; 16] {
    let s = scan4(c);
    let mut o = [0i32; 16];
    o[..15].copy_from_slice(&s[1..]);
    o
}

fn cbp_inter_code(cbp_l: u8, cbp_c: u8) -> u32 {
    let cbp = cbp_l | (cbp_c << 4);
    const MAP: [u8; 48] = [
        0, 16, 1, 2, 4, 8, 32, 3, 5, 10, 12, 15, 47, 7, 11, 13,
        14, 6, 9, 31, 35, 37, 42, 44, 33, 34, 36, 40, 39, 43, 45, 46,
        17, 18, 20, 24, 19, 21, 26, 28, 23, 27, 29, 30, 22, 25, 38, 41,
    ];
    MAP.iter().position(|&v| v == cbp).unwrap_or(0) as u32
}

fn nc_luma(nnz: &[u8], mb_w: usize, mx: usize, my: usize, i4: usize) -> i32 {
    let (bx, by) = blk_xy(i4);
    let x = mx * 4 + bx;
    let y = my * 4 + by;
    let stride = mb_w * 4;
    let left = if x == 0 { None } else { Some(nnz[y * stride + x - 1]) };
    let up = if y == 0 { None } else { Some(nnz[(y - 1) * stride + x]) };
    match (left, up) {
        (Some(a), Some(b)) => ((a as i32 + b as i32 + 1) >> 1),
        (Some(a), None) => a as i32,
        (None, Some(b)) => b as i32,
        (None, None) => 0,
    }
}

fn set_nnz(nnz: &mut [u8], mb_w: usize, mx: usize, my: usize, i4: usize, n: u8) {
    let (bx, by) = blk_xy(i4);
    nnz[(my * 4 + by) * mb_w * 4 + mx * 4 + bx] = n;
}

fn nc_chroma(nnz: &[u8], mb_w: usize, mx: usize, my: usize, plane: usize, i: usize) -> i32 {
    let stride = mb_w * 2;
    let rows = nnz.len() / (2 * stride);
    let x = mx * 2 + (i % 2);
    let y = my * 2 + (i / 2);
    let base = plane * stride * rows;
    let left = if x == 0 { None } else { Some(nnz[base + y * stride + x - 1]) };
    let up = if y == 0 { None } else { Some(nnz[base + (y - 1) * stride + x]) };
    match (left, up) {
        (Some(a), Some(b)) => (a as i32 + b as i32 + 1) >> 1,
        (Some(a), None) => a as i32,
        (None, Some(b)) => b as i32,
        (None, None) => 0,
    }
}

fn set_nnz_c(nnz: &mut [u8], mb_w: usize, mx: usize, my: usize, plane: usize, i: usize, n: u8) {
    let stride = mb_w * 2;
    let x = mx * 2 + (i % 2);
    let y = my * 2 + (i / 2);
    nnz[plane * stride * (nnz.len() / (2 * stride)).max(1) + y * stride + x] = n;
    let _ = n;
}

fn clear_nnz(nnz: &mut [u8], nnz_c: &mut [u8], mb_w: usize, mx: usize, my: usize) {
    for i4 in 0..16 {
        set_nnz(nnz, mb_w, mx, my, i4, 0);
    }
    for p in 0..2 {
        for i in 0..4 {
            set_nnz_c(nnz_c, mb_w, mx, my, p, i, 0);
        }
    }
}

fn cavlc_block(b: &mut Bits, coeff: &[i32], nc: i32, max: usize) -> u8 {
    let mut levels = Vec::new();
    let mut zeros_run = 0usize;
    let mut total_zeros = 0usize;
    let mut last_nz = None;
    for i in 0..max {
        let c = if i < coeff.len() { coeff[i] } else { 0 };
        if c != 0 {
            if last_nz.is_some() {
                total_zeros += zeros_run;
            }
            levels.push((c, zeros_run));
            zeros_run = 0;
            last_nz = Some(i);
        } else if last_nz.is_some() || true {
            zeros_run += 1;
        }
    }
    // rebuild properly
    levels.clear();
    let mut coeffs_nz = Vec::new();
    for i in 0..max {
        let c = coeff.get(i).copied().unwrap_or(0);
        coeffs_nz.push(c);
    }
    let total = coeffs_nz.iter().filter(|&&c| c != 0).count();
    let mut trailing = 0usize;
    for &c in coeffs_nz.iter().rev() {
        if c == 0 {
            continue;
        }
        if c.abs() == 1 && trailing < 3 {
            trailing += 1;
        } else {
            break;
        }
    }
    write_coeff_token(b, nc, total, trailing);
    if total == 0 {
        return 0;
    }
    let mut seen = 0usize;
    let mut t1_signs = Vec::new();
    let mut rest = Vec::new();
    for &c in coeffs_nz.iter().rev() {
        if c == 0 {
            continue;
        }
        if seen < trailing {
            t1_signs.push(c < 0);
            seen += 1;
        } else {
            rest.push(c);
        }
    }
    for sign in t1_signs {
        b.bit(sign as u32);
    }
    let mut suffix_len = if total > 10 && trailing < 3 { 1 } else { 0 };
    for (i, &level) in rest.iter().enumerate() {
        let mut level_code = if level < 0 { -2 * level - 1 } else { 2 * level - 2 };
        if i == 0 && trailing < 3 {
            level_code -= 2;
        }
        write_level(b, level_code, suffix_len);
        if suffix_len == 0 {
            suffix_len = 1;
        }
        if level.abs() > (3 << (suffix_len - 1)) && suffix_len < 6 {
            suffix_len += 1;
        }
    }
    if total < max {
        write_total_zeros(b, nc, total, total_zeros_of(&coeffs_nz));
    }
    let mut zeros_left = total_zeros_of(&coeffs_nz);
    let mut nz_seen = 0usize;
    for i in (0..max).rev() {
        if coeffs_nz[i] == 0 {
            continue;
        }
        nz_seen += 1;
        if nz_seen == total {
            break;
        }
        let mut run = 0usize;
        let mut j = i;
        while j > 0 && coeffs_nz[j - 1] == 0 {
            run += 1;
            j -= 1;
        }
        write_run(b, zeros_left, run);
        zeros_left -= run;
    }
    total as u8
}

fn total_zeros_of(c: &[i32]) -> usize {
    let last = c.iter().rposition(|&v| v != 0).unwrap_or(0);
    c[..=last].iter().filter(|&&v| v == 0).count()
}

fn write_coeff_token(b: &mut Bits, nc: i32, total: usize, trailing: usize) {
    if nc == -1 {
        let len = CHROMA_DC_LEN[total][trailing] as u32;
        let bits = CHROMA_DC_BITS[total][trailing] as u32;
        b.bits(bits, len);
        return;
    }
    let table = if nc < 2 { 0 } else if nc < 4 { 1 } else if nc < 8 { 2 } else { 3 };
    if table == 3 {
        let code = if total == 0 { 3 } else { ((total - 1) << 2) | trailing };
        b.bits(code as u32, 6);
        return;
    }
    let len = COEFF_LEN[table][total][trailing] as u32;
    let bits = COEFF_BITS[table][total][trailing] as u32;
    b.bits(bits, len);
}

fn write_level(b: &mut Bits, level_code: i32, suffix: usize) {
    let code = level_code.max(0) as u32;
    let (prefix, suffix_size, suffix_bits) = if suffix == 0 && code < 14 {
        (code, 0u32, 0u32)
    } else if suffix == 0 && code < 30 {
        (14, 4, code - 14)
    } else if suffix == 0 {
        let mut prefix = 15u32;
        loop {
            let size = prefix - 3;
            let extra = if prefix >= 16 { (1u32 << size) - 4096 } else { 0 };
            let base = 30 + extra;
            let span = 1u32 << size;
            if code >= base && code - base < span {
                break (prefix, size, code - base);
            }
            prefix += 1;
            if prefix > 28 {
                break (15, 12, 0);
            }
        }
    } else {
        let direct = code >> suffix;
        if direct < 15 {
            (direct, suffix as u32, code & ((1 << suffix) - 1))
        } else {
            let mut prefix = 15u32;
            loop {
                let size = prefix - 3;
                let extra = if prefix >= 16 { (1u32 << size) - 4096 } else { 0 };
                let base = (15u32 << suffix) + extra;
                let span = 1u32 << size;
                if code >= base && code - base < span {
                    break (prefix, size, code - base);
                }
                prefix += 1;
                if prefix > 28 {
                    break (15, 12, 0);
                }
            }
        }
    };
    for _ in 0..prefix {
        b.bit(0);
    }
    b.bit(1);
    if suffix_size > 0 {
        b.bits(suffix_bits, suffix_size);
    }
}

fn write_total_zeros(b: &mut Bits, nc: i32, total: usize, zeros: usize) {
    if nc == -1 {
        let len = CDC_TZ_LEN[total - 1][zeros] as u32;
        let bits = CDC_TZ_BITS[total - 1][zeros] as u32;
        b.bits(bits, len);
        return;
    }
    let len = TZ_LEN[total - 1][zeros] as u32;
    let bits = TZ_BITS[total - 1][zeros] as u32;
    b.bits(bits, len);
}

fn write_run(b: &mut Bits, zeros_left: usize, run: usize) {
    if zeros_left == 0 {
        return;
    }
    let row = if zeros_left < 7 { zeros_left - 1 } else { 6 };
    let len = RUN_LEN[row][run] as u32;
    let bits = RUN_BITS[row][run] as u32;
    b.bits(bits, len);
}

struct Bits {
    data: Vec<u8>,
    cur: u8,
    n: u8,
}

impl Bits {
    fn new() -> Self {
        Self { data: Vec::new(), cur: 0, n: 0 }
    }
    fn bit(&mut self, v: u32) {
        self.cur = (self.cur << 1) | (v as u8 & 1);
        self.n += 1;
        if self.n == 8 {
            self.data.push(self.cur);
            self.cur = 0;
            self.n = 0;
        }
    }
    fn bits(&mut self, v: u32, n: u32) {
        for i in (0..n).rev() {
            self.bit((v >> i) & 1);
        }
    }
    fn ue(&mut self, v: u32) {
        let v = v + 1;
        let bits = 32 - v.leading_zeros();
        for _ in 0..bits - 1 {
            self.bit(0);
        }
        self.bits(v, bits);
    }
    fn se(&mut self, v: i32) {
        let k = if v <= 0 { (-v * 2) as u32 } else { (v * 2 - 1) as u32 };
        self.ue(k);
    }
    fn align(&mut self) {
        while self.n != 0 {
            self.bit(0);
        }
    }
    fn trailing(&mut self) {
        self.bit(1);
        while self.n != 0 {
            self.bit(0);
        }
    }
    fn finish(mut self) -> Vec<u8> {
        if self.n != 0 {
            self.trailing();
        }
        self.data
    }
}

fn push_nal(sample: &mut Vec<u8>, nal: &[u8]) {
    let ebsp = escape_nal(nal);
    sample.extend_from_slice(&(ebsp.len() as u32).to_be_bytes());
    sample.extend_from_slice(&ebsp);
}

fn escape_nal(nal: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(nal.len() + 8);
    let mut zeros = 0usize;
    for &b in nal {
        if zeros >= 2 && b <= 3 {
            out.push(3);
            zeros = 0;
        }
        out.push(b);
        zeros = if b == 0 { zeros + 1 } else { 0 };
    }
    out
}

fn encode_mp4_av(
    frames: &[Frame],
    width: usize,
    height: usize,
    fps_num: u32,
    fps_den: u32,
    audio: Option<&AacTrack>,
) -> Option<Vec<u8>> {
    let video = encode_mp4(frames, width, height, fps_num, fps_den)?;
    let Some(audio) = audio else {
        return Some(video);
    };
    mux_aac(&video, audio, fps_num, fps_den, frames.len())
}

fn mux_aac(video: &[u8], audio: &AacTrack, fps_num: u32, fps_den: u32, frames: usize) -> Option<Vec<u8>> {
    let moov = find_box_body_local(video, b"moov")?;
    let mdat = find_box_body_local(video, b"mdat")?;
    let ftyp_at = find_box(video, b"ftyp")?;
    let ftyp_size = u32::from_be_bytes(video.get(ftyp_at..ftyp_at + 4)?.try_into().ok()?) as usize;
    let ftyp = video.get(ftyp_at..ftyp_at + ftyp_size)?;
    let mut audio_bytes = Vec::new();
    let mut sizes = Vec::new();
    for sample in &audio.samples {
        sizes.push(sample.len() as u32);
        audio_bytes.extend_from_slice(sample);
    }
    let video_duration = fps_den * frames as u32;
    let movie_scale = fps_num.max(1);
    let audio_duration = audio.samples.len() as u32 * 1024;
    let movie_audio = ((audio_duration as u64) * u64::from(movie_scale) / u64::from(audio.timescale.max(1))) as u32;
    let movie_duration = video_duration.max(movie_audio);

    let mut stsd = vec![0, 0, 0, 0, 0, 0, 0, 1];
    let mut mp4a = Vec::new();
    mp4a.extend_from_slice(&[0; 6]);
    mp4a.extend_from_slice(&1u16.to_be_bytes());
    mp4a.extend_from_slice(&[0; 8]);
    mp4a.extend_from_slice(&audio.channels.to_be_bytes());
    mp4a.extend_from_slice(&16u16.to_be_bytes());
    mp4a.extend_from_slice(&0u16.to_be_bytes());
    mp4a.extend_from_slice(&0u16.to_be_bytes());
    mp4a.extend_from_slice(&(audio.timescale << 16).to_be_bytes());
    mp4a.extend(box_bytes(b"esds", &audio.config));
    stsd.extend(box_bytes(b"mp4a", &mp4a));
    let mut stts = vec![0, 0, 0, 0];
    stts.extend_from_slice(&1u32.to_be_bytes());
    stts.extend_from_slice(&(audio.samples.len() as u32).to_be_bytes());
    stts.extend_from_slice(&1024u32.to_be_bytes());
    let mut stsc = vec![0, 0, 0, 0];
    stsc.extend_from_slice(&1u32.to_be_bytes());
    stsc.extend_from_slice(&1u32.to_be_bytes());
    stsc.extend_from_slice(&(audio.samples.len() as u32).to_be_bytes());
    stsc.extend_from_slice(&1u32.to_be_bytes());
    let mut stsz = vec![0, 0, 0, 0];
    stsz.extend_from_slice(&0u32.to_be_bytes());
    stsz.extend_from_slice(&(audio.samples.len() as u32).to_be_bytes());
    for size in &sizes {
        stsz.extend_from_slice(&size.to_be_bytes());
    }
    let mut stco = vec![0, 0, 0, 0];
    stco.extend_from_slice(&1u32.to_be_bytes());
    stco.extend_from_slice(&0u32.to_be_bytes());
    let stbl = concat_boxes(&[
        box_bytes(b"stsd", &stsd),
        box_bytes(b"stts", &stts),
        box_bytes(b"stsc", &stsc),
        box_bytes(b"stsz", &stsz),
        box_bytes(b"stco", &stco),
    ]);
    let mut smhd = vec![0, 0, 0, 0];
    smhd.extend_from_slice(&[0; 4]);
    let mut dref = vec![0, 0, 0, 0];
    dref.extend_from_slice(&1u32.to_be_bytes());
    dref.extend(box_bytes(b"url ", &[0, 0, 0, 1]));
    let minf = concat_boxes(&[
        box_bytes(b"smhd", &smhd),
        box_bytes(b"dinf", &box_bytes(b"dref", &dref)),
        box_bytes(b"stbl", &stbl),
    ]);
    let mut mdhd = vec![0, 0, 0, 0];
    mdhd.extend_from_slice(&0u32.to_be_bytes());
    mdhd.extend_from_slice(&0u32.to_be_bytes());
    mdhd.extend_from_slice(&audio.timescale.to_be_bytes());
    mdhd.extend_from_slice(&audio_duration.to_be_bytes());
    mdhd.extend_from_slice(&0x55c4u16.to_be_bytes());
    mdhd.extend_from_slice(&0u16.to_be_bytes());
    let mut hdlr = vec![0, 0, 0, 0];
    hdlr.extend_from_slice(&0u32.to_be_bytes());
    hdlr.extend_from_slice(b"soun");
    hdlr.extend_from_slice(&[0; 12]);
    hdlr.extend_from_slice(b"SoundHandler\0");
    let mdia = concat_boxes(&[box_bytes(b"mdhd", &mdhd), box_bytes(b"hdlr", &hdlr), box_bytes(b"minf", &minf)]);
    let mut tkhd = vec![0, 0, 0, 7];
    tkhd.extend_from_slice(&0u32.to_be_bytes());
    tkhd.extend_from_slice(&0u32.to_be_bytes());
    tkhd.extend_from_slice(&2u32.to_be_bytes());
    tkhd.extend_from_slice(&0u32.to_be_bytes());
    tkhd.extend_from_slice(&movie_duration.to_be_bytes());
    tkhd.extend_from_slice(&[0; 8]);
    tkhd.extend_from_slice(&0u16.to_be_bytes());
    tkhd.extend_from_slice(&1u16.to_be_bytes());
    tkhd.extend_from_slice(&0x0100u16.to_be_bytes());
    tkhd.extend_from_slice(&0u16.to_be_bytes());
    for v in [0x00010000u32, 0, 0, 0, 0x00010000, 0, 0, 0, 0x40000000] {
        tkhd.extend_from_slice(&v.to_be_bytes());
    }
    tkhd.extend_from_slice(&0u32.to_be_bytes());
    tkhd.extend_from_slice(&0u32.to_be_bytes());
    let trak = box_bytes(b"trak", &concat_boxes(&[box_bytes(b"tkhd", &tkhd), box_bytes(b"mdia", &mdia)]));

    let mut moov_body = moov.to_vec();
    // mvhd duration sits at offset 16 in a version-0 header: size+type already stripped.
    if moov_body.len() >= 28 {
        moov_body[24..28].copy_from_slice(&movie_duration.to_be_bytes());
    }
    if moov_body.len() >= 4 {
        let next = u32::from_be_bytes(moov_body[moov_body.len() - 4..].try_into().ok()?);
        let _ = next;
    }
    // next_track_id is the last field of mvhd.
    if let Some(mvhd) = find_box(&moov_body, b"mvhd") {
        let at = mvhd + 8 + 96;
        if at + 4 <= moov_body.len() {
            moov_body[at..at + 4].copy_from_slice(&3u32.to_be_bytes());
        }
    }
    moov_body.extend_from_slice(&trak);
    let mut mdat_body = mdat.to_vec();
    let audio_at = mdat_body.len();
    mdat_body.extend_from_slice(&audio_bytes);
    let mut out = Vec::new();
    out.extend_from_slice(ftyp);
    let moov_box = box_bytes(b"moov", &moov_body);
    let video_chunk = (out.len() + moov_box.len() + 8) as u32;
    let audio_chunk = video_chunk + mdat.len() as u32;
    let mut moov_patched = moov_box;
    let mut seen = 0usize;
    let mut search = 0usize;
    while let Some(rel) = find_box(&moov_patched[search..], b"stco") {
        let box_at = search + rel;
        let size = u32::from_be_bytes(moov_patched[box_at..box_at + 4].try_into().ok()?) as usize;
        let at = box_at + 16;
        if at + 4 <= moov_patched.len() {
            let value = if seen == 0 { video_chunk } else { audio_chunk };
            moov_patched[at..at + 4].copy_from_slice(&value.to_be_bytes());
        }
        seen += 1;
        if size < 8 {
            break;
        }
        search = box_at + size;
    }
    let _ = audio_at;
    out.extend(moov_patched);
    out.extend(box_bytes(b"mdat", &mdat_body));
    Some(out)
}

fn mux_mp4(samples: &[Vec<u8>], sps: &[u8], pps: &[u8], width: usize, height: usize, fps_num: u32, fps_den: u32) -> Vec<u8> {
    let mut mdat = Vec::new();
    let mut sizes = Vec::new();
    for s in samples {
        sizes.push(s.len() as u32);
        mdat.extend_from_slice(s);
    }
    let timescale = fps_num;
    let delta = fps_den;
    let duration = delta * samples.len() as u32;
    let mut avcc = vec![1, sps[1], sps[2], sps[3], 0xff, 0xe1];
    let sps_e = escape_nal(sps);
    let mut pps_e = escape_nal(pps);
    if pps_e.last() == Some(&0x80) {
        pps_e.push(0);
    }
    avcc.extend_from_slice(&(sps_e.len() as u16).to_be_bytes());
    avcc.extend_from_slice(&sps_e);
    avcc.push(1);
    avcc.extend_from_slice(&(pps_e.len() as u16).to_be_bytes());
    avcc.extend_from_slice(&pps_e);

    let mut stsd_body = Vec::new();
    stsd_body.extend_from_slice(&[0, 0, 0, 0, 0, 0, 0, 1]);
    let mut avc1 = Vec::new();
    avc1.extend_from_slice(&[0; 6]);
    avc1.extend_from_slice(&1u16.to_be_bytes());
    avc1.extend_from_slice(&[0; 16]);
    avc1.extend_from_slice(&(width as u16).to_be_bytes());
    avc1.extend_from_slice(&(height as u16).to_be_bytes());
    avc1.extend_from_slice(&0x00480000u32.to_be_bytes());
    avc1.extend_from_slice(&0x00480000u32.to_be_bytes());
    avc1.extend_from_slice(&0u32.to_be_bytes());
    avc1.extend_from_slice(&1u16.to_be_bytes());
    avc1.extend_from_slice(&[0; 32]);
    avc1.extend_from_slice(&0x0018u16.to_be_bytes());
    avc1.extend_from_slice(&(-1i16).to_be_bytes());
    avc1.extend(box_bytes(b"avcC", &avcc));
    stsd_body.extend(box_bytes(b"avc1", &avc1));

    let mut stts = vec![0, 0, 0, 0];
    stts.extend_from_slice(&1u32.to_be_bytes());
    stts.extend_from_slice(&(samples.len() as u32).to_be_bytes());
    stts.extend_from_slice(&delta.to_be_bytes());
    let mut stsc = vec![0, 0, 0, 0];
    stsc.extend_from_slice(&1u32.to_be_bytes());
    stsc.extend_from_slice(&1u32.to_be_bytes());
    stsc.extend_from_slice(&(samples.len() as u32).to_be_bytes());
    stsc.extend_from_slice(&1u32.to_be_bytes());
    let mut stsz = vec![0, 0, 0, 0];
    stsz.extend_from_slice(&0u32.to_be_bytes());
    stsz.extend_from_slice(&(samples.len() as u32).to_be_bytes());
    for s in &sizes {
        stsz.extend_from_slice(&s.to_be_bytes());
    }
    let mut stco_placeholder = vec![0, 0, 0, 0];
    stco_placeholder.extend_from_slice(&1u32.to_be_bytes());
    stco_placeholder.extend_from_slice(&0u32.to_be_bytes());
    let mut stss = vec![0, 0, 0, 0];
    stss.extend_from_slice(&(samples.len() as u32).to_be_bytes());
    for i in 1..=samples.len() {
        stss.extend_from_slice(&(i as u32).to_be_bytes());
    }

    let stbl = concat_boxes(&[
        box_bytes(b"stsd", &stsd_body),
        box_bytes(b"stts", &stts),
        box_bytes(b"stsc", &stsc),
        box_bytes(b"stsz", &stsz),
        box_bytes(b"stco", &stco_placeholder),
        box_bytes(b"stss", &stss),
    ]);
    let mut vmhd = vec![0, 0, 0, 1];
    vmhd.extend_from_slice(&[0; 8]);
    let mut dref = vec![0, 0, 0, 0];
    dref.extend_from_slice(&1u32.to_be_bytes());
    dref.extend(box_bytes(b"url ", &[0, 0, 0, 1]));
    let dinf = box_bytes(b"dinf", &box_bytes(b"dref", &dref));
    let minf = concat_boxes(&[box_bytes(b"vmhd", &vmhd), dinf, box_bytes(b"stbl", &stbl)]);
    let mut mdhd = vec![0, 0, 0, 0];
    mdhd.extend_from_slice(&0u32.to_be_bytes());
    mdhd.extend_from_slice(&0u32.to_be_bytes());
    mdhd.extend_from_slice(&timescale.to_be_bytes());
    mdhd.extend_from_slice(&duration.to_be_bytes());
    mdhd.extend_from_slice(&0x55c4u16.to_be_bytes());
    mdhd.extend_from_slice(&0u16.to_be_bytes());
    let mut hdlr = vec![0, 0, 0, 0];
    hdlr.extend_from_slice(&0u32.to_be_bytes());
    hdlr.extend_from_slice(b"vide");
    hdlr.extend_from_slice(&[0; 12]);
    hdlr.extend_from_slice(b"VideoHandler\0");
    let mdia = concat_boxes(&[box_bytes(b"mdhd", &mdhd), box_bytes(b"hdlr", &hdlr), box_bytes(b"minf", &minf)]);
    let mut tkhd = vec![0, 0, 0, 7];
    tkhd.extend_from_slice(&0u32.to_be_bytes());
    tkhd.extend_from_slice(&0u32.to_be_bytes());
    tkhd.extend_from_slice(&1u32.to_be_bytes());
    tkhd.extend_from_slice(&0u32.to_be_bytes());
    tkhd.extend_from_slice(&duration.to_be_bytes());
    tkhd.extend_from_slice(&[0; 8]);
    tkhd.extend_from_slice(&0u16.to_be_bytes());
    tkhd.extend_from_slice(&0u16.to_be_bytes());
    tkhd.extend_from_slice(&0u16.to_be_bytes());
    tkhd.extend_from_slice(&0u16.to_be_bytes());
    for v in [0x00010000u32, 0, 0, 0, 0x00010000, 0, 0, 0, 0x40000000] {
        tkhd.extend_from_slice(&v.to_be_bytes());
    }
    tkhd.extend_from_slice(&((width as u32) << 16).to_be_bytes());
    tkhd.extend_from_slice(&((height as u32) << 16).to_be_bytes());
    let trak = box_bytes(b"trak", &concat_boxes(&[box_bytes(b"tkhd", &tkhd), box_bytes(b"mdia", &mdia)]));
    let mut mvhd = vec![0, 0, 0, 0];
    mvhd.extend_from_slice(&0u32.to_be_bytes());
    mvhd.extend_from_slice(&0u32.to_be_bytes());
    mvhd.extend_from_slice(&timescale.to_be_bytes());
    mvhd.extend_from_slice(&duration.to_be_bytes());
    mvhd.extend_from_slice(&0x00010000u32.to_be_bytes());
    mvhd.extend_from_slice(&0x0100u16.to_be_bytes());
    mvhd.extend_from_slice(&[0; 10]);
    for v in [0x00010000u32, 0, 0, 0, 0x00010000, 0, 0, 0, 0x40000000] {
        mvhd.extend_from_slice(&v.to_be_bytes());
    }
    mvhd.extend_from_slice(&[0; 24]);
    mvhd.extend_from_slice(&2u32.to_be_bytes());
    let mut moov_body = concat_boxes(&[box_bytes(b"mvhd", &mvhd), trak]);
    let ftyp = box_bytes(b"ftyp", b"isom\0\0\0\x01isomavc1");
    let mdat_box = box_bytes(b"mdat", &mdat);
    let chunk_offset = (ftyp.len() + 8 + moov_body.len() + 8) as u32;
    if let Some(pos) = find_box(&moov_body, b"stco") {
        let at = pos + 16; // header 8 + version/flags 4 + count 4
        moov_body[at..at + 4].copy_from_slice(&chunk_offset.to_be_bytes());
    }
    let mut out = Vec::new();
    out.extend(ftyp);
    out.extend(box_bytes(b"moov", &moov_body));
    out.extend(mdat_box);
    out
}

fn box_bytes(kind: &[u8; 4], body: &[u8]) -> Vec<u8> {
    let mut o = Vec::with_capacity(8 + body.len());
    o.extend_from_slice(&((8 + body.len()) as u32).to_be_bytes());
    o.extend_from_slice(kind);
    o.extend_from_slice(body);
    o
}

fn concat_boxes(parts: &[Vec<u8>]) -> Vec<u8> {
    let mut o = Vec::new();
    for p in parts {
        o.extend_from_slice(p);
    }
    o
}

fn find_box(data: &[u8], kind: &[u8; 4]) -> Option<usize> {
    let mut at = 0usize;
    while at + 8 <= data.len() {
        let size = u32::from_be_bytes(data[at..at + 4].try_into().ok()?) as usize;
        if size < 8 || at + size > data.len() {
            return None;
        }
        if &data[at + 4..at + 8] == kind {
            return Some(at);
        }
        if let Some(inner) = find_box(&data[at + 8..at + size], kind) {
            return Some(at + 8 + inner);
        }
        at += size;
    }
    None
}

// coeff_token tables indexed [total][trailing], trailing 0..3
const COEFF_LEN: [[[u8; 4]; 17]; 3] = [
    [
        [1, 0, 0, 0], [6, 2, 0, 0], [8, 6, 3, 0], [9, 8, 7, 5], [10, 9, 8, 6],
        [11, 10, 9, 7], [13, 11, 10, 8], [13, 13, 11, 9], [13, 13, 13, 10], [14, 14, 13, 11],
        [14, 14, 14, 13], [15, 15, 14, 14], [15, 15, 15, 14], [16, 15, 15, 15], [16, 16, 16, 15],
        [16, 16, 16, 16], [16, 16, 16, 16],
    ],
    [
        [2, 0, 0, 0], [6, 2, 0, 0], [6, 5, 3, 0], [7, 6, 6, 4], [8, 6, 6, 4],
        [8, 7, 7, 5], [9, 8, 8, 6], [11, 9, 9, 6], [11, 11, 11, 7], [12, 11, 11, 9],
        [12, 12, 12, 11], [12, 12, 12, 11], [13, 13, 13, 12], [13, 13, 13, 13], [13, 14, 13, 13],
        [14, 14, 14, 13], [14, 14, 14, 14],
    ],
    [
        [4, 0, 0, 0], [6, 4, 0, 0], [6, 5, 4, 0], [6, 5, 5, 4], [7, 5, 5, 4],
        [7, 5, 5, 4], [7, 6, 6, 4], [7, 6, 6, 4], [8, 7, 7, 5], [8, 8, 7, 6],
        [9, 8, 8, 7], [9, 9, 8, 8], [9, 9, 9, 8], [10, 9, 9, 9], [10, 10, 10, 10],
        [10, 10, 10, 10], [10, 10, 10, 10],
    ],
];
const COEFF_BITS: [[[u8; 4]; 17]; 3] = [
    [
        [1, 0, 0, 0], [5, 1, 0, 0], [7, 4, 1, 0], [7, 6, 5, 3], [7, 6, 5, 3],
        [7, 6, 5, 4], [15, 6, 5, 4], [11, 14, 5, 4], [8, 10, 13, 4], [15, 14, 9, 4],
        [11, 10, 13, 12], [15, 14, 9, 12], [11, 10, 13, 8], [15, 1, 9, 12], [11, 14, 13, 8],
        [7, 10, 9, 12], [4, 6, 5, 8],
    ],
    [
        [3, 0, 0, 0], [11, 2, 0, 0], [7, 7, 3, 0], [7, 10, 9, 5], [7, 6, 5, 4],
        [4, 6, 5, 6], [7, 6, 5, 8], [15, 6, 5, 4], [11, 14, 13, 4], [15, 10, 9, 4],
        [11, 14, 13, 12], [8, 10, 9, 8], [15, 14, 13, 12], [11, 10, 9, 12], [7, 11, 6, 8],
        [9, 8, 10, 1], [7, 6, 5, 4],
    ],
    [
        [15, 0, 0, 0], [15, 14, 0, 0], [11, 15, 13, 0], [8, 12, 14, 12], [15, 10, 11, 11],
        [11, 8, 9, 10], [9, 14, 13, 9], [8, 10, 9, 8], [15, 14, 13, 13], [11, 14, 10, 12],
        [15, 10, 13, 12], [11, 14, 9, 12], [8, 10, 13, 8], [13, 7, 9, 12], [9, 12, 11, 10],
        [5, 8, 7, 6], [1, 4, 3, 2],
    ],
];
const CHROMA_DC_LEN: [[u8; 4]; 5] = [[2, 0, 0, 0], [6, 1, 0, 0], [6, 6, 3, 0], [6, 7, 7, 6], [6, 8, 8, 7]];
const CHROMA_DC_BITS: [[u8; 4]; 5] = [[1, 0, 0, 0], [7, 1, 0, 0], [4, 6, 1, 0], [3, 3, 2, 5], [2, 3, 2, 0]];
const TZ_LEN: [[u8; 16]; 15] = [
    [1, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 9],
    [3, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 6, 6, 6, 6, 0],
    [4, 3, 3, 3, 4, 4, 3, 3, 4, 5, 5, 6, 5, 6, 0, 0],
    [5, 3, 4, 4, 3, 3, 3, 4, 3, 4, 5, 5, 5, 0, 0, 0],
    [4, 4, 4, 3, 3, 3, 3, 3, 4, 5, 4, 5, 0, 0, 0, 0],
    [6, 5, 3, 3, 3, 3, 3, 3, 4, 3, 6, 0, 0, 0, 0, 0],
    [6, 5, 3, 3, 3, 2, 3, 4, 3, 6, 0, 0, 0, 0, 0, 0],
    [6, 4, 5, 3, 2, 2, 3, 3, 6, 0, 0, 0, 0, 0, 0, 0],
    [6, 6, 4, 2, 2, 3, 2, 5, 0, 0, 0, 0, 0, 0, 0, 0],
    [5, 5, 3, 2, 2, 2, 4, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [4, 4, 3, 3, 1, 3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [4, 4, 2, 1, 3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [3, 3, 1, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [2, 2, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
];
const TZ_BITS: [[u8; 16]; 15] = [
    [1, 3, 2, 3, 2, 3, 2, 3, 2, 3, 2, 3, 2, 3, 2, 1],
    [7, 6, 5, 4, 3, 5, 4, 3, 2, 3, 2, 3, 2, 1, 0, 0],
    [5, 7, 6, 5, 4, 3, 4, 3, 2, 3, 2, 1, 1, 0, 0, 0],
    [3, 7, 5, 4, 6, 5, 4, 3, 3, 2, 2, 1, 0, 0, 0, 0],
    [5, 4, 3, 7, 6, 5, 4, 3, 2, 1, 1, 0, 0, 0, 0, 0],
    [1, 1, 7, 6, 5, 4, 3, 2, 1, 1, 0, 0, 0, 0, 0, 0],
    [1, 1, 5, 4, 3, 3, 2, 1, 1, 0, 0, 0, 0, 0, 0, 0],
    [1, 1, 1, 3, 3, 2, 2, 1, 0, 0, 0, 0, 0, 0, 0, 0],
    [1, 0, 1, 3, 2, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0],
    [1, 0, 1, 3, 2, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [0, 1, 1, 2, 1, 3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [0, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [0, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [0, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
];
const CDC_TZ_LEN: [[u8; 4]; 3] = [[1, 2, 3, 3], [1, 2, 2, 0], [1, 1, 0, 0]];
const CDC_TZ_BITS: [[u8; 4]; 3] = [[1, 1, 1, 0], [1, 1, 0, 0], [1, 0, 0, 0]];
const RUN_LEN: [[u8; 16]; 7] = [
    [1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [1, 2, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [2, 2, 2, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [2, 2, 2, 3, 3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [2, 2, 3, 3, 3, 3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [2, 3, 3, 3, 3, 3, 3, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [3, 3, 3, 3, 3, 3, 3, 4, 5, 6, 7, 8, 9, 10, 11, 0],
];
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pack_bench_video() {
        let data = std::fs::read("/tmp/borr-mixed-bench/src/video.mp4").unwrap();
        let packed = pack(&data).expect("pack");
        eprintln!("video packet {}", packed.len());
        let restored = unpack(&packed).expect("unpack");
        std::fs::write("/tmp/reel-out.mp4", &restored).unwrap();
        eprintln!("video restored {}", restored.len());
        assert_eq!(restored, data);
    }
}

#[cfg(test)]
mod pred_tests {
    use super::*;

    #[test]
    fn coder_roundtrip() {
        let mut enc = RangeEnc::new();
        let mut model = Model::new(256);
        let symbols: Vec<usize> = (0..5000).map(|i| (i * 37) % 256).collect();
        for symbol in &symbols {
            enc.symbol(&mut model, *symbol);
        }
        let bytes = enc.finish();
        let mut dec = RangeDec::new(&bytes).unwrap();
        let mut model = Model::new(256);
        for symbol in &symbols {
            assert_eq!(dec.symbol(&mut model), Some(*symbol));
        }
    }

    #[test]
    fn decode_sample_mp4() {
        let data = std::fs::read("/tmp/borr-mixed-bench/src/file_example_MP4_1280_10MG.mp4").unwrap();
        eprintln!("profile {:?}", crate::h264::mp4_profile_idc(&data));
        let video = crate::h264::decode_mp4(&data);
        assert!(video.is_some(), "decode failed");
        let video = video.unwrap();
        assert_eq!(video.frames.len(), 901);
        assert_eq!(video.frames[0].y.len(), video.width * video.height);
        assert_eq!(video.frames[0].u.len(), (video.width / 2) * (video.height / 2));
    }
}

const RUN_BITS: [[u8; 16]; 7] = [
    [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [3, 2, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [3, 2, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [3, 2, 3, 2, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [3, 0, 1, 3, 2, 5, 4, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [7, 6, 5, 4, 3, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0],
];
