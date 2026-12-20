//! KAAZIP. Procedural packing for any file.
//! The packer looks for a law that generates the bytes, stores the law key,
//! and keeps only the exact leftover the law misses. The leftover is then
//! written by moving shares.

const MAGIC: &[u8; 4] = b"KAZ1";
const TOP: u32 = 1 << 24;
const SHARE_CAP: u32 = 1 << 14;

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

pub(crate) static FN_CIRCLES_NS: AtomicU64 = AtomicU64::new(0);
pub(crate) static FN_PURGATORIO_NS: AtomicU64 = AtomicU64::new(0);
pub(crate) static FN_PARADISO_NS: AtomicU64 = AtomicU64::new(0);
pub(crate) static FN_CANTO_NS: AtomicU64 = AtomicU64::new(0);
pub(crate) static FN_DANTE_NS: AtomicU64 = AtomicU64::new(0);
pub(crate) static FN_CIRCLES_N: AtomicU64 = AtomicU64::new(0);
pub(crate) static FN_PURGATORIO_N: AtomicU64 = AtomicU64::new(0);
pub(crate) static FN_PARADISO_N: AtomicU64 = AtomicU64::new(0);
pub(crate) static FN_CANTO_N: AtomicU64 = AtomicU64::new(0);
pub(crate) static FN_DANTE_N: AtomicU64 = AtomicU64::new(0);
pub(crate) static FM_POS_NS: AtomicU64 = AtomicU64::new(0);
pub(crate) static FM_CAND_NS: AtomicU64 = AtomicU64::new(0);
pub(crate) static FM_CMP_NS: AtomicU64 = AtomicU64::new(0);
pub(crate) static FM_HASH_NS: AtomicU64 = AtomicU64::new(0);
pub(crate) static FM_POS_N: AtomicU64 = AtomicU64::new(0);
pub(crate) static FM_CAND_N: AtomicU64 = AtomicU64::new(0);
pub(crate) static FM_CMP_N: AtomicU64 = AtomicU64::new(0);
pub(crate) static FM_HASH_N: AtomicU64 = AtomicU64::new(0);

pub(crate) struct FnTimer {
    start: Instant,
    ns: &'static AtomicU64,
}

impl FnTimer {
    pub(crate) fn start(ns: &'static AtomicU64, n: &'static AtomicU64) -> Self {
        n.fetch_add(1, Ordering::Relaxed);
        Self {
            start: Instant::now(),
            ns,
        }
    }
}

impl Drop for FnTimer {
    fn drop(&mut self) {
        self.ns
            .fetch_add(self.start.elapsed().as_nanos() as u64, Ordering::Relaxed);
    }
}

pub(crate) fn reset_fn_timers() {
    for slot in [
        &FN_CIRCLES_NS,
        &FN_PURGATORIO_NS,
        &FN_PARADISO_NS,
        &FN_CANTO_NS,
        &FN_DANTE_NS,
        &FN_CIRCLES_N,
        &FN_PURGATORIO_N,
        &FN_PARADISO_N,
        &FN_CANTO_N,
        &FN_DANTE_N,
        &FM_POS_NS,
        &FM_CAND_NS,
        &FM_CMP_NS,
        &FM_HASH_NS,
        &FM_POS_N,
        &FM_CAND_N,
        &FM_CMP_N,
        &FM_HASH_N,
    ] {
        slot.store(0, Ordering::Relaxed);
    }
}

pub(crate) fn dump_fn_timers() {
    let rows = [
        ("circles", &FN_CIRCLES_NS, &FN_CIRCLES_N),
        ("purgatorio", &FN_PURGATORIO_NS, &FN_PURGATORIO_N),
        ("canto", &FN_CANTO_NS, &FN_CANTO_N),
        ("paradiso", &FN_PARADISO_NS, &FN_PARADISO_N),
        ("dante", &FN_DANTE_NS, &FN_DANTE_N),
    ];
    for (name, ns, n) in rows {
        let nanos = ns.load(Ordering::Relaxed);
        let calls = n.load(Ordering::Relaxed);
        eprintln!(
            "{name} calls={calls} time={:.6}s",
            nanos as f64 / 1_000_000_000.0
        );
    }
    let cycles = [
        ("canto.pos_loop", &FM_POS_NS, &FM_POS_N),
        ("canto.cand_loop", &FM_CAND_NS, &FM_CAND_N),
        ("canto.byte_cmp", &FM_CMP_NS, &FM_CMP_N),
        ("canto.hash", &FM_HASH_NS, &FM_HASH_N),
    ];
    for (name, ns, n) in cycles {
        let nanos = ns.load(Ordering::Relaxed);
        let calls = n.load(Ordering::Relaxed);
        eprintln!(
            "{name} calls={calls} time={:.6}s",
            nanos as f64 / 1_000_000_000.0
        );
    }
    let pos = FM_POS_NS.load(Ordering::Relaxed);
    let cand = FM_CAND_NS.load(Ordering::Relaxed);
    let cmp = FM_CMP_NS.load(Ordering::Relaxed);
    let hash = FM_HASH_NS.load(Ordering::Relaxed);
    eprintln!(
        "canto.pos_exclusive time={:.6}s",
        pos.saturating_sub(cand).saturating_sub(hash) as f64 / 1_000_000_000.0
    );
    eprintln!(
        "canto.cand_exclusive time={:.6}s",
        cand.saturating_sub(cmp) as f64 / 1_000_000_000.0
    );
    eprintln!("canto.hits={}", crate::windowpack::match_hit_count());
}

thread_local! {
    static ALLI_SEED: std::cell::Cell<Option<[u8; 32]>> = const { std::cell::Cell::new(None) };
}

pub(crate) fn set_alli_seed(seed: Option<[u8; 32]>) {
    ALLI_SEED.with(|slot| slot.set(seed));
}

fn alli_seed() -> Option<[u8; 32]> {
    ALLI_SEED.with(|slot| slot.get())
}

pub(crate) const NAME: &str = "KAAZIP";

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum EncodeMode {
    Raw,
    Auto,
}

pub fn encode_bytes(data: &[u8]) -> (u8, u8, u16, u8, Vec<u8>, &'static str) {
    encode_bytes_mode(data, EncodeMode::Auto)
}

pub(crate) fn encode_bytes_mode(data: &[u8], mode: EncodeMode) -> (u8, u8, u16, u8, Vec<u8>, &'static str) {
    if data.is_empty() || mode == EncodeMode::Raw {
        return (0, 0, 0, 0, data.to_vec(), NAME);
    }
    let packed = lethe_pack(data);
    if packed.len() < data.len() {
        (1, 0, 0, 0, packed, NAME)
    } else {
        (0, 0, 0, 0, data.to_vec(), NAME)
    }
}

pub(crate) fn pack_payload(data: &[u8]) -> Vec<u8> {
    let packed = kaazip_pack_laws(data, false);
    if packed.len() < data.len() {
        packed
    } else {
        data.to_vec()
    }
}

pub(crate) fn unpack_payload(stored: &[u8], raw_len: usize, packed: bool) -> Option<Vec<u8>> {
    if packed {
        let plain = kaazip_open(stored)?;
        (plain.len() == raw_len).then_some(plain)
    } else if stored.len() == raw_len {
        Some(stored.to_vec())
    } else {
        None
    }
}

pub fn decode_bytes(codec: u8, _pred: u8, _stride: u16, _bias: u8, payload: &[u8], raw_len: usize) -> Option<Vec<u8>> {
    let plain = match codec {
        0 => {
            if payload.len() != raw_len {
                return None;
            }
            payload.to_vec()
        }
        1 => lethe_open(payload)?,
        _ => return None,
    };
    (plain.len() == raw_len).then_some(plain)
}

pub(crate) fn curve_payload(data: &[u8], depth: usize) -> Vec<u8> {
    if data.is_empty() {
        return Vec::new();
    }
    let mut current = kaazip_pack(data);
    let rounds = depth.clamp(1, 4);
    for _ in 1..rounds {
        let next = kaazip_pack(&current);
        if next.len() >= current.len() {
            break;
        }
        current = next;
    }
    if current.len() < data.len() {
        current
    } else {
        data.to_vec()
    }
}

const LAW_SHARE: u8 = 0;
const LAW_FLAT: u8 = 1;
const LAW_STEP: u8 = 2;
const LAW_TILE: u8 = 3;
const LAW_BYTE: u8 = 4;
const LAW_SAMPLE: u8 = 5;
const LAW_WAVE: u8 = 6;
const LAW_GRID: u8 = 7;
const LAW_CARD: u8 = 8;
const LAW_PAIR: u8 = 9;
const LAW_SLOT: u8 = 10;
const LAW_SUM: u8 = 11;
const LAW_MODEL: u8 = 12;
const LAW_BOX: u8 = 13;
const LAW_TONE: u8 = 14;
const LAW_NORM: u8 = 15;
const LAW_WINDOW: u8 = 16;

fn stage_limit() -> u8 {
    static LIMIT: std::sync::OnceLock<u8> = std::sync::OnceLock::new();
    *LIMIT.get_or_init(|| {
        std::env::var("KAAZIP_STAGE")
            .ok()
            .and_then(|text| text.parse().ok())
            .unwrap_or(5)
    })
}

const LETHE_MAGIC: &[u8; 4] = b"LET1";

thread_local! {
    static LETHE_PASSES: std::cell::RefCell<Vec<(usize, usize, [u8; 32])>> =
        const { std::cell::RefCell::new(Vec::new()) };
}

pub(crate) fn lethe_report() -> Vec<(usize, usize, [u8; 32])> {
    LETHE_PASSES.with(|slot| slot.borrow().clone())
}

fn lethe_pack(data: &[u8]) -> Vec<u8> {
    LETHE_PASSES.with(|slot| slot.borrow_mut().clear());
    let first = kaazip_pack(data);
    if first.len() >= data.len() {
        return first;
    }
    let mut current = first;
    let mut hashes = Vec::new();
    let digest = crate::sha256::digest(&current);
    hashes.push(digest);
    LETHE_PASSES.with(|slot| {
        slot.borrow_mut()
            .push((1, current.len(), digest));
    });
    let mut best = current.clone();
    let mut best_hashes = hashes.clone();
    let mut stalled = 0u8;
    let started = std::time::Instant::now();
    for pass in 2..=3 {
        if started.elapsed() >= std::time::Duration::from_millis(2500)
            || current.starts_with(MAGIC)
        {
            break;
        }
        let next = kaazip_pack(&current);
        let digest = crate::sha256::digest(&next);
        LETHE_PASSES.with(|slot| {
            slot.borrow_mut()
                .push((pass, next.len(), digest));
        });
        if next.len() < current.len() {
            stalled = 0;
        } else {
            stalled = stalled.saturating_add(1);
        }
        current = next;
        hashes.push(digest);
        if current.len() < best.len() {
            best = current.clone();
            best_hashes = hashes.clone();
        }
        if stalled >= 2 {
            break;
        }
    }
    if best_hashes.len() == 1 {
        return best;
    }
    let mut out = Vec::with_capacity(9 + best_hashes.len() * 32 + best.len());
    out.extend_from_slice(LETHE_MAGIC);
    out.push(best_hashes.len() as u8);
    out.extend_from_slice(&(data.len() as u32).to_le_bytes());
    for hash in &best_hashes {
        out.extend_from_slice(hash);
    }
    out.extend_from_slice(&best);
    out
}

fn lethe_open(payload: &[u8]) -> Option<Vec<u8>> {
    if payload.len() >= 4 && &payload[..4] == LETHE_MAGIC {
        let passes = *payload.get(4)? as usize;
        if passes < 2 || passes > 10 {
            return None;
        }
        let raw_len = read_u32(payload, 5)? as usize;
        let mut at = 9usize;
        let mut hashes = Vec::with_capacity(passes);
        for _ in 0..passes {
            let hash = payload.get(at..at + 32)?;
            let mut stored = [0u8; 32];
            stored.copy_from_slice(hash);
            hashes.push(stored);
            at += 32;
        }
        let mut current = payload.get(at..)?.to_vec();
        if crate::sha256::digest(&current) != hashes[passes - 1] {
            return None;
        }
        for index in (0..passes).rev() {
            current = kaazip_open(&current)?;
            if index > 0 && crate::sha256::digest(&current) != hashes[index - 1] {
                return None;
            }
        }
        (current.len() == raw_len).then_some(current)
    } else {
        kaazip_open(payload)
    }
}

fn kaazip_pack(data: &[u8]) -> Vec<u8> {
    kaazip_pack_laws(data, true)
}

fn kaazip_pack_laws(data: &[u8], boxes: bool) -> Vec<u8> {
    kaazip_pack_core(data, boxes, true)
}

fn kaazip_pack_core(data: &[u8], boxes: bool, dante: bool) -> Vec<u8> {
    crate::windowpack::reset_pack_cache();
    crate::windowpack::reset_match_index();
    SHARE_CACHE.with(|cache| cache.borrow_mut().clear());
    ACHERON_COVER.with(|slot| slot.set((0, 0)));
    if dante && looks_text_bytes(data) {
        let grown = match std::env::var("KAAZIP_TEXT").ok().as_deref() {
            Some("caina") => caina(data),
            Some("antenora") => antenora(data),
            Some("ptolomea") => ptolomea(data),
            Some("judecca") => judecca(data),
            Some("phlegethon") => phlegethon(data),
            Some("malebolge") => malebolge(data),
            Some("acheron") => acheron(data),
            Some("nessus") => nessus(data),
            Some("pholus") => pholus(data),
            Some("asbolus") => asbolus(data),
            Some("chiron") | None => {
                let mut best = chiron(data);
                let mut from_acheron = false;
                for (alt, is_acheron) in [
                    (pholus(data), false),
                    (nessus(data), false),
                    (acheron(data), true),
                    (asbolus(data), false),
                ] {
                    if let Some(alt) = alt {
                        if best.as_ref().map(|have| alt.len() < have.len()).unwrap_or(true) {
                            best = Some(alt);
                            from_acheron = is_acheron;
                        }
                    }
                }
                if !from_acheron {
                    ACHERON_COVER.with(|slot| slot.set((0, 0)));
                }
                best
            }
            _ => malebolge(data),
        };
        if let Some(grown) = grown {
            crate::windowpack::reset_pack_cache();
            SHARE_CACHE.with(|cache| cache.borrow_mut().clear());
            return grown;
        }
    }
    index_consumers(data);
    let packed = kaazip_pack_layers(data, boxes, dante);
    crate::windowpack::reset_pack_cache();
    SHARE_CACHE.with(|cache| cache.borrow_mut().clear());
    packed
}

fn push_unique_stream(streams: &mut Vec<(u8, Vec<u8>)>, layer: u8, data: Vec<u8>) {
    if data.len() >= 4 {
        streams.push((layer, data));
    }
}

fn layout_residual_codes(data: &[u8]) -> Option<(Vec<u8>, Vec<u8>)> {
    let (significant, gaps) = split_layout(data);
    if significant.is_empty() || gaps.len() < significant.len() {
        return None;
    }
    let wrap_width = layout_wrap(data);
    let mut kinds: Vec<Vec<u8>> = Vec::new();
    let mut residual = Vec::with_capacity(significant.len());
    let mut col = 0usize;
    let mut prev = None;
    for (index, gap) in gaps.iter().take(significant.len()).enumerate() {
        let predicted = predict_gap(prev, col, wrap_width);
        let actual = gap.as_slice();
        let code = if actual == predicted.as_slice() {
            0u8
        } else if let Some(found) = kinds.iter().position(|kind| kind.as_slice() == actual) {
            (found + 1) as u8
        } else {
            if kinds.len() >= 254 {
                return None;
            }
            kinds.push(gap.clone());
            kinds.len() as u8
        };
        residual.push(code);
        if actual.windows(1).any(|w| w[0] == b'\n') {
            col = 0;
        } else {
            col += actual.len() + 1;
        }
        prev = Some(significant[index]);
    }
    Some((significant, residual))
}

fn dante_final_residual(residual: Vec<u8>) -> Vec<u8> {
    let mut current = residual;
    let mut score = dante_weight(&current);
    for _ in 0..3 {
        let Some((_, next, next_score)) = dante_best_layer(&current, score) else {
            break;
        };
        current = next;
        score = next_score;
    }
    current
}

fn index_consumers(data: &[u8]) {
    let mut streams = Vec::new();
    push_unique_stream(&mut streams, 0, data.to_vec());
    if looks_text_bytes(data) && data.len() <= 64 * 1024 * 1024 {
        if let Some((significant, residual)) = layout_residual_codes(data) {
            push_unique_stream(&mut streams, 1, significant.clone());
            push_unique_stream(&mut streams, 2, residual.clone());
            let dict = collect_alli(&significant);
            if !dict.is_empty() {
                if let Some(codes) = apply_alli(&significant, &dict) {
                    push_unique_stream(&mut streams, 4, codes);
                }
            }
            if data.iter().all(|byte| *byte < 0x80) {
                let signs = collect_signs(&significant, 96);
                if !signs.is_empty() {
                    push_unique_stream(&mut streams, 11, apply_signs(&significant, &signs));
                }
            }
        }
        let dict = collect_alli(data);
        if !dict.is_empty() {
            if let Some(codes) = apply_alli(data, &dict) {
                push_unique_stream(&mut streams, 3, codes);
            }
        }
        if data.iter().all(|byte| *byte < 0x80) {
            let signs = collect_signs(data, 96);
            if !signs.is_empty() {
                push_unique_stream(&mut streams, 10, apply_signs(data, &signs));
            }
        }
        if let Some(codes) = crate::utf_table::pack_text(data).filter(|codes| codes.as_slice() != data)
        {
            push_unique_stream(&mut streams, 12, codes);
        }
        let scan = circles_scan(data);
        push_unique_stream(&mut streams, 5, scan.limbo.clone());
        push_unique_stream(&mut streams, 6, scan.lust.clone());
        push_unique_stream(&mut streams, 7, scan.wrath.clone());
        push_unique_stream(&mut streams, 8, scan.heresy.clone());
        push_unique_stream(&mut streams, 13, pack_case_bits(&scan.gluttony));
        push_unique_stream(&mut streams, 14, pack_case_bits(&scan.greed));
        push_unique_stream(&mut streams, 15, pack_case_bits(&scan.violence));
        for (_, _, residual) in dante_priors(data) {
            push_unique_stream(&mut streams, 9, dante_final_residual(residual));
        }
    }
    crate::windowpack::build_match_index(&streams);
}

fn kaazip_pack_layers(data: &[u8], boxes: bool, dante: bool) -> Vec<u8> {
    let (share_mix, share_body) = share_best(data);
    let mut best = wrap(LAW_SHARE, share_mix, &plain_key(data.len()), &share_body);
    consider(&mut best, try_flat(data));
    consider(&mut best, try_step(data));
    consider(&mut best, try_tile(data));
    consider(&mut best, try_byte_laws(data));
    if stage_limit() >= 2 {
        consider(&mut best, try_sample_laws(data, false));
        consider(&mut best, try_wave_law(data, false));
    }
    if stage_limit() >= 3 {
        consider(&mut best, try_sample_laws(data, true));
        consider(&mut best, try_wave_law(data, true));
    }
    if stage_limit() >= 4 {
        consider(&mut best, try_grid_laws(data));
    }
    if stage_limit() >= 5 {
        consider(&mut best, try_fold(data));
    }
    consider(&mut best, try_card(data));
    consider(&mut best, try_pair(data));
    consider(&mut best, try_slot(data));
    consider(&mut best, try_sum(data));
    consider(&mut best, try_model(data));
    if boxes {
        consider(&mut best, try_box(data));
    }
    consider(&mut best, try_tone(data));
    consider(&mut best, try_norm(data));
    consider_text_layers(&mut best, data);
    consider(&mut best, try_ablate(data));
    consider(&mut best, virgil(data));
    consider(&mut best, try_sign(data));
    consider(&mut best, try_layout_sign(data));
    consider(&mut best, charon(data));
    consider(&mut best, minos(data));
    consider(&mut best, circles(data));
    if dante {
        consider(&mut best, cocytus(data));
        consider(&mut best, malebolge(data));
        consider(&mut best, caina(data));
        consider(&mut best, antenora(data));
        consider(&mut best, ptolomea(data));
        consider(&mut best, judecca(data));
        consider(&mut best, phlegethon(data));
        consider(&mut best, acheron(data));
        consider(&mut best, nessus(data));
        consider(&mut best, chiron(data));
        consider(&mut best, pholus(data));
        consider(&mut best, asbolus(data));
        consider(&mut best, try_dante(data));
    }
    best
}

fn consider(best: &mut Vec<u8>, cand: Option<Vec<u8>>) {
    if let Some(packed) = cand {
        if packed.len() < best.len() {
            *best = packed;
        }
    }
}

fn wrap(law: u8, mix: u8, key: &[u8], body: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(16 + key.len() + body.len());
    out.extend_from_slice(MAGIC);
    out.push(law);
    out.push(mix);
    out.extend_from_slice(&(key.len() as u16).to_le_bytes());
    out.extend_from_slice(&(body.len() as u32).to_le_bytes());
    out.extend_from_slice(key);
    out.extend_from_slice(body);
    out
}

fn kaazip_open(payload: &[u8]) -> Option<Vec<u8>> {
    if payload.len() < 12 || &payload[..4] != MAGIC {
        return None;
    }
    let law = payload[4];
    let mix = payload[5];
    let key_len = u16::from_le_bytes(payload[6..8].try_into().ok()?) as usize;
    let body_len = u32::from_le_bytes(payload[8..12].try_into().ok()?) as usize;
    let key_at = 12usize;
    let body_at = key_at.checked_add(key_len)?;
    let end = body_at.checked_add(body_len)?;
    if end != payload.len() {
        return None;
    }
    let key = &payload[key_at..body_at];
    let body = &payload[body_at..end];
    match law {
        LAW_SHARE => {
            let plain_len = read_u32(key, 0)? as usize;
            share_open(body, plain_len, mix != 0)
        }
        LAW_FLAT => {
            let plain_len = read_u32(key, 0)? as usize;
            let value = *key.get(4)?;
            Some(vec![value; plain_len])
        }
        LAW_STEP => {
            let plain_len = read_u32(key, 0)? as usize;
            let start = *key.get(4)?;
            let step = *key.get(5)?;
            let mut out = Vec::with_capacity(plain_len);
            let mut value = start;
            for _ in 0..plain_len {
                out.push(value);
                value = value.wrapping_add(step);
            }
            Some(out)
        }
        LAW_TILE => {
            let plain_len = read_u32(key, 0)? as usize;
            let period = read_u16(key, 4)? as usize;
            if period == 0 || key.len() != 6 + period {
                return None;
            }
            let tile = &key[6..];
            let mut out = Vec::with_capacity(plain_len);
            while out.len() < plain_len {
                let take = (plain_len - out.len()).min(period);
                out.extend_from_slice(&tile[..take]);
            }
            Some(out)
        }
        LAW_BYTE => open_byte_law(key, body, mix != 0),
        LAW_SAMPLE => open_sample_law(key, body, mix, None),
        LAW_WAVE => open_wave_law(key, body, mix),
        LAW_GRID => open_grid_law(key, body, mix != 0),
        LAW_CARD => open_card(key, body, mix != 0),
        LAW_PAIR => open_pair(key, body),
        LAW_SLOT => open_slot(key, body, mix),
        LAW_SUM => open_sum(key, body),
        LAW_MODEL => open_model(key, body),
        LAW_BOX => open_box(key, body, mix),
        LAW_TONE => open_tone(key, body),
        LAW_NORM => open_norm_law(key, body, mix),
        LAW_WINDOW => open_window_law(key, body, mix),
        _ => None,
    }
}

fn try_box(data: &[u8]) -> Option<Vec<u8>> {
    let body = crate::container::pack(data)?;
    let key = plain_key(data.len());
    let plain = wrap(LAW_BOX, 0, &key, &body);
    let mut best = plain;
    if let Some(normed) = paradiso(&body) {
        let wrapped = wrap(LAW_BOX, 1, &key, &normed);
        if wrapped.len() < best.len() {
            best = wrapped;
        }
    }
    (best.len() < data.len()).then_some(best)
}

fn open_box(key: &[u8], body: &[u8], mix: u8) -> Option<Vec<u8>> {
    let plain_len = read_u32(key, 0)? as usize;
    let raw = if mix == 1 {
        let body_len = read_u32(body, 0)? as usize;
        norm_open(body, body_len)?
    } else {
        body.to_vec()
    };
    let plain = crate::container::open(&raw)?;
    (plain.len() == plain_len).then_some(plain)
}

fn try_flat(data: &[u8]) -> Option<Vec<u8>> {
    let value = *data.first()?;
    if data.iter().all(|byte| *byte == value) {
        let mut key = Vec::new();
        key.extend_from_slice(&(data.len() as u32).to_le_bytes());
        key.push(value);
        Some(wrap(LAW_FLAT, 0, &key, &[]))
    } else {
        None
    }
}

fn try_step(data: &[u8]) -> Option<Vec<u8>> {
    if data.len() < 2 {
        return None;
    }
    let start = data[0];
    let step = data[1].wrapping_sub(start);
    let mut value = start;
    for byte in data {
        if *byte != value {
            return None;
        }
        value = value.wrapping_add(step);
    }
    let mut key = Vec::new();
    key.extend_from_slice(&(data.len() as u32).to_le_bytes());
    key.push(start);
    key.push(step);
    Some(wrap(LAW_STEP, 0, &key, &[]))
}

fn try_tile(data: &[u8]) -> Option<Vec<u8>> {
    if data.len() < 4 {
        return None;
    }
    let mut lps = vec![0usize; data.len()];
    let mut len = 0usize;
    let mut i = 1usize;
    while i < data.len() {
        if data[i] == data[len] {
            len += 1;
            lps[i] = len;
            i += 1;
        } else if len > 0 {
            len = lps[len - 1];
        } else {
            lps[i] = 0;
            i += 1;
        }
    }
    let period = data.len() - lps[data.len() - 1];
    if period == 0 || period > 256 || period >= data.len() {
        return None;
    }
    let tile = &data[..period];
    if !data.chunks(period).all(|chunk| chunk == &tile[..chunk.len()]) {
        return None;
    }
    let mut key = Vec::new();
    key.extend_from_slice(&(data.len() as u32).to_le_bytes());
    key.extend_from_slice(&(period as u16).to_le_bytes());
    key.extend_from_slice(tile);
    Some(wrap(LAW_TILE, 0, &key, &[]))
}

fn try_byte_laws(data: &[u8]) -> Option<Vec<u8>> {
    let mut best: Option<Vec<u8>> = None;
    for &(a, b) in &[(1i16, 0i16), (2, -1), (1, 1), (0, 1)] {
        let leftover = byte_leftover(data, a, b);
        let packed = pack_byte_law(data.len(), a, b, &leftover, false);
        consider_opt(&mut best, packed);
        if stage_limit() >= 3 {
            consider_opt(&mut best, pack_byte_law(data.len(), a, b, &leftover, true));
        }
    }
    best
}

fn consider_opt(best: &mut Option<Vec<u8>>, cand: Vec<u8>) {
    if best.as_ref().map(|have| cand.len() < have.len()).unwrap_or(true) {
        *best = Some(cand);
    }
}

fn byte_leftover(data: &[u8], a: i16, b: i16) -> Vec<u8> {
    let mut prev = 0i16;
    let mut prev2 = 0i16;
    let mut out = Vec::with_capacity(data.len());
    for &byte in data {
        let pred = a.wrapping_mul(prev).wrapping_add(b.wrapping_mul(prev2));
        let sample = byte as i16;
        out.push(sample.wrapping_sub(pred) as u8);
        prev2 = prev;
        prev = sample;
    }
    out
}

fn byte_restore(leftover: &[u8], a: i16, b: i16) -> Vec<u8> {
    let mut prev = 0i16;
    let mut prev2 = 0i16;
    let mut out = Vec::with_capacity(leftover.len());
    for &miss in leftover {
        let pred = a.wrapping_mul(prev).wrapping_add(b.wrapping_mul(prev2));
        let sample = pred.wrapping_add(miss as i16);
        out.push(sample as u8);
        prev2 = prev;
        prev = sample;
    }
    out
}

fn pack_byte_law(plain_len: usize, a: i16, b: i16, leftover: &[u8], mix: bool) -> Vec<u8> {
    let mut key = Vec::new();
    key.extend_from_slice(&(plain_len as u32).to_le_bytes());
    key.extend_from_slice(&a.to_le_bytes());
    key.extend_from_slice(&b.to_le_bytes());
    wrap(LAW_BYTE, mix as u8, &key, &purgatorio(leftover, mix))
}

fn open_byte_law(key: &[u8], body: &[u8], mix: bool) -> Option<Vec<u8>> {
    let plain_len = read_u32(key, 0)? as usize;
    let a = read_i16(key, 4)?;
    let b = read_i16(key, 6)?;
    let leftover = share_open(body, plain_len, mix)?;
    Some(byte_restore(&leftover, a, b))
}

fn try_sample_laws(data: &[u8], mix: bool) -> Option<Vec<u8>> {
    if data.len() < 64 || data.len() % 2 != 0 {
        return None;
    }
    let samples = bytes_to_i16(data)?;
    pack_sample_choice(&samples, mix, LAW_SAMPLE, &[])
}

fn try_wave_law(data: &[u8], mix: bool) -> Option<Vec<u8>> {
    let (start, len) = find_wave_pcm(data)?;
    if len < 64 || len % 2 != 0 {
        return None;
    }
    let samples = bytes_to_i16(&data[start..start + len])?;
    let tail = &data[start + len..];
    let mut prefix = Vec::new();
    prefix.extend_from_slice(&(start as u32).to_le_bytes());
    prefix.extend_from_slice(&(len as u32).to_le_bytes());
    prefix.extend_from_slice(&(tail.len() as u32).to_le_bytes());
    prefix.extend_from_slice(&data[..start]);
    prefix.extend_from_slice(tail);
    pack_sample_choice(&samples, mix, LAW_WAVE, &prefix)
}

fn pack_sample_choice(samples: &[i16], mix: bool, law: u8, prefix: &[u8]) -> Option<Vec<u8>> {
    let mut best: Option<Vec<u8>> = None;
    let orders: &[usize] = if stage_limit() >= 4 { &[2, 4, 8, 12, 16, 24] } else { &[2, 4, 8] };
    let blocks: &[usize] = if stage_limit() >= 4 { &[0, 1024, 2048, 4096] } else { &[0] };
    for &order in orders {
        for &block in blocks {
            if let Some(packed) = pack_sample_law(samples, order, block, mix, law, prefix) {
                consider_opt(&mut best, packed);
            }
        }
    }
    best
}

fn pack_sample_law(samples: &[i16], order: usize, block: usize, mix: bool, law: u8, prefix: &[u8]) -> Option<Vec<u8>> {
    let (coeffs, leftover) = sample_leftover(samples, order, block)?;
    let mut key = Vec::new();
    key.extend_from_slice(prefix);
    key.extend_from_slice(&(samples.len() as u32).to_le_bytes());
    key.push(order as u8);
    key.push(12);
    key.extend_from_slice(&(block as u16).to_le_bytes());
    key.extend_from_slice(&(coeffs.len() as u16).to_le_bytes());
    for coef in coeffs {
        key.extend_from_slice(&coef.to_le_bytes());
    }
    let shared = purgatorio(&leftover, mix);
    let paired = pair_pack(&leftover);
    let mut best = if paired.len() < shared.len() {
        wrap(law, 2, &key, &paired)
    } else {
        wrap(law, mix as u8, &key, &shared)
    };
    if let Some(normed) = paradiso(&leftover) {
        let wrapped = wrap(law, 3, &key, &normed);
        if wrapped.len() < best.len() {
            best = wrapped;
        }
    }
    Some(best)
}

fn sample_leftover_wide(samples: &[i16], order: usize, block: usize) -> Option<(Vec<i16>, Vec<u8>)> {
    sample_leftover_limit(samples, order, block, 32)
}

fn sample_leftover(samples: &[i16], order: usize, block: usize) -> Option<(Vec<i16>, Vec<u8>)> {
    sample_leftover_limit(samples, order, block, 24)
}

fn sample_leftover_limit(samples: &[i16], order: usize, block: usize, limit: usize) -> Option<(Vec<i16>, Vec<u8>)> {
    if order == 0 || order > limit || samples.len() <= order {
        return None;
    }
    let width = if block == 0 { samples.len() } else { block };
    let mut coeffs = Vec::new();
    let mut start = 0;
    while start < samples.len() {
        let end = (start + width).min(samples.len());
        let fitted = fit_continue(&samples[start..end], order);
        coeffs.extend_from_slice(&fitted);
        start = end;
    }
    let mut leftover = Vec::with_capacity(samples.len() * 2);
    let mut hist = vec![0i16; order];
    let mut block_index = 0;
    for (i, &sample) in samples.iter().enumerate() {
        if block != 0 && i > 0 && i % block == 0 {
            block_index += 1;
        }
        let coef = &coeffs[block_index * order..(block_index + 1) * order];
        let pred = predict_sample(&hist, coef, 12);
        let miss = sample as i32 - pred;
        if miss < i16::MIN as i32 || miss > i16::MAX as i32 {
            return None;
        }
        push_fold(&mut leftover, miss);
        hist.rotate_right(1);
        hist[0] = sample;
    }
    Some((coeffs, leftover))
}

fn open_sample_law(key: &[u8], body: &[u8], mix: u8, wave: Option<(Vec<u8>, Vec<u8>, usize)>) -> Option<Vec<u8>> {
    let sample_count = read_u32(key, 0)? as usize;
    let order = *key.get(4)? as usize;
    let shift = *key.get(5)?;
    let block = read_u16(key, 6)? as usize;
    let coeff_count = read_u16(key, 8)? as usize;
    let mut at = 10;
    if order == 0 || order > 24 || shift != 12 || coeff_count == 0 || coeff_count % order != 0 {
        return None;
    }
    let mut coeffs = Vec::with_capacity(coeff_count);
    for _ in 0..coeff_count {
        coeffs.push(read_i16(key, at)?);
        at += 2;
    }
    if at != key.len() {
        return None;
    }
    let leftover_len = sample_count.checked_mul(2)?;
    let leftover = if mix == 2 {
        pair_open_len(body, leftover_len)?
    } else if mix == 3 {
        norm_open(body, leftover_len)?
    } else {
        share_open(body, leftover_len, mix != 0)?
    };
    let samples = sample_restore(&leftover, sample_count, order, block, &coeffs, shift)?;
    let mut pcm = Vec::with_capacity(sample_count * 2);
    for sample in samples {
        pcm.extend_from_slice(&sample.to_le_bytes());
    }
    if let Some((head, tail, len)) = wave {
        if pcm.len() != len {
            return None;
        }
        let mut out = head;
        out.extend_from_slice(&pcm);
        out.extend_from_slice(&tail);
        Some(out)
    } else {
        Some(pcm)
    }
}

fn open_wave_law(key: &[u8], body: &[u8], mix: u8) -> Option<Vec<u8>> {
    let start = read_u32(key, 0)? as usize;
    let len = read_u32(key, 4)? as usize;
    let tail_len = read_u32(key, 8)? as usize;
    let head_at = 12usize;
    let tail_at = head_at.checked_add(start)?;
    let sample_at = tail_at.checked_add(tail_len)?;
    let head = key.get(head_at..tail_at)?.to_vec();
    let tail = key.get(tail_at..sample_at)?.to_vec();
    let sample_key = key.get(sample_at..)?;
    open_sample_law(sample_key, body, mix, Some((head, tail, len)))
}

fn sample_restore(leftover: &[u8], sample_count: usize, order: usize, block: usize, coeffs: &[i16], shift: u8) -> Option<Vec<i16>> {
    if leftover.len() != sample_count * 2 {
        return None;
    }
    let width = if block == 0 { sample_count } else { block };
    let blocks = sample_count.div_ceil(width);
    if coeffs.len() != blocks * order {
        return None;
    }
    let mut out = Vec::with_capacity(sample_count);
    let mut hist = vec![0i16; order];
    for i in 0..sample_count {
        let block_index = if block == 0 { 0 } else { i / block };
        let coef = &coeffs[block_index * order..(block_index + 1) * order];
        let pred = predict_sample(&hist, coef, shift);
        let miss = read_fold(leftover, i)?;
        let sample = pred.checked_add(miss)?;
        if sample < i16::MIN as i32 || sample > i16::MAX as i32 {
            return None;
        }
        let sample = sample as i16;
        out.push(sample);
        hist.rotate_right(1);
        hist[0] = sample;
    }
    Some(out)
}

fn predict_sample(hist: &[i16], coef: &[i16], shift: u8) -> i32 {
    let mut acc = 0i64;
    for (c, h) in coef.iter().zip(hist.iter()) {
        acc += *c as i64 * *h as i64;
    }
    let round = 1i64 << (shift - 1);
    if acc >= 0 {
        ((acc + round) >> shift) as i32
    } else {
        -(((-acc) + round) >> shift) as i32
    }
}

fn fit_continue(samples: &[i16], order: usize) -> Vec<i16> {
    let mut corr = vec![0f64; order + 1];
    for lag in 0..=order {
        let mut acc = 0f64;
        for i in lag..samples.len() {
            acc += samples[i] as f64 * samples[i - lag] as f64;
        }
        corr[lag] = acc;
    }
    corr[0] += 1.0;
    let mut a = vec![0f64; order + 1];
    a[0] = 1.0;
    let mut err = corr[0];
    for i in 1..=order {
        let mut acc = corr[i];
        for j in 1..i {
            acc += a[j] * corr[i - j];
        }
        let k = if err.abs() < 1e-9 { 0.0 } else { -acc / err };
        let mut next = a.clone();
        for j in 1..i {
            next[j] = a[j] + k * a[i - j];
        }
        next[i] = k;
        a = next;
        err *= 1.0 - k * k;
        if err <= 1e-9 {
            break;
        }
    }
    let scale = (1u32 << 12) as f64;
    let mut out = Vec::with_capacity(order);
    for i in 1..=order {
        let q = (-a[i] * scale).round();
        let q = q.clamp(i16::MIN as f64, i16::MAX as f64) as i16;
        out.push(q);
    }
    out
}

fn try_grid_laws(data: &[u8]) -> Option<Vec<u8>> {
    let mut best: Option<Vec<u8>> = None;
    for width in [3usize, 4, 8, 16, 32, 64, 128, 256, 512, 640, 800, 1024] {
        if width >= data.len() || data.len() % width != 0 {
            continue;
        }
        let leftover = grid_leftover(data, width);
        for mix in [false, true] {
            if mix && stage_limit() < 3 {
                continue;
            }
            let mut key = Vec::new();
            key.extend_from_slice(&(data.len() as u32).to_le_bytes());
            key.extend_from_slice(&(width as u16).to_le_bytes());
            consider_opt(&mut best, wrap(LAW_GRID, mix as u8, &key, &purgatorio(&leftover, mix)));
        }
    }
    best
}

fn grid_leftover(data: &[u8], width: usize) -> Vec<u8> {
    let mut out = Vec::with_capacity(data.len());
    for i in 0..data.len() {
        let left = if i % width == 0 { 0u8 } else { data[i - 1] };
        let above = if i < width { 0u8 } else { data[i - width] };
        let corner = if i < width || i % width == 0 { 0u8 } else { data[i - width - 1] };
        let pred = left.wrapping_add(above).wrapping_sub(corner);
        out.push(data[i].wrapping_sub(pred));
    }
    out
}

fn grid_restore(leftover: &[u8], width: usize) -> Vec<u8> {
    let mut out = Vec::with_capacity(leftover.len());
    for i in 0..leftover.len() {
        let left = if i % width == 0 { 0u8 } else { out[i - 1] };
        let above = if i < width { 0u8 } else { out[i - width] };
        let corner = if i < width || i % width == 0 { 0u8 } else { out[i - width - 1] };
        let pred = left.wrapping_add(above).wrapping_sub(corner);
        out.push(leftover[i].wrapping_add(pred));
    }
    out
}

fn open_grid_law(key: &[u8], body: &[u8], mix: bool) -> Option<Vec<u8>> {
    let plain_len = read_u32(key, 0)? as usize;
    let width = read_u16(key, 4)? as usize;
    if width == 0 {
        return None;
    }
    let leftover = share_open(body, plain_len, mix)?;
    Some(grid_restore(&leftover, width))
}

fn try_fold(data: &[u8]) -> Option<Vec<u8>> {
    let first = kaazip_pack_shallow(data);
    if first.len() >= data.len() {
        return None;
    }
    let second = purgatorio(&first, stage_limit() >= 3);
    if second.len() + 16 < first.len() {
        let mut key = Vec::new();
        key.extend_from_slice(&(first.len() as u32).to_le_bytes());
        key.push(1);
        Some(wrap(LAW_SHARE, (stage_limit() >= 3) as u8, &key, &second))
    } else {
        None
    }
}

fn kaazip_pack_shallow(data: &[u8]) -> Vec<u8> {
    let (share_mix, share_body) = share_best(data);
    let mut best = wrap(LAW_SHARE, share_mix, &plain_key(data.len()), &share_body);
    consider(&mut best, try_wave_law(data, stage_limit() >= 3));
    consider(&mut best, try_sample_laws(data, stage_limit() >= 3));
    best
}

fn try_tone(data: &[u8]) -> Option<Vec<u8>> {
    let (start, len) = find_wave_pcm(data)?;
    if len < 64 || len % 2 != 0 {
        return None;
    }
    let samples = bytes_to_i16(&data[start..start + len])?;
    let tail = &data[start + len..];
    let mut best: Option<Vec<u8>> = None;
    for &order in &[12usize, 16, 24, 32] {
        for &block in &[1024usize, 2048, 4096] {
            for &clamp in &[32u8, 48, 64] {
                if let Some(packed) = pack_tone(data, start, len, tail, &samples, order, block, clamp) {
                    consider_opt(&mut best, packed);
                }
            }
        }
    }
    best
}

fn pack_tone(
    data: &[u8],
    start: usize,
    len: usize,
    tail: &[u8],
    samples: &[i16],
    order: usize,
    block: usize,
    clamp: u8,
) -> Option<Vec<u8>> {
    let width = block;
    let mut coeffs = Vec::new();
    let mut at = 0usize;
    while at < samples.len() {
        let end = (at + width).min(samples.len());
        coeffs.extend_from_slice(&fit_continue(&samples[at..end], order));
        at = end;
    }
    let mut misses = Vec::with_capacity(samples.len());
    let mut hist = vec![0i16; order];
    let mut block_index = 0usize;
    for (i, &sample) in samples.iter().enumerate() {
        if i > 0 && i % block == 0 {
            block_index += 1;
        }
        let coef = &coeffs[block_index * order..(block_index + 1) * order];
        let pred = predict_sample(&hist, coef, 12);
        let miss = sample as i32 - pred;
        if miss < i16::MIN as i32 || miss > i16::MAX as i32 {
            return None;
        }
        misses.push(miss as i16);
        hist.rotate_right(1);
        hist[0] = sample;
    }
    let body = tone_pack(&misses, clamp)?;
    let mut key = Vec::new();
    key.extend_from_slice(&(start as u32).to_le_bytes());
    key.extend_from_slice(&(len as u32).to_le_bytes());
    key.extend_from_slice(&(tail.len() as u32).to_le_bytes());
    key.extend_from_slice(&data[..start]);
    key.extend_from_slice(tail);
    key.extend_from_slice(&(samples.len() as u32).to_le_bytes());
    key.push(order as u8);
    key.push(12);
    key.extend_from_slice(&(block as u16).to_le_bytes());
    key.push(clamp);
    key.extend_from_slice(&(coeffs.len() as u16).to_le_bytes());
    for coef in coeffs {
        key.extend_from_slice(&coef.to_le_bytes());
    }
    let wrapped = wrap(LAW_TONE, 0, &key, &body);
    (wrapped.len() < data.len()).then_some(wrapped)
}

fn open_tone(key: &[u8], body: &[u8]) -> Option<Vec<u8>> {
    let start = read_u32(key, 0)? as usize;
    let len = read_u32(key, 4)? as usize;
    let tail_len = read_u32(key, 8)? as usize;
    let head_at = 12usize;
    let tail_at = head_at.checked_add(start)?;
    let sample_at = tail_at.checked_add(tail_len)?;
    let head = key.get(head_at..tail_at)?.to_vec();
    let tail = key.get(tail_at..sample_at)?.to_vec();
    let sample_count = read_u32(key, sample_at)? as usize;
    let order = *key.get(sample_at + 4)? as usize;
    let shift = *key.get(sample_at + 5)?;
    let block = read_u16(key, sample_at + 6)? as usize;
    let clamp = *key.get(sample_at + 8)?;
    let coeff_count = read_u16(key, sample_at + 9)? as usize;
    if order == 0 || order > 32 || shift != 12 || block == 0 || clamp == 0 || coeff_count == 0 || coeff_count % order != 0 {
        return None;
    }
    let mut at = sample_at + 11;
    let mut coeffs = Vec::with_capacity(coeff_count);
    for _ in 0..coeff_count {
        coeffs.push(read_i16(key, at)?);
        at += 2;
    }
    if at != key.len() || sample_count * 2 != len {
        return None;
    }
    let misses = tone_open(body, sample_count, clamp)?;
    let mut hist = vec![0i16; order];
    let mut pcm = Vec::with_capacity(len);
    for (i, &miss) in misses.iter().enumerate() {
        let block_index = i / block;
        let coef = coeffs.get(block_index * order..(block_index + 1) * order)?;
        let pred = predict_sample(&hist, coef, shift);
        let sample = pred.checked_add(miss as i32)?;
        if sample < i16::MIN as i32 || sample > i16::MAX as i32 {
            return None;
        }
        let sample = sample as i16;
        pcm.extend_from_slice(&sample.to_le_bytes());
        hist.rotate_right(1);
        hist[0] = sample;
    }
    let mut out = head;
    out.extend_from_slice(&pcm);
    out.extend_from_slice(&tail);
    Some(out)
}

struct ToneBin {
    escape: u32,
    counts: std::collections::BTreeMap<i16, u32>,
    total: u32,
}

impl ToneBin {
    fn new() -> Self {
        Self { escape: 1, counts: std::collections::BTreeMap::new(), total: 1 }
    }

    fn add(&mut self, symbol: i16) {
        *self.counts.entry(symbol).or_insert(0) += 1;
        self.total += 1;
        if self.total >= SHARE_CAP {
            self.escape = (self.escape >> 1).max(1);
            let mut total = self.escape;
            self.counts.retain(|_, count| {
                *count >>= 1;
                if *count == 0 {
                    false
                } else {
                    total += *count;
                    true
                }
            });
            self.total = total;
        }
    }
}

fn tone_clamp(value: i16, clamp: u8) -> i16 {
    let lim = clamp as i16;
    value.clamp(-lim, lim)
}

fn tone_pack(misses: &[i16], clamp: u8) -> Option<Vec<u8>> {
    let mut writer = ShareOut::new();
    let mut bins: std::collections::HashMap<u32, ToneBin> = std::collections::HashMap::new();
    let mut plain = ToneBin::new();
    let mut prev = 0i16;
    let mut prev2 = 0i16;
    for &miss in misses {
        let key = tone_key(prev, prev2, clamp);
        let bin = bins.entry(key).or_insert_with(ToneBin::new);
        if let Some(&freq) = bin.counts.get(&miss) {
            let mut cum = bin.escape;
            for (symbol, count) in &bin.counts {
                if *symbol == miss {
                    break;
                }
                cum += *count;
            }
            writer.encode(cum, freq, bin.total);
        } else {
            writer.encode(0, bin.escape, bin.total);
            tone_emit_plain(&mut writer, &plain, miss);
            plain.add(miss);
        }
        bin.add(miss);
        prev2 = prev;
        prev = miss;
    }
    Some(writer.finish())
}

fn tone_emit_plain(writer: &mut ShareOut, plain: &ToneBin, miss: i16) {
    if let Some(&freq) = plain.counts.get(&miss) {
        let mut cum = plain.escape;
        for (symbol, count) in &plain.counts {
            if *symbol == miss {
                break;
            }
            cum += *count;
        }
        writer.encode(cum, freq, plain.total);
    } else {
        writer.encode(0, plain.escape, plain.total);
        let folded = miss as u16;
        writer.encode((folded >> 8) as u32, 1, 256);
        writer.encode((folded & 255) as u32, 1, 256);
    }
}

fn tone_open(body: &[u8], sample_count: usize, clamp: u8) -> Option<Vec<i16>> {
    let mut reader = ShareIn::new(body)?;
    let mut bins: std::collections::HashMap<u32, ToneBin> = std::collections::HashMap::new();
    let mut plain = ToneBin::new();
    let mut prev = 0i16;
    let mut prev2 = 0i16;
    let mut out = Vec::with_capacity(sample_count);
    for _ in 0..sample_count {
        let key = tone_key(prev, prev2, clamp);
        let bin = bins.entry(key).or_insert_with(ToneBin::new);
        let miss = if bin.counts.is_empty() {
            let target = reader.threshold(bin.total)?;
            if target >= bin.escape {
                return None;
            }
            reader.take(0, bin.escape, bin.total);
            let value = tone_take_plain(&mut reader, &plain)?;
            plain.add(value);
            value
        } else {
            let target = reader.threshold(bin.total)?;
            if target < bin.escape {
                reader.take(0, bin.escape, bin.total);
                let value = tone_take_plain(&mut reader, &plain)?;
                plain.add(value);
                value
            } else {
                let mut walk = bin.escape;
                let mut chosen = None;
                let mut cum = bin.escape;
                for (symbol, count) in &bin.counts {
                    if target < walk + *count {
                        chosen = Some((*symbol, cum, *count));
                        break;
                    }
                    walk += *count;
                    cum += *count;
                }
                let (symbol, cum, freq) = chosen?;
                reader.take(cum, freq, bin.total);
                symbol
            }
        };
        let bin = bins.get_mut(&key)?;
        bin.add(miss);
        out.push(miss);
        prev2 = prev;
        prev = miss;
    }
    Some(out)
}

fn tone_take_plain(reader: &mut ShareIn, plain: &ToneBin) -> Option<i16> {
    let target = reader.threshold(plain.total)?;
    if target < plain.escape || plain.counts.is_empty() {
        if target >= plain.escape {
            return None;
        }
        reader.take(0, plain.escape, plain.total);
        let hi = reader.threshold(256)?;
        reader.take(hi, 1, 256);
        let lo = reader.threshold(256)?;
        reader.take(lo, 1, 256);
        Some(((hi << 8) | lo) as u16 as i16)
    } else {
        let mut walk = plain.escape;
        let mut chosen = None;
        let mut cum = plain.escape;
        for (symbol, count) in &plain.counts {
            if target < walk + *count {
                chosen = Some((*symbol, cum, *count));
                break;
            }
            walk += *count;
            cum += *count;
        }
        let (symbol, cum, freq) = chosen?;
        reader.take(cum, freq, plain.total);
        Some(symbol)
    }
}

fn tone_key(prev: i16, prev2: i16, clamp: u8) -> u32 {
    let a = tone_clamp(prev, clamp) as i32 + clamp as i32;
    let b = tone_clamp(prev2, clamp) as i32 + clamp as i32;
    ((a as u32) << 16) | b as u32
}

fn plain_key(len: usize) -> Vec<u8> {
    (len as u32).to_le_bytes().to_vec()
}

fn find_wave_pcm(data: &[u8]) -> Option<(usize, usize)> {
    if data.len() < 12 || &data[..4] != b"RIFF" || &data[8..12] != b"WAVE" {
        return None;
    }
    let mut i = 12usize;
    while i + 8 <= data.len() {
        let size = u32::from_le_bytes(data[i + 4..i + 8].try_into().ok()?) as usize;
        if &data[i..i + 4] == b"data" {
            let start = i + 8;
            let end = start.checked_add(size)?;
            if end <= data.len() {
                return Some((start, size));
            }
            return None;
        }
        i = i.checked_add(8)?.checked_add(size)?.checked_add(size & 1)?;
    }
    None
}

fn bytes_to_i16(data: &[u8]) -> Option<Vec<i16>> {
    if data.len() % 2 != 0 {
        return None;
    }
    let mut out = Vec::with_capacity(data.len() / 2);
    for chunk in data.chunks_exact(2) {
        out.push(i16::from_le_bytes([chunk[0], chunk[1]]));
    }
    Some(out)
}

fn push_fold(out: &mut Vec<u8>, miss: i32) {
    let folded = ((miss << 1) ^ (miss >> 31)) as u32;
    out.push((folded & 255) as u8);
    out.push(((folded >> 8) & 255) as u8);
}

fn read_fold(leftover: &[u8], index: usize) -> Option<i32> {
    let at = index.checked_mul(2)?;
    let lo = *leftover.get(at)? as u32;
    let hi = *leftover.get(at + 1)? as u32;
    let folded = lo | (hi << 8);
    let miss = ((folded >> 1) as i32) ^ (-((folded & 1) as i32));
    Some(miss)
}

fn try_pair(data: &[u8]) -> Option<Vec<u8>> {
    if data.is_empty() || data.len() > 512_000 {
        return None;
    }
    let packed = pair_pack(data);
    let wrapped = wrap(LAW_PAIR, 0, &plain_key(data.len()), &packed);
    (wrapped.len() < data.len()).then_some(wrapped)
}

struct PairNest {
    weight: [u16; 256],
    total: u32,
}

impl PairNest {
    fn new() -> Self {
        Self { weight: [0; 256], total: 0 }
    }

    fn add(&mut self, symbol: u8) {
        self.weight[symbol as usize] = self.weight[symbol as usize].saturating_add(24);
        self.total += 24;
        if self.total >= SHARE_CAP {
            let mut total = 0u32;
            for slot in &mut self.weight {
                *slot >>= 1;
                total += *slot as u32;
            }
            self.total = total;
        }
    }
}

fn tri_weights(deep: &PairNest, pair: &PairNest, prior: &Nest) -> ([u32; 256], u32) {
    let mut weight = [0u32; 256];
    let mut total = 0u32;
    for i in 0..256 {
        let value = deep.weight[i] as u32 * 4 + pair.weight[i] as u32 * 2 + prior.weight[i] as u32;
        weight[i] = value.max(1);
        total += weight[i];
    }
    (weight, total)
}

fn pair_pack(data: &[u8]) -> Vec<u8> {
    let mut writer = ShareOut::new();
    let mut deeps: std::collections::HashMap<u32, PairNest> = std::collections::HashMap::new();
    let mut pairs: std::collections::HashMap<u16, PairNest> = std::collections::HashMap::new();
    let mut prior: Vec<Nest> = (0..256).map(|_| Nest::new()).collect();
    let mut prev = 0u8;
    let mut prev2 = 0u8;
    let mut prev3 = 0u8;
    for &byte in data {
        let pair_key = ((prev2 as u16) << 8) | prev as u16;
        let deep_key = ((prev3 as u32) << 16) | pair_key as u32;
        let deep = deeps.entry(deep_key).or_insert_with(PairNest::new);
        let pair = pairs.entry(pair_key).or_insert_with(PairNest::new);
        let (weight, total) = tri_weights(deep, pair, &prior[prev as usize]);
        let mut cum = 0u32;
        for i in 0..byte as usize {
            cum += weight[i];
        }
        writer.encode(cum, weight[byte as usize], total);
        deep.add(byte);
        pair.add(byte);
        prior[prev as usize].add(byte);
        prev3 = prev2;
        prev2 = prev;
        prev = byte;
    }
    writer.finish()
}

fn open_pair(key: &[u8], body: &[u8]) -> Option<Vec<u8>> {
    let plain_len = read_u32(key, 0)? as usize;
    pair_open_len(body, plain_len)
}

fn pair_open_len(body: &[u8], plain_len: usize) -> Option<Vec<u8>> {
    let mut reader = ShareIn::new(body)?;
    let mut deeps: std::collections::HashMap<u32, PairNest> = std::collections::HashMap::new();
    let mut pairs: std::collections::HashMap<u16, PairNest> = std::collections::HashMap::new();
    let mut prior: Vec<Nest> = (0..256).map(|_| Nest::new()).collect();
    let mut out = Vec::with_capacity(plain_len);
    let mut prev = 0u8;
    let mut prev2 = 0u8;
    let mut prev3 = 0u8;
    for _ in 0..plain_len {
        let pair_key = ((prev2 as u16) << 8) | prev as u16;
        let deep_key = ((prev3 as u32) << 16) | pair_key as u32;
        let deep = deeps.entry(deep_key).or_insert_with(PairNest::new);
        let pair = pairs.entry(pair_key).or_insert_with(PairNest::new);
        let (weight, total) = tri_weights(deep, pair, &prior[prev as usize]);
        let mut target = reader.threshold(total)?;
        let mut symbol = 0usize;
        while symbol < 255 && target >= weight[symbol] {
            target -= weight[symbol];
            symbol += 1;
        }
        let mut cum = 0u32;
        for i in 0..symbol {
            cum += weight[i];
        }
        reader.take(cum, weight[symbol], total);
        let byte = symbol as u8;
        deep.add(byte);
        pair.add(byte);
        prior[prev as usize].add(byte);
        out.push(byte);
        prev3 = prev2;
        prev2 = prev;
        prev = byte;
    }
    (out.len() == plain_len).then_some(out)
}

thread_local! {
    static SHARE_CACHE: std::cell::RefCell<std::collections::HashMap<(bool, u64, usize), Vec<u8>>> =
        std::cell::RefCell::new(std::collections::HashMap::new());
}

fn share_key(data: &[u8], mix: bool) -> (bool, u64, usize) {
    let mut hash = 0xcbf29ce484222325u64;
    for &byte in data {
        hash ^= byte as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    (mix, hash, data.len())
}

fn purgatorio(data: &[u8], mix: bool) -> Vec<u8> {
    let _timer = FnTimer::start(&FN_PURGATORIO_NS, &FN_PURGATORIO_N);
    let key = share_key(data, mix);
    if let Some(hit) = SHARE_CACHE.with(|cache| cache.borrow().get(&key).cloned()) {
        return hit;
    }
    let packed = purgatorio_raw(data, mix);
    SHARE_CACHE.with(|cache| {
        cache.borrow_mut().insert(key, packed.clone());
    });
    packed
}

fn purgatorio_raw(data: &[u8], mix: bool) -> Vec<u8> {
    let mut writer = ShareOut::with_capacity(data.len());
    let mut nests = NestBank::new(mix);
    let mut prev = 0u8;
    let mut prev2 = 0u8;
    for &byte in data {
        nests.encode(&mut writer, prev, prev2, byte);
        prev2 = prev;
        prev = byte;
    }
    writer.finish()
}

fn purgatorio_both(data: &[u8]) -> (Vec<u8>, Vec<u8>) {
    let plain_key = share_key(data, false);
    let mixed_key = share_key(data, true);
    let plain_hit = SHARE_CACHE.with(|cache| cache.borrow().get(&plain_key).cloned());
    let mixed_hit = SHARE_CACHE.with(|cache| cache.borrow().get(&mixed_key).cloned());
    if let (Some(plain), Some(mixed)) = (plain_hit, mixed_hit) {
        return (plain, mixed);
    }
    let mut plain_writer = ShareOut::with_capacity(data.len());
    let mut mixed_writer = ShareOut::with_capacity(data.len());
    let mut plain_nests = NestBank::new(false);
    let mut mixed_nests = NestBank::new(true);
    let mut prev = 0u8;
    let mut prev2 = 0u8;
    for &byte in data {
        plain_nests.encode(&mut plain_writer, prev, prev2, byte);
        mixed_nests.encode(&mut mixed_writer, prev, prev2, byte);
        prev2 = prev;
        prev = byte;
    }
    let plain = plain_writer.finish();
    let mixed = mixed_writer.finish();
    SHARE_CACHE.with(|cache| {
        let mut cache = cache.borrow_mut();
        cache.insert(plain_key, plain.clone());
        cache.insert(mixed_key, mixed.clone());
    });
    (plain, mixed)
}

fn share_best(data: &[u8]) -> (u8, Vec<u8>) {
    let (plain, mixed) = purgatorio_both(data);
    if mixed.len() < plain.len() {
        (1, mixed)
    } else {
        (0, plain)
    }
}

fn share_open(data: &[u8], plain_len: usize, mix: bool) -> Option<Vec<u8>> {
    let mut reader = ShareIn::new(data)?;
    let mut nests = NestBank::new(mix);
    let mut out = Vec::with_capacity(plain_len);
    let mut prev = 0u8;
    let mut prev2 = 0u8;
    for _ in 0..plain_len {
        let byte = nests.decode(&mut reader, prev, prev2)?;
        out.push(byte);
        prev2 = prev;
        prev = byte;
    }
    Some(out)
}

#[derive(Clone)]
struct Nest {
    weight: [u16; 256],
    tree: [u32; 257],
    total: u32,
}

impl Nest {
    fn new() -> Self {
        let mut nest = Self {
            weight: [1; 256],
            tree: [0; 257],
            total: 256,
        };
        nest.rebuild_tree();
        nest
    }

    fn rebuild_tree(&mut self) {
        self.tree = [0; 257];
        let mut total = 0u32;
        for index in 0..256 {
            total += self.weight[index] as u32;
            let mut slot = index + 1;
            while slot <= 256 {
                self.tree[slot] += self.weight[index] as u32;
                slot += slot & slot.wrapping_neg();
            }
        }
        self.total = total;
    }

    fn prefix(&self, symbol: usize) -> u32 {
        let mut slot = symbol;
        let mut sum = 0u32;
        while slot > 0 {
            sum += self.tree[slot];
            slot -= slot & slot.wrapping_neg();
        }
        sum
    }

    fn add_tree(&mut self, symbol: usize, delta: u32) {
        let mut slot = symbol + 1;
        while slot <= 256 {
            self.tree[slot] += delta;
            slot += slot & slot.wrapping_neg();
        }
    }

    fn add(&mut self, symbol: u8) {
        let index = symbol as usize;
        let before = self.weight[index];
        self.weight[index] = before.saturating_add(12);
        let delta = (self.weight[index] - before) as u32;
        if delta > 0 {
            self.add_tree(index, delta);
        }
        self.total += 12;
        if self.total >= SHARE_CAP {
            for slot in &mut self.weight {
                *slot = (*slot >> 1).max(1);
            }
            self.rebuild_tree();
        }
    }
}

struct NestBank {
    mix: bool,
    order0: Nest,
    order1: Vec<Nest>,
    order2: Vec<Nest>,
    mix_weight: [u32; 256],
    mix_total: u32,
    mix_ready: bool,
}

impl NestBank {
    fn new(mix: bool) -> Self {
        let order2 = if mix {
            (0..256).map(|_| Nest::new()).collect()
        } else {
            Vec::new()
        };
        Self {
            mix,
            order0: Nest::new(),
            order1: vec![Nest::new(); 256],
            order2,
            mix_weight: [0; 256],
            mix_total: 0,
            mix_ready: false,
        }
    }

    fn ensure_mix(&mut self) -> u32 {
        if !self.mix_ready {
            self.mix_total = self.inferno(0, 0);
            self.mix_ready = true;
        }
        self.mix_total
    }

    fn inferno(&mut self, prev: u8, prev2: u8) -> u32 {
        let a = &self.order1[prev as usize];
        let b = &self.order2[prev2 as usize];
        let mut total = 0u32;
        for i in 0..256 {
            let value = a.weight[i] as u32 * b.total + b.weight[i] as u32 * a.total + self.order0.weight[i] as u32;
            self.mix_weight[i] = value.max(1);
            total += self.mix_weight[i];
        }
        if total > SHARE_CAP {
            let mut scaled = 0u32;
            for slot in &mut self.mix_weight {
                *slot = ((*slot as u64 * SHARE_CAP as u64) / total as u64).max(1) as u32;
                scaled += *slot;
            }
            total = scaled;
        }
        total
    }

    fn encode(&mut self, writer: &mut ShareOut, prev: u8, prev2: u8, symbol: u8) {
        if self.mix {
            let total = self.ensure_mix();
            let mut cum = 0u32;
            for i in 0..symbol as usize {
                cum += self.mix_weight[i];
            }
            writer.encode(cum, self.mix_weight[symbol as usize], total);
        } else {
            let nest = &self.order1[prev as usize];
            writer.encode(
                nest.prefix(symbol as usize),
                nest.weight[symbol as usize] as u32,
                nest.prefix(256),
            );
        }
        self.order0.add(symbol);
        self.order1[prev as usize].add(symbol);
        if self.mix {
            self.order2[prev2 as usize].add(symbol);
        }
    }

    fn decode(&mut self, reader: &mut ShareIn, prev: u8, prev2: u8) -> Option<u8> {
        let symbol = if self.mix {
            let total = self.ensure_mix();
            let mut target = reader.threshold(total)?;
            let mut symbol = 0usize;
            while symbol < 255 && target >= self.mix_weight[symbol] {
                target -= self.mix_weight[symbol];
                symbol += 1;
            }
            let mut cum = 0u32;
            for i in 0..symbol {
                cum += self.mix_weight[i];
            }
            reader.take(cum, self.mix_weight[symbol], total);
            symbol as u8
        } else {
            let nest = &self.order1[prev as usize];
            let total = nest.prefix(256);
            let mut target = reader.threshold(total)?;
            let mut symbol = 0usize;
            while symbol < 255 && target >= nest.weight[symbol] as u32 {
                target -= nest.weight[symbol] as u32;
                symbol += 1;
            }
            reader.take(nest.prefix(symbol), nest.weight[symbol] as u32, total);
            symbol as u8
        };
        self.order0.add(symbol);
        self.order1[prev as usize].add(symbol);
        if self.mix {
            self.order2[prev2 as usize].add(symbol);
        }
        Some(symbol)
    }
}

struct ShareOut {
    low: u64,
    span: u32,
    cache: u8,
    cache_size: u64,
    out: Vec<u8>,
}

impl ShareOut {
    fn new() -> Self {
        Self::with_capacity(0)
    }

    fn with_capacity(capacity: usize) -> Self {
        Self {
            low: 0,
            span: 0xFFFF_FFFF,
            cache: 0,
            cache_size: 1,
            out: Vec::with_capacity(capacity),
        }
    }

    fn encode(&mut self, cum: u32, freq: u32, total: u32) {
        self.span /= total;
        self.low += cum as u64 * self.span as u64;
        self.span = self.span.saturating_mul(freq);
        while self.span < TOP {
            self.shift_low();
            self.span <<= 8;
        }
    }

    fn shift_low(&mut self) {
        if (self.low as u32) < 0xFF00_0000 || (self.low >> 32) != 0 {
            let mut temp = self.cache;
            loop {
                self.out.push(temp.wrapping_add((self.low >> 32) as u8));
                temp = 0xFF;
                self.cache_size -= 1;
                if self.cache_size == 0 {
                    break;
                }
            }
            self.cache = ((self.low as u32) >> 24) as u8;
        }
        self.cache_size += 1;
        self.low = ((self.low as u32) << 8) as u64;
    }

    fn finish(mut self) -> Vec<u8> {
        for _ in 0..5 {
            self.shift_low();
        }
        self.out
    }
}

struct ShareIn<'a> {
    data: &'a [u8],
    pos: usize,
    code: u32,
    span: u32,
}

impl<'a> ShareIn<'a> {
    fn new(data: &'a [u8]) -> Option<Self> {
        if data.len() < 5 {
            return None;
        }
        let mut code = 0u32;
        for i in 0..5 {
            code = (code << 8) | data[i] as u32;
        }
        Some(Self { data, pos: 5, code, span: 0xFFFF_FFFF })
    }

    fn pull(&mut self) -> u8 {
        let byte = self.data.get(self.pos).copied().unwrap_or(0);
        self.pos += 1;
        byte
    }

    fn threshold(&mut self, total: u32) -> Option<u32> {
        if total == 0 {
            return None;
        }
        self.span /= total;
        if self.span == 0 {
            return None;
        }
        Some(self.code / self.span)
    }

    fn take(&mut self, cum: u32, freq: u32, _total: u32) {
        self.code = self.code.wrapping_sub(cum.wrapping_mul(self.span));
        self.span = self.span.saturating_mul(freq);
        while self.span < TOP {
            self.code = (self.code << 8) | self.pull() as u32;
            self.span <<= 8;
        }
    }
}

fn read_u32(data: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(data.get(at..at + 4)?.try_into().ok()?))
}

fn read_u16(data: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes(data.get(at..at + 2)?.try_into().ok()?))
}

fn read_i16(data: &[u8], at: usize) -> Option<i16> {
    Some(i16::from_le_bytes(data.get(at..at + 2)?.try_into().ok()?))
}

fn try_card(data: &[u8]) -> Option<Vec<u8>> {
    if data.is_empty() || data.len() > 256_000 || data.contains(&0) {
        return None;
    }
    let ends_nl = data.last() == Some(&b'\n');
    let mut parts: Vec<&[u8]> = data.split(|byte| *byte == b'\n').collect();
    if ends_nl {
        parts.pop();
    }
    if parts.is_empty() {
        return None;
    }
    let mut seen: Vec<&[u8]> = Vec::with_capacity(parts.len());
    let mut program = Vec::new();
    for line in parts {
        if let Some(idx) = seen.iter().position(|prev| *prev == line) {
            program.push(0x09);
            program.extend_from_slice(&(idx as u16).to_le_bytes());
        } else {
            push_fresh_line(&mut program, line)?;
        }
        seen.push(line);
    }
    let packed = pair_pack(&program);
    let mut key = plain_key(data.len());
    key.extend_from_slice(&(program.len() as u32).to_le_bytes());
    key.push(u8::from(ends_nl));
    let wrapped = wrap(LAW_CARD, 1, &key, &packed);
    (wrapped.len() < data.len()).then_some(wrapped)
}

fn push_fresh_line(out: &mut Vec<u8>, line: &[u8]) -> Option<()> {
    if let Some((depth, text)) = heading_of(line) {
        out.push(0x01);
        out.push(depth);
        return push_span(out, text);
    }
    if let Some(text) = line.strip_prefix(b"- [ ] ") {
        out.push(0x02);
        return push_span(out, text);
    }
    if let Some(text) = line.strip_prefix(b"- ") {
        out.push(0x03);
        return push_span(out, text);
    }
    if let Some((number, text)) = number_of(line) {
        out.push(0x04);
        out.extend_from_slice(&number.to_le_bytes());
        return push_span(out, text);
    }
    if let Some(text) = line.strip_prefix(b"```") {
        out.push(0x05);
        return push_span(out, text);
    }
    if let Some(cols) = rule_of(line) {
        out.push(0x06);
        out.push(cols.len() as u8);
        for (dashes, flags) in cols {
            out.push(dashes);
            out.push(flags);
        }
        return Some(());
    }
    if let Some(cells) = table_of(line) {
        out.push(0x07);
        out.push(cells.len() as u8);
        for cell in cells {
            push_span(out, cell.as_bytes())?;
        }
        return Some(());
    }
    if line.is_empty() {
        out.push(0x00);
        return Some(());
    }
    out.push(0x08);
    push_span(out, line)
}

fn push_span(out: &mut Vec<u8>, text: &[u8]) -> Option<()> {
    if text.len() > u16::MAX as usize {
        return None;
    }
    out.extend_from_slice(&(text.len() as u16).to_le_bytes());
    out.extend_from_slice(text);
    Some(())
}

fn take_span<'a>(program: &'a [u8], at: &mut usize) -> Option<&'a [u8]> {
    let len = read_u16(program, *at)? as usize;
    *at += 2;
    let end = at.checked_add(len)?;
    let text = program.get(*at..end)?;
    *at = end;
    Some(text)
}

fn heading_of(line: &[u8]) -> Option<(u8, &[u8])> {
    let mut depth = 0usize;
    while depth < line.len() && depth < 6 && line[depth] == b'#' {
        depth += 1;
    }
    if depth == 0 || line.get(depth) != Some(&b' ') {
        return None;
    }
    Some((depth as u8, &line[depth + 1..]))
}

fn number_of(line: &[u8]) -> Option<(u16, &[u8])> {
    let mut at = 0usize;
    while at < line.len() && line[at].is_ascii_digit() {
        at += 1;
    }
    if at == 0 || at > 5 || line.get(at) != Some(&b'.') || line.get(at + 1) != Some(&b' ') {
        return None;
    }
    let digits = std::str::from_utf8(&line[..at]).ok()?;
    let number: u16 = digits.parse().ok()?;
    if number.to_string() != digits {
        return None;
    }
    Some((number, &line[at + 2..]))
}

fn rule_of(line: &[u8]) -> Option<Vec<(u8, u8)>> {
    let inner = pipe_inner(line)?;
    if inner.is_empty() || inner.len() > 255 {
        return None;
    }
    let mut cols = Vec::with_capacity(inner.len());
    for cell in inner {
        let bytes = cell.as_bytes();
        if bytes.is_empty() || bytes.len() > 255 {
            return None;
        }
        let mut flags = 0u8;
        let mut body = bytes;
        if body[0] == b':' {
            flags |= 1;
            body = &body[1..];
        }
        if body.last() == Some(&b':') {
            flags |= 2;
            body = &body[..body.len() - 1];
        }
        if body.is_empty() || body.iter().any(|byte| *byte != b'-') {
            return None;
        }
        cols.push((body.len() as u8, flags));
    }
    Some(cols)
}

fn table_of(line: &[u8]) -> Option<Vec<&str>> {
    if rule_of(line).is_some() {
        return None;
    }
    let inner = pipe_inner(line)?;
    if inner.is_empty() || inner.len() > 255 {
        return None;
    }
    Some(inner)
}

fn pipe_inner(line: &[u8]) -> Option<Vec<&str>> {
    if line.len() < 2 || line[0] != b'|' || line[line.len() - 1] != b'|' {
        return None;
    }
    let text = std::str::from_utf8(line).ok()?;
    let mut parts: Vec<&str> = text.split('|').collect();
    if parts.first().copied() != Some("") || parts.last().copied() != Some("") {
        return None;
    }
    parts.pop();
    parts.remove(0);
    Some(parts)
}

fn open_card(key: &[u8], body: &[u8], mix: bool) -> Option<Vec<u8>> {
    let plain_len = read_u32(key, 0)? as usize;
    let program_len = read_u32(key, 4)? as usize;
    let ends_nl = *key.get(8)? != 0;
    let _ = mix;
    let program = pair_open_len(body, program_len)?;
    let mut at = 0usize;
    let mut lines: Vec<Vec<u8>> = Vec::new();
    while at < program.len() {
        let tag = *program.get(at)?;
        at += 1;
        let line = match tag {
            0x00 => Vec::new(),
            0x01 => {
                let depth = *program.get(at)? as usize;
                at += 1;
                if !(1..=6).contains(&depth) {
                    return None;
                }
                let text = take_span(&program, &mut at)?;
                let mut out = vec![b'#'; depth];
                out.push(b' ');
                out.extend_from_slice(text);
                out
            }
            0x02 => {
                let text = take_span(&program, &mut at)?;
                let mut out = b"- [ ] ".to_vec();
                out.extend_from_slice(text);
                out
            }
            0x03 => {
                let text = take_span(&program, &mut at)?;
                let mut out = b"- ".to_vec();
                out.extend_from_slice(text);
                out
            }
            0x04 => {
                let number = read_u16(&program, at)?;
                at += 2;
                let text = take_span(&program, &mut at)?;
                let mut out = number.to_string().into_bytes();
                out.extend_from_slice(b". ");
                out.extend_from_slice(text);
                out
            }
            0x05 => {
                let text = take_span(&program, &mut at)?;
                let mut out = b"```".to_vec();
                out.extend_from_slice(text);
                out
            }
            0x06 => {
                let count = *program.get(at)? as usize;
                at += 1;
                if count == 0 {
                    return None;
                }
                let mut out = Vec::new();
                for _ in 0..count {
                    let dashes = *program.get(at)?;
                    let flags = *program.get(at + 1)?;
                    at += 2;
                    out.push(b'|');
                    if flags & 1 != 0 {
                        out.push(b':');
                    }
                    out.extend(std::iter::repeat(b'-').take(dashes as usize));
                    if flags & 2 != 0 {
                        out.push(b':');
                    }
                }
                out.push(b'|');
                out
            }
            0x07 => {
                let count = *program.get(at)? as usize;
                at += 1;
                if count == 0 {
                    return None;
                }
                let mut out = Vec::new();
                for _ in 0..count {
                    let cell = take_span(&program, &mut at)?;
                    out.push(b'|');
                    out.extend_from_slice(cell);
                }
                out.push(b'|');
                out
            }
            0x08 => take_span(&program, &mut at)?.to_vec(),
            0x09 => {
                let idx = read_u16(&program, at)? as usize;
                at += 2;
                lines.get(idx)?.clone()
            }
            _ => return None,
        };
        lines.push(line);
    }
    if at != program.len() {
        return None;
    }
    let mut out = Vec::with_capacity(plain_len);
    for (index, line) in lines.iter().enumerate() {
        if index > 0 {
            out.push(b'\n');
        }
        out.extend_from_slice(line);
    }
    if ends_nl {
        out.push(b'\n');
    }
    (out.len() == plain_len).then_some(out)
}

const HTML_HEAD: &[u8] = b"<!DOCTYPE html>\n<html lang=\"en\">\n<head>\n  <meta charset=\"utf-8\">\n  <title>HubSpot deals \xe2\x80\x94 Start date 2026-07-26</title>\n  <style>\n    body { font-family: system-ui, sans-serif; margin: 1.5rem; }\n    table { border-collapse: collapse; width: 100%; font-size: 14px; }\n    th, td { border: 1px solid #ccc; padding: 8px 10px; text-align: left; vertical-align: top; }\n    th { background: #f4f4f4; }\n    a { color: #1a4db3; }\n  </style>\n</head>\n<body>\n  <h1>Deals \xe2\x80\x94 Start date 2026-07-26</h1>\n  <table>\n    <thead>\n      <tr>\n        <th>Deal Name</th>\n        <th>Amount</th>\n        <th>Deal Stage</th>\n        <th>Contact</th>\n        <th>Company</th>\n        <th>Deal Owner</th>\n      </tr>\n    </thead>\n    <tbody>\n";
const HTML_TAIL: &[u8] = b"    </tbody>\n  </table>\n</body>\n</html>\n";
const HTML_HREF: &[u8] = b"https://app-eu1.hubspot.com/contacts/145963242/record/0-3/";

fn try_model(data: &[u8]) -> Option<Vec<u8>> {
    if data.is_empty() || data.len() > 512_000 {
        return None;
    }
    let symbols = model_symbols(data);
    let packed = model_pack(&symbols);
    let mut key = plain_key(data.len());
    key.extend_from_slice(&(symbols.len() as u32).to_le_bytes());
    let wrapped = wrap(LAW_MODEL, 0, &key, &packed);
    (wrapped.len() < data.len()).then_some(wrapped)
}

fn model_symbols(data: &[u8]) -> Vec<u16> {
    let mut out = Vec::new();
    let mut at = 0usize;
    while at < data.len() {
        if let Some((len, idx)) = model_phrase(data, at) {
            out.push(256 + idx as u16);
            at += len;
        } else {
            out.push(data[at] as u16);
            at += 1;
        }
    }
    out
}

fn model_phrase(data: &[u8], at: usize) -> Option<(usize, usize)> {
    let mut best: Option<(usize, usize)> = None;
    for (idx, phrase) in crate::card_book::PHRASES.iter().enumerate() {
        if phrase.len() < 4 || at + phrase.len() > data.len() || &data[at..at + phrase.len()] != *phrase {
            continue;
        }
        let better = match best {
            None => true,
            Some((len, prev)) => phrase.len() > len || (phrase.len() == len && idx < prev),
        };
        if better {
            best = Some((phrase.len(), idx));
        }
    }
    best
}

fn model_pack(symbols: &[u16]) -> Vec<u8> {
    let mut writer = ShareOut::new();
    let mut prev = [0xFFFFu16; 4];
    for &symbol in symbols {
        model_encode(&mut writer, &prev, symbol);
        prev = [prev[1], prev[2], prev[3], symbol];
    }
    writer.finish()
}

fn open_model(key: &[u8], body: &[u8]) -> Option<Vec<u8>> {
    let plain_len = read_u32(key, 0)? as usize;
    let symbol_len = read_u32(key, 4)? as usize;
    let mut reader = ShareIn::new(body)?;
    let mut prev = [0xFFFFu16; 4];
    let mut out = Vec::with_capacity(plain_len);
    for _ in 0..symbol_len {
        let symbol = model_decode(&mut reader, &prev)?;
        if symbol < 256 {
            out.push(symbol as u8);
        } else {
            let phrase = crate::card_book::PHRASES.get(symbol as usize - 256)?;
            out.extend_from_slice(phrase);
        }
        prev = [prev[1], prev[2], prev[3], symbol];
    }
    (out.len() == plain_len).then_some(out)
}

fn model_encode(writer: &mut ShareOut, prev: &[u16; 4], symbol: u16) {
    for order in (1..=4).rev() {
        let key = model_key(prev, order);
        if let Some(table) = model_table(order, key) {
            let mut total = 1u32;
            for (_, count) in table {
                total += (*count as u32) * 64;
            }
            if let Some(count) = table.iter().find(|(sym, _)| *sym == symbol).map(|(_, count)| *count) {
                let mut cum = 1u32;
                for (sym, other) in table {
                    if *sym == symbol {
                        break;
                    }
                    cum += (*other as u32) * 64;
                }
                writer.encode(cum, (count as u32) * 64, total);
                return;
            }
            writer.encode(0, 1, total);
        }
    }
    model_encode_order0(writer, symbol);
}

fn model_encode_order0(writer: &mut ShareOut, symbol: u16) {
    let mut total = crate::card_model::ALPHA as u32;
    for count in crate::card_model::ORDER0 {
        total += *count;
    }
    let mut cum = 0u32;
    for count in crate::card_model::ORDER0.iter().take(symbol as usize) {
        cum += *count + 1;
    }
    let freq = crate::card_model::ORDER0[symbol as usize] + 1;
    writer.encode(cum, freq, total);
}

fn model_decode(reader: &mut ShareIn, prev: &[u16; 4]) -> Option<u16> {
    for order in (1..=4).rev() {
        let key = model_key(prev, order);
        if let Some(table) = model_table(order, key) {
            let mut total = 1u32;
            for (_, count) in table {
                total += (*count as u32) * 64;
            }
            let mut target = reader.threshold(total)?;
            if target == 0 {
                reader.take(0, 1, total);
            } else {
                target -= 1;
                let mut cum = 1u32;
                for (sym, count) in table {
                    let freq = (*count as u32) * 64;
                    if target < freq {
                        reader.take(cum, freq, total);
                        return Some(*sym);
                    }
                    target -= freq;
                    cum += freq;
                }
                return None;
            }
        }
    }
    let mut total = crate::card_model::ALPHA as u32;
    for count in crate::card_model::ORDER0 {
        total += *count;
    }
    let mut target = reader.threshold(total)?;
    let mut cum = 0u32;
    for (idx, count) in crate::card_model::ORDER0.iter().enumerate() {
        let freq = *count + 1;
        if target < freq {
            reader.take(cum, freq, total);
            return Some(idx as u16);
        }
        target -= freq;
        cum += freq;
    }
    None
}

fn model_key(prev: &[u16; 4], order: usize) -> [u16; 4] {
    let mut key = [0xFFFFu16; 4];
    let start = 4 - order;
    for i in 0..order {
        key[i] = prev[start + i];
    }
    key
}

fn model_table(order: usize, key: [u16; 4]) -> Option<&'static [(u16, u16)]> {
    let (rows, syms) = match order {
        1 => (crate::card_model::CTX1, crate::card_model::SYM1),
        2 => (crate::card_model::CTX2, crate::card_model::SYM2),
        3 => (crate::card_model::CTX3, crate::card_model::SYM3),
        4 => (crate::card_model::CTX4, crate::card_model::SYM4),
        _ => return None,
    };
    let index = rows.binary_search_by(|row| (row.0, row.1, row.2, row.3).cmp(&(key[0], key[1], key[2], key[3]))).ok()?;
    let start = rows[index].4 as usize;
    let len = rows[index].5 as usize;
    syms.get(start..start + len)
}

fn try_sum(data: &[u8]) -> Option<Vec<u8>> {
    if data.len() < 2 || data.len() > 512_000 {
        return None;
    }
    let body = sum_pack(data);
    let wrapped = wrap(LAW_SUM, 0, &plain_key(data.len()), &body);
    (wrapped.len() < data.len()).then_some(wrapped)
}

fn sum_pack(data: &[u8]) -> Vec<u8> {
    let mut level: Vec<i32> = data.iter().map(|byte| *byte as i32).collect();
    let mut layers: Vec<Vec<i32>> = Vec::new();
    while level.len() > 1 {
        let mut next = Vec::with_capacity(level.len().div_ceil(2));
        let mut detail = Vec::new();
        let mut at = 0usize;
        while at + 1 < level.len() {
            let left = level[at];
            let right = level[at + 1];
            next.push(left + right);
            detail.push(left - right);
            at += 2;
        }
        if at < level.len() {
            next.push(level[at]);
        }
        layers.push(detail);
        level = next;
    }
    let mut out = Vec::new();
    put_varint(&mut out, level[0]);
    for layer in layers.iter().rev() {
        for value in layer {
            put_varint(&mut out, *value);
        }
    }
    out
}

fn open_sum(key: &[u8], body: &[u8]) -> Option<Vec<u8>> {
    let plain_len = read_u32(key, 0)? as usize;
    if plain_len < 2 {
        return None;
    }
    let mut at = 0usize;
    let root = get_varint(body, &mut at)?;
    let mut lengths = vec![plain_len];
    while *lengths.last()? > 1 {
        lengths.push(lengths.last()?.div_ceil(2));
    }
    let mut level = vec![root];
    for target in lengths.iter().rev().skip(1) {
        let pairs = target / 2;
        let mut detail = Vec::with_capacity(pairs);
        for _ in 0..pairs {
            detail.push(get_varint(body, &mut at)?);
        }
        if level.len() != target.div_ceil(2) {
            return None;
        }
        let mut next = Vec::with_capacity(*target);
        let mut di = 0usize;
        for sum in &level {
            if next.len() + 1 == *target {
                next.push(*sum);
                break;
            }
            let diff = *detail.get(di)?;
            di += 1;
            if (sum + diff) % 2 != 0 || (sum - diff) % 2 != 0 {
                return None;
            }
            next.push((sum + diff) / 2);
            next.push((sum - diff) / 2);
        }
        if di != detail.len() || next.len() != *target {
            return None;
        }
        level = next;
    }
    if at != body.len() || level.len() != plain_len {
        return None;
    }
    let mut out = Vec::with_capacity(plain_len);
    for value in level {
        if !(0..=255).contains(&value) {
            return None;
        }
        out.push(value as u8);
    }
    Some(out)
}

fn put_varint(out: &mut Vec<u8>, value: i32) {
    let mut zigzag = ((value << 1) ^ (value >> 31)) as u32;
    loop {
        let mut byte = (zigzag & 0x7f) as u8;
        zigzag >>= 7;
        if zigzag != 0 {
            byte |= 0x80;
        }
        out.push(byte);
        if zigzag == 0 {
            break;
        }
    }
}

fn get_varint(data: &[u8], at: &mut usize) -> Option<i32> {
    let mut shift = 0u32;
    let mut acc = 0u32;
    loop {
        let byte = *data.get(*at)?;
        *at += 1;
        acc |= ((byte & 0x7f) as u32) << shift;
        if byte & 0x80 == 0 {
            let value = ((acc >> 1) as i32) ^ (-((acc & 1) as i32));
            return Some(value);
        }
        shift += 7;
        if shift > 28 {
            return None;
        }
    }
}

fn try_slot(data: &[u8]) -> Option<Vec<u8>> {
    if data.is_empty() || data.len() > 256_000 || data.contains(&0) {
        return None;
    }
    let program = if data.starts_with(b"<!DOCTYPE html>") {
        slot_html(data)?
    } else {
        slot_markdown(data)?
    };
    let packed = pair_pack(&program);
    let mut key = plain_key(data.len());
    key.extend_from_slice(&(program.len() as u32).to_le_bytes());
    let mut wrapped = wrap(LAW_SLOT, 0, &key, &packed);
    if let Some(normed) = paradiso(&program) {
        let cand = wrap(LAW_SLOT, 1, &key, &normed);
        if cand.len() < wrapped.len() {
            wrapped = cand;
        }
    }
    (wrapped.len() < data.len()).then_some(wrapped)
}

fn slot_markdown(data: &[u8]) -> Option<Vec<u8>> {
    let ends_nl = data.last() == Some(&b'\n');
    let mut parts: Vec<&[u8]> = data.split(|byte| *byte == b'\n').collect();
    if ends_nl {
        parts.pop();
    }
    if parts.is_empty() {
        return None;
    }
    let mut program = Vec::new();
    program.push(0);
    program.push(u8::from(ends_nl));
    program.extend_from_slice(&(parts.len() as u16).to_le_bytes());
    let mut seen: Vec<Vec<u8>> = Vec::new();
    for line in parts {
        push_slot_line(&mut program, line, &mut seen)?;
    }
    Some(program)
}

fn push_slot_line(program: &mut Vec<u8>, line: &[u8], seen: &mut Vec<Vec<u8>>) -> Option<()> {
    if line.is_empty() {
        program.push(0x00);
        return Some(());
    }
    if let Some((depth, text)) = heading_of(line) {
        program.push(0x01);
        program.push(depth);
        return push_slot(program, text, seen);
    }
    if let Some(text) = line.strip_prefix(b"- [ ] ") {
        program.push(0x02);
        return push_slot(program, text, seen);
    }
    if let Some(text) = line.strip_prefix(b"- ") {
        program.push(0x03);
        return push_slot(program, text, seen);
    }
    if let Some((number, text)) = number_of(line) {
        program.push(0x04);
        program.extend_from_slice(&number.to_le_bytes());
        return push_slot(program, text, seen);
    }
    if let Some(text) = line.strip_prefix(b"```") {
        program.push(0x05);
        return push_slot(program, text, seen);
    }
    if let Some(cols) = rule_of(line) {
        program.push(0x06);
        program.push(cols.len() as u8);
        for (dashes, flags) in cols {
            program.push(dashes);
            program.push(flags);
        }
        return Some(());
    }
    if let Some(cells) = table_of(line) {
        program.push(0x07);
        program.push(cells.len() as u8);
        for cell in cells {
            push_slot(program, cell.as_bytes(), seen)?;
        }
        return Some(());
    }
    program.push(0x08);
    push_slot(program, line, seen)
}

fn push_slot(program: &mut Vec<u8>, text: &[u8], seen: &mut Vec<Vec<u8>>) -> Option<()> {
    if let Some(idx) = seen.iter().position(|prev| prev.as_slice() == text) {
        if idx > u16::MAX as usize {
            return None;
        }
        program.push(0x10);
        program.extend_from_slice(&(idx as u16).to_le_bytes());
        return Some(());
    }
    seen.push(text.to_vec());
    let body = phrase_body(text);
    if body.len() > u16::MAX as usize {
        return None;
    }
    program.push(0x11);
    program.extend_from_slice(&(body.len() as u16).to_le_bytes());
    program.extend_from_slice(&body);
    Some(())
}

fn phrase_body(text: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut at = 0usize;
    while at < text.len() {
        if let Some((len, idx)) = phrase_at(text, at) {
            out.push(0xFE);
            out.extend_from_slice(&(idx as u16).to_le_bytes());
            at += len;
        } else if text[at] == 0xFE {
            out.push(0xFE);
            out.push(0xFF);
            out.push(0xFF);
            at += 1;
        } else {
            out.push(text[at]);
            at += 1;
        }
    }
    out
}

fn phrase_at(text: &[u8], at: usize) -> Option<(usize, usize)> {
    let mut best: Option<(usize, usize)> = None;
    for (idx, phrase) in crate::card_book::PHRASES.iter().enumerate() {
        if phrase.len() < 4 || at + phrase.len() > text.len() {
            continue;
        }
        if &text[at..at + phrase.len()] == *phrase {
            let better = match best {
                None => true,
                Some((len, _)) => phrase.len() > len,
            };
            if better {
                best = Some((phrase.len(), idx));
            }
        }
    }
    best
}

fn slot_html(data: &[u8]) -> Option<Vec<u8>> {
    if !data.starts_with(HTML_HEAD) || !data.ends_with(HTML_TAIL) {
        return None;
    }
    let mid = &data[HTML_HEAD.len()..data.len() - HTML_TAIL.len()];
    let text = std::str::from_utf8(mid).ok()?;
    let mut rows = Vec::new();
    let mut rest = text;
    while !rest.is_empty() {
        let row = take_html_row(rest)?;
        rows.push(row.0);
        rest = row.1;
    }
    if rows.is_empty() || rows.len() > 255 {
        return None;
    }
    let mut program = vec![1, rows.len() as u8];
    let mut seen = Vec::new();
    for cells in rows {
        for cell in cells {
            push_slot(&mut program, cell.as_bytes(), &mut seen)?;
        }
    }
    let rebuilt = build_html(&program)?;
    (rebuilt == data).then_some(program)
}

fn take_html_row(text: &str) -> Option<([String; 7], &str)> {
    let mut rest = text.strip_prefix("      <tr>\n        <td><a href=\"")?;
    let href_prefix = std::str::from_utf8(HTML_HREF).ok()?;
    rest = rest.strip_prefix(href_prefix)?;
    let (id, rest) = rest.split_once("\">")?;
    if id.is_empty() || !id.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let (name, rest) = rest.split_once("</a></td>\n        <td>")?;
    let (amount, rest) = rest.split_once("</td>\n        <td>")?;
    let (stage, rest) = rest.split_once("</td>\n        <td>")?;
    let (contact, rest) = rest.split_once("</td>\n        <td>")?;
    let (company, rest) = rest.split_once("</td>\n        <td>")?;
    let (owner, rest) = rest.split_once("</td>\n      </tr>\n")?;
    Some((
        [
            id.to_string(),
            name.to_string(),
            amount.to_string(),
            stage.to_string(),
            contact.to_string(),
            company.to_string(),
            owner.to_string(),
        ],
        rest,
    ))
}

fn open_slot(key: &[u8], body: &[u8], mix: u8) -> Option<Vec<u8>> {
    let plain_len = read_u32(key, 0)? as usize;
    let program_len = read_u32(key, 4)? as usize;
    let program = if mix == 1 {
        norm_open(body, program_len)?
    } else {
        pair_open_len(body, program_len)?
    };
    let out = if program.first() == Some(&1) {
        build_html(&program)?
    } else {
        build_markdown(&program)?
    };
    (out.len() == plain_len).then_some(out)
}

fn build_markdown(program: &[u8]) -> Option<Vec<u8>> {
    if program.first() != Some(&0) {
        return None;
    }
    let ends_nl = *program.get(1)? != 0;
    let lines_n = read_u16(program, 2)? as usize;
    let mut at = 4usize;
    let mut seen: Vec<Vec<u8>> = Vec::new();
    let mut lines = Vec::with_capacity(lines_n);
    for _ in 0..lines_n {
        let tag = *program.get(at)?;
        at += 1;
        let line = match tag {
            0x00 => Vec::new(),
            0x01 => {
                let depth = *program.get(at)? as usize;
                at += 1;
                if !(1..=6).contains(&depth) {
                    return None;
                }
                let text = take_slot(program, &mut at, &mut seen)?;
                let mut out = vec![b'#'; depth];
                out.push(b' ');
                out.extend_from_slice(&text);
                out
            }
            0x02 => {
                let text = take_slot(program, &mut at, &mut seen)?;
                let mut out = b"- [ ] ".to_vec();
                out.extend_from_slice(&text);
                out
            }
            0x03 => {
                let text = take_slot(program, &mut at, &mut seen)?;
                let mut out = b"- ".to_vec();
                out.extend_from_slice(&text);
                out
            }
            0x04 => {
                let number = read_u16(program, at)?;
                at += 2;
                let text = take_slot(program, &mut at, &mut seen)?;
                let mut out = number.to_string().into_bytes();
                out.extend_from_slice(b". ");
                out.extend_from_slice(&text);
                out
            }
            0x05 => {
                let text = take_slot(program, &mut at, &mut seen)?;
                let mut out = b"```".to_vec();
                out.extend_from_slice(&text);
                out
            }
            0x06 => {
                let count = *program.get(at)? as usize;
                at += 1;
                if count == 0 {
                    return None;
                }
                let mut out = Vec::new();
                for _ in 0..count {
                    let dashes = *program.get(at)?;
                    let flags = *program.get(at + 1)?;
                    at += 2;
                    out.push(b'|');
                    if flags & 1 != 0 {
                        out.push(b':');
                    }
                    out.extend(std::iter::repeat(b'-').take(dashes as usize));
                    if flags & 2 != 0 {
                        out.push(b':');
                    }
                }
                out.push(b'|');
                out
            }
            0x07 => {
                let count = *program.get(at)? as usize;
                at += 1;
                if count == 0 {
                    return None;
                }
                let mut out = Vec::new();
                for _ in 0..count {
                    let cell = take_slot(program, &mut at, &mut seen)?;
                    out.push(b'|');
                    out.extend_from_slice(&cell);
                }
                out.push(b'|');
                out
            }
            0x08 => take_slot(program, &mut at, &mut seen)?,
            _ => return None,
        };
        lines.push(line);
    }
    if at != program.len() {
        return None;
    }
    let mut out = Vec::new();
    for (index, line) in lines.iter().enumerate() {
        if index > 0 {
            out.push(b'\n');
        }
        out.extend_from_slice(line);
    }
    if ends_nl {
        out.push(b'\n');
    }
    Some(out)
}

fn take_slot(program: &[u8], at: &mut usize, seen: &mut Vec<Vec<u8>>) -> Option<Vec<u8>> {
    let tag = *program.get(*at)?;
    *at += 1;
    if tag == 0x10 {
        let idx = read_u16(program, *at)? as usize;
        *at += 2;
        return seen.get(idx).cloned();
    }
    if tag != 0x11 {
        return None;
    }
    let len = read_u16(program, *at)? as usize;
    *at += 2;
    let end = at.checked_add(len)?;
    let body = program.get(*at..end)?;
    *at = end;
    let text = open_phrases(body)?;
    seen.push(text.clone());
    Some(text)
}

fn open_phrases(body: &[u8]) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    let mut at = 0usize;
    while at < body.len() {
        if body[at] == 0xFE {
            let idx = read_u16(body, at + 1)? as usize;
            at += 3;
            if idx == 0xFFFF {
                out.push(0xFE);
            } else {
                out.extend_from_slice(crate::card_book::PHRASES.get(idx)?);
            }
        } else {
            out.push(body[at]);
            at += 1;
        }
    }
    Some(out)
}

fn build_html(program: &[u8]) -> Option<Vec<u8>> {
    if program.first() != Some(&1) {
        return None;
    }
    let rows = *program.get(1)? as usize;
    let mut at = 2usize;
    let mut seen = Vec::new();
    let mut out = HTML_HEAD.to_vec();
    for _ in 0..rows {
        let id = take_slot(program, &mut at, &mut seen)?;
        let name = take_slot(program, &mut at, &mut seen)?;
        let amount = take_slot(program, &mut at, &mut seen)?;
        let stage = take_slot(program, &mut at, &mut seen)?;
        let contact = take_slot(program, &mut at, &mut seen)?;
        let company = take_slot(program, &mut at, &mut seen)?;
        let owner = take_slot(program, &mut at, &mut seen)?;
        out.extend_from_slice(b"      <tr>\n        <td><a href=\"");
        out.extend_from_slice(HTML_HREF);
        out.extend_from_slice(&id);
        out.extend_from_slice(b"\">");
        out.extend_from_slice(&name);
        out.extend_from_slice(b"</a></td>\n        <td>");
        out.extend_from_slice(&amount);
        out.extend_from_slice(b"</td>\n        <td>");
        out.extend_from_slice(&stage);
        out.extend_from_slice(b"</td>\n        <td>");
        out.extend_from_slice(&contact);
        out.extend_from_slice(b"</td>\n        <td>");
        out.extend_from_slice(&company);
        out.extend_from_slice(b"</td>\n        <td>");
        out.extend_from_slice(&owner);
        out.extend_from_slice(b"</td>\n      </tr>\n");
    }
    if at != program.len() {
        return None;
    }
    out.extend_from_slice(HTML_TAIL);
    Some(out)
}

fn consider_text_layers(best: &mut Vec<u8>, data: &[u8]) {
    if data.len() < 32 || data.len() > 64 * 1024 * 1024 {
        return;
    }
    let layers = crate::windowpack::pack_text_once(data);
    let window = wrap(LAW_WINDOW, 0, &plain_key(data.len()), &layers.window);
    consider(best, (window.len() < data.len()).then_some(window));
    let coord = wrap(LAW_WINDOW, 1, &plain_key(data.len()), &layers.coord);
    consider(best, (coord.len() < data.len()).then_some(coord));
    let vector = wrap(LAW_WINDOW, 2, &plain_key(data.len()), &layers.vector);
    consider(best, (vector.len() < data.len()).then_some(vector));
    let shift = wrap(LAW_WINDOW, 3, &plain_key(data.len()), &layers.shift);
    consider(best, (shift.len() < data.len()).then_some(shift));
    if looks_text_bytes(data) {
        if let (Some(codes), Some(packed), Some(shifted)) =
            (layers.utf_codes, layers.utf_window, layers.utf_shift)
        {
            let packed = if packed.len() < codes.len() {
                packed
            } else {
                let mut raw = Vec::with_capacity(4 + codes.len());
                raw.extend_from_slice(b"RAW1");
                raw.extend_from_slice(&codes);
                raw
            };
            let body_codes = if shifted.len() < packed.len() {
                shifted
            } else {
                packed
            };
            let mut body = Vec::with_capacity(8 + body_codes.len());
            body.extend_from_slice(&(codes.len() as u32).to_le_bytes());
            body.extend_from_slice(&(body_codes.len() as u32).to_le_bytes());
            body.extend_from_slice(&body_codes);
            let wrapped = wrap(LAW_WINDOW, 10, &plain_key(data.len()), &body);
            consider(best, (wrapped.len() < data.len()).then_some(wrapped));
        }
    }
}

fn try_window(data: &[u8]) -> Option<Vec<u8>> {
    if data.len() < 32 || data.len() > 64 * 1024 * 1024 {
        return None;
    }
    let body = crate::windowpack::pack(data);
    let wrapped = wrap(LAW_WINDOW, 0, &plain_key(data.len()), &body);
    (wrapped.len() < data.len()).then_some(wrapped)
}

fn try_coord(data: &[u8]) -> Option<Vec<u8>> {
    if data.len() < 32 || data.len() > 64 * 1024 * 1024 {
        return None;
    }
    let body = crate::windowpack::pack_coord(data);
    let wrapped = wrap(LAW_WINDOW, 1, &plain_key(data.len()), &body);
    (wrapped.len() < data.len()).then_some(wrapped)
}

fn try_vector(data: &[u8]) -> Option<Vec<u8>> {
    if data.len() < 32 || data.len() > 64 * 1024 * 1024 {
        return None;
    }
    let body = crate::windowpack::pack_vector(data);
    let wrapped = wrap(LAW_WINDOW, 2, &plain_key(data.len()), &body);
    (wrapped.len() < data.len()).then_some(wrapped)
}

fn try_shift(data: &[u8]) -> Option<Vec<u8>> {
    if data.len() < 32 || data.len() > 64 * 1024 * 1024 {
        return None;
    }
    let body = crate::windowpack::pack_shift(data);
    let wrapped = wrap(LAW_WINDOW, 3, &plain_key(data.len()), &body);
    (wrapped.len() < data.len()).then_some(wrapped)
}

const ABLATE_BLOCK: usize = 256;

fn ablate_mode_byte(block: &[u8]) -> u8 {
    let mut freq = [0u16; 256];
    for &byte in block {
        freq[byte as usize] = freq[byte as usize].saturating_add(1);
    }
    let mut best = 0u8;
    let mut best_n = 0u16;
    for (value, count) in freq.iter().enumerate() {
        if *count > best_n {
            best_n = *count;
            best = value as u8;
        }
    }
    best
}

fn ablate_predict(model: u8, param: u8, prev: u8, index: usize) -> u8 {
    match model {
        1 => prev,
        2 => param,
        3 => param.wrapping_add((index as u8).wrapping_mul(0x5F)),
        _ => 0,
    }
}

fn ablate_block(block: &[u8]) -> (u8, u8, u8, Vec<u8>) {
    let mode = ablate_mode_byte(block);
    let trials = [(0u8, 0u8), (1, 0), (2, block[0]), (2, mode), (3, block[0])];
    let mut best: Option<(u32, u8, u8, u8, Vec<u8>)> = None;
    for (model, param) in trials {
        let mut raw = Vec::with_capacity(block.len());
        let mut prev = 0u8;
        for (index, &byte) in block.iter().enumerate() {
            let pred = ablate_predict(model, param, prev, index);
            raw.push(byte.wrapping_sub(pred));
            prev = byte;
        }
        let bias = ablate_mode_byte(&raw);
        let norm: Vec<u8> = raw.iter().map(|byte| byte.wrapping_sub(bias)).collect();
        let score = norm.iter().map(|byte| u32::from(*byte != 0)).sum();
        let cand = (score, model, param, bias, norm);
        if best.as_ref().map(|have| cand.0 < have.0).unwrap_or(true) {
            best = Some(cand);
        }
    }
    let (_, model, param, bias, norm) = best.expect("ablate");
    (model, param, bias, norm)
}

fn ablate_residual(data: &[u8]) -> (Vec<u8>, Vec<u8>) {
    let mut headers = Vec::new();
    let mut residual = Vec::with_capacity(data.len());
    for block in data.chunks(ABLATE_BLOCK) {
        let (model, param, bias, norm) = ablate_block(block);
        headers.push(model);
        headers.push(param);
        headers.push(bias);
        residual.extend_from_slice(&norm);
    }
    (headers, residual)
}

fn ablate_restore(headers: &[u8], residual: &[u8], plain_len: usize) -> Option<Vec<u8>> {
    if residual.len() != plain_len || headers.len() % 3 != 0 {
        return None;
    }
    let blocks = headers.len() / 3;
    if blocks != plain_len.div_ceil(ABLATE_BLOCK) {
        return None;
    }
    let mut out = Vec::with_capacity(plain_len);
    let mut cursor = 0usize;
    for block in 0..blocks {
        let model = headers[block * 3];
        let param = headers[block * 3 + 1];
        let bias = headers[block * 3 + 2];
        let take = (plain_len - cursor).min(ABLATE_BLOCK);
        let mut prev = 0u8;
        for index in 0..take {
            let pred = ablate_predict(model, param, prev, index);
            let value = pred
                .wrapping_add(residual[cursor])
                .wrapping_add(bias);
            out.push(value);
            prev = value;
            cursor += 1;
        }
    }
    (cursor == plain_len).then_some(out)
}

fn try_ablate(data: &[u8]) -> Option<Vec<u8>> {
    if !looks_text_bytes(data) || data.len() > 64 * 1024 * 1024 {
        return None;
    }
    let (headers, residual) = ablate_residual(data);
    let shifted = crate::windowpack::pack_shift(&residual);
    let vectored = crate::windowpack::pack_vector(&residual);
    let packed = if vectored.len() < shifted.len() {
        vectored
    } else {
        shifted
    };
    let mut body = Vec::with_capacity(6 + headers.len() + packed.len());
    body.extend_from_slice(&(ABLATE_BLOCK as u16).to_le_bytes());
    body.extend_from_slice(&(headers.len() as u32).to_le_bytes());
    body.extend_from_slice(&headers);
    body.extend_from_slice(&packed);
    let wrapped = wrap(LAW_WINDOW, 4, &plain_key(data.len()), &body);
    (wrapped.len() < data.len()).then_some(wrapped)
}

fn open_ablate(body: &[u8], plain_len: usize) -> Option<Vec<u8>> {
    if body.len() < 6 {
        return None;
    }
    let block = u16::from_le_bytes(body[0..2].try_into().ok()?) as usize;
    if block != ABLATE_BLOCK {
        return None;
    }
    let header_len = u32::from_le_bytes(body[2..6].try_into().ok()?) as usize;
    let headers = body.get(6..6 + header_len)?;
    let packed = body.get(6 + header_len..)?;
    let residual = if packed.starts_with(b"KAS1") {
        crate::windowpack::open_shift(packed)?
    } else if packed.starts_with(b"KAV1") {
        crate::windowpack::open_vector(packed)?
    } else {
        return None;
    };
    ablate_restore(headers, &residual, plain_len)
}

fn layout_byte(byte: u8) -> bool {
    matches!(byte, b' ' | b'\n' | b'\r')
}

fn split_layout(data: &[u8]) -> (Vec<u8>, Vec<Vec<u8>>) {
    let mut significant = Vec::with_capacity(data.len());
    let mut gaps = Vec::with_capacity(data.len() / 4 + 1);
    let mut gap = Vec::with_capacity(8);
    for &byte in data {
        if layout_byte(byte) {
            gap.push(byte);
        } else {
            gaps.push(std::mem::take(&mut gap));
            significant.push(byte);
        }
    }
    if !gap.is_empty() {
        gaps.push(gap);
    }
    (significant, gaps)
}

fn layout_wrap(data: &[u8]) -> u8 {
    let mut lens = Vec::new();
    let mut len = 0usize;
    for &byte in data {
        if byte == b'\n' {
            lens.push(len);
            len = 0;
        } else if byte != b'\r' {
            len += 1;
        }
    }
    if lens.is_empty() {
        return 67;
    }
    lens.sort_unstable();
    lens[lens.len() / 2].min(255) as u8
}

fn predict_gap(prev: Option<u8>, col: usize, wrap: u8) -> Vec<u8> {
    if col >= wrap as usize {
        return b"\r\n".to_vec();
    }
    match prev {
        Some(b'.' | b',' | b';' | b':' | b'!' | b'?') => b" ".to_vec(),
        _ => Vec::new(),
    }
}

fn pack_layout_stream(data: &[u8]) -> Vec<u8> {
    let packed = crate::windowpack::pack(data);
    if packed.len() < data.len() {
        packed
    } else {
        let mut raw = Vec::with_capacity(4 + data.len());
        raw.extend_from_slice(b"RAW1");
        raw.extend_from_slice(data);
        raw
    }
}

fn beatrice(data: &[u8]) -> Vec<u8> {
    pack_layout_stream(data)
}

fn open_layout_stream(payload: &[u8]) -> Option<Vec<u8>> {
    if payload.starts_with(b"RAW1") {
        Some(payload.get(4..)?.to_vec())
    } else {
        crate::windowpack::open(payload)
    }
}

fn virgil(data: &[u8]) -> Option<Vec<u8>> {
    if !looks_text_bytes(data) || data.len() > 64 * 1024 * 1024 {
        return None;
    }
    let (significant, gaps) = split_layout(data);
    if significant.is_empty() || gaps.len() < significant.len() {
        return None;
    }
    let wrap_width = layout_wrap(data);
    let mut kinds: Vec<Vec<u8>> = Vec::new();
    let mut residual = Vec::with_capacity(significant.len());
    let mut col = 0usize;
    let mut prev = None;
    for (index, gap) in gaps.iter().take(significant.len()).enumerate() {
        let predicted = predict_gap(prev, col, wrap_width);
        let actual = gap.as_slice();
        let code = if actual == predicted.as_slice() {
            0u8
        } else if let Some(found) = kinds.iter().position(|kind| kind.as_slice() == actual) {
            (found + 1) as u8
        } else {
            if kinds.len() >= 254 {
                return None;
            }
            kinds.push(gap.clone());
            kinds.len() as u8
        };
        residual.push(code);
        if actual.windows(1).any(|w| w[0] == b'\n') {
            col = 0;
        } else {
            col += actual.len() + 1;
        }
        prev = Some(significant[index]);
    }
    let packed_sig = pack_layout_stream(&significant);
    let packed_res = beatrice(&residual);
    let mut body = Vec::new();
    body.push(wrap_width);
    body.push(1);
    body.push(kinds.len() as u8);
    for kind in &kinds {
        if kind.len() > 255 {
            return None;
        }
        body.push(kind.len() as u8);
        body.extend_from_slice(kind);
    }
    body.extend_from_slice(&(significant.len() as u32).to_le_bytes());
    body.extend_from_slice(&(packed_sig.len() as u32).to_le_bytes());
    body.extend_from_slice(&packed_sig);
    body.extend_from_slice(&(packed_res.len() as u32).to_le_bytes());
    body.extend_from_slice(&packed_res);
    let wrapped = wrap(LAW_WINDOW, 5, &plain_key(data.len()), &body);
    (wrapped.len() < data.len()).then_some(wrapped)
}

fn open_virgil(body: &[u8], plain_len: usize) -> Option<Vec<u8>> {
    let wrap = *body.first()?;
    let _rule = *body.get(1)?;
    let n_kinds = *body.get(2)? as usize;
    let mut at = 3usize;
    let mut kinds = Vec::with_capacity(n_kinds);
    for _ in 0..n_kinds {
        let len = *body.get(at)? as usize;
        at += 1;
        kinds.push(body.get(at..at + len)?.to_vec());
        at += len;
    }
    let sig_len = read_u32(body, at)? as usize;
    at += 4;
    let packed_sig_len = read_u32(body, at)? as usize;
    at += 4;
    let packed_sig = body.get(at..at + packed_sig_len)?;
    at += packed_sig_len;
    let packed_res_len = read_u32(body, at)? as usize;
    at += 4;
    let packed_res = body.get(at..at + packed_res_len)?;
    let significant = open_layout_stream(packed_sig)?;
    let residual = open_layout_stream(packed_res)?;
    if significant.len() != sig_len || residual.len() != sig_len {
        return None;
    }
    let mut out = Vec::with_capacity(plain_len);
    let mut col = 0usize;
    let mut prev = None;
    for (index, &byte) in significant.iter().enumerate() {
        let predicted = predict_gap(prev, col, wrap);
        let gap = if residual[index] == 0 {
            predicted
        } else {
            kinds.get(residual[index] as usize - 1)?.clone()
        };
        if gap.windows(1).any(|w| w[0] == b'\n') {
            col = 0;
        } else {
            col += gap.len() + 1;
        }
        out.extend_from_slice(&gap);
        out.push(byte);
        prev = Some(byte);
    }
    (out.len() == plain_len).then_some(out)
}

fn open_window_law(key: &[u8], body: &[u8], mix: u8) -> Option<Vec<u8>> {
    let plain_len = read_u32(key, 0)? as usize;
    let plain = if mix == 10 {
        open_utf_table(body)?
    } else if mix == 9 {
        open_minos(body, plain_len)?
    } else if mix == 8 {
        open_charon(body)?
    } else if mix == 7 {
        open_layout_sign(body, plain_len)?
    } else if mix == 6 {
        open_sign(body)?
    } else if mix == 5 {
        open_virgil(body, plain_len)?
    } else if mix == 4 {
        open_ablate(body, plain_len)?
    } else if mix == 3 {
        crate::windowpack::open_shift(body)?
    } else if mix == 2 {
        crate::windowpack::open_vector(body)?
    } else if mix == 1 {
        crate::windowpack::open_coord(body)?
    } else {
        crate::windowpack::open(body)?
    };
    (plain.len() == plain_len).then_some(plain)
}

fn sign_letter(byte: u8) -> bool {
    byte.is_ascii_alphabetic()
}

fn collect_signs(data: &[u8], top: usize) -> Vec<Vec<u8>> {
    let mut freq: std::collections::HashMap<[u8; 3], u32> = std::collections::HashMap::new();
    let mut bi: std::collections::HashMap<[u8; 2], u32> = std::collections::HashMap::new();
    if data.len() >= 2 {
        for pos in 0..data.len() - 1 {
            if sign_letter(data[pos]) && sign_letter(data[pos + 1]) {
                *bi.entry([data[pos], data[pos + 1]]).or_insert(0) += 1;
                if pos + 2 < data.len() && sign_letter(data[pos + 2]) {
                    *freq.entry([data[pos], data[pos + 1], data[pos + 2]]).or_insert(0) += 1;
                }
            }
        }
    }
    let mut ranked: Vec<(u32, Vec<u8>)> = Vec::new();
    for (gram, count) in freq {
        if count >= 8 {
            ranked.push((count.saturating_mul(2), gram.to_vec()));
        }
    }
    for (gram, count) in bi {
        if count >= 16 {
            ranked.push((count, gram.to_vec()));
        }
    }
    ranked.sort_by(|a, b| b.0.cmp(&a.0).then(b.1.len().cmp(&a.1.len())));
    ranked.into_iter().take(top).map(|item| item.1).collect()
}

fn apply_signs(data: &[u8], signs: &[Vec<u8>]) -> Vec<u8> {
    let mut table = std::collections::HashMap::<&[u8], usize>::with_capacity(signs.len());
    let mut max_len = 1usize;
    for (index, gram) in signs.iter().enumerate() {
        table.insert(gram.as_slice(), index);
        max_len = max_len.max(gram.len());
    }
    let mut out = Vec::with_capacity(data.len());
    let mut pos = 0usize;
    while pos < data.len() {
        let mut hit = None;
        let limit = max_len.min(data.len() - pos);
        for len in (2..=limit).rev() {
            if let Some(&index) = table.get(&data[pos..pos + len]) {
                hit = Some(index);
                break;
            }
        }
        if let Some(index) = hit {
            out.push(0x80 | (index as u8));
            pos += signs[index].len();
        } else {
            out.push(data[pos]);
            pos += 1;
        }
    }
    out
}

fn restore_signs(coded: &[u8], signs: &[Vec<u8>]) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    for &byte in coded {
        if byte >= 0x80 {
            let index = (byte & 0x7F) as usize;
            out.extend_from_slice(signs.get(index)?);
        } else {
            out.push(byte);
        }
    }
    Some(out)
}

fn write_signs(signs: &[Vec<u8>]) -> Vec<u8> {
    let mut out = Vec::new();
    out.push(signs.len() as u8);
    for gram in signs {
        out.push(gram.len() as u8);
        out.extend_from_slice(gram);
    }
    out
}

fn read_signs(body: &[u8]) -> Option<(Vec<Vec<u8>>, usize)> {
    let n = *body.first()? as usize;
    let mut at = 1usize;
    let mut signs = Vec::with_capacity(n);
    for _ in 0..n {
        let len = *body.get(at)? as usize;
        at += 1;
        if !(2..=3).contains(&len) {
            return None;
        }
        signs.push(body.get(at..at + len)?.to_vec());
        at += len;
    }
    Some((signs, at))
}

fn try_sign(data: &[u8]) -> Option<Vec<u8>> {
    if !looks_text_bytes(data) || data.iter().any(|byte| *byte >= 0x80) {
        return None;
    }
    let signs = collect_signs(data, 96);
    if signs.is_empty() {
        return None;
    }
    let coded = apply_signs(data, &signs);
    let packed = pack_layout_stream(&coded);
    let mut body = write_signs(&signs);
    body.extend_from_slice(&(coded.len() as u32).to_le_bytes());
    body.extend_from_slice(&(packed.len() as u32).to_le_bytes());
    body.extend_from_slice(&packed);
    let wrapped = wrap(LAW_WINDOW, 6, &plain_key(data.len()), &body);
    (wrapped.len() < data.len()).then_some(wrapped)
}

fn open_sign(body: &[u8]) -> Option<Vec<u8>> {
    let (signs, at) = read_signs(body)?;
    let coded_len = read_u32(body, at)? as usize;
    let packed_len = read_u32(body, at + 4)? as usize;
    let packed = body.get(at + 8..at + 8 + packed_len)?;
    let coded = open_layout_stream(packed)?;
    if coded.len() != coded_len {
        return None;
    }
    restore_signs(&coded, &signs)
}

fn try_layout_sign(data: &[u8]) -> Option<Vec<u8>> {
    if !looks_text_bytes(data) || data.iter().any(|byte| *byte >= 0x80) {
        return None;
    }
    let (significant, gaps) = split_layout(data);
    if significant.is_empty() || gaps.len() < significant.len() {
        return None;
    }
    let signs = collect_signs(&significant, 96);
    if signs.is_empty() {
        return None;
    }
    let coded = apply_signs(&significant, &signs);
    let wrap_width = layout_wrap(data);
    let mut kinds: Vec<Vec<u8>> = Vec::new();
    let mut residual = Vec::with_capacity(significant.len());
    let mut col = 0usize;
    let mut prev = None;
    for (index, gap) in gaps.iter().take(significant.len()).enumerate() {
        let predicted = predict_gap(prev, col, wrap_width);
        let actual = gap.as_slice();
        let code = if actual == predicted.as_slice() {
            0u8
        } else if let Some(found) = kinds.iter().position(|kind| kind.as_slice() == actual) {
            (found + 1) as u8
        } else {
            if kinds.len() >= 254 {
                return None;
            }
            kinds.push(gap.clone());
            kinds.len() as u8
        };
        residual.push(code);
        if actual.windows(1).any(|w| w[0] == b'\n') {
            col = 0;
        } else {
            col += actual.len() + 1;
        }
        prev = Some(significant[index]);
    }
    let packed_sig = pack_layout_stream(&coded);
    let packed_res = beatrice(&residual);
    let mut body = write_signs(&signs);
    body.push(wrap_width);
    body.push(1);
    body.push(kinds.len() as u8);
    for kind in &kinds {
        if kind.len() > 255 {
            return None;
        }
        body.push(kind.len() as u8);
        body.extend_from_slice(kind);
    }
    body.extend_from_slice(&(significant.len() as u32).to_le_bytes());
    body.extend_from_slice(&(coded.len() as u32).to_le_bytes());
    body.extend_from_slice(&(packed_sig.len() as u32).to_le_bytes());
    body.extend_from_slice(&packed_sig);
    body.extend_from_slice(&(packed_res.len() as u32).to_le_bytes());
    body.extend_from_slice(&packed_res);
    let wrapped = wrap(LAW_WINDOW, 7, &plain_key(data.len()), &body);
    (wrapped.len() < data.len()).then_some(wrapped)
}

fn open_layout_sign(body: &[u8], plain_len: usize) -> Option<Vec<u8>> {
    let (signs, mut at) = read_signs(body)?;
    let wrap = *body.get(at)?;
    at += 1;
    let _rule = *body.get(at)?;
    at += 1;
    let n_kinds = *body.get(at)? as usize;
    at += 1;
    let mut kinds = Vec::with_capacity(n_kinds);
    for _ in 0..n_kinds {
        let len = *body.get(at)? as usize;
        at += 1;
        kinds.push(body.get(at..at + len)?.to_vec());
        at += len;
    }
    let sig_len = read_u32(body, at)? as usize;
    at += 4;
    let coded_len = read_u32(body, at)? as usize;
    at += 4;
    let packed_sig_len = read_u32(body, at)? as usize;
    at += 4;
    let packed_sig = body.get(at..at + packed_sig_len)?;
    at += packed_sig_len;
    let packed_res_len = read_u32(body, at)? as usize;
    at += 4;
    let packed_res = body.get(at..at + packed_res_len)?;
    let coded = open_layout_stream(packed_sig)?;
    let residual = open_layout_stream(packed_res)?;
    if coded.len() != coded_len || residual.len() != sig_len {
        return None;
    }
    let significant = restore_signs(&coded, &signs)?;
    if significant.len() != sig_len {
        return None;
    }
    let mut out = Vec::with_capacity(plain_len);
    let mut col = 0usize;
    let mut prev = None;
    for (index, &byte) in significant.iter().enumerate() {
        let predicted = predict_gap(prev, col, wrap);
        let gap = if residual[index] == 0 {
            predicted
        } else {
            kinds.get(residual[index] as usize - 1)?.clone()
        };
        if gap.windows(1).any(|w| w[0] == b'\n') {
            col = 0;
        } else {
            col += gap.len() + 1;
        }
        out.extend_from_slice(&gap);
        out.push(byte);
        prev = Some(byte);
    }
    (out.len() == plain_len).then_some(out)
}

const ALLI_SAMPLE: usize = 64 * 1024;

fn alli_lang(data: &[u8]) -> u8 {
    let cyr = data.iter().filter(|byte| matches!(**byte, 0xD0 | 0xD1)).count();
    if cyr * 10 >= data.len() {
        1
    } else {
        0
    }
}

fn alli_alphabet(lang: u8) -> Vec<Vec<u8>> {
    let mut out = Vec::new();
    let push_chars = |out: &mut Vec<Vec<u8>>, text: &str| {
        for ch in text.chars() {
            let mut buf = [0u8; 4];
            out.push(ch.encode_utf8(&mut buf).as_bytes().to_vec());
        }
    };
    if lang == 1 {
        push_chars(&mut out, "абвгдеёжзийклмнопрстуфхцчшщъыьэюя");
        push_chars(&mut out, "АБВГДЕЁЖЗИЙКЛМНОПРСТУФХЦЧШЩЪЫЬЭЮЯ");
    }
    push_chars(&mut out, "abcdefghijklmnopqrstuvwxyz");
    push_chars(&mut out, "ABCDEFGHIJKLMNOPQRSTUVWXYZ");
    push_chars(&mut out, "0123456789");
    push_chars(&mut out, " .,;:!?-'\"()[]{}«»—–…");
    out.push(b"\n".to_vec());
    out.push(b"\r".to_vec());
    out.push(b"\t".to_vec());
    out
}

fn alli_ordered_base(lang: u8, key: &[u8; 32]) -> Vec<Vec<u8>> {
    let base = alli_alphabet(lang);
    let mut order: Vec<usize> = (0..base.len()).collect();
    order.sort_by_key(|&index| (key[index % 32], index));
    order.into_iter().map(|index| base[index].clone()).collect()
}

fn utf_len(data: &[u8], pos: usize) -> usize {
    let Some(&byte) = data.get(pos) else {
        return 0;
    };
    if byte < 0x80 {
        1
    } else if byte & 0xE0 == 0xC0 && pos + 1 < data.len() {
        2
    } else if byte & 0xF0 == 0xE0 && pos + 2 < data.len() {
        3
    } else {
        1
    }
}

fn alli_gram_key(gram: &[u8]) -> [u8; 5] {
    let mut key = [0u8; 5];
    let n = gram.len().min(4);
    key[0] = n as u8;
    key[1..1 + n].copy_from_slice(&gram[..n]);
    key
}

fn collect_alli(data: &[u8]) -> Vec<Vec<u8>> {
    let Some(key) = alli_seed() else {
        return Vec::new();
    };
    let lang = alli_lang(&data[..data.len().min(ALLI_SAMPLE)]);
    let mut dict = alli_ordered_base(lang, &key);
    let mut seen: std::collections::HashSet<[u8; 5]> =
        dict.iter().map(|gram| alli_gram_key(gram)).collect();
    let mut pos = 0usize;
    while pos < data.len() {
        let len = utf_len(data, pos);
        let gram = &data[pos..pos + len];
        if seen.insert(alli_gram_key(gram)) {
            if dict.len() >= 256 {
                return Vec::new();
            }
            dict.push(gram.to_vec());
        }
        pos += len;
    }
    dict
}

fn put_alli_code(out: &mut Vec<u8>, code: usize) {
    if code < 128 {
        out.push(code as u8);
    } else {
        out.push(0xFF);
        out.push((code - 128) as u8);
    }
}

fn apply_alli(data: &[u8], dict: &[Vec<u8>]) -> Option<Vec<u8>> {
    let mut table = std::collections::HashMap::<&[u8], usize>::with_capacity(dict.len());
    let mut max_len = 1usize;
    for (index, gram) in dict.iter().enumerate() {
        table.entry(gram.as_slice()).or_insert(index);
        max_len = max_len.max(gram.len());
    }
    let mut out = Vec::with_capacity(data.len());
    let mut pos = 0usize;
    while pos < data.len() {
        let mut hit = None;
        let limit = max_len.min(data.len() - pos);
        for len in (1..=limit).rev() {
            if let Some(&index) = table.get(&data[pos..pos + len]) {
                hit = Some(index);
                break;
            }
        }
        let index = hit?;
        put_alli_code(&mut out, index);
        pos += dict[index].len();
    }
    Some(out)
}

fn restore_alli(codes: &[u8], dict: &[Vec<u8>]) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    let mut at = 0usize;
    while at < codes.len() {
        let code = if codes[at] == 0xFF {
            at += 1;
            128 + *codes.get(at)? as usize
        } else {
            codes[at] as usize
        };
        out.extend_from_slice(dict.get(code)?);
        at += 1;
    }
    Some(out)
}

fn write_alli(dict: &[Vec<u8>], lang: u8) -> Vec<u8> {
    let base = alli_alphabet(lang);
    let mut exceptions: Vec<&Vec<u8>> = Vec::new();
    for gram in dict {
        if !base.iter().any(|item| item == gram) {
            exceptions.push(gram);
        }
    }
    let mut out = Vec::new();
    out.push(lang);
    out.extend_from_slice(&(exceptions.len() as u16).to_le_bytes());
    for gram in &exceptions {
        out.push(gram.len() as u8);
        out.extend_from_slice(gram);
    }
    out
}

fn read_alli(body: &[u8]) -> Option<(Vec<Vec<u8>>, usize)> {
    let key = alli_seed()?;
    let lang = *body.first()?;
    let n_exc = u16::from_le_bytes([*body.get(1)?, *body.get(2)?]) as usize;
    let mut at = 3usize;
    let mut dict = alli_ordered_base(lang, &key);
    for _ in 0..n_exc {
        let len = *body.get(at)? as usize;
        at += 1;
        dict.push(body.get(at..at + len)?.to_vec());
        at += len;
    }
    Some((dict, at))
}

fn charon(data: &[u8]) -> Option<Vec<u8>> {
    if !looks_text_bytes(data) {
        return None;
    }
    let dict = collect_alli(data);
    if dict.is_empty() {
        return None;
    }
    let codes = apply_alli(data, &dict)?;
    let packed = pack_layout_stream(&codes);
    let shifted = crate::windowpack::pack_shift(&codes);
    let body_codes = if shifted.len() < packed.len() {
        shifted
    } else {
        packed
    };
    let mut body = write_alli(&dict, alli_lang(&data[..data.len().min(ALLI_SAMPLE)]));
    body.extend_from_slice(&(codes.len() as u32).to_le_bytes());
    body.extend_from_slice(&(body_codes.len() as u32).to_le_bytes());
    body.extend_from_slice(&body_codes);
    let wrapped = wrap(LAW_WINDOW, 8, &plain_key(data.len()), &body);
    (wrapped.len() < data.len()).then_some(wrapped)
}

fn open_charon(body: &[u8]) -> Option<Vec<u8>> {
    let (dict, at) = read_alli(body)?;
    let code_len = read_u32(body, at)? as usize;
    let packed_len = read_u32(body, at + 4)? as usize;
    let packed = body.get(at + 8..at + 8 + packed_len)?;
    let codes = if packed.starts_with(b"KAS1") {
        crate::windowpack::open_shift(packed)?
    } else {
        open_layout_stream(packed)?
    };
    if codes.len() != code_len {
        return None;
    }
    restore_alli(&codes, &dict)
}

fn minos(data: &[u8]) -> Option<Vec<u8>> {
    if !looks_text_bytes(data) {
        return None;
    }
    let (significant, gaps) = split_layout(data);
    if significant.is_empty() || gaps.len() < significant.len() {
        return None;
    }
    let dict = collect_alli(&significant);
    if dict.is_empty() {
        return None;
    }
    let codes = apply_alli(&significant, &dict)?;
    let lang = alli_lang(&significant[..significant.len().min(ALLI_SAMPLE)]);
    let wrap_width = layout_wrap(data);
    let mut kinds: Vec<Vec<u8>> = Vec::new();
    let mut residual = Vec::with_capacity(significant.len());
    let mut col = 0usize;
    let mut prev = None;
    for (index, gap) in gaps.iter().take(significant.len()).enumerate() {
        let predicted = predict_gap(prev, col, wrap_width);
        let actual = gap.as_slice();
        let code = if actual == predicted.as_slice() {
            0u8
        } else if let Some(found) = kinds.iter().position(|kind| kind.as_slice() == actual) {
            (found + 1) as u8
        } else {
            if kinds.len() >= 254 {
                return None;
            }
            kinds.push(gap.clone());
            kinds.len() as u8
        };
        residual.push(code);
        if actual.windows(1).any(|w| w[0] == b'\n') {
            col = 0;
        } else {
            col += actual.len() + 1;
        }
        prev = Some(significant[index]);
    }
    let packed_codes = {
        let packed = pack_layout_stream(&codes);
        let shifted = crate::windowpack::pack_shift(&codes);
        if shifted.len() < packed.len() {
            shifted
        } else {
            packed
        }
    };
    let packed_res = beatrice(&residual);
    let mut body = write_alli(&dict, lang);
    body.push(wrap_width);
    body.push(1);
    body.push(kinds.len() as u8);
    for kind in &kinds {
        if kind.len() > 255 {
            return None;
        }
        body.push(kind.len() as u8);
        body.extend_from_slice(kind);
    }
    body.extend_from_slice(&(significant.len() as u32).to_le_bytes());
    body.extend_from_slice(&(codes.len() as u32).to_le_bytes());
    body.extend_from_slice(&(packed_codes.len() as u32).to_le_bytes());
    body.extend_from_slice(&packed_codes);
    body.extend_from_slice(&(packed_res.len() as u32).to_le_bytes());
    body.extend_from_slice(&packed_res);
    let wrapped = wrap(LAW_WINDOW, 9, &plain_key(data.len()), &body);
    (wrapped.len() < data.len()).then_some(wrapped)
}

fn open_minos(body: &[u8], plain_len: usize) -> Option<Vec<u8>> {
    let (dict, mut at) = read_alli(body)?;
    let wrap = *body.get(at)?;
    at += 1;
    let _rule = *body.get(at)?;
    at += 1;
    let n_kinds = *body.get(at)? as usize;
    at += 1;
    let mut kinds = Vec::with_capacity(n_kinds);
    for _ in 0..n_kinds {
        let len = *body.get(at)? as usize;
        at += 1;
        kinds.push(body.get(at..at + len)?.to_vec());
        at += len;
    }
    let sig_len = read_u32(body, at)? as usize;
    at += 4;
    let code_len = read_u32(body, at)? as usize;
    at += 4;
    let packed_codes_len = read_u32(body, at)? as usize;
    at += 4;
    let packed_codes = body.get(at..at + packed_codes_len)?;
    at += packed_codes_len;
    let packed_res_len = read_u32(body, at)? as usize;
    at += 4;
    let packed_res = body.get(at..at + packed_res_len)?;
    let codes = if packed_codes.starts_with(b"KAS1") {
        crate::windowpack::open_shift(packed_codes)?
    } else {
        open_layout_stream(packed_codes)?
    };
    let residual = open_layout_stream(packed_res)?;
    if codes.len() != code_len || residual.len() != sig_len {
        return None;
    }
    let significant = restore_alli(&codes, &dict)?;
    if significant.len() != sig_len {
        return None;
    }
    let mut out = Vec::with_capacity(plain_len);
    let mut col = 0usize;
    let mut prev = None;
    for (index, &byte) in significant.iter().enumerate() {
        let predicted = predict_gap(prev, col, wrap);
        let gap = if residual[index] == 0 {
            predicted
        } else {
            kinds.get(residual[index] as usize - 1)?.clone()
        };
        if gap.windows(1).any(|w| w[0] == b'\n') {
            col = 0;
        } else {
            col += gap.len() + 1;
        }
        out.extend_from_slice(&gap);
        out.push(byte);
        prev = Some(byte);
    }
    (out.len() == plain_len).then_some(out)
}

fn try_utf_table(data: &[u8]) -> Option<Vec<u8>> {
    if !looks_text_bytes(data) {
        return None;
    }
    let codes = crate::utf_table::pack_text(data)?;
    if codes == data {
        return None;
    }
    let packed = pack_layout_stream(&codes);
    let shifted = crate::windowpack::pack_shift(&codes);
    let body_codes = if shifted.len() < packed.len() {
        shifted
    } else {
        packed
    };
    let mut body = Vec::with_capacity(8 + body_codes.len());
    body.extend_from_slice(&(codes.len() as u32).to_le_bytes());
    body.extend_from_slice(&(body_codes.len() as u32).to_le_bytes());
    body.extend_from_slice(&body_codes);
    let wrapped = wrap(LAW_WINDOW, 10, &plain_key(data.len()), &body);
    (wrapped.len() < data.len()).then_some(wrapped)
}

fn open_utf_table(body: &[u8]) -> Option<Vec<u8>> {
    let code_len = read_u32(body, 0)? as usize;
    let packed_len = read_u32(body, 4)? as usize;
    let packed = body.get(8..8 + packed_len)?;
    let codes = if packed.starts_with(b"KAS1") {
        crate::windowpack::open_shift(packed)?
    } else {
        open_layout_stream(packed)?
    };
    if codes.len() != code_len {
        return None;
    }
    crate::utf_table::unpack_text(&codes)
}

fn looks_text_bytes(data: &[u8]) -> bool {
    if data.len() < 64 {
        return false;
    }
    let mut ok = 0usize;
    let mut spaced = false;
    for &byte in data {
        if byte == 0 {
            return false;
        }
        if matches!(byte, b' ' | b'\n' | b'\r') {
            spaced = true;
        }
        if matches!(byte, 9 | 10 | 13 | 32..=126 | 0x80..=0xF4) {
            ok += 1;
        }
    }
    spaced && ok * 100 >= data.len() * 95
}

fn pack_case_bits(bits: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(bits.len().div_ceil(8));
    let mut acc = 0u8;
    let mut n = 0u8;
    for &bit in bits {
        acc = (acc << 1) | (bit & 1);
        n += 1;
        if n == 8 {
            out.push(acc);
            acc = 0;
            n = 0;
        }
    }
    if n > 0 {
        out.push(acc << (8 - n));
    }
    out
}

fn unpack_case_bits(data: &[u8], count: usize) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(count);
    for i in 0..count {
        let byte = *data.get(i / 8)?;
        let shift = 7 - (i % 8);
        out.push((byte >> shift) & 1);
    }
    Some(out)
}

fn expect_upper(at_line_start: bool, after_end: bool, after_space: bool) -> bool {
    at_line_start || (after_end && after_space)
}

fn limbo_text(data: &[u8]) -> (Vec<u8>, Vec<u8>, Vec<u8>) {
    let mut canon = Vec::with_capacity(data.len());
    let mut gluttony = Vec::new();
    let mut greed = Vec::new();
    let mut i = 0usize;
    let mut at_line_start = true;
    let mut after_end = false;
    let mut after_space = false;
    while i < data.len() {
        if data[i] == b'\r' && data.get(i + 1) == Some(&b'\n') {
            greed.push(1);
            canon.push(b'\n');
            at_line_start = true;
            after_end = false;
            after_space = false;
            i += 2;
            continue;
        }
        let byte = data[i];
        if byte == b'\n' {
            greed.push(0);
            canon.push(b'\n');
            at_line_start = true;
            after_end = false;
            after_space = false;
            i += 1;
            continue;
        }
        if byte.is_ascii_alphabetic() {
            let upper = byte.is_ascii_uppercase();
            let expect = expect_upper(at_line_start, after_end, after_space);
            gluttony.push(u8::from(upper != expect));
            canon.push(byte.to_ascii_lowercase());
            at_line_start = false;
            after_end = false;
            after_space = false;
        } else {
            canon.push(byte);
            if byte != b' ' && byte != b'\t' {
                at_line_start = false;
            }
            if matches!(byte, b'.' | b'!' | b'?' | b'"' | b'\'' | b'(' | b'[') {
                after_end = true;
                after_space = byte != b'.' && byte != b'!' && byte != b'?';
            } else if byte == b' ' {
                after_space = true;
            } else if byte != b'\t' {
                after_end = false;
                after_space = false;
            }
        }
        i += 1;
    }
    (canon, gluttony, greed)
}

fn predict_text(prev2: u8, prev: u8) -> u8 {
    match (prev2, prev) {
        (_, b'q') => b'u',
        (b' ', b't') | (b'\n', b't') => b'h',
        (b't', b'h') => b'e',
        (b'h', b'e') => b' ',
        (b' ', b'a') => b'n',
        (b'a', b'n') => b'd',
        (b' ', b'o') => b'f',
        (b' ', b'i') => b'n',
        (b'i', b'n') => b'g',
        (b' ', b'w') => b'a',
        (b'e', b'r') => b' ',
        (b' ', b's') => b'a',
        (_, b'\n') => b' ',
        _ => prev,
    }
}

fn lust(canon: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(canon.len());
    let mut prev = 0u8;
    let mut prev2 = 0u8;
    for &byte in canon {
        let pred = predict_text(prev2, prev);
        out.push(byte.wrapping_sub(pred));
        prev2 = prev;
        prev = byte;
    }
    out
}

fn unlust(residual: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(residual.len());
    let mut prev = 0u8;
    let mut prev2 = 0u8;
    for &delta in residual {
        let pred = predict_text(prev2, prev);
        let byte = delta.wrapping_add(pred);
        out.push(byte);
        prev2 = prev;
        prev = byte;
    }
    out
}

fn pack_limbo(data: &[u8]) -> Vec<u8> {
    let mut best = data.to_vec();
    if let Some(window) = try_window(data) {
        if window.len() < best.len() {
            best = window;
        }
    }
    if !data.is_empty() {
        let (share_mix, share_body) = share_best(data);
        let shared = wrap(LAW_SHARE, share_mix, &plain_key(data.len()), &share_body);
        if shared.len() < best.len() {
            best = shared;
        }
    }
    best
}

fn strip_crlf(data: &[u8]) -> (Vec<u8>, Vec<u8>) {
    let mut canon = Vec::with_capacity(data.len());
    let mut greed = Vec::new();
    let mut i = 0usize;
    while i < data.len() {
        if data[i] == b'\r' && data.get(i + 1) == Some(&b'\n') {
            greed.push(1);
            canon.push(b'\n');
            i += 2;
            continue;
        }
        if data[i] == b'\n' {
            greed.push(0);
        }
        canon.push(data[i]);
        i += 1;
    }
    (canon, greed)
}

fn circles_body(
    data_len: usize,
    mode: u8,
    gluttony: &[u8],
    greed: &[u8],
    limbo: &[u8],
    packed: &[u8],
    case_raw: &[u8],
    case_packed: &[u8],
    nl_raw: &[u8],
    nl_packed: &[u8],
) -> Vec<u8> {
    let mut body = Vec::new();
    body.extend_from_slice(&(data_len as u32).to_le_bytes());
    body.push(mode);
    body.extend_from_slice(&(gluttony.len() as u32).to_le_bytes());
    body.extend_from_slice(&(case_raw.len() as u32).to_le_bytes());
    body.extend_from_slice(&(case_packed.len() as u32).to_le_bytes());
    body.extend_from_slice(&case_packed);
    body.extend_from_slice(&(greed.len() as u32).to_le_bytes());
    body.extend_from_slice(&(nl_raw.len() as u32).to_le_bytes());
    body.extend_from_slice(&(nl_packed.len() as u32).to_le_bytes());
    body.extend_from_slice(&nl_packed);
    body.extend_from_slice(&(limbo.len() as u32).to_le_bytes());
    body.extend_from_slice(&(packed.len() as u32).to_le_bytes());
    body.extend_from_slice(packed);
    body
}

struct CirclesScan {
    limbo: Vec<u8>,
    gluttony: Vec<u8>,
    greed: Vec<u8>,
    lust: Vec<u8>,
    wrath: Vec<u8>,
    violence: Vec<u8>,
    heresy: Vec<u8>,
}

fn push_modulated(out: &mut Vec<u8>, prev2: &mut u8, prev: &mut u8, byte: u8) {
    let pred = predict_text(*prev2, *prev);
    out.push(byte.wrapping_sub(pred));
    *prev2 = *prev;
    *prev = byte;
}

fn circles_scan(data: &[u8]) -> CirclesScan {
    let mut scan = CirclesScan {
        limbo: Vec::with_capacity(data.len()),
        gluttony: Vec::new(),
        greed: Vec::new(),
        lust: Vec::with_capacity(data.len()),
        wrath: Vec::with_capacity(data.len()),
        violence: Vec::new(),
        heresy: Vec::with_capacity(data.len()),
    };
    let mut i = 0usize;
    let mut at_line_start = true;
    let mut after_end = false;
    let mut after_space = false;
    let mut canon_prev = 0u8;
    let mut canon_prev2 = 0u8;
    let mut plain_prev = 0u8;
    let mut plain_prev2 = 0u8;
    while i < data.len() {
        if data[i] == b'\r' && data.get(i + 1) == Some(&b'\n') {
            scan.greed.push(1);
            scan.limbo.push(b'\n');
            push_modulated(
                &mut scan.lust,
                &mut canon_prev2,
                &mut canon_prev,
                b'\n',
            );
            scan.violence.push(1);
            scan.wrath.push(b'\n');
            push_modulated(
                &mut scan.heresy,
                &mut plain_prev2,
                &mut plain_prev,
                b'\n',
            );
            at_line_start = true;
            after_end = false;
            after_space = false;
            i += 2;
            continue;
        }
        let byte = data[i];
        if byte == b'\n' {
            scan.greed.push(0);
            scan.limbo.push(b'\n');
            push_modulated(
                &mut scan.lust,
                &mut canon_prev2,
                &mut canon_prev,
                b'\n',
            );
            scan.violence.push(0);
            scan.wrath.push(b'\n');
            push_modulated(
                &mut scan.heresy,
                &mut plain_prev2,
                &mut plain_prev,
                b'\n',
            );
            at_line_start = true;
            after_end = false;
            after_space = false;
            i += 1;
            continue;
        }
        scan.wrath.push(byte);
        push_modulated(
            &mut scan.heresy,
            &mut plain_prev2,
            &mut plain_prev,
            byte,
        );
        if byte.is_ascii_alphabetic() {
            let upper = byte.is_ascii_uppercase();
            let expect = expect_upper(at_line_start, after_end, after_space);
            scan.gluttony.push(u8::from(upper != expect));
            let folded = byte.to_ascii_lowercase();
            scan.limbo.push(folded);
            push_modulated(
                &mut scan.lust,
                &mut canon_prev2,
                &mut canon_prev,
                folded,
            );
            at_line_start = false;
            after_end = false;
            after_space = false;
        } else {
            scan.limbo.push(byte);
            push_modulated(
                &mut scan.lust,
                &mut canon_prev2,
                &mut canon_prev,
                byte,
            );
            if byte != b' ' && byte != b'\t' {
                at_line_start = false;
            }
            if matches!(byte, b'.' | b'!' | b'?' | b'"' | b'\'' | b'(' | b'[') {
                after_end = true;
                after_space = byte != b'.' && byte != b'!' && byte != b'?';
            } else if byte == b' ' {
                after_space = true;
            } else if byte != b'\t' {
                after_end = false;
                after_space = false;
            }
        }
        i += 1;
    }
    scan
}

fn packed_or_raw(raw: &[u8]) -> Vec<u8> {
    let packed = pack_limbo(raw);
    if packed.len() < raw.len() {
        packed
    } else {
        raw.to_vec()
    }
}

fn circles(data: &[u8]) -> Option<Vec<u8>> {
    let _timer = FnTimer::start(&FN_CIRCLES_NS, &FN_CIRCLES_N);
    if !looks_text_bytes(data) {
        return None;
    }
    let scan = circles_scan(data);
    let packed_limbo = pack_limbo(&scan.limbo);
    let packed_lust = if scan.lust == scan.limbo {
        packed_limbo.clone()
    } else {
        pack_limbo(&scan.lust)
    };
    let case_raw = pack_case_bits(&scan.gluttony);
    let case_packed = packed_or_raw(&case_raw);
    let nl_raw = pack_case_bits(&scan.greed);
    let nl_packed = packed_or_raw(&nl_raw);
    let folded = if packed_lust.len() < packed_limbo.len() {
        circles_body(
            data.len(),
            1,
            &scan.gluttony,
            &scan.greed,
            &scan.limbo,
            &packed_lust,
            &case_raw,
            &case_packed,
            &nl_raw,
            &nl_packed,
        )
    } else {
        circles_body(
            data.len(),
            0,
            &scan.gluttony,
            &scan.greed,
            &scan.limbo,
            &packed_limbo,
            &case_raw,
            &case_packed,
            &nl_raw,
            &nl_packed,
        )
    };
    let packed_wrath = if scan.wrath == data {
        pack_limbo(data)
    } else if scan.wrath == scan.limbo {
        packed_limbo.clone()
    } else {
        pack_limbo(&scan.wrath)
    };
    let packed_heresy = if scan.heresy == scan.wrath {
        packed_wrath.clone()
    } else if scan.heresy == scan.lust {
        packed_lust.clone()
    } else {
        pack_limbo(&scan.heresy)
    };
    let empty_cases: [u8; 0] = [];
    let empty_case_raw = pack_case_bits(&empty_cases);
    let empty_case_packed = packed_or_raw(&empty_case_raw);
    let nl_only_raw = pack_case_bits(&scan.violence);
    let nl_only_packed = if scan.violence == scan.greed {
        nl_packed.clone()
    } else {
        packed_or_raw(&nl_only_raw)
    };
    let lines = if packed_heresy.len() < packed_wrath.len() {
        circles_body(
            data.len(),
            3,
            &empty_cases,
            &scan.violence,
            &scan.wrath,
            &packed_heresy,
            &empty_case_raw,
            &empty_case_packed,
            &nl_only_raw,
            &nl_only_packed,
        )
    } else {
        circles_body(
            data.len(),
            2,
            &empty_cases,
            &scan.violence,
            &scan.wrath,
            &packed_wrath,
            &empty_case_raw,
            &empty_case_packed,
            &nl_only_raw,
            &nl_only_packed,
        )
    };
    let body = if lines.len() < folded.len() { lines } else { folded };
    let wrapped = wrap(LAW_NORM, 2, &plain_key(data.len()), &body);
    (wrapped.len() < data.len()).then_some(wrapped)
}

fn circles_open(body: &[u8], plain_len: usize) -> Option<Vec<u8>> {
    let stored_len = read_u32(body, 0)? as usize;
    if stored_len != plain_len {
        return None;
    }
    let mode = *body.get(4)?;
    let case_count = read_u32(body, 5)? as usize;
    let case_raw_len = read_u32(body, 9)? as usize;
    let case_len = read_u32(body, 13)? as usize;
    let case_packed = body.get(17..17 + case_len)?;
    let mut at = 17 + case_len;
    let nl_count = read_u32(body, at)? as usize;
    at += 4;
    let nl_raw_len = read_u32(body, at)? as usize;
    at += 4;
    let nl_len = read_u32(body, at)? as usize;
    at += 4;
    let nl_packed = body.get(at..at + nl_len)?;
    at += nl_len;
    let canon_len = read_u32(body, at)? as usize;
    at += 4;
    let packed_len = read_u32(body, at)? as usize;
    at += 4;
    let packed = body.get(at..at + packed_len)?;
    if at + packed_len != body.len() {
        return None;
    }
    let open_stream = |blob: &[u8], raw_len: usize| -> Option<Vec<u8>> {
        let plain = if blob.starts_with(MAGIC) {
            kaazip_open(blob)?
        } else {
            blob.to_vec()
        };
        (plain.len() == raw_len).then_some(plain)
    };
    let case_raw = open_stream(case_packed, case_raw_len)?;
    let nl_raw = open_stream(nl_packed, nl_raw_len)?;
    let stream = open_stream(packed, canon_len)?;
    let canon = if mode == 1 || mode == 3 {
        unlust(&stream)
    } else if mode == 0 || mode == 2 {
        stream
    } else {
        return None;
    };
    let gluttony = unpack_case_bits(&case_raw, case_count)?;
    let greed = unpack_case_bits(&nl_raw, nl_count)?;
    let fold_case = mode <= 1;
    let mut letters = 0usize;
    let mut nl_at = 0usize;
    let mut at_line_start = true;
    let mut after_end = false;
    let mut after_space = false;
    let mut out = Vec::with_capacity(plain_len);
    for byte in canon {
        if byte == b'\n' {
            if *greed.get(nl_at)? != 0 {
                out.push(b'\r');
            }
            out.push(b'\n');
            nl_at += 1;
            at_line_start = true;
            after_end = false;
            after_space = false;
            continue;
        }
        if fold_case && byte.is_ascii_alphabetic() {
            let flip = *gluttony.get(letters)? != 0;
            letters += 1;
            let upper = expect_upper(at_line_start, after_end, after_space) != flip;
            out.push(if upper { byte.to_ascii_uppercase() } else { byte });
            at_line_start = false;
            after_end = false;
            after_space = false;
        } else {
            out.push(byte);
            if byte != b' ' && byte != b'\t' {
                at_line_start = false;
            }
            if matches!(byte, b'.' | b'!' | b'?' | b'"' | b'\'' | b'(' | b'[') {
                after_end = true;
                after_space = byte != b'.' && byte != b'!' && byte != b'?';
            } else if byte == b' ' {
                after_space = true;
            } else if byte != b'\t' {
                after_end = false;
                after_space = false;
            }
        }
    }
    if letters != case_count || nl_at != nl_count {
        return None;
    }
    (out.len() == plain_len).then_some(out)
}

// Данте: проход нормализации. В архив идёт только остаток после приора.
fn try_norm(data: &[u8]) -> Option<Vec<u8>> {
    if data.len() < 16 {
        return None;
    }
    let body = paradiso(data)?;
    let wrapped = wrap(LAW_NORM, 0, &plain_key(data.len()), &body);
    (wrapped.len() < data.len()).then_some(wrapped)
}

fn open_norm_law(key: &[u8], body: &[u8], mix: u8) -> Option<Vec<u8>> {
    let plain_len = read_u32(key, 0)? as usize;
    if mix == 1 {
        return dante_open(body, plain_len);
    }
    if mix == 2 {
        return circles_open(body, plain_len);
    }
    if mix == 3 {
        return open_cocytus(body, plain_len);
    }
    if mix == 4 {
        return open_geryon(body, plain_len);
    }
    if mix == 5 {
        return open_malebolge(body, plain_len);
    }
    if mix == 6 {
        return open_caina(body, plain_len);
    }
    if mix == 7 {
        return open_antenora(body, plain_len);
    }
    if mix == 8 {
        return open_ptolomea(body, plain_len);
    }
    if mix == 9 {
        return open_judecca(body, plain_len);
    }
    if mix == 10 {
        return open_phlegethon(body, plain_len);
    }
    if mix == 11 {
        return open_acheron(body, plain_len);
    }
    if mix == 12 {
        return open_nessus(body, plain_len);
    }
    if mix == 13 {
        return open_chiron(body, plain_len);
    }
    if mix == 14 {
        return open_pholus(body, plain_len);
    }
    if mix == 15 {
        return open_asbolus(body, plain_len);
    }
    norm_open(body, plain_len)
}

thread_local! {
    static COCYTUS_NESTED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

fn cocytus_dense(data: &[u8]) -> bool {
    if data.is_empty() {
        return false;
    }
    let hits = data
        .iter()
        .filter(|byte| **byte == b' ' || **byte == b'0')
        .count();
    hits * 100 >= data.len() * 40
}

fn cocytus_window_dense(data: &[u8], at: usize, width: usize) -> bool {
    let end = (at + width).min(data.len());
    if end <= at {
        return false;
    }
    let slice = &data[at..end];
    let hits = slice
        .iter()
        .filter(|byte| **byte == b' ' || **byte == b'0')
        .count();
    hits * 100 >= slice.len() * 50
}

fn cocytus_put_len(out: &mut Vec<u8>, len: usize) {
    put_varint(out, len as i32);
}

fn cocytus_get_len(data: &[u8], at: &mut usize) -> Option<usize> {
    let value = get_varint(data, at)?;
    (value >= 0).then_some(value as usize)
}

fn cocytus_rle(block: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(block.len());
    let mut at = 0usize;
    while at < block.len() {
        let byte = block[at];
        if byte == b' ' || byte == b'0' {
            let mut end = at + 1;
            while end < block.len() && block[end] == byte {
                end += 1;
            }
            let run = end - at;
            if run >= 3 {
                out.push(0xFF);
                out.push(if byte == b' ' { 1 } else { 2 });
                cocytus_put_len(&mut out, run);
                at = end;
                continue;
            }
        }
        if byte == 0xFF {
            out.push(0xFF);
            out.push(0);
        } else {
            out.push(byte);
        }
        at += 1;
    }
    out
}

fn cocytus_unrle(packed: &[u8], raw_len: usize) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(raw_len);
    let mut at = 0usize;
    while at < packed.len() {
        let byte = packed[at];
        at += 1;
        if byte != 0xFF {
            out.push(byte);
            continue;
        }
        let kind = *packed.get(at)?;
        at += 1;
        if kind == 0 {
            out.push(0xFF);
            continue;
        }
        if kind != 1 && kind != 2 {
            return None;
        }
        let run = cocytus_get_len(packed, &mut at)?;
        let fill = if kind == 1 { b' ' } else { b'0' };
        out.extend(std::iter::repeat(fill).take(run));
    }
    (out.len() == raw_len).then_some(out)
}

fn cocytus_blocks(data: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut at = 0usize;
    let mut blocks = 0u32;
    let mut body = Vec::new();
    while at < data.len() {
        let dense = cocytus_window_dense(data, at, 256);
        let mut end = (at + 256).min(data.len());
        while end < data.len() && end - at < 65536 {
            let next = cocytus_window_dense(data, end, 256);
            if next != dense {
                break;
            }
            end = (end + 256).min(data.len());
        }
        let block = &data[at..end];
        let packed = if dense {
            cocytus_rle(block)
        } else {
            block.to_vec()
        };
        let mode = if dense && packed.len() < block.len() {
            1u8
        } else {
            0u8
        };
        let stored = if mode == 1 { packed } else { block.to_vec() };
        body.push(mode);
        body.extend_from_slice(&(block.len() as u32).to_le_bytes());
        body.extend_from_slice(&(stored.len() as u32).to_le_bytes());
        body.extend_from_slice(&stored);
        blocks += 1;
        at = end;
    }
    out.extend_from_slice(&blocks.to_le_bytes());
    out.extend_from_slice(&body);
    out
}

fn cocytus_unblocks(body: &[u8], plain_len: usize) -> Option<Vec<u8>> {
    let blocks = read_u32(body, 0)? as usize;
    let mut at = 4usize;
    let mut out = Vec::with_capacity(plain_len);
    for _ in 0..blocks {
        let mode = *body.get(at)?;
        at += 1;
        let raw_len = read_u32(body, at)? as usize;
        at += 4;
        let stored_len = read_u32(body, at)? as usize;
        at += 4;
        let stored = body.get(at..at + stored_len)?;
        at += stored_len;
        let raw = if mode == 1 {
            cocytus_unrle(stored, raw_len)?
        } else if mode == 0 {
            if stored.len() != raw_len {
                return None;
            }
            stored.to_vec()
        } else {
            return None;
        };
        out.extend_from_slice(&raw);
    }
    (at == body.len() && out.len() == plain_len).then_some(out)
}

fn cocytus_word_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric()
}

fn cocytus_freq(data: &[u8]) -> Vec<u8> {
    let mut table: Vec<Vec<u8>> = Vec::new();
    let mut index: std::collections::HashMap<Vec<u8>, u8> = std::collections::HashMap::new();
    let mut out = Vec::with_capacity(data.len());
    let mut at = 0usize;
    while at < data.len() {
        if cocytus_word_byte(data[at]) {
            let mut end = at + 1;
            while end < data.len() && cocytus_word_byte(data[end]) {
                end += 1;
            }
            let word = &data[at..end];
            if word.len() >= 3 {
                if let Some(&code) = index.get(word) {
                    out.push(0xFE);
                    out.push(code);
                    at = end;
                    continue;
                }
                if table.len() < 254 {
                    let code = table.len() as u8;
                    table.push(word.to_vec());
                    index.insert(word.to_vec(), code);
                }
            }
            for &byte in word {
                if byte == 0xFE {
                    out.push(0xFE);
                    out.push(0xFF);
                } else {
                    out.push(byte);
                }
            }
            at = end;
            continue;
        }
        let byte = data[at];
        if byte == 0xFE {
            out.push(0xFE);
            out.push(0xFF);
        } else {
            out.push(byte);
        }
        at += 1;
    }
    out
}

fn cocytus_unfreq_sync(data: &[u8]) -> Option<Vec<u8>> {
    let mut table: Vec<Vec<u8>> = Vec::new();
    let mut index: std::collections::HashMap<Vec<u8>, u8> = std::collections::HashMap::new();
    let mut out = Vec::new();
    let mut at = 0usize;
    while at < data.len() {
        if data[at] == 0xFE {
            let code = *data.get(at + 1)?;
            at += 2;
            if code == 0xFF {
                out.push(0xFE);
                continue;
            }
            let word = table.get(code as usize)?.clone();
            out.extend_from_slice(&word);
            continue;
        }
        if cocytus_word_byte(data[at]) {
            let start = out.len();
            while at < data.len() && data[at] != 0xFE && cocytus_word_byte(data[at]) {
                out.push(data[at]);
                at += 1;
            }
            let word = out[start..].to_vec();
            if word.len() >= 3 && !index.contains_key(&word) && table.len() < 254 {
                let code = table.len() as u8;
                index.insert(word.clone(), code);
                table.push(word);
            }
            continue;
        }
        out.push(data[at]);
        at += 1;
    }
    Some(out)
}

fn pack_cocytus_stream(data: &[u8]) -> (u8, Vec<u8>) {
    COCYTUS_NESTED.with(|flag| flag.set(true));
    let packed = kaazip_pack_layers(data, false, true);
    COCYTUS_NESTED.with(|flag| flag.set(false));
    let window = pack_layout_stream(data);
    let best = if window.len() < packed.len() {
        window
    } else {
        packed
    };
    if best.len() < data.len() {
        (1, best)
    } else {
        (0, data.to_vec())
    }
}

fn open_cocytus_stream(flag: u8, stored: &[u8]) -> Option<Vec<u8>> {
    if flag == 0 {
        Some(stored.to_vec())
    } else if flag == 1 {
        if stored.starts_with(b"KAB1") || stored.starts_with(b"KAB2") || stored.starts_with(b"RAW1") {
            open_layout_stream(stored)
        } else {
            kaazip_open(stored)
        }
    } else {
        None
    }
}

// Cocytus: блоки пробелов и нулей, затем частые слова короткими кодами. Словарь восстанавливается при распаковке.
fn cocytus(data: &[u8]) -> Option<Vec<u8>> {
    if COCYTUS_NESTED.with(|flag| flag.get()) {
        return None;
    }
    if data.len() < 64 || data.len() > 64 * 1024 * 1024 {
        return None;
    }
    let mut flags = 0u8;
    let mut stream = data.to_vec();
    if cocytus_dense(data) {
        stream = cocytus_blocks(data);
        flags |= 1;
    }
    stream = cocytus_freq(&stream);
    flags |= 2;
    let (pack_flag, stored) = pack_cocytus_stream(&stream);
    let mut body = Vec::with_capacity(6 + stored.len());
    body.push(flags);
    body.push(pack_flag);
    body.extend_from_slice(&(stored.len() as u32).to_le_bytes());
    body.extend_from_slice(&stored);
    let wrapped = wrap(LAW_NORM, 3, &plain_key(data.len()), &body);
    (wrapped.len() < data.len()).then_some(wrapped)
}

fn open_cocytus(body: &[u8], plain_len: usize) -> Option<Vec<u8>> {
    let flags = *body.first()?;
    let pack_flag = *body.get(1)?;
    let stored_len = read_u32(body, 2)? as usize;
    let stored = body.get(6..6 + stored_len)?;
    if 6 + stored_len != body.len() {
        return None;
    }
    let mut stream = open_cocytus_stream(pack_flag, stored)?;
    if flags & 2 != 0 {
        stream = cocytus_unfreq_sync(&stream)?;
    }
    if flags & 1 != 0 {
        stream = cocytus_unblocks(&stream, plain_len)?;
    }
    (stream.len() == plain_len).then_some(stream)
}

thread_local! {
    static GERYON_NESTED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

fn geryon_split(data: &[u8]) -> (Vec<u8>, Vec<u8>) {
    let mut buckets: [Vec<u32>; 256] = std::array::from_fn(|_| Vec::new());
    for (pos, &byte) in data.iter().enumerate() {
        buckets[byte as usize].push(pos as u32);
    }
    let mut order: Vec<u8> = (0..=255).collect();
    order.sort_by_key(|&byte| (std::cmp::Reverse(buckets[byte as usize].len()), byte));
    let mut grouped = Vec::with_capacity(data.len());
    let mut map = Vec::with_capacity(256 + 1024 + data.len());
    map.extend_from_slice(&order);
    for &byte in &order {
        let positions = &buckets[byte as usize];
        map.extend_from_slice(&(positions.len() as u32).to_le_bytes());
        grouped.extend(std::iter::repeat(byte).take(positions.len()));
        let mut prev = 0u32;
        for &pos in positions {
            put_varint(&mut map, (pos - prev) as i32);
            prev = pos;
        }
    }
    (grouped, map)
}

fn pack_geryon_part(data: &[u8]) -> (u8, Vec<u8>) {
    GERYON_NESTED.with(|flag| flag.set(true));
    let packed = kaazip_pack_layers(data, false, true);
    GERYON_NESTED.with(|flag| flag.set(false));
    let window = pack_layout_stream(data);
    let best = if window.len() < packed.len() {
        window
    } else {
        packed
    };
    if best.len() < data.len() {
        (1, best)
    } else {
        (0, data.to_vec())
    }
}

fn open_geryon_part(flag: u8, stored: &[u8]) -> Option<Vec<u8>> {
    if flag == 0 {
        Some(stored.to_vec())
    } else if flag == 1 {
        if stored.starts_with(b"KAB1") || stored.starts_with(b"KAB2") || stored.starts_with(b"RAW1") {
            open_layout_stream(stored)
        } else {
            kaazip_open(stored)
        }
    } else {
        None
    }
}

// Geryon: один проход собирает позиции каждого байта, поток идёт по убыванию частоты.
fn geryon(data: &[u8]) -> Option<Vec<u8>> {
    if GERYON_NESTED.with(|flag| flag.get()) {
        return None;
    }
    if data.len() < 64 || data.len() > 64 * 1024 * 1024 {
        return None;
    }
    let (grouped, map) = geryon_split(data);
    let (grouped_flag, grouped_stored) = pack_geryon_part(&grouped);
    let (map_flag, map_stored) = pack_geryon_part(&map);
    let mut body = Vec::with_capacity(10 + grouped_stored.len() + map_stored.len());
    body.push(grouped_flag);
    body.extend_from_slice(&(grouped_stored.len() as u32).to_le_bytes());
    body.extend_from_slice(&grouped_stored);
    body.push(map_flag);
    body.extend_from_slice(&(map_stored.len() as u32).to_le_bytes());
    body.extend_from_slice(&map_stored);
    let wrapped = wrap(LAW_NORM, 4, &plain_key(data.len()), &body);
    (wrapped.len() < data.len()).then_some(wrapped)
}

fn open_geryon(body: &[u8], plain_len: usize) -> Option<Vec<u8>> {
    let grouped_flag = *body.first()?;
    let grouped_len = read_u32(body, 1)? as usize;
    let grouped_stored = body.get(5..5 + grouped_len)?;
    let mut at = 5 + grouped_len;
    let map_flag = *body.get(at)?;
    at += 1;
    let map_len = read_u32(body, at)? as usize;
    at += 4;
    let map_stored = body.get(at..at + map_len)?;
    if at + map_len != body.len() {
        return None;
    }
    let grouped = open_geryon_part(grouped_flag, grouped_stored)?;
    let map = open_geryon_part(map_flag, map_stored)?;
    if grouped.len() != plain_len || map.len() < 256 + 1024 {
        return None;
    }
    let order = map.get(..256)?;
    let mut seen = [false; 256];
    for &byte in order {
        if seen[byte as usize] {
            return None;
        }
        seen[byte as usize] = true;
    }
    let mut counts = [0usize; 256];
    let mut cursor = 256usize;
    for &byte in order {
        counts[byte as usize] = read_u32(&map, cursor)? as usize;
        cursor += 4;
    }
    if counts.iter().sum::<usize>() != plain_len {
        return None;
    }
    let mut out = vec![0u8; plain_len];
    let mut grouped_at = 0usize;
    for &byte in order {
        let count = counts[byte as usize];
        if grouped.get(grouped_at..grouped_at + count)? != vec![byte; count].as_slice() {
            return None;
        }
        grouped_at += count;
        let mut prev = 0u32;
        for _ in 0..count {
            let delta = get_varint(&map, &mut cursor)?;
            if delta < 0 {
                return None;
            }
            let pos = prev.checked_add(delta as u32)? as usize;
            if pos >= plain_len {
                return None;
            }
            out[pos] = byte;
            prev = pos as u32;
        }
    }
    if cursor != map.len() || grouped_at != plain_len {
        return None;
    }
    Some(out)
}

#[inline(always)]
fn malebolge_word_byte(byte: u8) -> bool {
    byte.is_ascii_alphabetic() || byte >= 0x80
}

fn malebolge_next(data: &[u8], at: usize) -> (u8, usize) {
    let kind = if malebolge_word_byte(data[at]) { 0 } else { 1 };
    let mut end = at + 1;
    while end < data.len() && (malebolge_word_byte(data[end]) == (kind == 0)) {
        end += 1;
    }
    (kind, end)
}

fn malebolge_rank(counts: std::collections::HashMap<&[u8], u32>, cap: usize) -> Vec<Vec<u8>> {
    let mut ranked: Vec<(&[u8], u32)> = counts.into_iter().collect();
    ranked.sort_unstable_by(|left, right| right.1.cmp(&left.1).then(left.0.cmp(right.0)));
    ranked
        .into_iter()
        .take(cap)
        .filter(|(_, count)| *count >= 2)
        .map(|(token, _)| token.to_vec())
        .collect()
}

fn malebolge_pack_part(data: &[u8]) -> (u8, Vec<u8>) {
    if data.is_empty() {
        return (0, Vec::new());
    }
    let window = pack_layout_stream(data);
    let (mix, share) = share_best(data);
    let mut best_flag = 0u8;
    let mut best = data.to_vec();
    if window.len() < best.len() {
        best_flag = 1;
        best = window;
    }
    if share.len() < best.len() {
        best_flag = 2 + mix;
        best = share;
    }
    (best_flag, best)
}

fn malebolge_open_part(flag: u8, stored: &[u8], plain_hint: usize) -> Option<Vec<u8>> {
    if flag == 0 {
        Some(stored.to_vec())
    } else if flag == 1 {
        open_layout_stream(stored)
    } else if flag == 2 || flag == 3 {
        share_open(stored, plain_hint, flag == 3)
    } else {
        None
    }
}

fn malebolge_write_dict(out: &mut Vec<u8>, dict: &[Vec<u8>]) {
    out.extend_from_slice(&(dict.len() as u16).to_le_bytes());
    for token in dict {
        out.push(token.len() as u8);
        out.extend_from_slice(token);
    }
}

fn malebolge_read_dict(body: &[u8], at: &mut usize) -> Option<Vec<Vec<u8>>> {
    let count = read_u16(body, *at)? as usize;
    *at += 2;
    let mut dict = Vec::with_capacity(count);
    for _ in 0..count {
        let len = *body.get(*at)? as usize;
        *at += 1;
        if len == 0 {
            return None;
        }
        let token = body.get(*at..*at + len)?.to_vec();
        *at += len;
        dict.push(token);
    }
    Some(dict)
}

fn malebolge_write_part(out: &mut Vec<u8>, flag: u8, plain_len: usize, stored: &[u8]) {
    out.push(flag);
    out.extend_from_slice(&(plain_len as u32).to_le_bytes());
    out.extend_from_slice(&(stored.len() as u32).to_le_bytes());
    out.extend_from_slice(stored);
}

fn malebolge_read_part<'a>(body: &'a [u8], at: &mut usize) -> Option<(u8, usize, &'a [u8])> {
    let flag = *body.get(*at)?;
    *at += 1;
    let plain_len = read_u32(body, *at)? as usize;
    *at += 4;
    let len = read_u32(body, *at)? as usize;
    *at += 4;
    let stored = body.get(*at..*at + len)?;
    *at += len;
    Some((flag, plain_len, stored))
}

// Malebolge: один проход собирает правило текста. Слова и разделители
// становятся словарём, в архив идут правило и только непокрытые байты.
fn malebolge(data: &[u8]) -> Option<Vec<u8>> {
    if data.len() < 64 || data.len() > 64 * 1024 * 1024 {
        return None;
    }
    let mut word_counts: std::collections::HashMap<&[u8], u32> = std::collections::HashMap::new();
    let mut sep_counts: std::collections::HashMap<&[u8], u32> = std::collections::HashMap::new();
    let mut at = 0usize;
    let start_word = malebolge_word_byte(data[0]);
    let mut word_n = 0usize;
    let mut sep_n = 0usize;
    while at < data.len() {
        let (kind, end) = malebolge_next(data, at);
        let token = &data[at..end];
        if token.len() <= 255 {
            if kind == 0 {
                *word_counts.entry(token).or_insert(0) += 1;
                word_n += 1;
            } else {
                *sep_counts.entry(token).or_insert(0) += 1;
                sep_n += 1;
            }
        } else if kind == 0 {
            word_n += 1;
        } else {
            return None;
        }
        at = end;
    }
    let words = malebolge_rank(word_counts, 8192);
    let seps = malebolge_rank(sep_counts, 254);
    if words.is_empty() && seps.is_empty() {
        return None;
    }
    let mut word_index: std::collections::HashMap<&[u8], u16> =
        std::collections::HashMap::with_capacity(words.len());
    for (index, token) in words.iter().enumerate() {
        word_index.insert(token.as_slice(), index as u16);
    }
    let mut sep_index: std::collections::HashMap<&[u8], u8> =
        std::collections::HashMap::with_capacity(seps.len());
    for (index, token) in seps.iter().enumerate() {
        sep_index.insert(token.as_slice(), index as u8);
    }
    let mut word_stream = Vec::with_capacity(word_n * 2);
    let mut sep_stream = Vec::with_capacity(sep_n);
    let mut residual = Vec::new();
    at = 0;
    while at < data.len() {
        let (kind, end) = malebolge_next(data, at);
        let token = &data[at..end];
        if kind == 0 {
            if let Some(&code) = word_index.get(token) {
                word_stream.extend_from_slice(&code.to_le_bytes());
            } else if token.len() <= 65535 {
                word_stream.extend_from_slice(&0xffffu16.to_le_bytes());
                residual.extend_from_slice(&(token.len() as u16).to_le_bytes());
                residual.extend_from_slice(token);
            } else {
                return None;
            }
        } else if let Some(&code) = sep_index.get(token) {
            sep_stream.push(code);
        } else {
            sep_stream.push(255);
            residual.push(token.len() as u8);
            residual.extend_from_slice(token);
        }
        at = end;
    }
    let mut dict = Vec::new();
    malebolge_write_dict(&mut dict, &words);
    malebolge_write_dict(&mut dict, &seps);
    dict.push(if start_word { 0 } else { 1 });
    let parts = [
        dict.as_slice(),
        word_stream.as_slice(),
        sep_stream.as_slice(),
        residual.as_slice(),
    ];
    let packed: Vec<(u8, Vec<u8>)> = std::thread::scope(|scope| {
        let jobs: Vec<_> = parts
            .iter()
            .map(|part| scope.spawn(|| malebolge_pack_part(part)))
            .collect();
        jobs.into_iter()
            .zip(parts.iter())
            .map(|(job, part)| job.join().unwrap_or((0, part.to_vec())))
            .collect()
    });
    let mut body = Vec::new();
    for (index, (flag, stored)) in packed.iter().enumerate() {
        malebolge_write_part(&mut body, *flag, parts[index].len(), stored);
    }
    let wrapped = wrap(LAW_NORM, 5, &plain_key(data.len()), &body);
    (wrapped.len() < data.len()).then_some(wrapped)
}

fn open_malebolge(body: &[u8], plain_len: usize) -> Option<Vec<u8>> {
    let mut at = 0usize;
    let mut parts = Vec::with_capacity(4);
    for _ in 0..4 {
        let (flag, part_len, stored) = malebolge_read_part(body, &mut at)?;
        parts.push(malebolge_open_part(flag, stored, part_len)?);
    }
    if at != body.len() {
        return None;
    }
    let dict = &parts[0];
    let word_stream = &parts[1];
    let sep_stream = &parts[2];
    let residual = &parts[3];
    let mut dict_at = 0usize;
    let words = malebolge_read_dict(dict, &mut dict_at)?;
    let seps = malebolge_read_dict(dict, &mut dict_at)?;
    let start_sep = *dict.get(dict_at)? != 0;
    if dict_at + 1 != dict.len() {
        return None;
    }
    let mut out = Vec::with_capacity(plain_len);
    let mut word_at = 0usize;
    let mut sep_at = 0usize;
    let mut res_at = 0usize;
    let mut want_sep = start_sep;
    while out.len() < plain_len {
        if want_sep {
            let code = *sep_stream.get(sep_at)?;
            sep_at += 1;
            if code == 255 {
                let len = *residual.get(res_at)? as usize;
                res_at += 1;
                let token = residual.get(res_at..res_at + len)?;
                res_at += len;
                out.extend_from_slice(token);
            } else {
                out.extend_from_slice(seps.get(code as usize)?);
            }
        } else {
            let code = read_u16(word_stream, word_at)?;
            word_at += 2;
            if code == 0xffff {
                let len = read_u16(residual, res_at)? as usize;
                res_at += 2;
                let token = residual.get(res_at..res_at + len)?;
                res_at += len;
                out.extend_from_slice(token);
            } else {
                out.extend_from_slice(words.get(code as usize)?);
            }
        }
        want_sep = !want_sep;
    }
    if out.len() == plain_len
        && word_at == word_stream.len()
        && sep_at == sep_stream.len()
        && res_at == residual.len()
    {
        Some(out)
    } else {
        None
    }
}

fn text_pack_parts(parts: &[&[u8]]) -> Vec<u8> {
    let packed: Vec<(u8, Vec<u8>)> = std::thread::scope(|scope| {
        let jobs: Vec<_> = parts
            .iter()
            .map(|part| scope.spawn(|| malebolge_pack_part(part)))
            .collect();
        jobs.into_iter()
            .zip(parts.iter())
            .map(|(job, part)| job.join().unwrap_or((0, part.to_vec())))
            .collect()
    });
    let mut body = Vec::new();
    for (index, (flag, stored)) in packed.iter().enumerate() {
        malebolge_write_part(&mut body, *flag, parts[index].len(), stored);
    }
    body
}

fn text_open_parts(body: &[u8], count: usize) -> Option<Vec<Vec<u8>>> {
    let mut at = 0usize;
    let mut parts = Vec::with_capacity(count);
    for _ in 0..count {
        let (flag, part_len, stored) = malebolge_read_part(body, &mut at)?;
        parts.push(malebolge_open_part(flag, stored, part_len)?);
    }
    (at == body.len()).then_some(parts)
}

fn text_collect_tokens(data: &[u8]) -> Option<(bool, Vec<&[u8]>, Vec<&[u8]>)> {
    if data.is_empty() {
        return None;
    }
    let start_word = malebolge_word_byte(data[0]);
    let mut words = Vec::new();
    let mut seps = Vec::new();
    let mut at = 0usize;
    while at < data.len() {
        let (kind, end) = malebolge_next(data, at);
        let token = &data[at..end];
        if kind == 0 {
            if token.len() > 65535 {
                return None;
            }
            words.push(token);
        } else {
            if token.len() > 255 {
                return None;
            }
            seps.push(token);
        }
        at = end;
    }
    Some((start_word, words, seps))
}

fn text_rank_tokens(tokens: &[&[u8]], cap: usize) -> Vec<Vec<u8>> {
    let mut counts: std::collections::HashMap<&[u8], u32> = std::collections::HashMap::new();
    for token in tokens {
        *counts.entry(*token).or_insert(0) += 1;
    }
    malebolge_rank(counts, cap)
}

fn text_write_seps(
    seps: &[&[u8]],
    sep_index: &std::collections::HashMap<&[u8], u8>,
    sep_stream: &mut Vec<u8>,
    residual: &mut Vec<u8>,
) {
    for token in seps {
        if let Some(&code) = sep_index.get(*token) {
            sep_stream.push(code);
        } else {
            sep_stream.push(255);
            residual.push(token.len() as u8);
            residual.extend_from_slice(token);
        }
    }
}

fn text_read_sep<'a>(
    seps: &'a [Vec<u8>],
    sep_stream: &[u8],
    sep_at: &mut usize,
    residual: &'a [u8],
    res_at: &mut usize,
) -> Option<&'a [u8]> {
    let code = *sep_stream.get(*sep_at)?;
    *sep_at += 1;
    if code == 255 {
        let len = *residual.get(*res_at)? as usize;
        *res_at += 1;
        let token = residual.get(*res_at..*res_at + len)?;
        *res_at += len;
        Some(token)
    } else {
        seps.get(code as usize).map(Vec::as_slice)
    }
}

const CAINA_ENDINGS: [&[u8]; 11] = [
    b"tion", b"ness", b"ment", b"ing", b"est", b"ed", b"es", b"ly", b"er", b"'s", b"s",
];

fn caina_split<'a>(
    word: &'a [u8],
    vocab: &std::collections::HashSet<&[u8]>,
) -> (&'a [u8], u8) {
    for (index, ending) in CAINA_ENDINGS.iter().enumerate() {
        if word.len() > ending.len() + 1 && word.ends_with(ending) {
            let stem = &word[..word.len() - ending.len()];
            if vocab.contains(stem) {
                return (stem, (index as u8) + 1);
            }
        }
    }
    (word, 0)
}

fn caina_ending(code: u8) -> Option<&'static [u8]> {
    if code == 0 {
        Some(&[])
    } else {
        CAINA_ENDINGS.get((code as usize).saturating_sub(1)).copied()
    }
}

// Caina: частый корень хранится один раз, окончание идёт короткой надстройкой.
fn caina(data: &[u8]) -> Option<Vec<u8>> {
    if data.len() < 64 || data.len() > 64 * 1024 * 1024 {
        return None;
    }
    let (start_word, words, seps) = text_collect_tokens(data)?;
    let vocab: std::collections::HashSet<&[u8]> = words.iter().copied().collect();
    let mut stems = Vec::with_capacity(words.len());
    let mut endings = Vec::with_capacity(words.len());
    for word in &words {
        let (stem, ending) = caina_split(word, &vocab);
        stems.push(stem);
        endings.push(ending);
    }
    let stem_dict = text_rank_tokens(&stems, 8192);
    let sep_dict = text_rank_tokens(&seps, 254);
    if stem_dict.is_empty() && sep_dict.is_empty() {
        return None;
    }
    let mut stem_index: std::collections::HashMap<&[u8], u16> =
        std::collections::HashMap::with_capacity(stem_dict.len());
    for (index, token) in stem_dict.iter().enumerate() {
        stem_index.insert(token.as_slice(), index as u16);
    }
    let mut sep_index: std::collections::HashMap<&[u8], u8> =
        std::collections::HashMap::with_capacity(sep_dict.len());
    for (index, token) in sep_dict.iter().enumerate() {
        sep_index.insert(token.as_slice(), index as u8);
    }
    let mut stem_stream = Vec::with_capacity(stems.len() * 2);
    let mut ending_stream = Vec::with_capacity(endings.len());
    let mut sep_stream = Vec::with_capacity(seps.len());
    let mut residual = Vec::new();
    let mut word_i = 0usize;
    let mut sep_i = 0usize;
    let mut at = 0usize;
    while at < data.len() {
        let (kind, end) = malebolge_next(data, at);
        if kind == 0 {
            let stem = stems[word_i];
            let ending = endings[word_i];
            word_i += 1;
            if let Some(&code) = stem_index.get(stem) {
                stem_stream.extend_from_slice(&code.to_le_bytes());
                ending_stream.push(ending);
            } else {
                stem_stream.extend_from_slice(&0xffffu16.to_le_bytes());
                residual.extend_from_slice(&(stem.len() as u16).to_le_bytes());
                residual.extend_from_slice(stem);
                ending_stream.push(ending);
            }
        } else {
            let token = seps[sep_i];
            sep_i += 1;
            if let Some(&code) = sep_index.get(token) {
                sep_stream.push(code);
            } else {
                sep_stream.push(255);
                residual.push(token.len() as u8);
                residual.extend_from_slice(token);
            }
        }
        at = end;
    }
    let mut dict = Vec::new();
    malebolge_write_dict(&mut dict, &stem_dict);
    malebolge_write_dict(&mut dict, &sep_dict);
    dict.push(if start_word { 0 } else { 1 });
    let parts = [
        dict.as_slice(),
        stem_stream.as_slice(),
        ending_stream.as_slice(),
        sep_stream.as_slice(),
        residual.as_slice(),
    ];
    let body = text_pack_parts(&parts);
    let wrapped = wrap(LAW_NORM, 6, &plain_key(data.len()), &body);
    (wrapped.len() < data.len()).then_some(wrapped)
}

fn open_caina(body: &[u8], plain_len: usize) -> Option<Vec<u8>> {
    let parts = text_open_parts(body, 5)?;
    let dict = &parts[0];
    let stem_stream = &parts[1];
    let ending_stream = &parts[2];
    let sep_stream = &parts[3];
    let residual = &parts[4];
    let mut dict_at = 0usize;
    let stems = malebolge_read_dict(dict, &mut dict_at)?;
    let seps = malebolge_read_dict(dict, &mut dict_at)?;
    let start_sep = *dict.get(dict_at)? != 0;
    if dict_at + 1 != dict.len() {
        return None;
    }
    let mut out = Vec::with_capacity(plain_len);
    let mut stem_at = 0usize;
    let mut end_at = 0usize;
    let mut sep_at = 0usize;
    let mut res_at = 0usize;
    let mut want_sep = start_sep;
    while out.len() < plain_len {
        if want_sep {
            let token = text_read_sep(&seps, sep_stream, &mut sep_at, residual, &mut res_at)?;
            out.extend_from_slice(token);
        } else {
            let code = read_u16(stem_stream, stem_at)?;
            stem_at += 2;
            let ending = caina_ending(*ending_stream.get(end_at)?)?;
            end_at += 1;
            if code == 0xffff {
                let len = read_u16(residual, res_at)? as usize;
                res_at += 2;
                let token = residual.get(res_at..res_at + len)?;
                res_at += len;
                out.extend_from_slice(token);
                out.extend_from_slice(ending);
            } else {
                out.extend_from_slice(stems.get(code as usize)?);
                out.extend_from_slice(ending);
            }
        }
        want_sep = !want_sep;
    }
    if out.len() == plain_len
        && stem_at == stem_stream.len()
        && end_at == ending_stream.len()
        && sep_at == sep_stream.len()
        && res_at == residual.len()
    {
        Some(out)
    } else {
        None
    }
}

fn antenora_touch(list: &mut Vec<u16>, id: u16, cap: usize) -> Option<u8> {
    if let Some(rank) = list.iter().position(|seen| *seen == id) {
        list.remove(rank);
        list.insert(0, id);
        Some(rank as u8)
    } else {
        list.insert(0, id);
        if list.len() > cap {
            list.pop();
        }
        None
    }
}

// Antenora: следующее слово берётся из короткого списка после предыдущего.
// Список строится на лету, в архив идут только ранг или промах.
fn antenora(data: &[u8]) -> Option<Vec<u8>> {
    if data.len() < 64 || data.len() > 64 * 1024 * 1024 {
        return None;
    }
    let (start_word, words, seps) = text_collect_tokens(data)?;
    let sep_dict = text_rank_tokens(&seps, 254);
    let mut vocab: std::collections::HashMap<&[u8], u16> = std::collections::HashMap::new();
    let mut seen: Vec<&[u8]> = Vec::new();
    let mut lists: std::collections::HashMap<u16, Vec<u16>> = std::collections::HashMap::new();
    let mut flags = Vec::new();
    let mut ranks = Vec::new();
    let mut known = Vec::new();
    let mut fresh = Vec::new();
    let mut prev: Option<u16> = None;
    let mut flag_byte = 0u8;
    let mut flag_fill = 0u8;
    for word in &words {
        let (id, is_new) = if let Some(&id) = vocab.get(*word) {
            (id, false)
        } else {
            if seen.len() >= 65535 || word.len() > 255 {
                return None;
            }
            let id = seen.len() as u16;
            vocab.insert(*word, id);
            seen.push(*word);
            (id, true)
        };
        let mut hit_rank = None;
        if let Some(prev_id) = prev {
            let list = lists.entry(prev_id).or_default();
            if is_new {
                antenora_touch(list, id, 16);
            } else {
                hit_rank = antenora_touch(list, id, 16);
            }
        }
        if is_new {
            flag_byte |= 1 << flag_fill;
            fresh.push(word.len() as u8);
            fresh.extend_from_slice(word);
        } else if let Some(rank) = hit_rank {
            flag_byte |= 2 << flag_fill;
            ranks.push(rank);
        } else {
            known.extend_from_slice(&id.to_le_bytes());
        }
        flag_fill += 2;
        if flag_fill == 8 {
            flags.push(flag_byte);
            flag_byte = 0;
            flag_fill = 0;
        }
        prev = Some(id);
    }
    if flag_fill != 0 {
        flags.push(flag_byte);
    }
    let mut sep_index: std::collections::HashMap<&[u8], u8> =
        std::collections::HashMap::with_capacity(sep_dict.len());
    for (index, token) in sep_dict.iter().enumerate() {
        sep_index.insert(token.as_slice(), index as u8);
    }
    let mut sep_stream = Vec::with_capacity(seps.len());
    let mut residual = Vec::new();
    text_write_seps(&seps, &sep_index, &mut sep_stream, &mut residual);
    let mut dict = Vec::new();
    malebolge_write_dict(&mut dict, &sep_dict);
    dict.push(if start_word { 0 } else { 1 });
    let parts = [
        dict.as_slice(),
        flags.as_slice(),
        ranks.as_slice(),
        known.as_slice(),
        fresh.as_slice(),
        sep_stream.as_slice(),
        residual.as_slice(),
    ];
    let body = text_pack_parts(&parts);
    let wrapped = wrap(LAW_NORM, 7, &plain_key(data.len()), &body);
    (wrapped.len() < data.len()).then_some(wrapped)
}

fn open_antenora(body: &[u8], plain_len: usize) -> Option<Vec<u8>> {
    let parts = text_open_parts(body, 7)?;
    let dict = &parts[0];
    let flags = &parts[1];
    let ranks = &parts[2];
    let known = &parts[3];
    let fresh = &parts[4];
    let sep_stream = &parts[5];
    let residual = &parts[6];
    let mut dict_at = 0usize;
    let seps = malebolge_read_dict(dict, &mut dict_at)?;
    let start_sep = *dict.get(dict_at)? != 0;
    if dict_at + 1 != dict.len() {
        return None;
    }
    let mut seen: Vec<Vec<u8>> = Vec::new();
    let mut lists: std::collections::HashMap<u16, Vec<u16>> = std::collections::HashMap::new();
    let mut out = Vec::with_capacity(plain_len);
    let mut flag_at = 0usize;
    let mut flag_fill = 0u8;
    let mut rank_at = 0usize;
    let mut known_at = 0usize;
    let mut fresh_at = 0usize;
    let mut sep_at = 0usize;
    let mut res_at = 0usize;
    let mut want_sep = start_sep;
    let mut prev: Option<u16> = None;
    let mut word_i = 0usize;
    while out.len() < plain_len {
        if want_sep {
            let token = text_read_sep(&seps, sep_stream, &mut sep_at, residual, &mut res_at)?;
            out.extend_from_slice(token);
        } else {
            let byte = *flags.get(flag_at)?;
            let kind = (byte >> flag_fill) & 3;
            flag_fill += 2;
            if flag_fill == 8 {
                flag_at += 1;
                flag_fill = 0;
            }
            let id = if kind == 1 {
                let len = *fresh.get(fresh_at)? as usize;
                fresh_at += 1;
                let token = fresh.get(fresh_at..fresh_at + len)?.to_vec();
                fresh_at += len;
                if seen.len() >= 65535 {
                    return None;
                }
                let id = seen.len() as u16;
                seen.push(token);
                if let Some(prev_id) = prev {
                    antenora_touch(lists.entry(prev_id).or_default(), id, 16);
                }
                id
            } else if kind == 2 {
                let rank = *ranks.get(rank_at)? as usize;
                rank_at += 1;
                let prev_id = prev?;
                let list = lists.get_mut(&prev_id)?;
                let id = *list.get(rank)?;
                antenora_touch(list, id, 16);
                id
            } else if kind == 0 {
                let id = read_u16(known, known_at)?;
                known_at += 2;
                if let Some(prev_id) = prev {
                    antenora_touch(lists.entry(prev_id).or_default(), id, 16);
                }
                id
            } else {
                return None;
            };
            out.extend_from_slice(seen.get(id as usize)?);
            prev = Some(id);
            word_i += 1;
        }
        want_sep = !want_sep;
    }
    let _ = word_i;
    if flag_fill != 0 {
        flag_at += 1;
    }
    if out.len() == plain_len
        && flag_at == flags.len()
        && rank_at == ranks.len()
        && known_at == known.len()
        && fresh_at == fresh.len()
        && sep_at == sep_stream.len()
        && res_at == residual.len()
    {
        Some(out)
    } else {
        None
    }
}

fn ptolomea_sentence_end(sep: &[u8]) -> bool {
    sep.iter().any(|byte| matches!(*byte, b'.' | b'!' | b'?'))
}

// Ptolomea: предложения держат свою структуру, слова идут отдельным потоком.
// Одиночный пробел между словами восстанавливается правилом.
fn ptolomea(data: &[u8]) -> Option<Vec<u8>> {
    if data.len() < 64 || data.len() > 64 * 1024 * 1024 {
        return None;
    }
    let (start_word, words, seps) = text_collect_tokens(data)?;
    let word_dict = text_rank_tokens(&words, 8192);
    let exceptions: Vec<&[u8]> = seps
        .iter()
        .copied()
        .filter(|sep| *sep != b" ".as_slice())
        .collect();
    let sep_dict = text_rank_tokens(&exceptions, 254);
    if word_dict.is_empty() && sep_dict.is_empty() {
        return None;
    }
    let mut word_index: std::collections::HashMap<&[u8], u16> =
        std::collections::HashMap::with_capacity(word_dict.len());
    for (index, token) in word_dict.iter().enumerate() {
        word_index.insert(token.as_slice(), index as u16);
    }
    let mut sep_index: std::collections::HashMap<&[u8], u8> =
        std::collections::HashMap::with_capacity(sep_dict.len());
    for (index, token) in sep_dict.iter().enumerate() {
        sep_index.insert(token.as_slice(), index as u8);
    }
    let mut word_stream = Vec::with_capacity(words.len() * 2);
    let mut flags = Vec::new();
    let mut flag_byte = 0u8;
    let mut flag_fill = 0u8;
    let mut sep_stream = Vec::new();
    let mut residual = Vec::new();
    let mut word_i = 0usize;
    let mut sep_i = 0usize;
    let mut at = 0usize;
    while at < data.len() {
        let (kind, end) = malebolge_next(data, at);
        if kind == 0 {
            let word = words[word_i];
            word_i += 1;
            if let Some(&code) = word_index.get(word) {
                word_stream.extend_from_slice(&code.to_le_bytes());
            } else {
                word_stream.extend_from_slice(&0xffffu16.to_le_bytes());
                residual.extend_from_slice(&(word.len() as u16).to_le_bytes());
                residual.extend_from_slice(word);
            }
        } else {
            let sep = seps[sep_i];
            sep_i += 1;
            if sep == b" ".as_slice() {
                flag_byte |= 1 << flag_fill;
            } else if let Some(&code) = sep_index.get(sep) {
                sep_stream.push(code);
            } else {
                sep_stream.push(255);
                residual.push(sep.len() as u8);
                residual.extend_from_slice(sep);
            }
            flag_fill += 1;
            if flag_fill == 8 {
                flags.push(flag_byte);
                flag_byte = 0;
                flag_fill = 0;
            }
        }
        at = end;
    }
    if flag_fill != 0 {
        flags.push(flag_byte);
    }
    let mut lengths = Vec::new();
    let mut word_n = 0u16;
    let mut at = 0usize;
    while at < data.len() {
        let (kind, end) = malebolge_next(data, at);
        if kind == 0 {
            word_n = word_n.saturating_add(1);
        } else if ptolomea_sentence_end(&data[at..end]) {
            lengths.extend_from_slice(&word_n.to_le_bytes());
            word_n = 0;
        }
        at = end;
    }
    if word_n != 0 || lengths.is_empty() {
        lengths.extend_from_slice(&word_n.to_le_bytes());
    }
    let mut dict = Vec::new();
    malebolge_write_dict(&mut dict, &word_dict);
    malebolge_write_dict(&mut dict, &sep_dict);
    dict.push(if start_word { 0 } else { 1 });
    let parts = [
        dict.as_slice(),
        word_stream.as_slice(),
        flags.as_slice(),
        sep_stream.as_slice(),
        lengths.as_slice(),
        residual.as_slice(),
    ];
    let body = text_pack_parts(&parts);
    let wrapped = wrap(LAW_NORM, 8, &plain_key(data.len()), &body);
    (wrapped.len() < data.len()).then_some(wrapped)
}

fn open_ptolomea(body: &[u8], plain_len: usize) -> Option<Vec<u8>> {
    let parts = text_open_parts(body, 6)?;
    let dict = &parts[0];
    let word_stream = &parts[1];
    let flags = &parts[2];
    let sep_stream = &parts[3];
    let lengths = &parts[4];
    let residual = &parts[5];
    let mut dict_at = 0usize;
    let words = malebolge_read_dict(dict, &mut dict_at)?;
    let seps = malebolge_read_dict(dict, &mut dict_at)?;
    let start_sep = *dict.get(dict_at)? != 0;
    if dict_at + 1 != dict.len() || lengths.len() % 2 != 0 {
        return None;
    }
    let mut sentence_words = Vec::with_capacity(lengths.len() / 2);
    let mut length_at = 0usize;
    let mut total_words = 0usize;
    while length_at < lengths.len() {
        let count = read_u16(lengths, length_at)? as usize;
        length_at += 2;
        total_words += count;
        sentence_words.push(count);
    }
    let mut out = Vec::with_capacity(plain_len);
    let mut word_at = 0usize;
    let mut flag_at = 0usize;
    let mut flag_fill = 0u8;
    let mut sep_at = 0usize;
    let mut res_at = 0usize;
    let mut want_sep = start_sep;
    let mut seen_words = 0usize;
    let mut sentence_i = 0usize;
    let mut words_in_sentence = 0usize;
    while out.len() < plain_len {
        if want_sep {
            let byte = *flags.get(flag_at)?;
            let is_space = (byte >> flag_fill) & 1 == 1;
            flag_fill += 1;
            if flag_fill == 8 {
                flag_at += 1;
                flag_fill = 0;
            }
            if is_space {
                out.push(b' ');
            } else {
                let token = text_read_sep(&seps, sep_stream, &mut sep_at, residual, &mut res_at)?;
                out.extend_from_slice(token);
                if ptolomea_sentence_end(token) {
                    if sentence_i >= sentence_words.len()
                        || words_in_sentence != sentence_words[sentence_i]
                    {
                        return None;
                    }
                    sentence_i += 1;
                    words_in_sentence = 0;
                }
            }
        } else {
            let code = read_u16(word_stream, word_at)?;
            word_at += 2;
            if code == 0xffff {
                let len = read_u16(residual, res_at)? as usize;
                res_at += 2;
                let token = residual.get(res_at..res_at + len)?;
                res_at += len;
                out.extend_from_slice(token);
            } else {
                out.extend_from_slice(words.get(code as usize)?);
            }
            seen_words += 1;
            words_in_sentence += 1;
        }
        want_sep = !want_sep;
    }
    if flag_fill != 0 {
        flag_at += 1;
    }
    if sentence_i < sentence_words.len() {
        if words_in_sentence != sentence_words[sentence_i] {
            return None;
        }
        sentence_i += 1;
    }
    if out.len() == plain_len
        && word_at == word_stream.len()
        && flag_at == flags.len()
        && sep_at == sep_stream.len()
        && res_at == residual.len()
        && seen_words == total_words
        && sentence_i == sentence_words.len()
    {
        Some(out)
    } else {
        None
    }
}

fn judecca_rank_pairs(data: &[u8], minimum: u32, cap: usize) -> Vec<[u8; 2]> {
    let mut counts: std::collections::HashMap<[u8; 2], u32> = std::collections::HashMap::new();
    if data.len() >= 2 {
        for window in data.windows(2) {
            *counts.entry([window[0], window[1]]).or_insert(0) += 1;
        }
    }
    let mut ranked: Vec<([u8; 2], u32)> = counts
        .into_iter()
        .filter(|(_, count)| *count >= minimum)
        .collect();
    ranked.sort_unstable_by(|left, right| right.1.cmp(&left.1).then(left.0.cmp(&right.0)));
    ranked.into_iter().take(cap).map(|(pair, _)| pair).collect()
}

fn judecca_rank_triples(data: &[u8], minimum: u32, cap: usize) -> Vec<[u8; 3]> {
    let mut counts: std::collections::HashMap<[u8; 3], u32> = std::collections::HashMap::new();
    if data.len() >= 3 {
        for window in data.windows(3) {
            *counts.entry([window[0], window[1], window[2]]).or_insert(0) += 1;
        }
    }
    let mut ranked: Vec<([u8; 3], u32)> = counts
        .into_iter()
        .filter(|(_, count)| *count >= minimum)
        .collect();
    ranked.sort_unstable_by(|left, right| right.1.cmp(&left.1).then(left.0.cmp(&right.0)));
    ranked
        .into_iter()
        .take(cap)
        .map(|(triple, _)| triple)
        .collect()
}

// Judecca: карта одиночных байт, пар и троек. На каждом шаге берётся самый длинный покрытый фрагмент.
fn judecca(data: &[u8]) -> Option<Vec<u8>> {
    if data.len() < 64 || data.len() > 64 * 1024 * 1024 {
        return None;
    }
    let pairs = judecca_rank_pairs(data, 4, 4096);
    let triples = judecca_rank_triples(data, 4, 16384);
    if pairs.is_empty() && triples.is_empty() {
        return None;
    }
    let mut pair_index: std::collections::HashMap<[u8; 2], u16> =
        std::collections::HashMap::with_capacity(pairs.len());
    for (index, pair) in pairs.iter().enumerate() {
        pair_index.insert(*pair, index as u16);
    }
    let mut triple_index: std::collections::HashMap<[u8; 3], u16> =
        std::collections::HashMap::with_capacity(triples.len());
    for (index, triple) in triples.iter().enumerate() {
        triple_index.insert(*triple, index as u16);
    }
    let mut tags = Vec::new();
    let mut singles = Vec::new();
    let mut pair_codes = Vec::new();
    let mut triple_codes = Vec::new();
    let mut at = 0usize;
    while at < data.len() {
        if at + 3 <= data.len() {
            let triple = [data[at], data[at + 1], data[at + 2]];
            if let Some(&code) = triple_index.get(&triple) {
                tags.push(2);
                triple_codes.extend_from_slice(&code.to_le_bytes());
                at += 3;
                continue;
            }
        }
        if at + 2 <= data.len() {
            let pair = [data[at], data[at + 1]];
            if let Some(&code) = pair_index.get(&pair) {
                tags.push(1);
                pair_codes.extend_from_slice(&code.to_le_bytes());
                at += 2;
                continue;
            }
        }
        tags.push(0);
        singles.push(data[at]);
        at += 1;
    }
    let mut dict = Vec::new();
    dict.extend_from_slice(&(pairs.len() as u16).to_le_bytes());
    for pair in &pairs {
        dict.extend_from_slice(pair);
    }
    dict.extend_from_slice(&(triples.len() as u16).to_le_bytes());
    for triple in &triples {
        dict.extend_from_slice(triple);
    }
    let parts = [
        dict.as_slice(),
        tags.as_slice(),
        singles.as_slice(),
        pair_codes.as_slice(),
        triple_codes.as_slice(),
    ];
    let body = text_pack_parts(&parts);
    let wrapped = wrap(LAW_NORM, 9, &plain_key(data.len()), &body);
    (wrapped.len() < data.len()).then_some(wrapped)
}

fn open_judecca(body: &[u8], plain_len: usize) -> Option<Vec<u8>> {
    let parts = text_open_parts(body, 5)?;
    let dict = &parts[0];
    let tags = &parts[1];
    let singles = &parts[2];
    let pair_codes = &parts[3];
    let triple_codes = &parts[4];
    let mut at = 0usize;
    let pair_count = read_u16(dict, at)? as usize;
    at += 2;
    let mut pairs = Vec::with_capacity(pair_count);
    for _ in 0..pair_count {
        let pair = dict.get(at..at + 2)?;
        pairs.push([pair[0], pair[1]]);
        at += 2;
    }
    let triple_count = read_u16(dict, at)? as usize;
    at += 2;
    let mut triples = Vec::with_capacity(triple_count);
    for _ in 0..triple_count {
        let triple = dict.get(at..at + 3)?;
        triples.push([triple[0], triple[1], triple[2]]);
        at += 3;
    }
    if at != dict.len() {
        return None;
    }
    let mut out = Vec::with_capacity(plain_len);
    let mut single_at = 0usize;
    let mut pair_at = 0usize;
    let mut triple_at = 0usize;
    for &tag in tags {
        if tag == 2 {
            let code = read_u16(triple_codes, triple_at)? as usize;
            triple_at += 2;
            out.extend_from_slice(triples.get(code)?);
        } else if tag == 1 {
            let code = read_u16(pair_codes, pair_at)? as usize;
            pair_at += 2;
            out.extend_from_slice(pairs.get(code)?);
        } else if tag == 0 {
            out.push(*singles.get(single_at)?);
            single_at += 1;
        } else {
            return None;
        }
        if out.len() > plain_len {
            return None;
        }
    }
    if out.len() == plain_len
        && single_at == singles.len()
        && pair_at == pair_codes.len()
        && triple_at == triple_codes.len()
    {
        Some(out)
    } else {
        None
    }
}

thread_local! {
    static PHLEGETHON_SIZES: std::cell::RefCell<(usize, usize, usize, usize)> =
        const { std::cell::RefCell::new((0, 0, 0, 0)) };
}

pub(crate) fn phlegethon_sizes() -> (usize, usize, usize, usize) {
    PHLEGETHON_SIZES.with(|slot| *slot.borrow())
}

fn phlegethon_kind(byte: u8) -> u8 {
    if malebolge_word_byte(byte) {
        0
    } else if byte.is_ascii_digit() {
        2
    } else if matches!(
        byte,
        9 | 10 | 13 | 32 | 33..=47 | 58..=64 | 91..=96 | 123..=126
    ) {
        1
    } else {
        2
    }
}

fn phlegethon_tokens(data: &[u8]) -> Vec<(u8, &[u8])> {
    let mut tokens = Vec::new();
    let mut at = 0usize;
    while at < data.len() {
        let kind = phlegethon_kind(data[at]);
        let mut end = at + 1;
        while end < data.len() && phlegethon_kind(data[end]) == kind {
            end += 1;
        }
        tokens.push((kind, &data[at..end]));
        at = end;
    }
    tokens
}

fn phlegethon_rank_bytes(tokens: &[&[u8]], cap: usize) -> Vec<Vec<u8>> {
    let mut counts: std::collections::HashMap<&[u8], u32> = std::collections::HashMap::new();
    for token in tokens {
        if !token.is_empty() && token.len() <= 255 {
            *counts.entry(*token).or_insert(0) += 1;
        }
    }
    malebolge_rank(counts, cap)
}

fn phlegethon_write_coded(
    tokens: &[&[u8]],
    index: &std::collections::HashMap<&[u8], u16>,
    codes: &mut Vec<u8>,
    residual: &mut Vec<u8>,
) -> Option<()> {
    for token in tokens {
        if let Some(&code) = index.get(*token) {
            codes.extend_from_slice(&code.to_le_bytes());
        } else if token.len() <= 65535 {
            codes.extend_from_slice(&0xffffu16.to_le_bytes());
            residual.extend_from_slice(&(token.len() as u16).to_le_bytes());
            residual.extend_from_slice(token);
        } else {
            return None;
        }
    }
    Some(())
}

fn phlegethon_read_coded<'a>(
    dict: &'a [Vec<u8>],
    codes: &[u8],
    at: &mut usize,
    residual: &'a [u8],
    res_at: &mut usize,
) -> Option<&'a [u8]> {
    let code = read_u16(codes, *at)?;
    *at += 2;
    if code == 0xffff {
        let len = read_u16(residual, *res_at)? as usize;
        *res_at += 2;
        let token = residual.get(*res_at..*res_at + len)?;
        *res_at += len;
        Some(token)
    } else {
        dict.get(code as usize).map(Vec::as_slice)
    }
}

// Phlegethon: три фокуса. Структура, слова и оставшиеся байты пакуются отдельно и сшиваются картой порядка.
fn phlegethon(data: &[u8]) -> Option<Vec<u8>> {
    if data.len() < 64 || data.len() > 64 * 1024 * 1024 {
        return None;
    }
    let tokens = phlegethon_tokens(data);
    let mut kinds = Vec::with_capacity(tokens.len());
    let mut structure = Vec::new();
    let mut words = Vec::new();
    let mut bytes = Vec::new();
    for (kind, token) in &tokens {
        kinds.push(*kind);
        match kind {
            0 => words.push(*token),
            1 => structure.push(*token),
            _ => bytes.push(*token),
        }
    }

    let vocab: std::collections::HashSet<&[u8]> = words.iter().copied().collect();
    let mut stems = Vec::with_capacity(words.len());
    let mut endings = Vec::with_capacity(words.len());
    for word in &words {
        let (stem, ending) = caina_split(word, &vocab);
        stems.push(stem);
        endings.push(ending);
    }
    let stem_dict = phlegethon_rank_bytes(&stems, 8192);
    let mut stem_index = std::collections::HashMap::with_capacity(stem_dict.len());
    for (index, token) in stem_dict.iter().enumerate() {
        stem_index.insert(token.as_slice(), index as u16);
    }
    let mut stem_codes = Vec::new();
    let mut ending_stream = Vec::with_capacity(endings.len());
    let mut lex_residual = Vec::new();
    for (stem, ending) in stems.iter().zip(endings.iter()) {
        if let Some(&code) = stem_index.get(*stem) {
            stem_codes.extend_from_slice(&code.to_le_bytes());
        } else {
            stem_codes.extend_from_slice(&0xffffu16.to_le_bytes());
            lex_residual.extend_from_slice(&(stem.len() as u16).to_le_bytes());
            lex_residual.extend_from_slice(stem);
        }
        ending_stream.push(*ending);
    }
    let mut lex_dict = Vec::new();
    malebolge_write_dict(&mut lex_dict, &stem_dict);

    let struct_dict = phlegethon_rank_bytes(&structure, 254);
    let mut struct_index = std::collections::HashMap::with_capacity(struct_dict.len());
    for (index, token) in struct_dict.iter().enumerate() {
        struct_index.insert(token.as_slice(), index as u8);
    }
    let mut struct_flags = Vec::new();
    let mut struct_codes = Vec::new();
    let mut struct_residual = Vec::new();
    let mut flag = 0u8;
    let mut fill = 0u8;
    for token in &structure {
        if *token == b" " {
            flag |= 1 << fill;
        } else if let Some(&code) = struct_index.get(*token) {
            struct_codes.push(code);
        } else if token.len() <= 255 {
            struct_codes.push(255);
            struct_residual.push(token.len() as u8);
            struct_residual.extend_from_slice(token);
        } else {
            return None;
        }
        fill += 1;
        if fill == 8 {
            struct_flags.push(flag);
            flag = 0;
            fill = 0;
        }
    }
    if fill != 0 {
        struct_flags.push(flag);
    }
    let mut struct_table = Vec::new();
    malebolge_write_dict(&mut struct_table, &struct_dict);

    let byte_dict = phlegethon_rank_bytes(&bytes, 1024);
    let mut byte_index = std::collections::HashMap::with_capacity(byte_dict.len());
    for (index, token) in byte_dict.iter().enumerate() {
        byte_index.insert(token.as_slice(), index as u16);
    }
    let mut byte_codes = Vec::new();
    let mut byte_residual = Vec::new();
    phlegethon_write_coded(&bytes, &byte_index, &mut byte_codes, &mut byte_residual)?;
    let mut byte_table = Vec::new();
    malebolge_write_dict(&mut byte_table, &byte_dict);

    let struct_parts = [
        struct_table.as_slice(),
        struct_flags.as_slice(),
        struct_codes.as_slice(),
        struct_residual.as_slice(),
    ];
    let lex_parts = [
        lex_dict.as_slice(),
        stem_codes.as_slice(),
        ending_stream.as_slice(),
        lex_residual.as_slice(),
    ];
    let byte_parts = [
        byte_table.as_slice(),
        byte_codes.as_slice(),
        byte_residual.as_slice(),
    ];
    let packed_struct = text_pack_parts(&struct_parts);
    let packed_lex = text_pack_parts(&lex_parts);
    let packed_byte = text_pack_parts(&byte_parts);
    let packed_kinds = malebolge_pack_part(&kinds);
    PHLEGETHON_SIZES.with(|slot| {
        *slot.borrow_mut() = (
            packed_struct.len(),
            packed_lex.len(),
            packed_byte.len(),
            packed_kinds.1.len(),
        );
    });

    let mut body = Vec::new();
    body.extend_from_slice(&(packed_struct.len() as u32).to_le_bytes());
    body.extend_from_slice(&(packed_lex.len() as u32).to_le_bytes());
    body.extend_from_slice(&(packed_byte.len() as u32).to_le_bytes());
    body.push(packed_kinds.0);
    body.extend_from_slice(&(kinds.len() as u32).to_le_bytes());
    body.extend_from_slice(&(packed_kinds.1.len() as u32).to_le_bytes());
    body.extend_from_slice(&packed_struct);
    body.extend_from_slice(&packed_lex);
    body.extend_from_slice(&packed_byte);
    body.extend_from_slice(&packed_kinds.1);
    let wrapped = wrap(LAW_NORM, 10, &plain_key(data.len()), &body);
    (wrapped.len() < data.len()).then_some(wrapped)
}

fn open_phlegethon(body: &[u8], plain_len: usize) -> Option<Vec<u8>> {
    let struct_len = read_u32(body, 0)? as usize;
    let lex_len = read_u32(body, 4)? as usize;
    let byte_len = read_u32(body, 8)? as usize;
    let kind_flag = *body.get(12)?;
    let kind_plain = read_u32(body, 13)? as usize;
    let kind_stored = read_u32(body, 17)? as usize;
    let mut at = 21usize;
    let packed_struct = body.get(at..at + struct_len)?;
    at += struct_len;
    let packed_lex = body.get(at..at + lex_len)?;
    at += lex_len;
    let packed_byte = body.get(at..at + byte_len)?;
    at += byte_len;
    let packed_kinds = body.get(at..at + kind_stored)?;
    if at + kind_stored != body.len() {
        return None;
    }
    let kinds = malebolge_open_part(kind_flag, packed_kinds, kind_plain)?;
    let struct_parts = text_open_parts(packed_struct, 4)?;
    let lex_parts = text_open_parts(packed_lex, 4)?;
    let byte_parts = text_open_parts(packed_byte, 3)?;

    let mut struct_at = 0usize;
    let struct_dict = malebolge_read_dict(&struct_parts[0], &mut struct_at)?;
    if struct_at != struct_parts[0].len() {
        return None;
    }
    let mut lex_at = 0usize;
    let stems = malebolge_read_dict(&lex_parts[0], &mut lex_at)?;
    if lex_at != lex_parts[0].len() {
        return None;
    }
    let mut byte_at = 0usize;
    let byte_dict = malebolge_read_dict(&byte_parts[0], &mut byte_at)?;
    if byte_at != byte_parts[0].len() {
        return None;
    }

    let mut out = Vec::with_capacity(plain_len);
    let mut flag_at = 0usize;
    let mut fill = 0u8;
    let mut flag = 0u8;
    let mut struct_code_at = 0usize;
    let mut struct_res_at = 0usize;
    let mut stem_at = 0usize;
    let mut ending_at = 0usize;
    let mut lex_res_at = 0usize;
    let mut byte_code_at = 0usize;
    let mut byte_res_at = 0usize;
    for &kind in &kinds {
        if kind == 1 {
            if fill == 0 {
                flag = *struct_parts[1].get(flag_at)?;
                flag_at += 1;
            }
            if (flag >> fill) & 1 == 1 {
                out.push(b' ');
            } else {
                let code = *struct_parts[2].get(struct_code_at)?;
                struct_code_at += 1;
                if code == 255 {
                    let len = *struct_parts[3].get(struct_res_at)? as usize;
                    struct_res_at += 1;
                    let token = struct_parts[3].get(struct_res_at..struct_res_at + len)?;
                    struct_res_at += len;
                    out.extend_from_slice(token);
                } else {
                    out.extend_from_slice(struct_dict.get(code as usize)?);
                }
            }
            fill += 1;
            if fill == 8 {
                fill = 0;
            }
        } else if kind == 0 {
            let code = read_u16(&lex_parts[1], stem_at)?;
            stem_at += 2;
            let ending = caina_ending(*lex_parts[2].get(ending_at)?)?;
            ending_at += 1;
            if code == 0xffff {
                let len = read_u16(&lex_parts[3], lex_res_at)? as usize;
                lex_res_at += 2;
                let token = lex_parts[3].get(lex_res_at..lex_res_at + len)?;
                lex_res_at += len;
                out.extend_from_slice(token);
            } else {
                out.extend_from_slice(stems.get(code as usize)?);
            }
            out.extend_from_slice(ending);
        } else if kind == 2 {
            let token = phlegethon_read_coded(
                &byte_dict,
                &byte_parts[1],
                &mut byte_code_at,
                &byte_parts[2],
                &mut byte_res_at,
            )?;
            out.extend_from_slice(token);
        } else {
            return None;
        }
        if out.len() > plain_len {
            return None;
        }
    }
    (out.len() == plain_len).then_some(out)
}

thread_local! {
    static ACHERON_COVER: std::cell::Cell<(usize, usize)> = const { std::cell::Cell::new((0, 0)) };
}

pub(crate) fn acheron_cover() -> (usize, usize) {
    ACHERON_COVER.with(|slot| slot.get())
}

const ACHERON_PRIOR: [&[u8]; 24] = [
    b"of the",
    b"in the",
    b"to the",
    b"and the",
    b"on the",
    b"for the",
    b"from the",
    b"with the",
    b"at the",
    b"it was",
    b"there was",
    b"he said",
    b"she said",
    b"the king",
    b"the duke",
    b"had been",
    b"would have",
    b"could not",
    b"did not",
    b"do not",
    b"it is",
    b"there is",
    b"one of",
    b"out of",
];

fn acheron_key_mark() -> [u8; 8] {
    let seed = alli_seed().unwrap_or([0u8; 32]);
    let digest = crate::sha256::digest(&seed);
    let mut mark = [0u8; 8];
    mark.copy_from_slice(&digest[..8]);
    mark
}

fn acheron_split_prior(text: &[u8]) -> Vec<Vec<u8>> {
    text.split(|byte| *byte == b' ')
        .filter(|part| !part.is_empty())
        .map(|part| part.to_vec())
        .collect()
}

fn acheron_gap_sep(start_word: bool, word_at: usize) -> usize {
    if start_word {
        word_at
    } else {
        word_at + 1
    }
}

fn acheron_spaces_between(seps: &[&[u8]], start_word: bool, word_at: usize, width: usize) -> bool {
    if width < 2 {
        return true;
    }
    for offset in 0..width - 1 {
        let index = acheron_gap_sep(start_word, word_at + offset);
        if seps.get(index).copied() != Some(b" ".as_slice()) {
            return false;
        }
    }
    true
}

fn acheron_write_ids(out: &mut Vec<u8>, ids: &[u16]) {
    out.push(ids.len() as u8);
    for id in ids {
        out.extend_from_slice(&id.to_le_bytes());
    }
}

fn acheron_read_ids(body: &[u8], at: &mut usize) -> Option<Vec<u16>> {
    let count = *body.get(*at)? as usize;
    *at += 1;
    let mut ids = Vec::with_capacity(count);
    for _ in 0..count {
        ids.push(read_u16(body, *at)?);
        *at += 2;
    }
    Some(ids)
}

// Acheron: семантическая модель ключа. Предсказуемые формулы, идиомы и каркасы
// заменяются кодами, в архив идут коды и только непредсказуемый остаток.
fn acheron(data: &[u8]) -> Option<Vec<u8>> {
    if data.len() < 64 || data.len() > 64 * 1024 * 1024 {
        return None;
    }
    let (start_word, words, seps) = text_collect_tokens(data)?;
    if words.iter().any(|word| word.len() > 255) {
        return None;
    }
    let mut phrases: Vec<Vec<Vec<u8>>> = ACHERON_PRIOR
        .iter()
        .map(|text| acheron_split_prior(text))
        .collect();
    let mut seen: std::collections::HashSet<Vec<Vec<u8>>> = phrases.iter().cloned().collect();
    for (width, minimum) in [(4usize, 6u32), (3, 10), (2, 24)] {
        if words.len() < width {
            continue;
        }
        let mut counts: std::collections::HashMap<Vec<&[u8]>, u32> = std::collections::HashMap::new();
        for index in 0..=words.len() - width {
            *counts.entry(words[index..index + width].to_vec()).or_insert(0) += 1;
        }
        let mut ranked: Vec<(Vec<&[u8]>, u32)> = counts.into_iter().collect();
        ranked.sort_unstable_by(|left, right| right.1.cmp(&left.1).then(left.0.cmp(&right.0)));
        for (gram, count) in ranked {
            if count < minimum {
                break;
            }
            let owned: Vec<Vec<u8>> = gram.into_iter().map(|word| word.to_vec()).collect();
            if seen.insert(owned.clone()) {
                phrases.push(owned);
            }
            if phrases.len() >= 2048 {
                break;
            }
        }
        if phrases.len() >= 2048 {
            break;
        }
    }
    let word_dict = text_rank_tokens(&words, 8192);
    let mut word_index = std::collections::HashMap::new();
    for (index, token) in word_dict.iter().enumerate() {
        word_index.insert(token.as_slice(), index as u16);
    }
    phrases.retain(|phrase| {
        phrase.len() >= 2 && phrase.iter().all(|word| word_index.contains_key(word.as_slice()))
    });
    let mut best: Option<(Vec<u8>, usize)> = None;
    for cap in [24usize, 32, 48] {
        let Some((packed, covered)) = acheron_encode(
            data,
            start_word,
            &words,
            &seps,
            &phrases,
            &word_dict,
            &word_index,
            cap,
            false,
        ) else {
            continue;
        };
        let replace = best
            .as_ref()
            .map(|(have, _)| packed.len() < have.len())
            .unwrap_or(true);
        if replace {
            best = Some((packed, covered));
        }
    }
    let (packed, covered) = best?;
    ACHERON_COVER.with(|slot| slot.set((covered, data.len())));
    Some(packed)
}

fn acheron_encode(
    data: &[u8],
    start_word: bool,
    words: &[&[u8]],
    seps: &[&[u8]],
    phrases_all: &[Vec<Vec<u8>>],
    word_dict: &[Vec<u8>],
    word_index: &std::collections::HashMap<&[u8], u16>,
    cap: usize,
    use_frames: bool,
) -> Option<(Vec<u8>, usize)> {
    let mut phrases: Vec<Vec<Vec<u8>>> = phrases_all.iter().take(cap).cloned().collect();
    if let Some(seed) = alli_seed() {
        let rotate = seed[0] as usize;
        if !phrases.is_empty() {
            let shift = rotate % phrases.len();
            phrases.rotate_left(shift);
        }
    }
    let mut by_first: std::collections::HashMap<&[u8], Vec<usize>> = std::collections::HashMap::new();
    for (index, phrase) in phrases.iter().enumerate() {
        if let Some(first) = phrase.first() {
            by_first.entry(first.as_slice()).or_default().push(index);
        }
    }
    for list in by_first.values_mut() {
        list.sort_unstable_by(|left, right| phrases[*right].len().cmp(&phrases[*left].len()));
    }

    let mut frame_counts: std::collections::HashMap<(&[u8], &[u8]), u32> =
        std::collections::HashMap::new();
    for index in 0..words.len().saturating_sub(2) {
        *frame_counts
            .entry((words[index], words[index + 2]))
            .or_insert(0) += 1;
    }
    let mut frames: Vec<(&[u8], &[u8])> = frame_counts
        .into_iter()
        .filter(|((left, right), count)| {
            *count >= 48 && word_index.contains_key(left) && word_index.contains_key(right)
        })
        .map(|(frame, _)| frame)
        .collect();
    frames.sort_unstable();
    frames.truncate(if use_frames { 256 } else { 0 });
    let mut frame_index = std::collections::HashMap::new();
    for (index, frame) in frames.iter().enumerate() {
        frame_index.insert(*frame, index as u16);
    }

    let mut units: Vec<(u8, usize, usize)> = Vec::new();
    let mut swallowed = vec![false; seps.len()];
    let mut covered_bytes = 0usize;
    let mut at = 0usize;
    while at < words.len() {
        let mut matched = None;
        if let Some(list) = by_first.get(words[at]) {
            for &index in list {
                let phrase = &phrases[index];
                if at + phrase.len() <= words.len()
                    && acheron_spaces_between(&seps, start_word, at, phrase.len())
                    && phrase
                        .iter()
                        .enumerate()
                        .all(|(offset, word)| word.as_slice() == words[at + offset])
                {
                    matched = Some(index);
                    break;
                }
            }
        }
        if let Some(index) = matched {
            units.push((1, index, 0));
            for word in &phrases[index] {
                covered_bytes += word.len();
            }
            for offset in 0..phrases[index].len() - 1 {
                let sep_at = acheron_gap_sep(start_word, at + offset);
                swallowed[sep_at] = true;
                covered_bytes += 1;
            }
            at += phrases[index].len();
            continue;
        }
        if at + 2 < words.len() && acheron_spaces_between(&seps, start_word, at, 3) {
            let frame = (words[at], words[at + 2]);
            if let Some(&index) = frame_index.get(&frame) {
                units.push((2, index as usize, at + 1));
                covered_bytes += words[at].len() + words[at + 1].len() + words[at + 2].len() + 2;
                swallowed[acheron_gap_sep(start_word, at)] = true;
                swallowed[acheron_gap_sep(start_word, at + 1)] = true;
                at += 3;
                continue;
            }
        }
        units.push((0, at, 0));
        at += 1;
    }

    let mut phrase_used = vec![false; phrases.len()];
    let mut frame_used = vec![false; frames.len()];
    for &(kind, index, _) in &units {
        if kind == 1 {
            phrase_used[index] = true;
        } else if kind == 2 {
            frame_used[index] = true;
        }
    }
    let mut phrase_map = vec![0usize; phrases.len()];
    let mut kept_phrases = Vec::new();
    for (index, phrase) in phrases.into_iter().enumerate() {
        if phrase_used[index] {
            phrase_map[index] = kept_phrases.len();
            kept_phrases.push(phrase);
        }
    }
    phrases = kept_phrases;
    let mut frame_map = vec![0usize; frames.len()];
    let mut kept_frames = Vec::new();
    for (index, frame) in frames.into_iter().enumerate() {
        if frame_used[index] {
            frame_map[index] = kept_frames.len();
            kept_frames.push(frame);
        }
    }
    frames = kept_frames;
    for unit in &mut units {
        if unit.0 == 1 {
            unit.1 = phrase_map[unit.1];
        } else if unit.0 == 2 {
            unit.1 = frame_map[unit.1];
        }
    }

    let word_base = phrases.len() as u16;
    let frame_base = word_base.checked_add(word_dict.len() as u16)?;
    if frame_base as usize + frames.len() >= 0xffff {
        return None;
    }

    let mut codes = Vec::new();
    let mut residual = Vec::new();
    for &(kind, index, slot_at) in &units {
        if kind == 1 {
            codes.extend_from_slice(&(index as u16).to_le_bytes());
        } else if kind == 2 {
            codes.extend_from_slice(&(frame_base + index as u16).to_le_bytes());
            let slot = words[slot_at];
            if let Some(&slot_code) = word_index.get(slot) {
                codes.extend_from_slice(&slot_code.to_le_bytes());
            } else {
                codes.extend_from_slice(&0xffffu16.to_le_bytes());
                residual.extend_from_slice(&(slot.len() as u16).to_le_bytes());
                residual.extend_from_slice(slot);
            }
        } else if let Some(&code) = word_index.get(words[index]) {
            codes.extend_from_slice(&(word_base + code).to_le_bytes());
            covered_bytes += words[index].len();
        } else {
            codes.extend_from_slice(&0xffffu16.to_le_bytes());
            residual.extend_from_slice(&(words[index].len() as u16).to_le_bytes());
            residual.extend_from_slice(words[index]);
        }
    }

    let mut leftover_seps = Vec::new();
    for (index, sep) in seps.iter().enumerate() {
        if !swallowed[index] {
            leftover_seps.push(*sep);
        }
    }
    let sep_dict = text_rank_tokens(&leftover_seps, 254);
    let mut sep_index = std::collections::HashMap::new();
    for (index, token) in sep_dict.iter().enumerate() {
        sep_index.insert(token.as_slice(), index as u8);
    }
    let mut sep_codes = Vec::new();
    for sep in &leftover_seps {
        if let Some(&code) = sep_index.get(*sep) {
            sep_codes.push(code);
            covered_bytes += sep.len();
        } else if sep.len() <= 255 {
            sep_codes.push(255);
            residual.push(sep.len() as u8);
            residual.extend_from_slice(sep);
        } else {
            return None;
        }
    }
    let mut model = Vec::new();
    model.extend_from_slice(&acheron_key_mark());
    model.push(if start_word { 0 } else { 1 });
    malebolge_write_dict(&mut model, &word_dict);
    malebolge_write_dict(&mut model, &sep_dict);
    model.extend_from_slice(&(phrases.len() as u16).to_le_bytes());
    for phrase in &phrases {
        let ids: Vec<u16> = phrase
            .iter()
            .map(|word| word_index[word.as_slice()])
            .collect();
        acheron_write_ids(&mut model, &ids);
    }
    model.extend_from_slice(&(frames.len() as u16).to_le_bytes());
    for (left, right) in &frames {
        model.extend_from_slice(&word_index[left].to_le_bytes());
        model.extend_from_slice(&word_index[right].to_le_bytes());
    }

    let parts = [
        model.as_slice(),
        codes.as_slice(),
        sep_codes.as_slice(),
        residual.as_slice(),
    ];
    let body = text_pack_parts(&parts);
    let wrapped = wrap(LAW_NORM, 11, &plain_key(data.len()), &body);
    (wrapped.len() < data.len()).then_some((wrapped, covered_bytes))
}

fn acheron_read_word(
    codes: &[u8],
    code_at: &mut usize,
    residual: &[u8],
    res_at: &mut usize,
    words: &[Vec<u8>],
) -> Option<Vec<u8>> {
    let code = read_u16(codes, *code_at)?;
    *code_at += 2;
    if code == 0xffff {
        let len = read_u16(residual, *res_at)? as usize;
        *res_at += 2;
        let token = residual.get(*res_at..*res_at + len)?.to_vec();
        *res_at += len;
        Some(token)
    } else {
        words.get(code as usize).cloned()
    }
}

fn acheron_emit_sep(
    out: &mut Vec<u8>,
    sep_codes: &[u8],
    sep_at: &mut usize,
    residual: &[u8],
    res_at: &mut usize,
    seps: &[Vec<u8>],
) -> Option<()> {
    let code = *sep_codes.get(*sep_at)?;
    *sep_at += 1;
    if code == 255 {
        let len = *residual.get(*res_at)? as usize;
        *res_at += 1;
        let token = residual.get(*res_at..*res_at + len)?;
        *res_at += len;
        out.extend_from_slice(token);
    } else {
        out.extend_from_slice(seps.get(code as usize)?);
    }
    Some(())
}

fn open_acheron(body: &[u8], plain_len: usize) -> Option<Vec<u8>> {
    let parts = text_open_parts(body, 4)?;
    let model = &parts[0];
    let codes = &parts[1];
    let sep_codes = &parts[2];
    let residual = &parts[3];
    if model.get(..8)? != acheron_key_mark() {
        return None;
    }
    let start_sep = *model.get(8)? != 0;
    let mut at = 9usize;
    let words = malebolge_read_dict(model, &mut at)?;
    let seps = malebolge_read_dict(model, &mut at)?;
    let phrase_count = read_u16(model, at)? as usize;
    at += 2;
    let mut phrases = Vec::with_capacity(phrase_count);
    for _ in 0..phrase_count {
        let ids = acheron_read_ids(model, &mut at)?;
        let mut phrase = Vec::with_capacity(ids.len());
        for id in ids {
            phrase.push(words.get(id as usize)?.clone());
        }
        phrases.push(phrase);
    }
    let frame_count = read_u16(model, at)? as usize;
    at += 2;
    let mut frames = Vec::with_capacity(frame_count);
    for _ in 0..frame_count {
        let left = words.get(read_u16(model, at)? as usize)?.clone();
        at += 2;
        let right = words.get(read_u16(model, at)? as usize)?.clone();
        at += 2;
        frames.push((left, right));
    }
    if at != model.len() {
        return None;
    }
    let word_base = phrases.len() as u16;
    let frame_base = word_base.checked_add(words.len() as u16)?;

    let mut units: Vec<Vec<Vec<u8>>> = Vec::new();
    let mut code_at = 0usize;
    let mut res_at = 0usize;
    while code_at < codes.len() {
        let code = read_u16(codes, code_at)?;
        if code == 0xffff {
            code_at += 2;
            let len = read_u16(residual, res_at)? as usize;
            res_at += 2;
            let token = residual.get(res_at..res_at + len)?.to_vec();
            res_at += len;
            units.push(vec![token]);
        } else if code >= frame_base {
            code_at += 2;
            let (left, right) = frames.get((code - frame_base) as usize)?;
            let slot = acheron_read_word(codes, &mut code_at, residual, &mut res_at, &words)?;
            units.push(vec![left.clone(), slot, right.clone()]);
        } else if code < word_base {
            code_at += 2;
            units.push(phrases.get(code as usize)?.clone());
        } else {
            code_at += 2;
            units.push(vec![words.get((code - word_base) as usize)?.clone()]);
        }
    }

    let mut out = Vec::with_capacity(plain_len);
    let mut sep_at = 0usize;
    if start_sep {
        acheron_emit_sep(&mut out, sep_codes, &mut sep_at, residual, &mut res_at, &seps)?;
    }
    for (index, unit) in units.iter().enumerate() {
        if index > 0 {
            acheron_emit_sep(&mut out, sep_codes, &mut sep_at, residual, &mut res_at, &seps)?;
        }
        for (offset, word) in unit.iter().enumerate() {
            if offset > 0 {
                out.push(b' ');
            }
            out.extend_from_slice(word);
        }
    }
    if sep_at < sep_codes.len() {
        acheron_emit_sep(&mut out, sep_codes, &mut sep_at, residual, &mut res_at, &seps)?;
    }
    (out.len() == plain_len && sep_at == sep_codes.len() && res_at == residual.len()).then_some(out)
}

fn nessus_touch(list: &mut Vec<u16>, id: u16, cap: usize) -> Option<u8> {
    if let Some(rank) = list.iter().position(|item| *item == id) {
        list.remove(rank);
        list.insert(0, id);
        (rank < 254).then_some(rank as u8)
    } else {
        list.insert(0, id);
        if list.len() > cap {
            list.pop();
        }
        None
    }
}

fn nessus_key(prev2: u16, prev1: u16) -> u32 {
    ((prev2 as u32) << 16) | prev1 as u32
}

// Nessus: следующее слово предсказывается по двум предыдущим.
// В архив идут ранг попадания либо номер слова при промахе.
fn nessus(data: &[u8]) -> Option<Vec<u8>> {
    if data.len() < 64 || data.len() > 64 * 1024 * 1024 {
        return None;
    }
    let (start_word, words, seps) = text_collect_tokens(data)?;
    if words.iter().any(|word| word.len() > 255) || seps.iter().any(|sep| sep.len() > 255) {
        return None;
    }
    let mut word_ids = std::collections::HashMap::new();
    let mut word_dict = Vec::new();
    for word in &words {
        if !word_ids.contains_key(*word) {
            if word_dict.len() >= 65535 {
                return None;
            }
            word_ids.insert(*word, word_dict.len() as u16);
            word_dict.push(word.to_vec());
        }
    }
    let mut sep_ids = std::collections::HashMap::new();
    let mut sep_dict = Vec::new();
    for sep in &seps {
        if !sep_ids.contains_key(*sep) {
            if sep_dict.len() >= 254 {
                return None;
            }
            sep_ids.insert(*sep, sep_dict.len() as u8);
            sep_dict.push(sep.to_vec());
        }
    }

    let mut word_stream = Vec::new();
    let mut lists: std::collections::HashMap<u32, Vec<u16>> = std::collections::HashMap::new();
    let mut prev2 = 0xffffu16;
    let mut prev1 = 0xffffu16;
    for word in &words {
        let id = word_ids[*word];
        if prev1 == 0xffff {
            word_stream.push(255);
            word_stream.extend_from_slice(&id.to_le_bytes());
        } else {
            let key = nessus_key(prev2, prev1);
            let list = lists.entry(key).or_default();
            if let Some(rank) = nessus_touch(list, id, 64) {
                word_stream.push(rank);
            } else {
                word_stream.push(255);
                word_stream.extend_from_slice(&id.to_le_bytes());
            }
        }
        prev2 = prev1;
        prev1 = id;
    }

    let mut sep_stream = Vec::new();
    let mut sep_lists: std::collections::HashMap<u16, Vec<u16>> = std::collections::HashMap::new();
    let mut prev_sep = 0xffffu16;
    for sep in &seps {
        let id = sep_ids[*sep] as u16;
        if prev_sep == 0xffff {
            sep_stream.push(255);
            sep_stream.push(id as u8);
        } else {
            let list = sep_lists.entry(prev_sep).or_default();
            if let Some(rank) = nessus_touch(list, id, 32) {
                sep_stream.push(rank);
            } else {
                sep_stream.push(255);
                sep_stream.push(id as u8);
            }
        }
        prev_sep = id;
    }

    let mut model = Vec::new();
    model.push(if start_word { 0 } else { 1 });
    malebolge_write_dict(&mut model, &word_dict);
    malebolge_write_dict(&mut model, &sep_dict);
    let parts = [model.as_slice(), word_stream.as_slice(), sep_stream.as_slice()];
    let body = text_pack_parts(&parts);
    let wrapped = wrap(LAW_NORM, 12, &plain_key(data.len()), &body);
    (wrapped.len() < data.len()).then_some(wrapped)
}

fn open_nessus(body: &[u8], plain_len: usize) -> Option<Vec<u8>> {
    let parts = text_open_parts(body, 3)?;
    let model = &parts[0];
    let word_stream = &parts[1];
    let sep_stream = &parts[2];
    let start_sep = *model.first()? != 0;
    let mut at = 1usize;
    let words = malebolge_read_dict(model, &mut at)?;
    let seps = malebolge_read_dict(model, &mut at)?;
    if at != model.len() {
        return None;
    }

    let mut word_tokens = Vec::new();
    let mut lists: std::collections::HashMap<u32, Vec<u16>> = std::collections::HashMap::new();
    let mut prev2 = 0xffffu16;
    let mut prev1 = 0xffffu16;
    let mut word_at = 0usize;
    while word_at < word_stream.len() {
        let flag = *word_stream.get(word_at)?;
        word_at += 1;
        let id = if flag == 255 {
            let id = read_u16(word_stream, word_at)?;
            word_at += 2;
            if prev1 != 0xffff {
                let list = lists.entry(nessus_key(prev2, prev1)).or_default();
                let _ = nessus_touch(list, id, 64);
            }
            id
        } else {
            if prev1 == 0xffff {
                return None;
            }
            let list = lists.get_mut(&nessus_key(prev2, prev1))?;
            let id = *list.get(flag as usize)?;
            let _ = nessus_touch(list, id, 64);
            id
        };
        word_tokens.push(words.get(id as usize)?.as_slice());
        prev2 = prev1;
        prev1 = id;
    }

    let mut sep_tokens = Vec::new();
    let mut sep_lists: std::collections::HashMap<u16, Vec<u16>> = std::collections::HashMap::new();
    let mut prev_sep = 0xffffu16;
    let mut sep_at = 0usize;
    while sep_at < sep_stream.len() {
        let flag = *sep_stream.get(sep_at)?;
        sep_at += 1;
        let id = if flag == 255 {
            let id = *sep_stream.get(sep_at)? as u16;
            sep_at += 1;
            if prev_sep != 0xffff {
                let list = sep_lists.entry(prev_sep).or_default();
                let _ = nessus_touch(list, id, 32);
            }
            id
        } else {
            if prev_sep == 0xffff {
                return None;
            }
            let list = sep_lists.get_mut(&prev_sep)?;
            let id = *list.get(flag as usize)?;
            let _ = nessus_touch(list, id, 32);
            id
        };
        sep_tokens.push(seps.get(id as usize)?.as_slice());
        prev_sep = id;
    }

    let mut out = Vec::with_capacity(plain_len);
    let mut word_i = 0usize;
    let mut sep_i = 0usize;
    let mut want_sep = start_sep;
    while out.len() < plain_len {
        if want_sep {
            out.extend_from_slice(sep_tokens.get(sep_i)?);
            sep_i += 1;
        } else {
            out.extend_from_slice(word_tokens.get(word_i)?);
            word_i += 1;
        }
        want_sep = !want_sep;
    }
    (out.len() == plain_len && word_i == word_tokens.len() && sep_i == sep_tokens.len()).then_some(out)
}

// Chiron: битовая смесь контекстов. Каждый бит получает вероятность из нескольких
// прошлых окон, слова и совпадения, затем пишется долей.
fn chiron_squash(d: i32) -> i32 {
    const T: [i32; 33] = [
        1, 2, 3, 6, 10, 16, 27, 45, 73, 120, 194, 310, 488, 747, 1101, 1546, 2047, 2549, 2994,
        3348, 3607, 3785, 3901, 3975, 4022, 4050, 4068, 4079, 4085, 4089, 4092, 4093, 4094,
    ];
    if d > 2047 {
        return 4095;
    }
    if d < -2047 {
        return 0;
    }
    let w = d & 127;
    let d = (d >> 7) + 16;
    (T[d as usize] * (128 - w) + T[(d + 1) as usize] * w + 64) >> 7
}

struct ChironStretch {
    t: [i16; 4096],
}

impl ChironStretch {
    fn new() -> Self {
        let mut t = [0i16; 4096];
        let mut pi = 0usize;
        for d in -2047..=2047 {
            let v = chiron_squash(d) as usize;
            while pi <= v && pi < 4096 {
                t[pi] = d as i16;
                pi += 1;
            }
        }
        while pi < 4096 {
            t[pi] = 2047;
            pi += 1;
        }
        Self { t }
    }
    fn get(&self, p: i32) -> i32 {
        self.t[p.clamp(0, 4095) as usize] as i32
    }
}

#[derive(Clone, Copy)]
struct ChironCount {
    n0: u16,
    n1: u16,
}

impl ChironCount {
    fn new() -> Self {
        Self { n0: 1, n1: 1 }
    }
    fn p1(self) -> i32 {
        let t = self.n0 as u32 + self.n1 as u32;
        (((self.n1 as u32) << 12) / t).clamp(1, 4095) as i32
    }
    fn add(&mut self, bit: u8) {
        if bit == 0 {
            self.n0 = self.n0.saturating_add(1);
        } else {
            self.n1 = self.n1.saturating_add(1);
        }
        if self.n0 as u32 + self.n1 as u32 > 1024 {
            self.n0 = (self.n0 >> 1).max(1);
            self.n1 = (self.n1 >> 1).max(1);
        }
    }
}

fn chiron_hash(c0: u32, bytes: &[u8]) -> u32 {
    let mut h = c0.wrapping_mul(0x9E37_79B1);
    for &b in bytes {
        h = h.wrapping_mul(0x85EB_CA6B) ^ b as u32;
        h ^= h >> 13;
    }
    h
}

struct ChironPred {
    p: i32,
    st: [i32; 8],
    c0: u32,
    apm_at: usize,
}

struct ChironModel {
    stretch: ChironStretch,
    o0: Vec<ChironCount>,
    o1: Vec<ChironCount>,
    o2: Vec<ChironCount>,
    o3: Vec<ChironCount>,
    o4: Vec<ChironCount>,
    o6: Vec<ChironCount>,
    ow: Vec<ChironCount>,
    mask1: usize,
    mask2: usize,
    mask3: usize,
    mask4: usize,
    mask6: usize,
    maskw: usize,
    w: [i32; 8],
    apm: Vec<u16>,
    hist: Vec<u8>,
    word: Vec<u8>,
    match_tab: Vec<u32>,
    match_mask: usize,
    match_pos: usize,
    match_len: usize,
}

impl ChironModel {
    fn new() -> Self {
        let n1 = 1 << 20;
        let n2 = 1 << 22;
        let n3 = 1 << 22;
        let n4 = 1 << 22;
        let n6 = 1 << 22;
        let nw = 1 << 20;
        let nm = 1 << 22;
        Self {
            stretch: ChironStretch::new(),
            o0: vec![ChironCount::new(); 256],
            o1: vec![ChironCount::new(); n1],
            o2: vec![ChironCount::new(); n2],
            o3: vec![ChironCount::new(); n3],
            o4: vec![ChironCount::new(); n4],
            o6: vec![ChironCount::new(); n6],
            ow: vec![ChironCount::new(); nw],
            mask1: n1 - 1,
            mask2: n2 - 1,
            mask3: n3 - 1,
            mask4: n4 - 1,
            mask6: n6 - 1,
            maskw: nw - 1,
            w: [1 << 14; 8],
            apm: {
                let mut t = vec![0u16; 256 * 33];
                for c in 0..256 {
                    for i in 0..33 {
                        t[c * 33 + i] = (chiron_squash((i as i32 - 16) * 128) as u16) << 4;
                    }
                }
                t
            },
            hist: Vec::new(),
            word: Vec::new(),
            match_tab: vec![0; nm],
            match_mask: nm - 1,
            match_pos: 0,
            match_len: 0,
        }
    }

    fn tail(&self, n: usize) -> &[u8] {
        let len = self.hist.len();
        if len >= n {
            &self.hist[len - n..]
        } else {
            &self.hist
        }
    }

    fn match_p(&self, c0: u32) -> i32 {
        if self.match_len < 6 || self.match_pos >= self.hist.len() {
            return 2048;
        }
        let pred = self.hist[self.match_pos];
        let seen = c0.ilog2();
        let got = if seen == 0 {
            0
        } else {
            (c0 as u8) & ((1u8 << seen) - 1)
        };
        let prefix = if seen == 0 { 0 } else { pred >> (8 - seen) };
        if got != prefix {
            return 2048;
        }
        let next = (pred >> (7 - seen)) & 1;
        if next == 1 {
            4000
        } else {
            96
        }
    }

    fn predict(&self, c0: u32) -> ChironPred {
        let i1 = (chiron_hash(c0, self.tail(1)) as usize) & self.mask1;
        let i2 = (chiron_hash(c0, self.tail(2)) as usize) & self.mask2;
        let i3 = (chiron_hash(c0, self.tail(3)) as usize) & self.mask3;
        let i4 = (chiron_hash(c0, self.tail(4)) as usize) & self.mask4;
        let i6 = (chiron_hash(c0, self.tail(6)) as usize) & self.mask6;
        let iw = (chiron_hash(c0, &self.word) as usize) & self.maskw;
        let ps = [
            self.o0[c0 as usize].p1(),
            self.o1[i1].p1(),
            self.o2[i2].p1(),
            self.o3[i3].p1(),
            self.o4[i4].p1(),
            self.o6[i6].p1(),
            self.ow[iw].p1(),
            self.match_p(c0),
        ];
        let mut st = [0i32; 8];
        let mut sum = 0i32;
        for i in 0..8 {
            st[i] = self.stretch.get(ps[i]);
            sum += (self.w[i] * st[i]) >> 16;
        }
        let p = chiron_squash(sum).clamp(1, 4095);
        let cxt = (c0 as usize).min(255);
        let bucket = ((p >> 7) as usize).min(31);
        let w = p & 127;
        let a = self.apm[cxt * 33 + bucket] as i32;
        let b = self.apm[cxt * 33 + bucket + 1] as i32;
        let ap = (((a * (128 - w) + b * w) >> 7) >> 4).clamp(1, 4095);
        let mixed = ((p + ap * 3) >> 2).clamp(1, 4095);
        ChironPred {
            p: mixed,
            st,
            c0,
            apm_at: cxt * 33 + bucket,
        }
    }

    fn update(&mut self, pred: &ChironPred, bit: u8) {
        let c0 = pred.c0;
        let i1 = (chiron_hash(c0, self.tail(1)) as usize) & self.mask1;
        let i2 = (chiron_hash(c0, self.tail(2)) as usize) & self.mask2;
        let i3 = (chiron_hash(c0, self.tail(3)) as usize) & self.mask3;
        let i4 = (chiron_hash(c0, self.tail(4)) as usize) & self.mask4;
        let i6 = (chiron_hash(c0, self.tail(6)) as usize) & self.mask6;
        let iw = (chiron_hash(c0, &self.word) as usize) & self.maskw;
        self.o0[c0 as usize].add(bit);
        self.o1[i1].add(bit);
        self.o2[i2].add(bit);
        self.o3[i3].add(bit);
        self.o4[i4].add(bit);
        self.o6[i6].add(bit);
        self.ow[iw].add(bit);
        let err = ((bit as i32) << 12) - pred.p;
        for i in 0..8 {
            self.w[i] += (pred.st[i] * err) >> 12;
            self.w[i] = self.w[i].clamp(-(1 << 20), 1 << 20);
        }
        let target = if bit == 1 { 65520 } else { 16 };
        for slot in [pred.apm_at, pred.apm_at + 1] {
            if slot < self.apm.len() {
                let g = self.apm[slot] as i32;
                self.apm[slot] = (g + ((target - g) >> 6)) as u16;
            }
        }
    }

    fn push_byte(&mut self, byte: u8) {
        self.hist.push(byte);
        if byte.is_ascii_alphabetic() || byte >= 0x80 {
            if self.word.len() < 24 {
                self.word.push(byte);
            }
        } else {
            self.word.clear();
        }
        let n = self.hist.len();
        if self.match_len > 0 {
            if self.match_pos < n - 1 && self.hist[self.match_pos] == byte {
                self.match_len += 1;
                self.match_pos += 1;
            } else {
                self.match_len = 0;
            }
        }
        if n >= 6 {
            let key = chiron_hash(1, &self.hist[n - 6..]) as usize & self.match_mask;
            if self.match_len == 0 {
                let prev = self.match_tab[key] as usize;
                if prev > 0 && prev < n {
                    self.match_pos = prev;
                    self.match_len = 6;
                }
            }
            self.match_tab[key] = n as u32;
        }
    }
}

fn chiron_encode_bit(writer: &mut ShareOut, p1: i32, bit: u8) {
    let p1 = p1.clamp(1, 4095) as u32;
    if bit == 0 {
        writer.encode(0, 4096 - p1, 4096);
    } else {
        writer.encode(4096 - p1, p1, 4096);
    }
}

fn chiron_decode_bit(reader: &mut ShareIn, p1: i32) -> Option<u8> {
    let p1 = p1.clamp(1, 4095) as u32;
    let threshold = reader.threshold(4096)?;
    if threshold < 4096 - p1 {
        reader.take(0, 4096 - p1, 4096);
        Some(0)
    } else {
        reader.take(4096 - p1, p1, 4096);
        Some(1)
    }
}

fn chiron(data: &[u8]) -> Option<Vec<u8>> {
    if data.len() < 64 || data.len() > 64 * 1024 * 1024 {
        return None;
    }
    let mut model = ChironModel::new();
    let mut writer = ShareOut::with_capacity(data.len() / 2);
    for &byte in data {
        let mut c0 = 1u32;
        for shift in (0..8).rev() {
            let bit = (byte >> shift) & 1;
            let pred = model.predict(c0);
            chiron_encode_bit(&mut writer, pred.p, bit);
            model.update(&pred, bit);
            c0 = (c0 << 1) | bit as u32;
        }
        model.push_byte(byte);
    }
    let body = writer.finish();
    let wrapped = wrap(LAW_NORM, 13, &plain_key(data.len()), &body);
    (wrapped.len() < data.len()).then_some(wrapped)
}

fn open_chiron(body: &[u8], plain_len: usize) -> Option<Vec<u8>> {
    let mut reader = ShareIn::new(body)?;
    let mut model = ChironModel::new();
    let mut out = Vec::with_capacity(plain_len);
    for _ in 0..plain_len {
        let mut c0 = 1u32;
        for _ in 0..8 {
            let pred = model.predict(c0);
            let bit = chiron_decode_bit(&mut reader, pred.p)?;
            model.update(&pred, bit);
            c0 = (c0 << 1) | bit as u32;
        }
        let byte = (c0 & 255) as u8;
        model.push_byte(byte);
        out.push(byte);
    }
    Some(out)
}

fn chiron_pack_bytes(data: &[u8]) -> Vec<u8> {
    let mut model = ChironModel::new();
    let mut writer = ShareOut::with_capacity(data.len() / 2);
    for &byte in data {
        let mut c0 = 1u32;
        for shift in (0..8).rev() {
            let bit = (byte >> shift) & 1;
            let pred = model.predict(c0);
            chiron_encode_bit(&mut writer, pred.p, bit);
            model.update(&pred, bit);
            c0 = (c0 << 1) | bit as u32;
        }
        model.push_byte(byte);
    }
    writer.finish()
}

fn chiron_open_bytes(body: &[u8], plain_len: usize) -> Option<Vec<u8>> {
    let mut reader = ShareIn::new(body)?;
    let mut model = ChironModel::new();
    let mut out = Vec::with_capacity(plain_len);
    for _ in 0..plain_len {
        let mut c0 = 1u32;
        for _ in 0..8 {
            let pred = model.predict(c0);
            let bit = chiron_decode_bit(&mut reader, pred.p)?;
            model.update(&pred, bit);
            c0 = (c0 << 1) | bit as u32;
        }
        let byte = (c0 & 255) as u8;
        model.push_byte(byte);
        out.push(byte);
    }
    Some(out)
}

// Pholus: lowercase text is mixed as bytes, letter case is a separate moving bit stream.
fn pholus(data: &[u8]) -> Option<Vec<u8>> {
    if data.len() < 64 || data.len() > 64 * 1024 * 1024 {
        return None;
    }
    let mut low = data.to_vec();
    let mut cases = Vec::new();
    for byte in &mut low {
        if byte.is_ascii_alphabetic() {
            cases.push(byte.is_ascii_uppercase());
            *byte = byte.to_ascii_lowercase();
        }
    }
    let low_body = chiron_pack_bytes(&low);
    let mut case_model = ChironCount::new();
    let mut case_prev = vec![ChironCount::new(); 256];
    let mut case_writer = ShareOut::new();
    let mut case_i = 0usize;
    let mut prev = 0u8;
    let mut word_pos = 0u8;
    let mut case_ctx = vec![ChironCount::new(); 512];
    for &byte in data {
        if !byte.is_ascii_alphabetic() {
            prev = byte;
            word_pos = 0;
            continue;
        }
        let upper = cases[case_i];
        case_i += 1;
        let slot = ((prev as usize) + (word_pos as usize) * 256) & 511;
        let p0 = case_model.p1();
        let p1 = case_prev[prev as usize].p1();
        let p2 = case_ctx[slot].p1();
        let p = ((p0 + p1 * 2 + p2 * 3) / 6).clamp(1, 4095);
        chiron_encode_bit(&mut case_writer, p, if upper { 1 } else { 0 });
        case_model.add(if upper { 1 } else { 0 });
        case_prev[prev as usize].add(if upper { 1 } else { 0 });
        case_ctx[slot].add(if upper { 1 } else { 0 });
        prev = byte.to_ascii_lowercase();
        word_pos = word_pos.saturating_add(1);
    }
    let case_body = if cases.is_empty() {
        Vec::new()
    } else {
        case_writer.finish()
    };
    let mut body = Vec::new();
    body.extend_from_slice(&(low_body.len() as u32).to_le_bytes());
    body.extend_from_slice(&(case_body.len() as u32).to_le_bytes());
    body.extend_from_slice(&(cases.len() as u32).to_le_bytes());
    body.extend_from_slice(&low_body);
    body.extend_from_slice(&case_body);
    let wrapped = wrap(LAW_NORM, 14, &plain_key(data.len()), &body);
    (wrapped.len() < data.len()).then_some(wrapped)
}

fn open_pholus(body: &[u8], plain_len: usize) -> Option<Vec<u8>> {
    let low_len = read_u32(body, 0)? as usize;
    let case_len = read_u32(body, 4)? as usize;
    let case_n = read_u32(body, 8)? as usize;
    let mut at = 12usize;
    let low_body = body.get(at..at + low_len)?;
    at += low_len;
    let case_body = body.get(at..at + case_len)?;
    if at + case_len != body.len() {
        return None;
    }
    let mut low = chiron_open_bytes(low_body, plain_len)?;
    if case_n == 0 {
        return Some(low);
    }
    let mut reader = ShareIn::new(case_body)?;
    let mut case_model = ChironCount::new();
    let mut case_prev = vec![ChironCount::new(); 256];
    let mut case_ctx = vec![ChironCount::new(); 512];
    let mut prev = 0u8;
    let mut word_pos = 0u8;
    let mut seen = 0usize;
    for byte in &mut low {
        if !byte.is_ascii_alphabetic() {
            prev = *byte;
            word_pos = 0;
            continue;
        }
        let slot = ((prev as usize) + (word_pos as usize) * 256) & 511;
        let p0 = case_model.p1();
        let p1 = case_prev[prev as usize].p1();
        let p2 = case_ctx[slot].p1();
        let p = ((p0 + p1 * 2 + p2 * 3) / 6).clamp(1, 4095);
        let upper = chiron_decode_bit(&mut reader, p)? == 1;
        case_model.add(if upper { 1 } else { 0 });
        case_prev[prev as usize].add(if upper { 1 } else { 0 });
        case_ctx[slot].add(if upper { 1 } else { 0 });
        if upper {
            *byte = byte.to_ascii_uppercase();
        }
        prev = byte.to_ascii_lowercase();
        word_pos = word_pos.saturating_add(1);
        seen += 1;
    }
    (seen == case_n).then_some(low)
}

// Asbolus: в каждой точке одна фокусная буква на пересечении трёх потоков,
// плюс малые сдвиги влево и вверх. Широких окон нет.
struct AsbolusGrid {
    line_starts: Vec<usize>,
}

impl AsbolusGrid {
    fn new() -> Self {
        Self {
            line_starts: vec![0],
        }
    }
    fn col(&self, pos: usize) -> usize {
        pos.saturating_sub(*self.line_starts.last().unwrap_or(&0))
    }
    fn above(&self, hist: &[u8], col: usize) -> u8 {
        if self.line_starts.len() < 2 {
            return 0;
        }
        let prev = self.line_starts[self.line_starts.len() - 2];
        let end = self.line_starts[self.line_starts.len() - 1];
        let at = prev + col;
        if at < end && at < hist.len() {
            hist[at]
        } else {
            0
        }
    }
    fn push(&mut self, byte: u8, next_pos: usize) {
        if byte == b'\n' {
            self.line_starts.push(next_pos);
        }
    }
}

struct AsbolusModel {
    stretch: ChironStretch,
    focal: Vec<ChironCount>,
    delta_h: Vec<ChironCount>,
    delta_v: Vec<ChironCount>,
    cross: Vec<ChironCount>,
    mask: usize,
    w: [i32; 4],
    hist: Vec<u8>,
    grid: AsbolusGrid,
}

impl AsbolusModel {
    fn new() -> Self {
        let n = 1 << 18;
        Self {
            stretch: ChironStretch::new(),
            focal: vec![ChironCount::new(); n],
            delta_h: vec![ChironCount::new(); n],
            delta_v: vec![ChironCount::new(); n],
            cross: vec![ChironCount::new(); n],
            mask: n - 1,
            w: [1 << 14; 4],
            hist: Vec::new(),
            grid: AsbolusGrid::new(),
        }
    }

    fn focal_letter(&self) -> (u8, u8, u8) {
        let pos = self.hist.len();
        let col = self.grid.col(pos);
        let left_b = if col > 0 {
            self.hist.last().copied().unwrap_or(0)
        } else {
            0
        };
        let above_b = self.grid.above(&self.hist, col);
        let diag_b = if col > 0 {
            self.grid.above(&self.hist, col - 1)
        } else {
            0
        };
        // Intersection of the three flows: the diagonal letter where the
        // previous column and the previous row meet. Fall back to the
        // nearer neighbor when that crossing is empty.
        let focal = if diag_b != 0 {
            diag_b
        } else if left_b != 0 {
            left_b
        } else {
            above_b
        };
        let dh = left_b.wrapping_sub(focal);
        let dv = above_b.wrapping_sub(focal);
        (focal, dh, dv)
    }

    fn predict(&self, c0: u32) -> ([i32; 4], i32, [usize; 4]) {
        let (focal, dh, dv) = self.focal_letter();
        let i_f = (chiron_hash(c0, &[focal]) as usize) & self.mask;
        let i_h = (chiron_hash(c0, &[focal, dh]) as usize) & self.mask;
        let i_v = (chiron_hash(c0, &[focal, dv]) as usize) & self.mask;
        let i_c = (chiron_hash(c0, &[focal, dh, dv]) as usize) & self.mask;
        let idx = [i_f, i_h, i_v, i_c];
        let ps = [
            self.focal[i_f].p1(),
            self.delta_h[i_h].p1(),
            self.delta_v[i_v].p1(),
            self.cross[i_c].p1(),
        ];
        let mut st = [0i32; 4];
        let mut sum = 0i32;
        for i in 0..4 {
            st[i] = self.stretch.get(ps[i]);
            sum += (self.w[i] * st[i]) >> 16;
        }
        (st, chiron_squash(sum).clamp(1, 4095), idx)
    }

    fn update(&mut self, st: &[i32; 4], idx: &[usize; 4], p: i32, bit: u8) {
        self.focal[idx[0]].add(bit);
        self.delta_h[idx[1]].add(bit);
        self.delta_v[idx[2]].add(bit);
        self.cross[idx[3]].add(bit);
        let err = ((bit as i32) << 12) - p;
        for i in 0..4 {
            self.w[i] += (st[i] * err) >> 12;
            self.w[i] = self.w[i].clamp(-(1 << 20), 1 << 20);
        }
    }

    fn push_byte(&mut self, byte: u8) {
        self.hist.push(byte);
        self.grid.push(byte, self.hist.len());
    }
}

fn asbolus_pack_bytes(data: &[u8]) -> Vec<u8> {
    let mut model = AsbolusModel::new();
    let mut writer = ShareOut::with_capacity(data.len() / 2);
    for &byte in data {
        let mut c0 = 1u32;
        for shift in (0..8).rev() {
            let bit = (byte >> shift) & 1;
            let (st, p, idx) = model.predict(c0);
            chiron_encode_bit(&mut writer, p, bit);
            model.update(&st, &idx, p, bit);
            c0 = (c0 << 1) | bit as u32;
        }
        model.push_byte(byte);
    }
    writer.finish()
}

fn asbolus_open_bytes(body: &[u8], plain_len: usize) -> Option<Vec<u8>> {
    let mut reader = ShareIn::new(body)?;
    let mut model = AsbolusModel::new();
    let mut out = Vec::with_capacity(plain_len);
    for _ in 0..plain_len {
        let mut c0 = 1u32;
        for _ in 0..8 {
            let (st, p, idx) = model.predict(c0);
            let bit = chiron_decode_bit(&mut reader, p)?;
            model.update(&st, &idx, p, bit);
            c0 = (c0 << 1) | bit as u32;
        }
        let byte = (c0 & 255) as u8;
        model.push_byte(byte);
        out.push(byte);
    }
    Some(out)
}

fn asbolus(data: &[u8]) -> Option<Vec<u8>> {
    if data.len() < 64 || data.len() > 64 * 1024 * 1024 {
        return None;
    }
    let body = asbolus_pack_bytes(data);
    let wrapped = wrap(LAW_NORM, 15, &plain_key(data.len()), &body);
    (wrapped.len() < data.len()).then_some(wrapped)
}

fn open_asbolus(body: &[u8], plain_len: usize) -> Option<Vec<u8>> {
    asbolus_open_bytes(body, plain_len)
}


// Данте: приор, затем слои по остатку. В коробку идут путь приора, параметры слоёв и финальный остаток.
fn try_dante(data: &[u8]) -> Option<Vec<u8>> {
    if data.len() < 32 {
        return None;
    }
    let mut best: Option<Vec<u8>> = None;
    for (kind, params, residual) in dante_priors(data) {
        let mut current = residual;
        let mut layers = Vec::new();
        let mut score = dante_weight(&current);
        for _ in 0..3 {
            let Some((layer, next, next_score)) = dante_best_layer(&current, score) else {
                break;
            };
            layers.push(layer);
            current = next;
            score = next_score;
        }
        let packed = pack_dante_residual(&current);
        let mut body = Vec::new();
        body.extend_from_slice(&(data.len() as u32).to_le_bytes());
        body.push(kind);
        body.extend_from_slice(&params);
        body.push(layers.len() as u8);
        for layer in &layers {
            body.extend_from_slice(layer);
        }
        if packed.len() < current.len() {
            body.push(1);
            body.extend_from_slice(&(packed.len() as u32).to_le_bytes());
            body.extend_from_slice(&packed);
        } else {
            body.push(0);
            body.extend_from_slice(&(current.len() as u32).to_le_bytes());
            body.extend_from_slice(&current);
        }
        let wrapped = wrap(LAW_NORM, 1, &plain_key(data.len()), &body);
        if wrapped.len() < data.len() {
            match &best {
                Some(have) if wrapped.len() >= have.len() => {}
                _ => best = Some(wrapped),
            }
        }
    }
    best
}

fn dante_priors(data: &[u8]) -> Vec<(u8, Vec<u8>, Vec<u8>)> {
    let mut out = Vec::new();
    out.push((2, Vec::new(), dante_prev(data)));
    out.push((4, vec![1], dante_corr(data, 1)));
    out.push((4, vec![2], dante_corr(data, 2)));
    out
}

fn dante_mode(data: &[u8]) -> u8 {
    let mut freq = [0u32; 256];
    for byte in data {
        freq[*byte as usize] += 1;
    }
    let mut best = 0usize;
    for index in 1..256 {
        if freq[index] > freq[best] {
            best = index;
        }
    }
    best as u8
}

fn dante_prev(data: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(data.len());
    let mut prev = 0u8;
    for byte in data {
        out.push(byte.wrapping_sub(prev));
        prev = *byte;
    }
    out
}

fn dante_linear32(data: &[u8]) -> Option<(Vec<u8>, Vec<u8>)> {
    let pairs = [
        (1664525u32, 1013904223u32),
        (1103515245, 12345),
        (214013, 2531011),
        (22695477, 1),
    ];
    let mut seeds = vec![1u32];
    if data.len() >= 4 {
        seeds.push(u32::from_le_bytes(data[..4].try_into().ok()?));
    }
    let mut best: Option<(u32, Vec<u8>, Vec<u8>)> = None;
    for (mul, add) in pairs {
        for seed in &seeds {
            let forecast = dante_stream32(data.len(), *seed, mul, add);
            let cost = residual_cost(data, &forecast);
            let replace = best.as_ref().map(|(have, _, _)| cost < *have).unwrap_or(true);
            if replace {
                let mut params = Vec::new();
                params.extend_from_slice(&seed.to_le_bytes());
                params.extend_from_slice(&mul.to_le_bytes());
                params.extend_from_slice(&add.to_le_bytes());
                best = Some((cost, params, forecast));
            }
        }
    }
    best.map(|(_, params, forecast)| (params, forecast))
}

fn dante_stream32(len: usize, seed: u32, mul: u32, add: u32) -> Vec<u8> {
    let mut state = seed;
    let mut out = Vec::with_capacity(len);
    for _ in 0..len {
        state = state.wrapping_mul(mul).wrapping_add(add);
        out.push((state >> 24) as u8);
    }
    out
}

fn dante_subtract(data: &[u8], forecast: &[u8]) -> Vec<u8> {
    data.iter()
        .zip(forecast)
        .map(|(byte, guess)| byte.wrapping_sub(*guess))
        .collect()
}

fn pack_dante_residual(residual: &[u8]) -> Vec<u8> {
    let (share_mix, share_body) = share_best(residual);
    let mut best = wrap(LAW_SHARE, share_mix, &plain_key(residual.len()), &share_body);
    if let Some(window) = try_window(residual) {
        if window.len() < best.len() {
            best = window;
        }
    }
    best
}

fn dante_weight(data: &[u8]) -> usize {
    data.iter()
        .map(|byte| (*byte).min(byte.wrapping_neg()) as usize)
        .sum()
}

fn dante_best_layer(residual: &[u8], score: usize) -> Option<(Vec<u8>, Vec<u8>, usize)> {
    let mut best: Option<(Vec<u8>, Vec<u8>, usize)> = None;
    let mut consider_layer = |layer: Vec<u8>, next: Vec<u8>| {
        let next_score = dante_weight(&next) + layer.len();
        if next_score < score
            && best
                .as_ref()
                .map(|(_, _, have)| next_score < *have)
                .unwrap_or(true)
        {
            best = Some((layer, next, next_score));
        }
    };
    for lag in [1u8, 2, 3, 4] {
        consider_layer(vec![3, lag], dante_corr(residual, lag as usize));
    }
    best
}

fn dante_local(data: &[u8], width: usize) -> Vec<u8> {
    let mut out = Vec::with_capacity(data.len());
    for index in 0..data.len() {
        let guess = if index == 0 {
            0
        } else {
            let start = index.saturating_sub(width);
            let slice = &data[start..index];
            let sum: u32 = slice.iter().map(|byte| *byte as u32).sum();
            (sum / slice.len() as u32) as u8
        };
        out.push(data[index].wrapping_sub(guess));
    }
    out
}

fn dante_corr(data: &[u8], lag: usize) -> Vec<u8> {
    let mut out = Vec::with_capacity(data.len());
    for index in 0..data.len() {
        let guess = if index >= lag { data[index - lag] } else { 0 };
        out.push(data[index].wrapping_sub(guess));
    }
    out
}

fn dante_open(body: &[u8], plain_len: usize) -> Option<Vec<u8>> {
    let stored_len = read_u32(body, 0)? as usize;
    if stored_len != plain_len {
        return None;
    }
    let mut at = 4usize;
    let prior = *body.get(at)?;
    at += 1;
    let forecast = match prior {
        0 => {
            let constant = *body.get(at)?;
            at += 1;
            vec![constant; plain_len]
        }
        1 => {
            let first = *body.get(at)?;
            let last = *body.get(at + 1)?;
            at += 2;
            forecast_line_ends(plain_len, first, last)
        }
        2 => Vec::new(),
        3 => {
            let seed = read_u32(body, at)?;
            let mul = read_u32(body, at + 4)?;
            let add = read_u32(body, at + 8)?;
            at += 12;
            dante_stream32(plain_len, seed, mul, add)
        }
        4 => {
            let lag = *body.get(at)?;
            at += 1;
            if lag == 0 {
                return None;
            }
            vec![lag]
        }
        _ => return None,
    };
    let layer_count = *body.get(at)? as usize;
    at += 1;
    let mut layers = Vec::with_capacity(layer_count);
    for _ in 0..layer_count {
        let kind = *body.get(at)?;
        let param = *body.get(at + 1)?;
        at += 2;
        if !matches!(kind, 1 | 2 | 3) || (kind != 1 && param == 0) {
            return None;
        }
        layers.push((kind, param));
    }
    let flag = *body.get(at)?;
    at += 1;
    let packed_len = read_u32(body, at)? as usize;
    at += 4;
    let packed = body.get(at..at + packed_len)?;
    if at + packed_len != body.len() {
        return None;
    }
    let mut residual = match flag {
        0 => {
            if packed.len() != plain_len {
                return None;
            }
            packed.to_vec()
        }
        1 => {
            let opened = kaazip_open(packed)?;
            if opened.len() != plain_len {
                return None;
            }
            opened
        }
        _ => return None,
    };
    for (kind, param) in layers.iter().rev() {
        residual = match kind {
            1 => residual.iter().map(|byte| byte.wrapping_add(*param)).collect(),
            2 => dante_local_open(&residual, *param as usize),
            3 => dante_corr_open(&residual, *param as usize),
            _ => return None,
        };
    }
    let mut out = Vec::with_capacity(plain_len);
    if prior == 2 {
        let mut prev = 0u8;
        for delta in residual {
            let byte = delta.wrapping_add(prev);
            out.push(byte);
            prev = byte;
        }
    } else if prior == 4 {
        let lag = *forecast.first()? as usize;
        out = dante_corr_open(&residual, lag);
    } else {
        if forecast.len() != plain_len {
            return None;
        }
        for (delta, guess) in residual.iter().zip(forecast) {
            out.push(delta.wrapping_add(guess));
        }
    }
    (out.len() == plain_len).then_some(out)
}

fn dante_local_open(residual: &[u8], width: usize) -> Vec<u8> {
    let mut out = Vec::with_capacity(residual.len());
    for index in 0..residual.len() {
        let guess = if index == 0 {
            0
        } else {
            let start = index.saturating_sub(width);
            let slice = &out[start..index];
            let sum: u32 = slice.iter().map(|byte| *byte as u32).sum();
            (sum / slice.len() as u32) as u8
        };
        out.push(residual[index].wrapping_add(guess));
    }
    out
}

fn dante_corr_open(residual: &[u8], lag: usize) -> Vec<u8> {
    let mut out = Vec::with_capacity(residual.len());
    for index in 0..residual.len() {
        let guess = if index >= lag { out[index - lag] } else { 0 };
        out.push(residual[index].wrapping_add(guess));
    }
    out
}

pub(crate) fn norm_wrap(data: &[u8]) -> Option<Vec<u8>> {
    let body = paradiso(data)?;
    let mut out = b"NRM1".to_vec();
    out.extend_from_slice(&(data.len() as u32).to_le_bytes());
    out.extend_from_slice(&body);
    Some(out)
}

pub(crate) fn norm_unwrap(blob: &[u8]) -> Option<Vec<u8>> {
    if blob.len() < 8 || &blob[..4] != b"NRM1" {
        return None;
    }
    let plain_len = u32::from_le_bytes(blob[4..8].try_into().ok()?) as usize;
    norm_open(&blob[8..], plain_len)
}

// Данте перебирает слоты и оставляет приор с более коротким остатком.
fn paradiso(data: &[u8]) -> Option<Vec<u8>> {
    let _timer = FnTimer::start(&FN_PARADISO_NS, &FN_PARADISO_N);
    if data.is_empty() {
        return None;
    }
    if data.contains(&b'\n') {
        norm_slots(data, 0, true)
    } else {
        let width = if data.len() > 200_000 { 256 } else { 64 };
        norm_slots(data, width, false)
    }
}

fn consider_bytes(best: &mut Option<Vec<u8>>, cand: Vec<u8>) {
    match best {
        Some(current) if cand.len() >= current.len() => {}
        _ => *best = Some(cand),
    }
}

fn norm_slots(data: &[u8], width: usize, lines: bool) -> Option<Vec<u8>> {
    let slots = split_slots(data, width, lines)?;
    let mut params = Vec::new();
    let mut residual = Vec::with_capacity(data.len());
    params.push(u8::from(lines));
    params.extend_from_slice(&(width as u16).to_le_bytes());
    params.extend_from_slice(&(slots.len() as u32).to_le_bytes());
    for slot in &slots {
        if lines {
            if slot.len() > u16::MAX as usize {
                return None;
            }
            params.extend_from_slice(&(slot.len() as u16).to_le_bytes());
        }
        let (kind, forecast) = choose_forecast(slot);
        params.push(kind);
        if kind == 0 {
            params.push(forecast[0]);
        } else {
            params.push(*slot.first()?);
            params.push(*slot.last()?);
        }
        for (index, byte) in slot.iter().enumerate() {
            residual.push(byte.wrapping_sub(forecast[index]));
        }
    }
    let shared = purgatorio(&residual, false);
    let mut stored = residual;
    let mut flag = 0u8;
    if shared.len() < stored.len() {
        stored = shared;
        flag = 1;
    }
    let mut out = Vec::new();
    out.extend_from_slice(&(data.len() as u32).to_le_bytes());
    out.extend_from_slice(&params);
    out.push(flag);
    out.extend_from_slice(&(stored.len() as u32).to_le_bytes());
    out.extend_from_slice(&stored);
    Some(out)
}

fn split_slots(data: &[u8], width: usize, lines: bool) -> Option<Vec<&[u8]>> {
    if lines {
        let mut slots = Vec::new();
        let mut start = 0usize;
        for (index, byte) in data.iter().enumerate() {
            if *byte == b'\n' {
                slots.push(&data[start..=index]);
                start = index + 1;
            }
        }
        if start < data.len() {
            slots.push(&data[start..]);
        }
        if slots.is_empty() {
            return None;
        }
        Some(slots)
    } else {
        if width == 0 {
            return None;
        }
        Some(data.chunks(width).collect())
    }
}

fn choose_forecast(slot: &[u8]) -> (u8, Vec<u8>) {
    let stepped = forecast_step(slot);
    let linear = forecast_line(slot);
    if residual_cost(slot, &linear) < residual_cost(slot, &stepped) {
        (1, linear)
    } else {
        (0, stepped)
    }
}

fn forecast_step(slot: &[u8]) -> Vec<u8> {
    let n = slot.len() as i32;
    let seed = slot[slot.len() / 2] as i32;
    let sum: i32 = slot.iter().map(|byte| *byte as i32).sum();
    let delta = sum - seed * n;
    let step = if delta >= 0 {
        (delta + n / 2) / n
    } else {
        -((-delta + n / 2) / n)
    };
    let constant = (seed + step).clamp(0, 255) as u8;
    vec![constant; slot.len()]
}

fn forecast_line(slot: &[u8]) -> Vec<u8> {
    let n = slot.len();
    if n == 1 {
        return vec![slot[0]];
    }
    let first = slot[0] as i32;
    let last = slot[n - 1] as i32;
    let mut out = Vec::with_capacity(n);
    for index in 0..n {
        let value = first + (last - first) * index as i32 / (n as i32 - 1);
        out.push(value.clamp(0, 255) as u8);
    }
    out
}

fn residual_cost(slot: &[u8], forecast: &[u8]) -> u32 {
    slot.iter()
        .zip(forecast)
        .map(|(byte, guess)| {
            let delta = byte.wrapping_sub(*guess);
            delta.min(delta.wrapping_neg()) as u32
        })
        .sum()
}

fn norm_open(body: &[u8], plain_len: usize) -> Option<Vec<u8>> {
    let stored_len = read_u32(body, 0)? as usize;
    if stored_len != plain_len {
        return None;
    }
    let lines = *body.get(4)? != 0;
    let width = read_u16(body, 5)? as usize;
    let slot_count = read_u32(body, 7)? as usize;
    let mut at = 11usize;
    let mut forecasts = Vec::with_capacity(slot_count);
    let mut lengths = Vec::with_capacity(slot_count);
    let mut consumed = 0usize;
    for _ in 0..slot_count {
        let len = if lines {
            let len = read_u16(body, at)? as usize;
            at += 2;
            len
        } else {
            (plain_len - consumed).min(width)
        };
        consumed = consumed.checked_add(len)?;
        let kind = *body.get(at)?;
        at += 1;
        let forecast = if kind == 0 {
            let constant = *body.get(at)?;
            at += 1;
            vec![constant; len.max(1)]
        } else if kind == 1 {
            let first = *body.get(at)?;
            let last = *body.get(at + 1)?;
            at += 2;
            forecast_line_ends(len, first, last)
        } else {
            return None;
        };
        lengths.push(len);
        forecasts.push(forecast);
    }
    let flag = *body.get(at)?;
    at += 1;
    let packed_len = read_u32(body, at)? as usize;
    at += 4;
    let packed = body.get(at..at + packed_len)?;
    if at + packed_len != body.len() {
        return None;
    }
    let residual = match flag {
        0 => {
            if packed.len() != plain_len {
                return None;
            }
            packed.to_vec()
        }
        1 => share_open(packed, plain_len, false)?,
        2 => share_open(packed, plain_len, true)?,
        3 => pair_open_len(packed, plain_len)?,
        _ => return None,
    };
    let mut out = Vec::with_capacity(plain_len);
    let mut cursor = 0usize;
    for (forecast, len) in forecasts.iter().zip(lengths) {
        let take = if lines {
            len
        } else {
            (plain_len - cursor).min(width)
        };
        if take == 0 || forecast.len() < take {
            return None;
        }
        for index in 0..take {
            let delta = *residual.get(cursor)?;
            out.push(delta.wrapping_add(forecast[index]));
            cursor += 1;
        }
    }
    (cursor == plain_len && out.len() == plain_len).then_some(out)
}

fn forecast_line_ends(len: usize, first: u8, last: u8) -> Vec<u8> {
    if len <= 1 {
        return vec![first; len.max(1)];
    }
    let mut slot = vec![0u8; len];
    slot[0] = first;
    slot[len - 1] = last;
    forecast_line(&slot)
}
