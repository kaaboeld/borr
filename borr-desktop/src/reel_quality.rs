//! Lossy video packets. Quality is chosen at pack time; unpack follows the packet.

use crate::h264::Frame;

const MAGIC: &[u8; 4] = b"VQL1";
const VERSION: u8 = 1;
const GOP: usize = 30;
const SEARCH: i32 = 16;

pub fn is_archive(data: &[u8]) -> bool {
    data.len() >= 5 && data.starts_with(MAGIC) && data[4] == VERSION
}

pub fn params_for_level(level: u8) -> Option<(i32, u32)> {
    Some(match level {
        1 => (6, 0),
        2 => (8, 256),
        3 => (12, 1024),
        4 => (14, 2048),
        5 => (16, 4096),
        6 => (20, 4096),
        7 => (24, 6144),
        8 => (28, 8192),
        9 => (32, 12288),
        _ => return None,
    })
}

pub fn pack(data: &[u8], level: u8) -> Option<Vec<u8>> {
    let (qbase, skip_sad) = params_for_level(level)?;
    let video = crate::h264::decode_mp4(data)?;
    if video.frames.is_empty()
        || video.width < 16
        || video.height < 16
        || video.width % 16 != 0
        || video.height % 16 != 0
        || video.width > u16::MAX as usize
        || video.height > u16::MAX as usize
    {
        return None;
    }
    let (fps_num, fps_den) = read_timing(data, video.frames.len()).unwrap_or((30, 1));
    if fps_num == 0 || fps_den == 0 {
        return None;
    }
    let tokens = encode_video(&video.frames, video.width, video.height, qbase, skip_sad)?;
    let packed = super::deflate_stored(&tokens);
    let audio = super::extract_aac(data);
    let mut out = Vec::with_capacity(packed.len() + 64);
    out.extend_from_slice(MAGIC);
    out.push(VERSION);
    out.extend_from_slice(&(video.width as u16).to_be_bytes());
    out.extend_from_slice(&(video.height as u16).to_be_bytes());
    out.push(qbase as u8);
    out.extend_from_slice(&skip_sad.to_be_bytes());
    out.extend_from_slice(&fps_num.to_be_bytes());
    out.extend_from_slice(&fps_den.to_be_bytes());
    out.extend_from_slice(&(video.frames.len() as u32).to_be_bytes());
    out.extend_from_slice(&(packed.len() as u32).to_be_bytes());
    out.extend_from_slice(&packed);
    write_audio(&mut out, audio.as_ref());
    Some(out)
}

pub fn unpack(data: &[u8]) -> Option<Vec<u8>> {
    if !is_archive(data) {
        return None;
    }
    let width = u16::from_be_bytes(data.get(5..7)?.try_into().ok()?) as usize;
    let height = u16::from_be_bytes(data.get(7..9)?.try_into().ok()?) as usize;
    let qbase = *data.get(9)? as i32;
    let skip_sad = u32::from_be_bytes(data.get(10..14)?.try_into().ok()?);
    let fps_num = u32::from_be_bytes(data.get(14..18)?.try_into().ok()?);
    let fps_den = u32::from_be_bytes(data.get(18..22)?.try_into().ok()?);
    let frames = u32::from_be_bytes(data.get(22..26)?.try_into().ok()?) as usize;
    let blob_len = u32::from_be_bytes(data.get(26..30)?.try_into().ok()?) as usize;
    let blob = data.get(30..30 + blob_len)?;
    if width < 16
        || height < 16
        || width % 16 != 0
        || height % 16 != 0
        || frames == 0
        || fps_num == 0
        || fps_den == 0
        || qbase <= 0
    {
        return None;
    }
    let _ = skip_sad;
    let tokens = super::inflate_stored(blob)?;
    let pics = decode_video(&tokens, width, height, frames, qbase)?;
    let mut at = 30 + blob_len;
    let audio = read_audio(data, &mut at)?;
    if at != data.len() {
        return None;
    }
    super::with_writer_qp(28, || {
        super::encode_mp4_av(&pics, width, height, fps_num, fps_den, audio.as_ref())
    })
}

fn read_timing(data: &[u8], frames: usize) -> Option<(u32, u32)> {
    let moov = super::find_box_body_local(data, b"moov")?;
    let mut found = None;
    super::walk(moov, 0, moov.len(), &mut |kind, body| {
        if kind == b"trak" && found.is_none() {
            let hdlr = super::find_box_body_local(body, b"hdlr");
            let mdhd = super::find_box_body_local(body, b"mdhd");
            if let (Some(hdlr), Some(mdhd)) = (hdlr, mdhd) {
                if hdlr.get(8..12) == Some(b"vide") && mdhd.len() >= 24 {
                    let version = mdhd[0];
                    let scale = if version == 1 && mdhd.len() >= 32 {
                        u32::from_be_bytes(mdhd[20..24].try_into().unwrap())
                    } else {
                        u32::from_be_bytes(mdhd[12..16].try_into().unwrap())
                    };
                    let mut delta = None;
                    if let Some(stts) = super::find_box_body_local(body, b"stts") {
                        if stts.len() >= 16 {
                            let entries = u32::from_be_bytes(stts[4..8].try_into().unwrap());
                            let count = u32::from_be_bytes(stts[8..12].try_into().unwrap());
                            let sample_delta = u32::from_be_bytes(stts[12..16].try_into().unwrap());
                            if entries == 1 && sample_delta > 0 && (count as usize == frames || frames == 0) {
                                delta = Some(sample_delta);
                            }
                        }
                    }
                    let delta = delta.or_else(|| super::read_fps(data, frames).map(|(_, den)| den));
                    if let Some(delta) = delta {
                        if scale > 0 && delta > 0 {
                            found = Some((scale, delta));
                        }
                    }
                }
            }
        }
        Some(())
    })?;
    found
}

fn write_audio(out: &mut Vec<u8>, audio: Option<&super::AacTrack>) {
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
}

fn read_audio(data: &[u8], at: &mut usize) -> Option<Option<super::AacTrack>> {
    let flag = *data.get(*at)?;
    *at += 1;
    if flag == 0 {
        return Some(None);
    }
    if flag != 1 {
        return None;
    }
    let timescale = u32::from_be_bytes(data.get(*at..*at + 4)?.try_into().ok()?);
    *at += 4;
    let channels = u16::from_be_bytes(data.get(*at..*at + 2)?.try_into().ok()?);
    *at += 2;
    let config_len = u16::from_be_bytes(data.get(*at..*at + 2)?.try_into().ok()?) as usize;
    *at += 2;
    let config = data.get(*at..*at + config_len)?.to_vec();
    *at += config_len;
    let count = u32::from_be_bytes(data.get(*at..*at + 4)?.try_into().ok()?) as usize;
    *at += 4;
    let mut samples = Vec::with_capacity(count);
    for _ in 0..count {
        let size = u32::from_be_bytes(data.get(*at..*at + 4)?.try_into().ok()?) as usize;
        *at += 4;
        samples.push(data.get(*at..*at + size)?.to_vec());
        *at += size;
    }
    Some(Some(super::AacTrack {
        timescale,
        channels,
        config,
        samples,
    }))
}

fn encode_video(frames: &[Frame], width: usize, height: usize, qbase: i32, skip_sad: u32) -> Option<Vec<u8>> {
    let mut tokens = Vec::new();
    let mut prev: Option<Frame> = None;
    for (index, frame) in frames.iter().enumerate() {
        if frame.y.len() != width * height
            || frame.u.len() != (width / 2) * (height / 2)
            || frame.v.len() != frame.u.len()
        {
            return None;
        }
        let recon = if index % GOP == 0 || prev.is_none() {
            encode_intra(&mut tokens, frame, width, height, qbase)
        } else {
            let prev = prev.as_ref().unwrap();
            encode_inter(&mut tokens, frame, prev, width, height, qbase, skip_sad)
        };
        prev = Some(recon);
    }
    Some(tokens)
}

fn decode_video(tokens: &[u8], width: usize, height: usize, frames: usize, qbase: i32) -> Option<Vec<Frame>> {
    let mut reader = Reader { data: tokens, at: 0 };
    let mut pics = Vec::with_capacity(frames);
    let mut prev: Option<Frame> = None;
    for index in 0..frames {
        let recon = if index % GOP == 0 || prev.is_none() {
            decode_intra(&mut reader, width, height, qbase)?
        } else {
            decode_inter(&mut reader, prev.as_ref().unwrap(), width, height, qbase)?
        };
        prev = Some(recon.clone());
        pics.push(recon);
    }
    if reader.at != tokens.len() {
        return None;
    }
    Some(pics)
}

fn encode_intra(tokens: &mut Vec<u8>, frame: &Frame, width: usize, height: usize, qbase: i32) -> Frame {
    Frame {
        y: encode_intra_plane(tokens, &frame.y, width, height, qbase),
        u: encode_intra_plane(tokens, &frame.u, width / 2, height / 2, qbase + 1),
        v: encode_intra_plane(tokens, &frame.v, width / 2, height / 2, qbase + 1),
    }
}

fn encode_intra_plane(tokens: &mut Vec<u8>, src: &[u8], width: usize, height: usize, qbase: i32) -> Vec<u8> {
    let mut recon = vec![0u8; width * height];
    for by in (0..height).step_by(8) {
        for bx in (0..width).step_by(8) {
            let pred = block_pred(&recon, width, height, bx, by);
            let mut block = [0i32; 64];
            for y in 0..8 {
                for x in 0..8 {
                    let px = (bx + x).min(width - 1);
                    let py = (by + y).min(height - 1);
                    block[y * 8 + x] = src[py * width + px] as i32 - pred;
                }
            }
            let q = quant_block(&block, qbase, true);
            write_block(tokens, &q);
            let rec = dequant_idct(&q, qbase, true);
            for y in 0..8 {
                for x in 0..8 {
                    let px = bx + x;
                    let py = by + y;
                    if px < width && py < height {
                        recon[py * width + px] = clip(pred + rec[y * 8 + x]);
                    }
                }
            }
        }
    }
    recon
}

fn decode_intra(reader: &mut Reader<'_>, width: usize, height: usize, qbase: i32) -> Option<Frame> {
    Some(Frame {
        y: decode_intra_plane(reader, width, height, qbase)?,
        u: decode_intra_plane(reader, width / 2, height / 2, qbase + 1)?,
        v: decode_intra_plane(reader, width / 2, height / 2, qbase + 1)?,
    })
}

fn decode_intra_plane(reader: &mut Reader<'_>, width: usize, height: usize, qbase: i32) -> Option<Vec<u8>> {
    let mut recon = vec![0u8; width * height];
    for by in (0..height).step_by(8) {
        for bx in (0..width).step_by(8) {
            let pred = block_pred(&recon, width, height, bx, by);
            let q = read_block(reader)?;
            let rec = dequant_idct(&q, qbase, true);
            for y in 0..8 {
                for x in 0..8 {
                    let px = bx + x;
                    let py = by + y;
                    if px < width && py < height {
                        recon[py * width + px] = clip(pred + rec[y * 8 + x]);
                    }
                }
            }
        }
    }
    Some(recon)
}

fn encode_inter(
    tokens: &mut Vec<u8>,
    frame: &Frame,
    prev: &Frame,
    width: usize,
    height: usize,
    qbase: i32,
    skip_sad: u32,
) -> Frame {
    let mut recon = prev.clone();
    for by in (0..height).step_by(16) {
        for bx in (0..width).step_by(16) {
            let (dx, dy) = best_mv(&frame.y, &prev.y, width, height, bx, by);
            if skip_sad > 0 && mb_sad(&frame.y, &prev.y, width, height, bx, by, dx, dy) <= skip_sad {
                tokens.push(0);
                tokens.push((dx + SEARCH) as u8);
                tokens.push((dy + SEARCH) as u8);
                copy_mb(&mut recon.y, &prev.y, width, height, bx, by, dx, dy, 16);
                copy_mb(&mut recon.u, &prev.u, width / 2, height / 2, bx / 2, by / 2, dx / 2, dy / 2, 8);
                copy_mb(&mut recon.v, &prev.v, width / 2, height / 2, bx / 2, by / 2, dx / 2, dy / 2, 8);
                continue;
            }
            tokens.push(1);
            tokens.push((dx + SEARCH) as u8);
            tokens.push((dy + SEARCH) as u8);
            for oy in [0usize, 8] {
                for ox in [0usize, 8] {
                    code_inter_block(
                        tokens,
                        &mut recon.y,
                        &frame.y,
                        &prev.y,
                        width,
                        height,
                        bx + ox,
                        by + oy,
                        dx,
                        dy,
                        qbase,
                    );
                }
            }
            code_inter_block(
                tokens,
                &mut recon.u,
                &frame.u,
                &prev.u,
                width / 2,
                height / 2,
                bx / 2,
                by / 2,
                dx / 2,
                dy / 2,
                qbase + 1,
            );
            code_inter_block(
                tokens,
                &mut recon.v,
                &frame.v,
                &prev.v,
                width / 2,
                height / 2,
                bx / 2,
                by / 2,
                dx / 2,
                dy / 2,
                qbase + 1,
            );
        }
    }
    recon
}

fn decode_inter(reader: &mut Reader<'_>, prev: &Frame, width: usize, height: usize, qbase: i32) -> Option<Frame> {
    let mut recon = prev.clone();
    for by in (0..height).step_by(16) {
        for bx in (0..width).step_by(16) {
            let flag = reader.u8()?;
            let dx = reader.u8()? as i32 - SEARCH;
            let dy = reader.u8()? as i32 - SEARCH;
            if !(-SEARCH..=SEARCH).contains(&dx) || !(-SEARCH..=SEARCH).contains(&dy) {
                return None;
            }
            if flag == 0 {
                copy_mb(&mut recon.y, &prev.y, width, height, bx, by, dx, dy, 16);
                copy_mb(&mut recon.u, &prev.u, width / 2, height / 2, bx / 2, by / 2, dx / 2, dy / 2, 8);
                copy_mb(&mut recon.v, &prev.v, width / 2, height / 2, bx / 2, by / 2, dx / 2, dy / 2, 8);
                continue;
            }
            if flag != 1 {
                return None;
            }
            for oy in [0usize, 8] {
                for ox in [0usize, 8] {
                    decode_inter_block(reader, &mut recon.y, &prev.y, width, height, bx + ox, by + oy, dx, dy, qbase)?;
                }
            }
            decode_inter_block(
                reader,
                &mut recon.u,
                &prev.u,
                width / 2,
                height / 2,
                bx / 2,
                by / 2,
                dx / 2,
                dy / 2,
                qbase + 1,
            )?;
            decode_inter_block(
                reader,
                &mut recon.v,
                &prev.v,
                width / 2,
                height / 2,
                bx / 2,
                by / 2,
                dx / 2,
                dy / 2,
                qbase + 1,
            )?;
        }
    }
    Some(recon)
}

fn code_inter_block(
    tokens: &mut Vec<u8>,
    recon: &mut [u8],
    src: &[u8],
    refer: &[u8],
    width: usize,
    height: usize,
    bx: usize,
    by: usize,
    dx: i32,
    dy: i32,
    qbase: i32,
) {
    let mut block = [0i32; 64];
    for y in 0..8 {
        for x in 0..8 {
            let px = (bx + x).min(width - 1);
            let py = (by + y).min(height - 1);
            let pred = sample(refer, width, height, px as i32 + dx, py as i32 + dy);
            block[y * 8 + x] = src[py * width + px] as i32 - pred;
        }
    }
    let q = quant_block(&block, qbase, false);
    if q.iter().all(|v| *v == 0) {
        tokens.push(0);
        for y in 0..8 {
            for x in 0..8 {
                let px = bx + x;
                let py = by + y;
                if px < width && py < height {
                    recon[py * width + px] = sample(refer, width, height, px as i32 + dx, py as i32 + dy) as u8;
                }
            }
        }
        return;
    }
    tokens.push(1);
    write_block(tokens, &q);
    let rec = dequant_idct(&q, qbase, false);
    for y in 0..8 {
        for x in 0..8 {
            let px = bx + x;
            let py = by + y;
            if px < width && py < height {
                let pred = sample(refer, width, height, px as i32 + dx, py as i32 + dy);
                recon[py * width + px] = clip(pred + rec[y * 8 + x]);
            }
        }
    }
}

fn decode_inter_block(
    reader: &mut Reader<'_>,
    recon: &mut [u8],
    refer: &[u8],
    width: usize,
    height: usize,
    bx: usize,
    by: usize,
    dx: i32,
    dy: i32,
    qbase: i32,
) -> Option<()> {
    let flag = reader.u8()?;
    if flag == 0 {
        for y in 0..8 {
            for x in 0..8 {
                let px = bx + x;
                let py = by + y;
                if px < width && py < height {
                    recon[py * width + px] = sample(refer, width, height, px as i32 + dx, py as i32 + dy) as u8;
                }
            }
        }
        return Some(());
    }
    if flag != 1 {
        return None;
    }
    let q = read_block(reader)?;
    let rec = dequant_idct(&q, qbase, false);
    for y in 0..8 {
        for x in 0..8 {
            let px = bx + x;
            let py = by + y;
            if px < width && py < height {
                let pred = sample(refer, width, height, px as i32 + dx, py as i32 + dy);
                recon[py * width + px] = clip(pred + rec[y * 8 + x]);
            }
        }
    }
    Some(())
}

fn mb_sad(src: &[u8], refer: &[u8], width: usize, height: usize, bx: usize, by: usize, dx: i32, dy: i32) -> u32 {
    let mut sad = 0u32;
    for y in 0..16 {
        for x in 0..16 {
            let sx = (bx + x).min(width - 1);
            let sy = (by + y).min(height - 1);
            let pred = sample(refer, width, height, sx as i32 + dx, sy as i32 + dy);
            sad += src[sy * width + sx].abs_diff(pred as u8) as u32;
        }
    }
    sad
}

fn copy_mb(
    recon: &mut [u8],
    refer: &[u8],
    width: usize,
    height: usize,
    bx: usize,
    by: usize,
    dx: i32,
    dy: i32,
    size: usize,
) {
    for y in 0..size {
        for x in 0..size {
            let px = bx + x;
            let py = by + y;
            if px < width && py < height {
                recon[py * width + px] = sample(refer, width, height, px as i32 + dx, py as i32 + dy) as u8;
            }
        }
    }
}

fn best_mv(src: &[u8], refer: &[u8], width: usize, height: usize, bx: usize, by: usize) -> (i32, i32) {
    let mut best = (0, 0);
    let mut best_sad = u32::MAX;
    for dy in -SEARCH..=SEARCH {
        for dx in -SEARCH..=SEARCH {
            let mut sad = 0u32;
            for y in (0..16).step_by(2) {
                for x in (0..16).step_by(2) {
                    let sx = (bx + x).min(width - 1);
                    let sy = (by + y).min(height - 1);
                    let pred = sample(refer, width, height, sx as i32 + dx, sy as i32 + dy);
                    sad += src[sy * width + sx].abs_diff(pred as u8) as u32;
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

fn block_pred(recon: &[u8], width: usize, height: usize, bx: usize, by: usize) -> i32 {
    let mut sum = 0i32;
    let mut n = 0i32;
    if bx > 0 {
        for y in 0..8 {
            let py = (by + y).min(height - 1);
            sum += recon[py * width + bx - 1] as i32;
            n += 1;
        }
    }
    if by > 0 {
        for x in 0..8 {
            let px = (bx + x).min(width - 1);
            sum += recon[(by - 1) * width + px] as i32;
            n += 1;
        }
    }
    if n == 0 {
        128
    } else {
        (sum + n / 2) / n
    }
}

fn sample(plane: &[u8], width: usize, height: usize, x: i32, y: i32) -> i32 {
    let x = x.clamp(0, width as i32 - 1) as usize;
    let y = y.clamp(0, height as i32 - 1) as usize;
    plane[y * width + x] as i32
}

fn quant_block(block: &[i32; 64], qbase: i32, intra: bool) -> [i32; 64] {
    let coeff = dct8(block);
    let mut out = [0i32; 64];
    for y in 0..8 {
        for x in 0..8 {
            let step = qstep(qbase, x, y, intra);
            out[y * 8 + x] = div_round(coeff[y * 8 + x], step);
        }
    }
    out
}

fn dequant_idct(q: &[i32; 64], qbase: i32, intra: bool) -> [i32; 64] {
    let mut coeff = [0i32; 64];
    for y in 0..8 {
        for x in 0..8 {
            let step = qstep(qbase, x, y, intra);
            coeff[y * 8 + x] = q[y * 8 + x] * step;
        }
    }
    idct8(&coeff)
}

fn qstep(qbase: i32, x: usize, y: usize, intra: bool) -> i32 {
    let freq = (x + y) as i32;
    let base = if intra { qbase } else { qbase + 1 };
    (base + freq * (base / 2).max(1)).max(1)
}

fn dct8(block: &[i32; 64]) -> [i32; 64] {
    let mut out = [0i32; 64];
    for v in 0..8 {
        for u in 0..8 {
            let mut sum = 0f64;
            for y in 0..8 {
                for x in 0..8 {
                    sum += block[y * 8 + x] as f64
                        * ((2 * x + 1) as f64 * u as f64 * std::f64::consts::PI / 16.0).cos()
                        * ((2 * y + 1) as f64 * v as f64 * std::f64::consts::PI / 16.0).cos();
                }
            }
            let cu = if u == 0 { 1.0 / 2f64.sqrt() } else { 1.0 };
            let cv = if v == 0 { 1.0 / 2f64.sqrt() } else { 1.0 };
            out[v * 8 + u] = (0.25 * cu * cv * sum).round() as i32;
        }
    }
    out
}

fn idct8(coeff: &[i32; 64]) -> [i32; 64] {
    let mut out = [0i32; 64];
    for y in 0..8 {
        for x in 0..8 {
            let mut sum = 0f64;
            for v in 0..8 {
                for u in 0..8 {
                    let cu = if u == 0 { 1.0 / 2f64.sqrt() } else { 1.0 };
                    let cv = if v == 0 { 1.0 / 2f64.sqrt() } else { 1.0 };
                    sum += cu
                        * cv
                        * coeff[v * 8 + u] as f64
                        * ((2 * x + 1) as f64 * u as f64 * std::f64::consts::PI / 16.0).cos()
                        * ((2 * y + 1) as f64 * v as f64 * std::f64::consts::PI / 16.0).cos();
                }
            }
            out[y * 8 + x] = (0.25 * sum).round() as i32;
        }
    }
    out
}

fn write_block(tokens: &mut Vec<u8>, q: &[i32; 64]) {
    for value in q {
        tokens.extend_from_slice(&(*value as i16).to_le_bytes());
    }
}

fn read_block(reader: &mut Reader<'_>) -> Option<[i32; 64]> {
    let mut q = [0i32; 64];
    for slot in &mut q {
        *slot = reader.i16()? as i32;
    }
    Some(q)
}

fn clip(v: i32) -> u8 {
    v.clamp(0, 255) as u8
}

fn div_round(v: i32, d: i32) -> i32 {
    if v >= 0 {
        (v + d / 2) / d
    } else {
        -((-v + d / 2) / d)
    }
}

struct Reader<'a> {
    data: &'a [u8],
    at: usize,
}

impl<'a> Reader<'a> {
    fn u8(&mut self) -> Option<u8> {
        let value = *self.data.get(self.at)?;
        self.at += 1;
        Some(value)
    }

    fn i16(&mut self) -> Option<i16> {
        let bytes = self.data.get(self.at..self.at + 2)?;
        self.at += 2;
        Some(i16::from_le_bytes(bytes.try_into().ok()?))
    }
}
