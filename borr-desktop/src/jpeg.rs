//! JPEG prior. Marker segments, quantization tables, and DCT coefficients
//! rebuild the original scan bytes.

const MODE: u8 = 2;
const TAG: u8 = b'J';

pub fn pack(data: &[u8]) -> Option<Vec<u8>> {
    let parsed = parse(data)?;
    let mut frame = decode_frame(&parsed)?;
    let rebuilt = encode_file(&parsed, &frame)?;
    if rebuilt != data {
        return None;
    }
    let streams = split_coeffs(&frame)?;
    let mut out = vec![crate_kind(), MODE, TAG];
    out.extend_from_slice(&(parsed.quant.len() as u16).to_le_bytes());
    for table in &parsed.quant {
        out.push(table.id);
        out.push(table.prec);
        out.extend_from_slice(&table.values);
    }
    let skeleton = write_skeleton(&parsed)?;
    write_blob(&mut out, &skeleton);
    for stream in &streams {
        write_blob(&mut out, stream);
    }
    let _ = &mut frame;
    Some(out)
}

pub fn decode_pixels(data: &[u8]) -> Option<(u32, u32, u8, Vec<u8>)> {
    let parsed = parse(data)?;
    let frame = decode_frame(&parsed)?;
    frame_to_pixels(&parsed, &frame)
}

pub fn encode_rgb(pixels: &[u8], width: u16, height: u16, channels: u8, quality: u8) -> Option<Vec<u8>> {
    encode_baseline(pixels, width, height, channels, quality)
}

pub fn open(body: &[u8]) -> Option<Vec<u8>> {
    if body.len() < 4 || body[0] != MODE || body[1] != TAG {
        return None;
    }
    let mut at = 2usize;
    let quant_count = read_u16(body, &mut at)? as usize;
    let mut quant = Vec::new();
    for _ in 0..quant_count {
        let id = *body.get(at)?;
        let prec = *body.get(at + 1)?;
        at += 2;
        let n = if prec == 0 { 64 } else if prec == 1 { 128 } else { return None };
        let values = body.get(at..at + n)?.to_vec();
        at += n;
        quant.push(Quant { id, prec, values });
    }
    let skeleton = read_blob(body, &mut at)?;
    let mut streams = Vec::new();
    for _ in 0..3 {
        streams.push(read_blob(body, &mut at)?);
    }
    if at != body.len() {
        return None;
    }
    let parsed = parse_skeleton(&skeleton, quant)?;
    if parsed.quant.len() != quant_count {
        return None;
    }
    let frame = join_coeffs(&parsed, &streams)?;
    encode_file(&parsed, &frame)
}

fn crate_kind() -> u8 {
    2
}

struct Quant {
    id: u8,
    prec: u8,
    values: Vec<u8>,
}

struct Segment {
    marker: u8,
    payload: Vec<u8>,
}

struct Scan {
    payload: Vec<u8>,
    entropy: Vec<u8>,
}

struct Parsed {
    segments: Vec<Segment>,
    scans: Vec<Scan>,
    quant: Vec<Quant>,
}

struct Comp {
    id: u8,
    h: usize,
    v: usize,
    q: u8,
    bw: usize,
    bh: usize,
    blocks: Vec<[i16; 64]>,
}

struct Frame {
    width: usize,
    height: usize,
    progressive: bool,
    comps: Vec<Comp>,
    mcux: usize,
    mcuy: usize,
}

fn parse(data: &[u8]) -> Option<Parsed> {
    if data.len() < 4 || data[0] != 0xff || data[1] != 0xd8 {
        return None;
    }
    let mut at = 2usize;
    let mut segments = Vec::new();
    let mut scans = Vec::new();
    let mut quant = Vec::new();
    let mut saw_frame = false;
    while at + 1 < data.len() {
        if data[at] != 0xff {
            return None;
        }
        while at < data.len() && data[at] == 0xff {
            at += 1;
        }
        let marker = *data.get(at)?;
        at += 1;
        if marker == 0xd9 {
            segments.push(Segment { marker, payload: Vec::new() });
            if at != data.len() {
                return None;
            }
            break;
        }
        if marker == 0x01 || (0xd0..=0xd7).contains(&marker) {
            return None;
        }
        let len = u16::from_be_bytes(data.get(at..at + 2)?.try_into().ok()?) as usize;
        if len < 2 {
            return None;
        }
        let payload = data.get(at..at + len)?.to_vec();
        at += len;
        if marker == 0xdb {
            read_quant(&payload, &mut quant)?;
        }
        if marker == 0xc0 || marker == 0xc2 {
            saw_frame = true;
        }
        if marker == 0xda {
            let start = at;
            while at + 1 < data.len() {
                if data[at] == 0xff && data[at + 1] != 0x00 && !(0xd0..=0xd7).contains(&data[at + 1]) {
                    break;
                }
                at += 1;
            }
            scans.push(Scan {
                payload: payload.clone(),
                entropy: data[start..at].to_vec(),
            });
        }
        segments.push(Segment { marker, payload });
    }
    if !saw_frame || scans.is_empty() || quant.is_empty() {
        return None;
    }
    if segments.last()?.marker != 0xd9 {
        return None;
    }
    Some(Parsed { segments, scans, quant })
}

fn read_quant(payload: &[u8], quant: &mut Vec<Quant>) -> Option<()> {
    let mut i = 2usize;
    while i < payload.len() {
        let info = *payload.get(i)?;
        i += 1;
        let prec = info >> 4;
        let id = info & 15;
        let n = if prec == 0 { 64 } else if prec == 1 { 128 } else { return None };
        let values = payload.get(i..i + n)?.to_vec();
        i += n;
        if let Some(slot) = quant.iter_mut().find(|table| table.id == id) {
            slot.prec = prec;
            slot.values = values;
        } else {
            quant.push(Quant { id, prec, values });
        }
    }
    Some(())
}

fn decode_frame(parsed: &Parsed) -> Option<Frame> {
    let mut frame = read_frame(parsed)?;
    let mut tables = Tables::new();
    let mut scan_at = 0usize;
    for segment in &parsed.segments {
        if segment.marker == 0xc4 {
            tables.load_lengths(&segment.payload)?;
        }
        if segment.marker == 0xda {
            let scan = parsed.scans.get(scan_at)?;
            scan_at += 1;
            decode_scan(&mut frame, &tables, scan)?;
        }
    }
    if scan_at != parsed.scans.len() {
        return None;
    }
    Some(frame)
}

fn read_frame(parsed: &Parsed) -> Option<Frame> {
    let sof = parsed.segments.iter().find(|segment| segment.marker == 0xc0 || segment.marker == 0xc2)?;
    let progressive = sof.marker == 0xc2;
    let p = &sof.payload;
    if p.len() < 8 || p[2] != 8 {
        return None;
    }
    let height = u16::from_be_bytes(p[3..5].try_into().ok()?) as usize;
    let width = u16::from_be_bytes(p[5..7].try_into().ok()?) as usize;
    let nf = p[7] as usize;
    if width == 0 || height == 0 || nf == 0 || nf > 4 || p.len() != 8 + nf * 3 {
        return None;
    }
    let mut comps = Vec::new();
    let mut hmax = 1usize;
    let mut vmax = 1usize;
    for i in 0..nf {
        let id = p[8 + i * 3];
        let hv = p[9 + i * 3];
        let h = (hv >> 4) as usize;
        let v = (hv & 15) as usize;
        let q = p[10 + i * 3];
        if h == 0 || v == 0 || h > 4 || v > 4 {
            return None;
        }
        if parsed.quant.iter().all(|table| table.id != q) {
            return None;
        }
        hmax = hmax.max(h);
        vmax = vmax.max(v);
        comps.push(Comp { id, h, v, q, bw: 0, bh: 0, blocks: Vec::new() });
    }
    let mcux = (width + 8 * hmax - 1) / (8 * hmax);
    let mcuy = (height + 8 * vmax - 1) / (8 * vmax);
    for comp in &mut comps {
        let cw = (width * comp.h + hmax - 1) / hmax;
        let ch = (height * comp.v + vmax - 1) / vmax;
        comp.bw = (cw + 7) / 8;
        comp.bh = (ch + 7) / 8;
        comp.blocks = vec![[0i16; 64]; mcux * comp.h * mcuy * comp.v];
    }
    Some(Frame { width, height, progressive, comps, mcux, mcuy })
}

struct Tables {
    decode: Vec<Option<DecodeTable>>,
    encode: Vec<Option<EncodeTable>>,
}

struct DecodeTable {
    map: Vec<(u8, u16, u8)>,
}

struct EncodeTable {
    codes: [u16; 256],
    lens: [u8; 256],
}

impl Tables {
    fn new() -> Self {
        Self {
            decode: (0..8).map(|_| None).collect(),
            encode: (0..8).map(|_| None).collect(),
        }
    }

    fn load_lengths(&mut self, payload: &[u8]) -> Option<()> {
        let mut i = 2usize;
        while i < payload.len() {
            let info = *payload.get(i)?;
            i += 1;
            let class = (info >> 4) as usize;
            let id = (info & 15) as usize;
            if class > 1 || id > 3 {
                return None;
            }
            let counts = payload.get(i..i + 16)?;
            i += 16;
            let n: usize = counts.iter().map(|c| *c as usize).sum();
            let symbols = payload.get(i..i + n)?;
            i += n;
            let slot = class * 4 + id;
            let (decode, encode) = build_tables(counts, symbols)?;
            self.decode[slot] = Some(decode);
            self.encode[slot] = Some(encode);
        }
        Some(())
    }
}

fn build_tables(counts: &[u8], symbols: &[u8]) -> Option<(DecodeTable, EncodeTable)> {
    let mut map = Vec::new();
    let mut codes = [0u16; 256];
    let mut lens = [0u8; 256];
    let mut code = 0u16;
    let mut k = 0usize;
    for length in 1..=16 {
        for _ in 0..counts[length - 1] {
            let symbol = *symbols.get(k)?;
            if lens[symbol as usize] != 0 {
                return None;
            }
            map.push((length as u8, code, symbol));
            codes[symbol as usize] = code;
            lens[symbol as usize] = length as u8;
            k += 1;
            code = code.checked_add(1)?;
        }
        code = code.checked_shl(1)?;
    }
    if k != symbols.len() {
        return None;
    }
    Some((DecodeTable { map }, EncodeTable { codes, lens }))
}

fn decode_scan(frame: &mut Frame, tables: &Tables, scan: &Scan) -> Option<()> {
    let spec = scan_spec(&scan.payload)?;
    if spec.ah != 0 || spec.al != 0 {
        return None;
    }
    if !frame.progressive && !(spec.ss == 0 && spec.se == 63) {
        return None;
    }
    let mut bits = BitIn::new(&scan.entropy);
    let mut eob = 0usize;
    let mut preds = [0i16; 256];
    if spec.ids.len() > 1 {
        for my in 0..frame.mcuy {
            for mx in 0..frame.mcux {
                for &(cid, td, ta) in &spec.ids {
                    let (h, v, base) = comp_geom(frame, cid)?;
                    for vy in 0..v {
                        for hx in 0..h {
                            let bi = (my * v + vy) * (frame.mcux * h) + (mx * h + hx);
                            let block = frame.comps.get_mut(base)?.blocks.get_mut(bi)?;
                            if spec.ss == 0 {
                                preds[cid as usize] = decode_dc(block, preds[cid as usize], tables, td, &mut bits)?;
                            } else {
                                decode_ac(block, tables, ta, spec.ss, spec.se, &mut bits, &mut eob)?;
                            }
                        }
                    }
                }
            }
        }
    } else {
        let (cid, td, ta) = spec.ids[0];
        let (h, v, base) = comp_geom(frame, cid)?;
        let bw = frame.comps[base].bw;
        let bh = frame.comps[base].bh;
        for by in 0..bh {
            for bx in 0..bw {
                let bi = ((by / v) * v + (by % v)) * (frame.mcux * h) + ((bx / h) * h + (bx % h));
                let block = frame.comps.get_mut(base)?.blocks.get_mut(bi)?;
                if spec.ss == 0 && spec.se == 0 {
                    preds[cid as usize] = decode_dc(block, preds[cid as usize], tables, td, &mut bits)?;
                } else {
                    decode_ac(block, tables, ta, spec.ss, spec.se, &mut bits, &mut eob)?;
                }
            }
        }
    }
    if eob != 0 {
        return None;
    }
    bits.finish()
}

struct ScanSpec {
    ids: Vec<(u8, u8, u8)>,
    ss: u8,
    se: u8,
    ah: u8,
    al: u8,
}

fn scan_spec(payload: &[u8]) -> Option<ScanSpec> {
    let ns = *payload.get(2)? as usize;
    if ns == 0 || ns > 4 || payload.len() != 2 + 1 + ns * 2 + 3 {
        return None;
    }
    let mut ids = Vec::new();
    let mut i = 3usize;
    for _ in 0..ns {
        let cid = payload[i];
        let td = payload[i + 1] >> 4;
        let ta = payload[i + 1] & 15;
        ids.push((cid, td, ta));
        i += 2;
    }
    Some(ScanSpec {
        ids,
        ss: payload[i],
        se: payload[i + 1],
        ah: payload[i + 2] >> 4,
        al: payload[i + 2] & 15,
    })
}

fn comp_geom(frame: &Frame, cid: u8) -> Option<(usize, usize, usize)> {
    let base = frame.comps.iter().position(|comp| comp.id == cid)?;
    Some((frame.comps[base].h, frame.comps[base].v, base))
}

fn decode_dc(block: &mut [i16; 64], pred: i16, tables: &Tables, td: u8, bits: &mut BitIn) -> Option<i16> {
    let table = tables.decode.get(td as usize)?.as_ref()?;
    let t = read_symbol(bits, table)?;
    let diff = if t == 0 { 0 } else { extend(bits.receive(t)?, t) };
    let dc = pred.checked_add(diff)?;
    block[0] = dc;
    Some(dc)
}

fn decode_ac(
    block: &mut [i16; 64],
    tables: &Tables,
    ta: u8,
    ss: u8,
    se: u8,
    bits: &mut BitIn,
    eob: &mut usize,
) -> Option<()> {
    if *eob > 0 {
        *eob -= 1;
        return Some(());
    }
    let table = tables.decode.get(4 + ta as usize)?.as_ref()?;
    let mut k = ss as usize;
    let se = se as usize;
    while k <= se {
        let rs = read_symbol(bits, table)?;
        let r = (rs >> 4) as usize;
        let s = rs & 15;
        if s == 0 {
            if r < 15 {
                let mut run = 1usize << r;
                if r > 0 {
                    run += bits.receive(r as u8)? as usize;
                }
                *eob = run - 1;
                return Some(());
            }
            k += 16;
        } else {
            k += r;
            if k > se {
                return None;
            }
            block[k] = extend(bits.receive(s)?, s);
            k += 1;
        }
    }
    Some(())
}

fn read_symbol(bits: &mut BitIn, table: &DecodeTable) -> Option<u8> {
    let mut code = 0u16;
    for length in 1..=16 {
        code = (code << 1) | bits.bit()? as u16;
        for &(len, want, symbol) in &table.map {
            if len == length && want == code {
                return Some(symbol);
            }
        }
    }
    None
}

fn extend(v: u16, t: u8) -> i16 {
    if t == 0 {
        return 0;
    }
    let vt = 1u16 << (t - 1);
    if v < vt {
        v as i16 - (1i16 << t) + 1
    } else {
        v as i16
    }
}

fn encode_file(parsed: &Parsed, frame: &Frame) -> Option<Vec<u8>> {
    let mut out = vec![0xff, 0xd8];
    let mut tables = Tables::new();
    let mut scan_at = 0usize;
    let mut preds_frame = frame_blank(frame)?;
    for segment in &parsed.segments {
        out.push(0xff);
        out.push(segment.marker);
        if segment.marker == 0xd9 {
            break;
        }
        out.extend_from_slice(&segment.payload);
        if segment.marker == 0xc4 {
            tables.load_lengths(&segment.payload)?;
        }
        if segment.marker == 0xda {
            let scan = parsed.scans.get(scan_at)?;
            scan_at += 1;
            let entropy = encode_scan(&mut preds_frame, &tables, scan)?;
            out.extend_from_slice(&entropy);
        }
    }
    Some(out)
}

fn frame_blank(frame: &Frame) -> Option<Frame> {
    let mut comps = Vec::new();
    for comp in &frame.comps {
        comps.push(Comp {
            id: comp.id,
            h: comp.h,
            v: comp.v,
            q: comp.q,
            bw: comp.bw,
            bh: comp.bh,
            blocks: comp.blocks.clone(),
        });
    }
    Some(Frame {
        width: frame.width,
        height: frame.height,
        progressive: frame.progressive,
        comps,
        mcux: frame.mcux,
        mcuy: frame.mcuy,
    })
}

fn encode_scan(frame: &mut Frame, tables: &Tables, scan: &Scan) -> Option<Vec<u8>> {
    let spec = scan_spec(&scan.payload)?;
    let mut bits = BitOut::new();
    let mut eob = 0usize;
    let mut preds = [0i16; 256];
    if spec.ids.len() > 1 {
        for my in 0..frame.mcuy {
            for mx in 0..frame.mcux {
                for &(cid, td, ta) in &spec.ids {
                    let (h, v, base) = comp_geom(frame, cid)?;
                    for vy in 0..v {
                        for hx in 0..h {
                            let bi = (my * v + vy) * (frame.mcux * h) + (mx * h + hx);
                            let block = *frame.comps.get(base)?.blocks.get(bi)?;
                            if spec.ss == 0 {
                                preds[cid as usize] = encode_dc(&block, preds[cid as usize], tables, td, &mut bits)?;
                            } else {
                                encode_ac(&block, tables, ta, spec.ss, spec.se, &mut bits, &mut eob)?;
                            }
                        }
                    }
                }
            }
        }
        if spec.ss != 0 {
            flush_eob(&mut bits, tables, spec.ids.last()?.2, &mut eob)?;
        }
    } else {
        let (cid, td, ta) = spec.ids[0];
        let (h, v, base) = comp_geom(frame, cid)?;
        let bw = frame.comps[base].bw;
        let bh = frame.comps[base].bh;
        for by in 0..bh {
            for bx in 0..bw {
                let bi = ((by / v) * v + (by % v)) * (frame.mcux * h) + ((bx / h) * h + (bx % h));
                let block = *frame.comps.get(base)?.blocks.get(bi)?;
                if spec.ss == 0 && spec.se == 0 {
                    preds[cid as usize] = encode_dc(&block, preds[cid as usize], tables, td, &mut bits)?;
                } else {
                    encode_ac(&block, tables, ta, spec.ss, spec.se, &mut bits, &mut eob)?;
                }
            }
        }
        if !(spec.ss == 0 && spec.se == 0) {
            flush_eob(&mut bits, tables, ta, &mut eob)?;
        }
    }
    bits.pad();
    Some(bits.out)
}

fn encode_dc(block: &[i16; 64], pred: i16, tables: &Tables, td: u8, bits: &mut BitOut) -> Option<i16> {
    let table = tables.encode.get(td as usize)?.as_ref()?;
    let dc = block[0];
    let diff = dc.checked_sub(pred)?;
    let s = bits_needed(diff);
    write_symbol(bits, table, s)?;
    write_extra(bits, diff, s);
    Some(dc)
}

fn encode_ac(
    block: &[i16; 64],
    tables: &Tables,
    ta: u8,
    ss: u8,
    se: u8,
    bits: &mut BitOut,
    eob: &mut usize,
) -> Option<()> {
    let table = tables.encode.get(4 + ta as usize)?.as_ref()?;
    let mut last = ss as i16 - 1;
    for k in ss..=se {
        if block[k as usize] != 0 {
            last = k as i16;
        }
    }
    if last < ss as i16 {
        *eob += 1;
        if *eob == 0x7fff {
            flush_eob(bits, tables, ta, eob)?;
        }
        return Some(());
    }
    flush_eob(bits, tables, ta, eob)?;
    let mut k = ss as usize;
    let ended_early = last < se as i16;
    while k <= last as usize {
        let mut run = 0u8;
        while k <= last as usize && block[k] == 0 {
            run += 1;
            k += 1;
        }
        while run > 15 {
            write_symbol(bits, table, 0xf0)?;
            run -= 16;
        }
        let val = block[k];
        let s = bits_needed(val);
        write_symbol(bits, table, (run << 4) | s)?;
        write_extra(bits, val, s);
        k += 1;
    }
    if ended_early {
        *eob += 1;
        if *eob == 0x7fff {
            flush_eob(bits, tables, ta, eob)?;
        }
    }
    Some(())
}

fn flush_eob(bits: &mut BitOut, tables: &Tables, ta: u8, eob: &mut usize) -> Option<()> {
    let run = *eob;
    if run == 0 {
        return Some(());
    }
    let table = tables.encode.get(4 + ta as usize)?.as_ref()?;
    let mut n = 0u8;
    while (1usize << (n + 1)) <= run && n < 14 {
        n += 1;
    }
    write_symbol(bits, table, n << 4)?;
    if n > 0 {
        bits.write((run - (1usize << n)) as u16, n);
    }
    *eob = 0;
    Some(())
}

fn bits_needed(v: i16) -> u8 {
    let mut n = 0u8;
    let mut a = v.unsigned_abs();
    while a > 0 {
        n += 1;
        a >>= 1;
    }
    n
}

fn write_symbol(bits: &mut BitOut, table: &EncodeTable, symbol: u8) -> Option<()> {
    let len = table.lens[symbol as usize];
    if len == 0 {
        return None;
    }
    bits.write(table.codes[symbol as usize], len);
    Some(())
}

fn write_extra(bits: &mut BitOut, v: i16, s: u8) {
    if s == 0 {
        return;
    }
    let mut value = v;
    if value < 0 {
        value += (1i16 << s) - 1;
    }
    bits.write(value as u16, s);
}

fn split_coeffs(frame: &Frame) -> Option<Vec<Vec<u8>>> {
    let mut dc = Vec::new();
    let mut runs = Vec::new();
    let mut vals = Vec::new();
    let mut order: Vec<usize> = (0..frame.comps.len()).collect();
    order.sort_by_key(|&i| frame.comps[i].id);
    for idx in order {
        let comp = &frame.comps[idx];
        let mut pred = 0i16;
        for block in &comp.blocks {
            let diff = block[0].checked_sub(pred)?;
            pred = block[0];
            if diff < -128 || diff > 127 {
                return None;
            }
            dc.push(diff as i8 as u8);
            let mut run = 0u8;
            for &value in &block[1..] {
                if value == 0 {
                    run = run.checked_add(1)?;
                } else {
                    if value < -128 || value > 127 {
                        return None;
                    }
                    runs.push(run);
                    vals.push(value as i8 as u8);
                    run = 0;
                }
            }
            runs.push(0xff);
        }
    }
    Some(vec![dc, runs, vals])
}

fn join_coeffs(parsed: &Parsed, streams: &[Vec<u8>]) -> Option<Frame> {
    if streams.len() != 3 {
        return None;
    }
    let mut frame = read_frame(parsed)?;
    let mut dc_at = 0usize;
    let mut run_at = 0usize;
    let mut val_at = 0usize;
    let mut order: Vec<usize> = (0..frame.comps.len()).collect();
    order.sort_by_key(|&i| frame.comps[i].id);
    for idx in order {
        let count = frame.comps[idx].blocks.len();
        let mut pred = 0i16;
        for bi in 0..count {
            let diff = *streams[0].get(dc_at)? as i8 as i16;
            dc_at += 1;
            pred = pred.checked_add(diff)?;
            frame.comps[idx].blocks[bi][0] = pred;
            let mut k = 1usize;
            loop {
                let run = *streams[1].get(run_at)?;
                run_at += 1;
                if run == 0xff {
                    break;
                }
                k = k.checked_add(run as usize)?;
                if k >= 64 {
                    return None;
                }
                let value = *streams[2].get(val_at)? as i8 as i16;
                val_at += 1;
                if value == 0 {
                    return None;
                }
                frame.comps[idx].blocks[bi][k] = value;
                k += 1;
            }
        }
    }
    if dc_at != streams[0].len() || run_at != streams[1].len() || val_at != streams[2].len() {
        return None;
    }
    Some(frame)
}

fn write_skeleton(parsed: &Parsed) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    out.extend_from_slice(&(parsed.segments.len() as u16).to_le_bytes());
    for segment in &parsed.segments {
        out.push(segment.marker);
        out.extend_from_slice(&(segment.payload.len() as u16).to_le_bytes());
        out.extend_from_slice(&segment.payload);
    }
    Some(out)
}

fn parse_skeleton(skeleton: &[u8], quant: Vec<Quant>) -> Option<Parsed> {
    let mut at = 0usize;
    let count = read_u16(skeleton, &mut at)? as usize;
    let mut segments = Vec::new();
    let mut scans = Vec::new();
    for _ in 0..count {
        let marker = *skeleton.get(at)?;
        at += 1;
        let len = read_u16(skeleton, &mut at)? as usize;
        let payload = skeleton.get(at..at + len)?.to_vec();
        at += len;
        if marker == 0xda {
            scans.push(Scan { payload: payload.clone(), entropy: Vec::new() });
        }
        segments.push(Segment { marker, payload });
    }
    if at != skeleton.len() {
        return None;
    }
    let mut from_segments = Vec::new();
    for segment in &segments {
        if segment.marker == 0xdb {
            read_quant(&segment.payload, &mut from_segments)?;
        }
    }
    if from_segments.len() != quant.len() {
        return None;
    }
    for (left, right) in from_segments.iter().zip(quant.iter()) {
        if left.id != right.id || left.prec != right.prec || left.values != right.values {
            return None;
        }
    }
    Some(Parsed { segments, scans, quant })
}

fn write_blob(out: &mut Vec<u8>, raw: &[u8]) {
    let stored = crate::codec::pack_payload(raw);
    let packed = stored.len() < raw.len();
    out.extend_from_slice(&(raw.len() as u32).to_le_bytes());
    out.push(packed as u8);
    out.extend_from_slice(&(stored.len() as u32).to_le_bytes());
    out.extend_from_slice(&stored);
}

fn read_blob(body: &[u8], at: &mut usize) -> Option<Vec<u8>> {
    let raw_len = read_u32(body, at)? as usize;
    let packed = *body.get(*at)? != 0;
    *at += 1;
    let stored_len = read_u32(body, at)? as usize;
    let stored = body.get(*at..*at + stored_len)?;
    *at += stored_len;
    crate::codec::unpack_payload(stored, raw_len, packed)
}

fn read_u16(data: &[u8], at: &mut usize) -> Option<u16> {
    let value = u16::from_le_bytes(data.get(*at..*at + 2)?.try_into().ok()?);
    *at += 2;
    Some(value)
}

fn read_u32(data: &[u8], at: &mut usize) -> Option<u32> {
    let value = u32::from_le_bytes(data.get(*at..*at + 4)?.try_into().ok()?);
    *at += 4;
    Some(value)
}

struct BitIn<'a> {
    data: &'a [u8],
    i: usize,
    buf: u8,
    n: u8,
}

impl<'a> BitIn<'a> {
    fn new(data: &'a [u8]) -> Self {
        Self { data, i: 0, buf: 0, n: 0 }
    }

    fn bit(&mut self) -> Option<u8> {
        if self.n == 0 {
            let mut b = *self.data.get(self.i)?;
            self.i += 1;
            if b == 0xff {
                let next = *self.data.get(self.i)?;
                if next != 0x00 {
                    return None;
                }
                self.i += 1;
                b = 0xff;
            }
            self.buf = b;
            self.n = 8;
        }
        self.n -= 1;
        Some((self.buf >> self.n) & 1)
    }

    fn receive(&mut self, s: u8) -> Option<u16> {
        let mut v = 0u16;
        for _ in 0..s {
            v = (v << 1) | self.bit()? as u16;
        }
        Some(v)
    }

    fn finish(&self) -> Option<()> {
        (self.i == self.data.len()).then_some(())
    }
}

const ZIGZAG: [usize; 64] = [
    0, 1, 8, 16, 9, 2, 3, 10, 17, 24, 32, 25, 18, 11, 4, 5, 12, 19, 26, 33, 40, 48, 41, 34, 27, 20,
    13, 6, 7, 14, 21, 28, 35, 42, 49, 56, 57, 50, 43, 36, 29, 22, 15, 23, 30, 37, 44, 51, 58, 59, 52,
    45, 38, 31, 39, 46, 53, 60, 61, 54, 47, 55, 62, 63,
];

fn frame_to_pixels(parsed: &Parsed, frame: &Frame) -> Option<(u32, u32, u8, Vec<u8>)> {
    let mut planes = Vec::new();
    let hmax = frame.comps.iter().map(|c| c.h).max()?;
    let vmax = frame.comps.iter().map(|c| c.v).max()?;
    for comp in &frame.comps {
        let table = parsed.quant.iter().find(|q| q.id == comp.q)?;
        if table.values.len() < 64 {
            return None;
        }
        let pw = frame.mcux * comp.h * 8;
        let ph = frame.mcuy * comp.v * 8;
        let mut plane = vec![0u8; pw * ph];
        for by in 0..frame.mcuy * comp.v {
            for bx in 0..frame.mcux * comp.h {
                let bi = by * (frame.mcux * comp.h) + bx;
                let block = comp.blocks.get(bi)?;
                let mut spatial = [0f32; 64];
                let mut zz = [0f32; 64];
                for k in 0..64 {
                    zz[k] = block[k] as f32 * table.values[k] as f32;
                }
                for k in 0..64 {
                    spatial[ZIGZAG[k]] = zz[k];
                }
                let idct = idct8(&spatial);
                for y in 0..8 {
                    for x in 0..8 {
                        let v = (idct[y * 8 + x] + 128.0).round().clamp(0.0, 255.0) as u8;
                        plane[(by * 8 + y) * pw + bx * 8 + x] = v;
                    }
                }
            }
        }
        let cw = (frame.width * comp.h + hmax - 1) / hmax;
        let ch = (frame.height * comp.v + vmax - 1) / vmax;
        planes.push((comp.h, comp.v, pw, plane, cw, ch));
    }
    let width = frame.width;
    let height = frame.height;
    if planes.len() == 1 {
        let (_, _, pw, plane, _, _) = &planes[0];
        let mut pixels = vec![0u8; width * height];
        for y in 0..height {
            pixels[y * width..(y + 1) * width].copy_from_slice(&plane[y * pw..y * pw + width]);
        }
        return Some((width as u32, height as u32, 1, pixels));
    }
    if planes.len() < 3 {
        return None;
    }
    let mut pixels = vec![0u8; width * height * 3];
    for y in 0..height {
        for x in 0..width {
            let yv = sample_plane(&planes[0], x, y, hmax, vmax) as f32;
            let cb = sample_plane(&planes[1], x, y, hmax, vmax) as f32 - 128.0;
            let cr = sample_plane(&planes[2], x, y, hmax, vmax) as f32 - 128.0;
            let r = (yv + 1.402 * cr).round().clamp(0.0, 255.0) as u8;
            let g = (yv - 0.344136 * cb - 0.714136 * cr).round().clamp(0.0, 255.0) as u8;
            let b = (yv + 1.772 * cb).round().clamp(0.0, 255.0) as u8;
            let i = (y * width + x) * 3;
            pixels[i] = r;
            pixels[i + 1] = g;
            pixels[i + 2] = b;
        }
    }
    Some((width as u32, height as u32, 3, pixels))
}

fn sample_plane(plane: &(usize, usize, usize, Vec<u8>, usize, usize), x: usize, y: usize, hmax: usize, vmax: usize) -> u8 {
    let (h, v, pw, data, cw, ch) = plane;
    let sx = (x * h / hmax).min(cw.saturating_sub(1));
    let sy = (y * v / vmax).min(ch.saturating_sub(1));
    data[sy * pw + sx]
}

fn idct8(coeff: &[f32; 64]) -> [f32; 64] {
    let mut m = [0f32; 64];
    for k in 0..8 {
        for n in 0..8 {
            let scale = if k == 0 { (1.0f32 / 8.0).sqrt() } else { (2.0f32 / 8.0).sqrt() };
            m[k * 8 + n] = scale * ((std::f32::consts::PI * (2 * n + 1) as f32 * k as f32) / 16.0).cos();
        }
    }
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

fn encode_baseline(pixels: &[u8], width: u16, height: u16, channels: u8, quality: u8) -> Option<Vec<u8>> {
    if width == 0 || height == 0 {
        return None;
    }
    let w = width as usize;
    let h = height as usize;
    let (luma, cb, cr) = rgb_planes(pixels, w, h, channels)?;
    let qy = scaled_quant(&QUANT_Y, quality);
    let qc = scaled_quant(&QUANT_C, quality);
    let y_blocks = fdct_plane(&luma, w, h, &qy)?;
    let cb_d = downsample420(&cb, w, h);
    let cr_d = downsample420(&cr, w, h);
    let cw = (w + 1) / 2;
    let ch = (h + 1) / 2;
    let cb_blocks = fdct_plane(&cb_d, cw, ch, &qc)?;
    let cr_blocks = fdct_plane(&cr_d, cw, ch, &qc)?;
    let mut out = vec![0xff, 0xd8];
    write_dqt(&mut out, 0, &qy);
    write_dqt(&mut out, 1, &qc);
    out.extend_from_slice(&[0xff, 0xc0, 0x00, 0x11, 0x08]);
    out.extend_from_slice(&height.to_be_bytes());
    out.extend_from_slice(&width.to_be_bytes());
    out.extend_from_slice(&[0x03, 0x01, 0x22, 0x00, 0x02, 0x11, 0x01, 0x03, 0x11, 0x01]);
    write_dht(&mut out);
    out.extend_from_slice(&[0xff, 0xda, 0x00, 0x0c, 0x03, 0x01, 0x00, 0x02, 0x11, 0x03, 0x11, 0x00, 0x3f, 0x00]);
    let mut bits = BitOut::new();
    let mut y_pred = 0i16;
    let mut cb_pred = 0i16;
    let mut cr_pred = 0i16;
    let mcus_x = (w + 15) / 16;
    let mcus_y = (h + 15) / 16;
    let y_bw = (w + 7) / 8;
    let c_bw = (cw + 7) / 8;
    for my in 0..mcus_y {
        for mx in 0..mcus_x {
            for vy in 0..2 {
                for hx in 0..2 {
                    let bx = mx * 2 + hx;
                    let by = my * 2 + vy;
                    if bx < y_bw && by < (h + 7) / 8 {
                        y_pred = encode_block(&mut bits, &y_blocks[by * y_bw + bx], y_pred, true)?;
                    } else {
                        y_pred = encode_block(&mut bits, &[0i16; 64], y_pred, true)?;
                    }
                }
            }
            let cbx = mx;
            let cby = my;
            if cbx < c_bw && cby < (ch + 7) / 8 {
                cb_pred = encode_block(&mut bits, &cb_blocks[cby * c_bw + cbx], cb_pred, false)?;
                cr_pred = encode_block(&mut bits, &cr_blocks[cby * c_bw + cbx], cr_pred, false)?;
            } else {
                cb_pred = encode_block(&mut bits, &[0i16; 64], cb_pred, false)?;
                cr_pred = encode_block(&mut bits, &[0i16; 64], cr_pred, false)?;
            }
        }
    }
    bits.pad();
    out.extend_from_slice(&bits.out);
    out.extend_from_slice(&[0xff, 0xd9]);
    Some(out)
}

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

fn scaled_quant(base: &[u8; 64], quality: u8) -> [u8; 64] {
    let q = quality.clamp(1, 100) as i32;
    let scale = if q < 50 { 5000 / q } else { 200 - 2 * q };
    let mut out = [0u8; 64];
    for i in 0..64 {
        out[i] = ((base[i] as i32 * scale + 50) / 100).clamp(1, 255) as u8;
    }
    out
}

fn rgb_planes(pixels: &[u8], w: usize, h: usize, channels: u8) -> Option<(Vec<f32>, Vec<f32>, Vec<f32>)> {
    let n = w * h;
    let mut y = vec![0f32; n];
    let mut cb = vec![0f32; n];
    let mut cr = vec![0f32; n];
    match channels {
        1 => {
            if pixels.len() != n {
                return None;
            }
            for i in 0..n {
                y[i] = pixels[i] as f32;
                cb[i] = 128.0;
                cr[i] = 128.0;
            }
        }
        3 | 4 => {
            if pixels.len() != n * channels as usize {
                return None;
            }
            for i in 0..n {
                let r = pixels[i * channels as usize] as f32;
                let g = pixels[i * channels as usize + 1] as f32;
                let b = pixels[i * channels as usize + 2] as f32;
                y[i] = 0.299 * r + 0.587 * g + 0.114 * b;
                cb[i] = -0.168736 * r - 0.331264 * g + 0.5 * b + 128.0;
                cr[i] = 0.5 * r - 0.418688 * g - 0.081312 * b + 128.0;
            }
        }
        _ => return None,
    }
    Some((y, cb, cr))
}

fn downsample420(plane: &[f32], w: usize, h: usize) -> Vec<f32> {
    let cw = (w + 1) / 2;
    let ch = (h + 1) / 2;
    let mut out = vec![0f32; cw * ch];
    for y in 0..ch {
        for x in 0..cw {
            let mut sum = 0f32;
            let mut n = 0f32;
            for dy in 0..2 {
                for dx in 0..2 {
                    let sy = y * 2 + dy;
                    let sx = x * 2 + dx;
                    if sy < h && sx < w {
                        sum += plane[sy * w + sx];
                        n += 1.0;
                    }
                }
            }
            out[y * cw + x] = sum / n;
        }
    }
    out
}

fn fdct_plane(plane: &[f32], w: usize, h: usize, quant: &[u8; 64]) -> Option<Vec<[i16; 64]>> {
    let bw = (w + 7) / 8;
    let bh = (h + 7) / 8;
    let mut blocks = Vec::with_capacity(bw * bh);
    let mut m = [0f32; 64];
    for k in 0..8 {
        for n in 0..8 {
            let scale = if k == 0 { (1.0f32 / 8.0).sqrt() } else { (2.0f32 / 8.0).sqrt() };
            m[k * 8 + n] = scale * ((std::f32::consts::PI * (2 * n + 1) as f32 * k as f32) / 16.0).cos();
        }
    }
    for by in 0..bh {
        for bx in 0..bw {
            let mut block = [0f32; 64];
            for y in 0..8 {
                for x in 0..8 {
                    let sy = (by * 8 + y).min(h - 1);
                    let sx = (bx * 8 + x).min(w - 1);
                    block[y * 8 + x] = plane[sy * w + sx] - 128.0;
                }
            }
            let coeff = fdct8(&m, &block);
            let mut zz = [0i16; 64];
            for k in 0..64 {
                zz[k] = (coeff[ZIGZAG[k]] / quant[ZIGZAG[k]] as f32).round() as i16;
            }
            blocks.push(zz);
        }
    }
    Some(blocks)
}

fn fdct8(m: &[f32; 64], block: &[f32; 64]) -> [f32; 64] {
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

fn write_dqt(out: &mut Vec<u8>, id: u8, quant: &[u8; 64]) {
    out.extend_from_slice(&[0xff, 0xdb, 0x00, 0x43, id]);
    for k in 0..64 {
        out.push(quant[ZIGZAG[k]]);
    }
}

fn write_dht(out: &mut Vec<u8>) {
    // Standard JPEG Huffman tables, DC/AC luma and chroma.
    const DC_L_BITS: [u8; 16] = [0, 1, 5, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0];
    const DC_L_VAL: [u8; 12] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11];
    const DC_C_BITS: [u8; 16] = [0, 3, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0];
    const DC_C_VAL: [u8; 12] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11];
    const AC_L_BITS: [u8; 16] = [0, 2, 1, 3, 3, 2, 4, 3, 5, 5, 4, 4, 0, 0, 1, 0x7d];
    const AC_L_VAL: [u8; 162] = [
        0x01, 0x02, 0x03, 0x00, 0x04, 0x11, 0x05, 0x12, 0x21, 0x31, 0x41, 0x06, 0x13, 0x51, 0x61, 0x07,
        0x22, 0x71, 0x14, 0x32, 0x81, 0x91, 0xa1, 0x08, 0x23, 0x42, 0xb1, 0xc1, 0x15, 0x52, 0xd1, 0xf0,
        0x24, 0x33, 0x62, 0x72, 0x82, 0x09, 0x0a, 0x16, 0x17, 0x18, 0x19, 0x1a, 0x25, 0x26, 0x27, 0x28,
        0x29, 0x2a, 0x34, 0x35, 0x36, 0x37, 0x38, 0x39, 0x3a, 0x43, 0x44, 0x45, 0x46, 0x47, 0x48, 0x49,
        0x4a, 0x53, 0x54, 0x55, 0x56, 0x57, 0x58, 0x59, 0x5a, 0x63, 0x64, 0x65, 0x66, 0x67, 0x68, 0x69,
        0x6a, 0x73, 0x74, 0x75, 0x76, 0x77, 0x78, 0x79, 0x7a, 0x83, 0x84, 0x85, 0x86, 0x87, 0x88, 0x89,
        0x8a, 0x92, 0x93, 0x94, 0x95, 0x96, 0x97, 0x98, 0x99, 0x9a, 0xa2, 0xa3, 0xa4, 0xa5, 0xa6, 0xa7,
        0xa8, 0xa9, 0xaa, 0xb2, 0xb3, 0xb4, 0xb5, 0xb6, 0xb7, 0xb8, 0xb9, 0xba, 0xc2, 0xc3, 0xc4, 0xc5,
        0xc6, 0xc7, 0xc8, 0xc9, 0xca, 0xd2, 0xd3, 0xd4, 0xd5, 0xd6, 0xd7, 0xd8, 0xd9, 0xda, 0xe1, 0xe2,
        0xe3, 0xe4, 0xe5, 0xe6, 0xe7, 0xe8, 0xe9, 0xea, 0xf1, 0xf2, 0xf3, 0xf4, 0xf5, 0xf6, 0xf7, 0xf8,
        0xf9, 0xfa,
    ];
    const AC_C_BITS: [u8; 16] = [0, 2, 1, 2, 4, 4, 3, 4, 7, 5, 4, 4, 0, 1, 2, 0x77];
    const AC_C_VAL: [u8; 162] = [
        0x00, 0x01, 0x02, 0x03, 0x11, 0x04, 0x05, 0x21, 0x31, 0x06, 0x12, 0x41, 0x51, 0x07, 0x61, 0x71,
        0x13, 0x22, 0x32, 0x81, 0x08, 0x14, 0x42, 0x91, 0xa1, 0xb1, 0xc1, 0x09, 0x23, 0x33, 0x52, 0xf0,
        0x15, 0x62, 0x72, 0xd1, 0x0a, 0x16, 0x24, 0x34, 0xe1, 0x25, 0xf1, 0x17, 0x18, 0x19, 0x1a, 0x26,
        0x27, 0x28, 0x29, 0x2a, 0x35, 0x36, 0x37, 0x38, 0x39, 0x3a, 0x43, 0x44, 0x45, 0x46, 0x47, 0x48,
        0x49, 0x4a, 0x53, 0x54, 0x55, 0x56, 0x57, 0x58, 0x59, 0x5a, 0x63, 0x64, 0x65, 0x66, 0x67, 0x68,
        0x69, 0x6a, 0x73, 0x74, 0x75, 0x76, 0x77, 0x78, 0x79, 0x7a, 0x82, 0x83, 0x84, 0x85, 0x86, 0x87,
        0x88, 0x89, 0x8a, 0x92, 0x93, 0x94, 0x95, 0x96, 0x97, 0x98, 0x99, 0x9a, 0xa2, 0xa3, 0xa4, 0xa5,
        0xa6, 0xa7, 0xa8, 0xa9, 0xaa, 0xb2, 0xb3, 0xb4, 0xb5, 0xb6, 0xb7, 0xb8, 0xb9, 0xba, 0xc2, 0xc3,
        0xc4, 0xc5, 0xc6, 0xc7, 0xc8, 0xc9, 0xca, 0xd2, 0xd3, 0xd4, 0xd5, 0xd6, 0xd7, 0xd8, 0xd9, 0xda,
        0xe2, 0xe3, 0xe4, 0xe5, 0xe6, 0xe7, 0xe8, 0xe9, 0xea, 0xf2, 0xf3, 0xf4, 0xf5, 0xf6, 0xf7, 0xf8,
        0xf9, 0xfa,
    ];
    fn emit(out: &mut Vec<u8>, class_id: u8, bits: &[u8; 16], vals: &[u8]) {
        let len = 2 + 1 + 16 + vals.len();
        out.extend_from_slice(&[0xff, 0xc4, (len >> 8) as u8, (len & 255) as u8, class_id]);
        out.extend_from_slice(bits);
        out.extend_from_slice(vals);
    }
    emit(out, 0x00, &DC_L_BITS, &DC_L_VAL);
    emit(out, 0x10, &AC_L_BITS, &AC_L_VAL);
    emit(out, 0x01, &DC_C_BITS, &DC_C_VAL);
    emit(out, 0x11, &AC_C_BITS, &AC_C_VAL);
}

fn encode_block(bits: &mut BitOut, block: &[i16; 64], pred: i16, luma: bool) -> Option<i16> {
    let dc = block[0];
    let diff = dc.checked_sub(pred)?;
    let (dc_bits, dc_vals) = if luma {
        (&[0u8, 1, 5, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0][..], &[0u8, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11][..])
    } else {
        (&[0u8, 3, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0][..], &[0u8, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11][..])
    };
    let (cat, extra, nbits) = category(diff);
    let (code, len) = huff_code(dc_bits, dc_vals, cat)?;
    bits.write(code, len);
    if nbits > 0 {
        bits.write(extra, nbits);
    }
    let (ac_bits, ac_vals): (&[u8], &[u8]) = if luma {
        (
            &[0, 2, 1, 3, 3, 2, 4, 3, 5, 5, 4, 4, 0, 0, 1, 0x7d],
            &[
                0x01, 0x02, 0x03, 0x00, 0x04, 0x11, 0x05, 0x12, 0x21, 0x31, 0x41, 0x06, 0x13, 0x51, 0x61, 0x07,
                0x22, 0x71, 0x14, 0x32, 0x81, 0x91, 0xa1, 0x08, 0x23, 0x42, 0xb1, 0xc1, 0x15, 0x52, 0xd1, 0xf0,
                0x24, 0x33, 0x62, 0x72, 0x82, 0x09, 0x0a, 0x16, 0x17, 0x18, 0x19, 0x1a, 0x25, 0x26, 0x27, 0x28,
                0x29, 0x2a, 0x34, 0x35, 0x36, 0x37, 0x38, 0x39, 0x3a, 0x43, 0x44, 0x45, 0x46, 0x47, 0x48, 0x49,
                0x4a, 0x53, 0x54, 0x55, 0x56, 0x57, 0x58, 0x59, 0x5a, 0x63, 0x64, 0x65, 0x66, 0x67, 0x68, 0x69,
                0x6a, 0x73, 0x74, 0x75, 0x76, 0x77, 0x78, 0x79, 0x7a, 0x83, 0x84, 0x85, 0x86, 0x87, 0x88, 0x89,
                0x8a, 0x92, 0x93, 0x94, 0x95, 0x96, 0x97, 0x98, 0x99, 0x9a, 0xa2, 0xa3, 0xa4, 0xa5, 0xa6, 0xa7,
                0xa8, 0xa9, 0xaa, 0xb2, 0xb3, 0xb4, 0xb5, 0xb6, 0xb7, 0xb8, 0xb9, 0xba, 0xc2, 0xc3, 0xc4, 0xc5,
                0xc6, 0xc7, 0xc8, 0xc9, 0xca, 0xd2, 0xd3, 0xd4, 0xd5, 0xd6, 0xd7, 0xd8, 0xd9, 0xda, 0xe1, 0xe2,
                0xe3, 0xe4, 0xe5, 0xe6, 0xe7, 0xe8, 0xe9, 0xea, 0xf1, 0xf2, 0xf3, 0xf4, 0xf5, 0xf6, 0xf7, 0xf8,
                0xf9, 0xfa,
            ],
        )
    } else {
        (
            &[0, 2, 1, 2, 4, 4, 3, 4, 7, 5, 4, 4, 0, 1, 2, 0x77],
            &[
                0x00, 0x01, 0x02, 0x03, 0x11, 0x04, 0x05, 0x21, 0x31, 0x06, 0x12, 0x41, 0x51, 0x07, 0x61, 0x71,
                0x13, 0x22, 0x32, 0x81, 0x08, 0x14, 0x42, 0x91, 0xa1, 0xb1, 0xc1, 0x09, 0x23, 0x33, 0x52, 0xf0,
                0x15, 0x62, 0x72, 0xd1, 0x0a, 0x16, 0x24, 0x34, 0xe1, 0x25, 0xf1, 0x17, 0x18, 0x19, 0x1a, 0x26,
                0x27, 0x28, 0x29, 0x2a, 0x35, 0x36, 0x37, 0x38, 0x39, 0x3a, 0x43, 0x44, 0x45, 0x46, 0x47, 0x48,
                0x49, 0x4a, 0x53, 0x54, 0x55, 0x56, 0x57, 0x58, 0x59, 0x5a, 0x63, 0x64, 0x65, 0x66, 0x67, 0x68,
                0x69, 0x6a, 0x73, 0x74, 0x75, 0x76, 0x77, 0x78, 0x79, 0x7a, 0x82, 0x83, 0x84, 0x85, 0x86, 0x87,
                0x88, 0x89, 0x8a, 0x92, 0x93, 0x94, 0x95, 0x96, 0x97, 0x98, 0x99, 0x9a, 0xa2, 0xa3, 0xa4, 0xa5,
                0xa6, 0xa7, 0xa8, 0xa9, 0xaa, 0xb2, 0xb3, 0xb4, 0xb5, 0xb6, 0xb7, 0xb8, 0xb9, 0xba, 0xc2, 0xc3,
                0xc4, 0xc5, 0xc6, 0xc7, 0xc8, 0xc9, 0xca, 0xd2, 0xd3, 0xd4, 0xd5, 0xd6, 0xd7, 0xd8, 0xd9, 0xda,
                0xe2, 0xe3, 0xe4, 0xe5, 0xe6, 0xe7, 0xe8, 0xe9, 0xea, 0xf2, 0xf3, 0xf4, 0xf5, 0xf6, 0xf7, 0xf8,
                0xf9, 0xfa,
            ],
        )
    };
    let mut run = 0u8;
    for k in 1..64 {
        let v = block[k];
        if v == 0 {
            run += 1;
        } else {
            while run > 15 {
                let (code, len) = huff_code(ac_bits, ac_vals, 0xf0)?;
                bits.write(code, len);
                run -= 16;
            }
            let (cat, extra, nbits) = category(v);
            let symbol = (run << 4) | cat;
            let (code, len) = huff_code(ac_bits, ac_vals, symbol)?;
            bits.write(code, len);
            if nbits > 0 {
                bits.write(extra, nbits);
            }
            run = 0;
        }
    }
    if run > 0 {
        let (code, len) = huff_code(ac_bits, ac_vals, 0x00)?;
        bits.write(code, len);
    }
    Some(dc)
}

fn category(value: i16) -> (u8, u16, u8) {
    if value == 0 {
        return (0, 0, 0);
    }
    let mut v = value.unsigned_abs();
    let mut n = 0u8;
    while v > 0 {
        n += 1;
        v >>= 1;
    }
    let extra = if value < 0 { (value - 1) as u16 } else { value as u16 };
    let mask = if n == 16 { 0xffff } else { (1u16 << n) - 1 };
    (n, extra & mask, n)
}

fn huff_code(bits: &[u8], vals: &[u8], symbol: u8) -> Option<(u16, u8)> {
    let mut code = 0u16;
    let mut k = 0usize;
    for len in 1..=16 {
        for _ in 0..bits[len - 1] {
            if *vals.get(k)? == symbol {
                return Some((code, len as u8));
            }
            code += 1;
            k += 1;
        }
        code <<= 1;
    }
    None
}

struct BitOut {
    out: Vec<u8>,
    buf: u8,
    n: u8,
}

impl BitOut {
    fn new() -> Self {
        Self { out: Vec::new(), buf: 0, n: 0 }
    }

    fn bit(&mut self, b: u8) {
        self.buf = (self.buf << 1) | (b & 1);
        self.n += 1;
        if self.n == 8 {
            self.out.push(self.buf);
            if self.buf == 0xff {
                self.out.push(0);
            }
            self.buf = 0;
            self.n = 0;
        }
    }

    fn write(&mut self, value: u16, s: u8) {
        for i in (0..s).rev() {
            self.bit(((value >> i) & 1) as u8);
        }
    }

    fn pad(&mut self) {
        while self.n != 0 {
            self.bit(1);
        }
    }
}
