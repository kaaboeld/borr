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
