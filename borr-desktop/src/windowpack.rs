//! Sliding-window pack. A match is a distance and a length; everything else is a
//! literal. The next choice depends on whether the previous symbols were
//! literals or matches, and each choice is written by a range coder whose
//! probabilities move with the bits already seen.

const WINDOW: usize = 1 << 24;
const HASH_BITS: usize = 18;
const HASH_SIZE: usize = 1 << HASH_BITS;
const CHAIN: usize = 128;
const MIN_MATCH: usize = 4;
const MAX_MATCH: usize = 273;
const POS_STATES: usize = 4;

thread_local! {
    static PACK_CACHE: std::cell::RefCell<std::collections::HashMap<(u8, u64, usize), Vec<u8>>> =
        std::cell::RefCell::new(std::collections::HashMap::new());
    static MATCH_INDEX: std::cell::RefCell<MatchIndex> =
        std::cell::RefCell::new(MatchIndex::new());
}

pub(crate) fn reset_pack_cache() {
    PACK_CACHE.with(|cache| cache.borrow_mut().clear());
}

pub(crate) fn reset_match_index() {
    MATCH_INDEX.with(|slot| *slot.borrow_mut() = MatchIndex::new());
}

#[derive(Clone, Copy)]
pub(crate) struct MatchHit {
    pub layer: u8,
    pub pos: u32,
    pub len: u16,
    pub dist: u32,
}

struct MatchIndex {
    tables: std::collections::HashMap<(u64, usize), std::sync::Arc<MatchTable>>,
    hits: Vec<MatchHit>,
}

impl MatchIndex {
    fn new() -> Self {
        Self {
            tables: std::collections::HashMap::new(),
            hits: Vec::new(),
        }
    }
}

fn stream_hash(data: &[u8]) -> (u64, usize) {
    let mut hash = 0xcbf29ce484222325u64;
    for &byte in data {
        hash ^= byte as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    (hash, data.len())
}

fn stream_key(kind: u8, data: &[u8]) -> (u8, u64, usize) {
    let mut hash = 0xcbf29ce484222325u64;
    for &byte in data {
        hash ^= byte as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    (kind, hash, data.len())
}

fn cached_pack(kind: u8, data: &[u8], build: impl FnOnce() -> Vec<u8>) -> Vec<u8> {
    let key = stream_key(kind, data);
    if let Some(hit) = PACK_CACHE.with(|cache| cache.borrow().get(&key).cloned()) {
        return hit;
    }
    let built = build();
    PACK_CACHE.with(|cache| {
        cache.borrow_mut().insert(key, built.clone());
    });
    built
}

struct MatchTable {
    start: Vec<u32>,
    items: Vec<(u16, u32)>,
}

impl MatchTable {
    fn at(&self, pos: usize) -> &[(u16, u32)] {
        let from = self.start[pos] as usize;
        let to = self.start[pos + 1] as usize;
        &self.items[from..to]
    }
}

struct Writer {
    low: u32,
    high: u32,
    out: Vec<u8>,
}

impl Writer {
    fn new() -> Self {
        Self { low: 0, high: 0xFFFF_FFFF, out: Vec::new() }
    }

    fn bit(&mut self, prob: &mut u16, bit: u32) {
        let p0 = ((*prob as u32) << 1).clamp(1, 4095);
        let span = self.high as u64 - self.low as u64;
        let mid = self.low + ((span >> 12) * p0 as u64) as u32;
        if bit == 0 {
            self.high = mid;
            *prob = prob.saturating_add((2048 - *prob) >> 5);
        } else {
            self.low = mid.saturating_add(1);
            *prob = prob.saturating_sub(*prob >> 5);
        }
        while (self.low ^ self.high) & 0xFF00_0000 == 0 {
            self.out.push((self.high >> 24) as u8);
            self.low <<= 8;
            self.high = (self.high << 8) | 0xFF;
        }
    }

    fn direct(&mut self, bit: u32) {
        let span = self.high as u64 - self.low as u64;
        let mid = self.low + (span >> 1) as u32;
        if bit == 0 {
            self.high = mid;
        } else {
            self.low = mid.saturating_add(1);
        }
        while (self.low ^ self.high) & 0xFF00_0000 == 0 {
            self.out.push((self.high >> 24) as u8);
            self.low <<= 8;
            self.high = (self.high << 8) | 0xFF;
        }
    }

    fn finish(mut self) -> Vec<u8> {
        for _ in 0..4 {
            self.out.push((self.high >> 24) as u8);
            self.high <<= 8;
        }
        self.out
    }
}

struct Reader<'a> {
    low: u32,
    high: u32,
    code: u32,
    data: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    fn new(data: &'a [u8]) -> Self {
        let mut reader = Self { low: 0, high: 0xFFFF_FFFF, code: 0, data, pos: 0 };
        for _ in 0..4 {
            reader.code = (reader.code << 8) | reader.pull() as u32;
        }
        reader
    }

    fn pull(&mut self) -> u8 {
        if self.pos < self.data.len() {
            let byte = self.data[self.pos];
            self.pos += 1;
            byte
        } else {
            0
        }
    }

    fn bit(&mut self, prob: &mut u16) -> u32 {
        let p0 = ((*prob as u32) << 1).clamp(1, 4095);
        let span = self.high as u64 - self.low as u64;
        let mid = self.low + ((span >> 12) * p0 as u64) as u32;
        let bit = if self.code <= mid { 0 } else { 1 };
        if bit == 0 {
            self.high = mid;
            *prob = prob.saturating_add((2048 - *prob) >> 5);
        } else {
            self.low = mid.saturating_add(1);
            *prob = prob.saturating_sub(*prob >> 5);
        }
        while (self.low ^ self.high) & 0xFF00_0000 == 0 {
            self.low <<= 8;
            self.high = (self.high << 8) | 0xFF;
            self.code = (self.code << 8) | self.pull() as u32;
        }
        bit
    }

    fn direct(&mut self) -> u32 {
        let span = self.high as u64 - self.low as u64;
        let mid = self.low + (span >> 1) as u32;
        let bit = if self.code <= mid { 0 } else { 1 };
        if bit == 0 {
            self.high = mid;
        } else {
            self.low = mid.saturating_add(1);
        }
        while (self.low ^ self.high) & 0xFF00_0000 == 0 {
            self.low <<= 8;
            self.high = (self.high << 8) | 0xFF;
            self.code = (self.code << 8) | self.pull() as u32;
        }
        bit
    }
}

struct Model {
    is_match: [[u16; POS_STATES]; 12],
    is_rep: [u16; 12],
    is_rep_g0: [u16; 12],
    is_rep_g1: [u16; 12],
    is_rep_g2: [u16; 12],
    is_rep0_long: [[u16; POS_STATES]; 12],
    literal: Vec<u16>,
    len_choice: u16,
    len_choice2: u16,
    len_low: [[u16; 8]; POS_STATES],
    len_mid: [[u16; 8]; POS_STATES],
    len_high: [u16; 256],
    rep_choice: u16,
    rep_choice2: u16,
    rep_low: [[u16; 8]; POS_STATES],
    rep_mid: [[u16; 8]; POS_STATES],
    rep_high: [u16; 256],
    pos_slot: [[u16; 64]; 4],
    pos_short: [u16; 256],
    align: [u16; 16],
}

impl Model {
    fn new() -> Self {
        Self {
            is_match: [[1024; POS_STATES]; 12],
            is_rep: [1024; 12],
            is_rep_g0: [1024; 12],
            is_rep_g1: [1024; 12],
            is_rep_g2: [1024; 12],
            is_rep0_long: [[1024; POS_STATES]; 12],
            literal: vec![1024; 256 * 0x300],
            len_choice: 1024,
            len_choice2: 1024,
            len_low: [[1024; 8]; POS_STATES],
            len_mid: [[1024; 8]; POS_STATES],
            len_high: [1024; 256],
            rep_choice: 1024,
            rep_choice2: 1024,
            rep_low: [[1024; 8]; POS_STATES],
            rep_mid: [[1024; 8]; POS_STATES],
            rep_high: [1024; 256],
            pos_slot: [[1024; 64]; 4],
            pos_short: [1024; 256],
            align: [1024; 16],
        }
    }

    fn lit(&mut self, prev: u8, index: usize) -> &mut u16 {
        &mut self.literal[prev as usize * 0x300 + index]
    }
}

fn put_tree(w: &mut Writer, probs: &mut [u16], bits: u32, value: u32) {
    let mut node = 1usize;
    for shift in (0..bits).rev() {
        let bit = (value >> shift) & 1;
        w.bit(&mut probs[node], bit);
        node = (node << 1) | bit as usize;
    }
}

fn get_tree(r: &mut Reader, probs: &mut [u16], bits: u32) -> u32 {
    let mut node = 1usize;
    for _ in 0..bits {
        let bit = r.bit(&mut probs[node]);
        node = (node << 1) | bit as usize;
    }
    node as u32 - (1 << bits)
}

fn put_literal(w: &mut Writer, model: &mut Model, prev: u8, byte: u8, matched: Option<u8>) {
    if let Some(mut match_byte) = matched {
        let mut symbol = 1usize;
        let mut offs = 0x100usize;
        for shift in (0..8).rev() {
            let match_bit = (match_byte >> 7) as usize;
            match_byte <<= 1;
            let bit = ((byte >> shift) & 1) as u32;
            let index = offs + (match_bit << 8) + symbol;
            w.bit(model.lit(prev, index), bit);
            symbol = (symbol << 1) | bit as usize;
            if match_bit != bit as usize {
                for rest in (0..shift).rev() {
                    let bit = ((byte >> rest) & 1) as u32;
                    w.bit(model.lit(prev, symbol), bit);
                    symbol = (symbol << 1) | bit as usize;
                }
                return;
            }
        }
        return;
    }
    let mut symbol = 1usize;
    for shift in (0..8).rev() {
        let bit = ((byte >> shift) & 1) as u32;
        w.bit(model.lit(prev, symbol), bit);
        symbol = (symbol << 1) | bit as usize;
    }
}

fn get_literal(r: &mut Reader, model: &mut Model, prev: u8, matched: Option<u8>) -> u8 {
    if let Some(mut match_byte) = matched {
        let mut symbol = 1usize;
        let mut offs = 0x100usize;
        for _ in 0..8 {
            let match_bit = (match_byte >> 7) as usize;
            match_byte <<= 1;
            let index = offs + (match_bit << 8) + symbol;
            let bit = r.bit(model.lit(prev, index));
            symbol = (symbol << 1) | bit as usize;
            if match_bit != bit as usize {
                while symbol < 0x100 {
                    let bit = r.bit(model.lit(prev, symbol));
                    symbol = (symbol << 1) | bit as usize;
                }
                break;
            }
        }
        return symbol as u8;
    }
    let mut symbol = 1usize;
    while symbol < 0x100 {
        let bit = r.bit(model.lit(prev, symbol));
        symbol = (symbol << 1) | bit as usize;
    }
    symbol as u8
}

fn put_len(w: &mut Writer, choice: &mut u16, choice2: &mut u16, low: &mut [[u16; 8]; POS_STATES], mid: &mut [[u16; 8]; POS_STATES], high: &mut [u16; 256], pos_state: usize, len: usize) {
    let value = (len - MIN_MATCH) as u32;
    if value < 8 {
        w.bit(choice, 0);
        put_tree(w, &mut low[pos_state], 3, value);
    } else if value < 16 {
        w.bit(choice, 1);
        w.bit(choice2, 0);
        put_tree(w, &mut mid[pos_state], 3, value - 8);
    } else {
        w.bit(choice, 1);
        w.bit(choice2, 1);
        put_tree(w, high, 8, value - 16);
    }
}

fn get_len(r: &mut Reader, choice: &mut u16, choice2: &mut u16, low: &mut [[u16; 8]; POS_STATES], mid: &mut [[u16; 8]; POS_STATES], high: &mut [u16; 256], pos_state: usize) -> usize {
    if r.bit(choice) == 0 {
        MIN_MATCH + get_tree(r, &mut low[pos_state], 3) as usize
    } else if r.bit(choice2) == 0 {
        MIN_MATCH + 8 + get_tree(r, &mut mid[pos_state], 3) as usize
    } else {
        MIN_MATCH + 16 + get_tree(r, high, 8) as usize
    }
}

fn slot_of(dist: u32) -> u32 {
    if dist < 4 {
        return dist;
    }
    let bits = 31 - dist.leading_zeros();
    (bits << 1) + ((dist >> (bits - 1)) & 1)
}

fn put_dist(w: &mut Writer, model: &mut Model, len: usize, dist: u32) {
    let slot = slot_of(dist);
    let len_state = (len - MIN_MATCH).min(3);
    put_tree(w, &mut model.pos_slot[len_state], 6, slot);
    if slot < 4 {
        return;
    }
    let footer = (slot >> 1) - 1;
    let base = (2 | (slot & 1)) << footer;
    let low = dist - base;
    if slot < 14 {
        let mut node = 1usize;
        let start = slot_base_index(slot);
        for shift in (0..footer).rev() {
            let bit = (low >> shift) & 1;
            w.bit(&mut model.pos_short[start + node], bit);
            node = (node << 1) | bit as usize;
        }
    } else {
        for shift in (4..footer).rev() {
            w.direct((low >> shift) & 1);
        }
        put_tree(w, &mut model.align, 4, low & 15);
    }
}

fn slot_base_index(slot: u32) -> usize {
    // slots 4..13 use short trees whose total node count is 115
    let mut index = 0usize;
    let mut s = 4u32;
    while s < slot {
        let footer = (s >> 1) - 1;
        index += 1 << (footer + 1);
        s += 1;
    }
    index
}

fn get_dist(r: &mut Reader, model: &mut Model, len: usize) -> Option<u32> {
    let len_state = (len - MIN_MATCH).min(3);
    let slot = get_tree(r, &mut model.pos_slot[len_state], 6);
    if slot < 4 {
        return Some(slot);
    }
    if slot > 63 {
        return None;
    }
    let footer = (slot >> 1) - 1;
    let mut low = 0u32;
    if slot < 14 {
        let start = slot_base_index(slot);
        let mut node = 1usize;
        for _ in 0..footer {
            let bit = r.bit(&mut model.pos_short[start + node]);
            node = (node << 1) | bit as usize;
            low = (low << 1) | bit;
        }
    } else {
        if footer < 4 {
            return None;
        }
        for _ in 4..footer {
            low = (low << 1) | r.direct();
        }
        low = (low << 4) | get_tree(r, &mut model.align, 4);
    }
    let base = (2 | (slot & 1)) << footer;
    Some(base + low)
}

fn hash_at(data: &[u8], pos: usize) -> usize {
    if pos + 2 >= data.len() {
        return 0;
    }
    let value = data[pos] as u32 | ((data[pos + 1] as u32) << 8) | ((data[pos + 2] as u32) << 16);
    (value.wrapping_mul(0x1E35_A7BD) >> (32 - HASH_BITS)) as usize
}

fn first_diff_u32(left: u32, right: u32) -> usize {
    ((left ^ right).trailing_zeros() / 8) as usize
}

fn first_diff_u64(left: u64, right: u64) -> usize {
    ((left ^ right).trailing_zeros() / 8) as usize
}

fn load_u32(data: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(data[at..at + 4].try_into().unwrap())
}

fn load_u64(data: &[u8], at: usize) -> u64 {
    u64::from_le_bytes(data[at..at + 8].try_into().unwrap())
}

#[inline(always)]
fn load_u64_ready(data: &[u8], at: usize) -> u64 {
    unsafe { (data.as_ptr().add(at) as *const u64).read_unaligned() }
}

fn match_len_from(data: &[u8], earlier: usize, pos: usize, mut len: usize, max_len: usize) -> usize {
    let max_len = max_len
        .min(data.len().saturating_sub(pos))
        .min(data.len().saturating_sub(earlier));
    if len >= max_len {
        return max_len;
    }
    if len == 0 && max_len >= 4 {
        let left = load_u32(data, earlier);
        let right = load_u32(data, pos);
        if left != right {
            return first_diff_u32(left, right);
        }
        len = 4;
        if max_len >= 8 {
            let left = load_u64(data, earlier);
            let right = load_u64(data, pos);
            if left != right {
                return 4 + first_diff_u32((left >> 32) as u32, (right >> 32) as u32);
            }
            len = 8;
        }
    }
    let earlier_ptr = earlier;
    let pos_ptr = pos;
    while len + 8 <= max_len {
        let left = load_u64_ready(data, earlier_ptr + len);
        let right = load_u64_ready(data, pos_ptr + len);
        if left != right {
            return len + first_diff_u64(left, right);
        }
        len += 8;
    }
    while len < max_len && data[earlier_ptr + len] == data[pos_ptr + len] {
        len += 1;
    }
    len
}

fn match_len(data: &[u8], earlier: usize, pos: usize) -> usize {
    match_len_from(data, earlier, pos, 0, MAX_MATCH.min(data.len().saturating_sub(pos)))
}

fn state_literal(state: usize) -> usize {
    if state < 4 {
        0
    } else if state < 10 {
        state - 3
    } else {
        state - 6
    }
}

fn state_match(state: usize) -> usize {
    if state < 7 { 7 } else { 10 }
}

fn state_rep(state: usize) -> usize {
    if state < 7 { 8 } else { 11 }
}

fn state_short(state: usize) -> usize {
    if state < 7 { 9 } else { 11 }
}

#[inline(always)]
fn tick_ns() -> u64 {
    let value: u64;
    unsafe {
        core::arch::asm!(
            "mrs {value}, cntvct_el0",
            value = out(reg) value,
            options(nomem, nostack, preserves_flags)
        );
    }
    value
}

fn hash4(data: &[u8], pos: usize) -> usize {
    let value = data[pos] as u32
        | ((data[pos + 1] as u32) << 8)
        | ((data[pos + 2] as u32) << 16)
        | ((data[pos + 3] as u32) << 24);
    (value.wrapping_mul(0x1E35_A7BD) >> (32 - HASH_BITS)) as usize
}

fn hash8(word: u64) -> usize {
    (word.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> (64 - HASH_BITS)) as usize
}

fn canto_chain(data: &[u8], layer: u8, hits: &mut Vec<MatchHit>) -> MatchTable {
    canto_span(data, 0, data.len(), layer, hits)
}

fn canto_span(data: &[u8], base: usize, len: usize, layer: u8, hits: &mut Vec<MatchHit>) -> MatchTable {
    let n = data.len();
    let end = base + len;
    let mut head = vec![u32::MAX; HASH_SIZE];
    let mut son = vec![u32::MAX; n.max(1) * 2];
    let mut start = vec![0u32; len + 1];
    let mut items = Vec::with_capacity(len.max(8));
    let mut filled = 0u32;
    for local in 0..len {
        let pos = base + local;
        start[local] = filled;
        if local + 3 >= len {
            continue;
        }
        let key = hash4(data, pos);
        let mut cur = head[key];
        head[key] = pos as u32;
        let window_limit = pos.saturating_sub(WINDOW) as u32;
        let limit = window_limit.max(base as u32);
        let mut ptr0 = pos * 2;
        let mut ptr1 = pos * 2 + 1;
        let mut len0 = 0usize;
        let mut len1 = 0usize;
        let mut best_len = 0usize;
        let mut best_dist = 0u32;
        let max_len = MAX_MATCH.min(end - pos);
        for _ in 0..CHAIN {
            if cur == u32::MAX || cur < limit {
                break;
            }
            let earlier = cur as usize;
            let pair = earlier * 2;
            let mut match_n = len0.min(len1);
            match_n = match_len_from(data, earlier, pos, match_n, max_len);
            if match_n > best_len && match_n >= MIN_MATCH {
                best_len = match_n;
                best_dist = (pos - earlier) as u32;
                items.push((match_n as u16, best_dist));
                filled += 1;
            }
            if match_n == max_len {
                son[ptr0] = son[pair];
                son[ptr1] = son[pair + 1];
                cur = u32::MAX;
                break;
            }
            if earlier + match_n < n && data[earlier + match_n] < data[pos + match_n] {
                son[ptr0] = cur;
                ptr0 = pair + 1;
                cur = son[ptr0];
                len0 = match_n;
            } else {
                son[ptr1] = cur;
                ptr1 = pair;
                cur = son[ptr1];
                len1 = match_n;
            }
        }
        if cur == u32::MAX || best_len < max_len {
            son[ptr0] = u32::MAX;
            son[ptr1] = u32::MAX;
        }
        if best_len >= MIN_MATCH {
            hits.push(MatchHit {
                layer,
                pos: local as u32,
                len: best_len as u16,
                dist: best_dist,
            });
        }
    }
    start[len] = filled;
    MatchTable { start, items }
}

fn index_streams(streams: &[(u8, &[u8])]) -> Vec<((u64, usize), MatchTable, Vec<MatchHit>)> {
    if streams.is_empty() {
        return Vec::new();
    }
    let workers = std::thread::available_parallelism()
        .map(|count| count.get())
        .unwrap_or(4)
        .min(streams.len())
        .max(1);
    if workers == 1 {
        return streams
            .iter()
            .map(|(layer, data)| {
                let mut hits = Vec::new();
                let table = canto_chain(data, *layer, &mut hits);
                (stream_hash(data), table, hits)
            })
            .collect();
    }
    let chunk = streams.len().div_ceil(workers);
    std::thread::scope(|scope| {
        let mut handles = Vec::new();
        for part in streams.chunks(chunk) {
            handles.push(scope.spawn(move || {
                part.iter()
                    .map(|(layer, data)| {
                        let mut hits = Vec::new();
                        let table = canto_chain(data, *layer, &mut hits);
                        (stream_hash(data), table, hits)
                    })
                    .collect::<Vec<_>>()
            }));
        }
        handles
            .into_iter()
            .flat_map(|handle| handle.join().unwrap_or_default())
            .collect()
    })
}

pub(crate) fn build_match_index(streams: &[(u8, Vec<u8>)]) {
    let _timer = crate::codec::FnTimer::start(
        &crate::codec::FN_CANTO_NS,
        &crate::codec::FN_CANTO_N,
    );
    let mut unique: Vec<(u8, &[u8])> = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for (layer, data) in streams {
        if data.len() < MIN_MATCH {
            continue;
        }
        let key = stream_hash(data);
        if seen.insert(key) {
            unique.push((*layer, data.as_slice()));
        }
    }
    let built = index_streams(&unique);
    MATCH_INDEX.with(|slot| {
        let mut index = slot.borrow_mut();
        for (key, table, hits) in built {
            index.tables.insert(key, std::sync::Arc::new(table));
            index.hits.extend(hits);
        }
    });
}

fn table_for(data: &[u8]) -> std::sync::Arc<MatchTable> {
    let key = stream_hash(data);
    if let Some(hit) = MATCH_INDEX.with(|slot| slot.borrow().tables.get(&key).cloned()) {
        return hit;
    }
    let _timer = crate::codec::FnTimer::start(
        &crate::codec::FN_CANTO_NS,
        &crate::codec::FN_CANTO_N,
    );
    let mut hits = Vec::new();
    let table = std::sync::Arc::new(canto_chain(data, 255, &mut hits));
    MATCH_INDEX.with(|slot| {
        let mut index = slot.borrow_mut();
        index.tables.insert(key, table.clone());
        index.hits.extend(hits);
    });
    table
}

pub(crate) fn match_hit_count() -> usize {
    MATCH_INDEX.with(|slot| {
        let index = slot.borrow();
        let mut layers = 0u32;
        for hit in &index.hits {
            layers |= 1u32 << (hit.layer.min(31));
            let _ = (hit.pos, hit.len, hit.dist);
        }
        let _ = layers;
        index.hits.len()
    })
}

fn len_bits(len: usize) -> u32 {
    let value = len - MIN_MATCH;
    if value < 8 {
        4
    } else if value < 16 {
        5
    } else {
        10
    }
}

fn dist_bits(dist: u32) -> u32 {
    let slot = slot_of(dist.saturating_sub(1));
    if slot < 4 {
        6
    } else if slot < 14 {
        6 + ((slot >> 1) - 1)
    } else {
        6 + ((slot >> 1) - 1 - 4) + 4
    }
}

fn choose_path(data: &[u8], found: &MatchTable, base: usize) -> (Vec<u16>, Vec<u32>) {
    let n = data.len();
    let mut cost = vec![u32::MAX; n + 1];
    let mut choice = vec![1u16; n];
    let mut dist_at = vec![0u32; n];
    cost[n] = 0;
    for pos in (0..n).rev() {
        let mut best = 104 + cost[pos + 1];
        let mut pick = 1u16;
        let mut pick_dist = 0u32;
        let mut prev_len = MIN_MATCH - 1;
        for &(cand_len, cand_dist) in found.at(base + pos) {
            let start = (prev_len + 1).max(MIN_MATCH);
            let end = cand_len as usize;
            for len in start..=end {
                let price = 16 * (2 + len_bits(len) + dist_bits(cand_dist));
                let total = price + cost[pos + len];
                if total < best {
                    best = total;
                    pick = len as u16;
                    pick_dist = cand_dist;
                }
            }
            prev_len = end;
        }
        cost[pos] = best;
        choice[pos] = pick;
        dist_at[pos] = pick_dist;
    }
    (choice, dist_at)
}

// Common English words sit in front of the file so the first repeats can
// point at this book. The decoder starts from the same bytes.
const WORD_BOOK: &[u8] = b" the of and to a in that is was he for it with as his on be at by this had not are but from or have an they which one you were her all she there would their we him been has when who will more no if out so said what up its about into than them can only other new some could time these two may then do first any my now such like our over man me even most made after also did many before must through back years where much your way well down should because each just those people how too little state good very make world still own see men work long get here between both life being under never day same another know while last might us great old year off come since against go came right used take three   ";

fn book_bytes() -> &'static [u8] {
    WORD_BOOK
}

pub(crate) fn pack(data: &[u8]) -> Vec<u8> {
    cached_pack(0, data, || dante(data, &[]))
}

fn dante(data: &[u8], book: &[u8]) -> Vec<u8> {
    let _timer = crate::codec::FnTimer::start(
        &crate::codec::FN_DANTE_NS,
        &crate::codec::FN_DANTE_N,
    );
    let n = data.len();
    let mut buf = Vec::with_capacity(book.len() + n);
    buf.extend_from_slice(book);
    buf.extend_from_slice(data);
    let found = table_for(&buf);
    dante_found(data, book, &buf, &found)
}

fn dante_found(data: &[u8], book: &[u8], buf: &[u8], found: &MatchTable) -> Vec<u8> {
    let n = data.len();
    let (choice, dists) = choose_path(data, found, book.len());
    let mut model = Model::new();
    let mut writer = Writer::new();
    let mut state = 0usize;
    let mut reps = [1u32, 1, 1, 1];
    let mut pos = 0usize;
    let base = book.len();

    while pos < n {
        let cpos = base + pos;
        let pos_state = cpos & (POS_STATES - 1);
        let mut best_len = choice[pos] as usize;
        let mut best_dist = if best_len >= MIN_MATCH { dists[pos] } else { 0 };
        if best_len >= MIN_MATCH && (best_dist == 0 || best_dist as usize > cpos) {
            best_len = 1;
        }
        let mut best_rep: Option<usize> = None;
        if best_len >= MIN_MATCH {
            for (index, dist) in reps.iter().enumerate() {
                let dist = *dist as usize;
                if dist <= cpos {
                    let len = match_len(&buf, cpos - dist, cpos);
                    if len >= best_len {
                        best_len = len.min(MAX_MATCH);
                        best_dist = dist as u32;
                        best_rep = Some(index);
                    }
                }
            }
        }

        let prev = if cpos == 0 { 0 } else { buf[cpos - 1] };
        if best_len < MIN_MATCH {
            writer.bit(&mut model.is_match[state][pos_state], 0);
            let matched = if state >= 7 && cpos >= reps[0] as usize {
                Some(buf[cpos - reps[0] as usize])
            } else {
                None
            };
            put_literal(&mut writer, &mut model, prev, buf[cpos], matched);
            state = state_literal(state);
            pos += 1;
            continue;
        }

        writer.bit(&mut model.is_match[state][pos_state], 1);
        if let Some(index) = best_rep {
            writer.bit(&mut model.is_rep[state], 1);
            if index == 0 {
                writer.bit(&mut model.is_rep_g0[state], 0);
                writer.bit(&mut model.is_rep0_long[state][pos_state], 1);
            } else {
                writer.bit(&mut model.is_rep_g0[state], 1);
                if index == 1 {
                    writer.bit(&mut model.is_rep_g1[state], 0);
                } else {
                    writer.bit(&mut model.is_rep_g1[state], 1);
                    writer.bit(&mut model.is_rep_g2[state], if index == 2 { 0 } else { 1 });
                }
                let dist = reps[index];
                for slot in (1..=index).rev() {
                    reps[slot] = reps[slot - 1];
                }
                reps[0] = dist;
            }
            put_len(
                &mut writer,
                &mut model.rep_choice,
                &mut model.rep_choice2,
                &mut model.rep_low,
                &mut model.rep_mid,
                &mut model.rep_high,
                pos_state,
                best_len,
            );
            state = state_rep(state);
        } else {
            writer.bit(&mut model.is_rep[state], 0);
            put_len(
                &mut writer,
                &mut model.len_choice,
                &mut model.len_choice2,
                &mut model.len_low,
                &mut model.len_mid,
                &mut model.len_high,
                pos_state,
                best_len,
            );
            put_dist(&mut writer, &mut model, best_len, best_dist - 1);
            reps = [best_dist, reps[0], reps[1], reps[2]];
            state = state_match(state);
        }
        pos += best_len;
    }

    let bits = writer.finish();
    let mut out = Vec::with_capacity(16 + bits.len());
    out.extend_from_slice(if book.is_empty() { b"KAB1" } else { b"KAB2" });
    out.extend_from_slice(&(n as u32).to_le_bytes());
    out.extend_from_slice(&(WINDOW as u32).to_le_bytes());
    out.extend_from_slice(&(bits.len() as u32).to_le_bytes());
    out.extend_from_slice(&bits);
    out
}

pub(crate) fn open(payload: &[u8]) -> Option<Vec<u8>> {
    if payload.len() < 16 {
        return None;
    }
    let book = if &payload[..4] == b"KAB1" {
        &[][..]
    } else if &payload[..4] == b"KAB2" {
        book_bytes()
    } else {
        return None;
    };
    let n = u32::from_le_bytes(payload[4..8].try_into().ok()?) as usize;
    let window = u32::from_le_bytes(payload[8..12].try_into().ok()?) as usize;
    let bit_len = u32::from_le_bytes(payload[12..16].try_into().ok()?) as usize;
    if n > 64 * 1024 * 1024 || window == 0 || 16 + bit_len > payload.len() {
        return None;
    }
    let mut reader = Reader::new(&payload[16..16 + bit_len]);
    let mut model = Model::new();
    let mut out = Vec::with_capacity(book.len() + n);
    out.extend_from_slice(book);
    let mut state = 0usize;
    let mut reps = [1u32, 1, 1, 1];
    let target = book.len() + n;
    while out.len() < target {
        let pos = out.len();
        let pos_state = pos & (POS_STATES - 1);
        let prev = if pos == 0 { 0 } else { out[pos - 1] };
        if reader.bit(&mut model.is_match[state][pos_state]) == 0 {
            let matched = if state >= 7 && pos >= reps[0] as usize {
                Some(out[pos - reps[0] as usize])
            } else {
                None
            };
            let byte = get_literal(&mut reader, &mut model, prev, matched);
            out.push(byte);
            state = state_literal(state);
            continue;
        }
        let len;
        if reader.bit(&mut model.is_rep[state]) == 1 {
            let index = if reader.bit(&mut model.is_rep_g0[state]) == 0 {
                if reader.bit(&mut model.is_rep0_long[state][pos_state]) == 0 {
                    let dist = reps[0] as usize;
                    if dist == 0 || dist > out.len() {
                        return None;
                    }
                    out.push(out[out.len() - dist]);
                    state = state_short(state);
                    continue;
                }
                0
            } else if reader.bit(&mut model.is_rep_g1[state]) == 0 {
                1
            } else if reader.bit(&mut model.is_rep_g2[state]) == 0 {
                2
            } else {
                3
            };
            if index > 0 {
                let dist = reps[index];
                for slot in (1..=index).rev() {
                    reps[slot] = reps[slot - 1];
                }
                reps[0] = dist;
            }
            len = get_len(
                &mut reader,
                &mut model.rep_choice,
                &mut model.rep_choice2,
                &mut model.rep_low,
                &mut model.rep_mid,
                &mut model.rep_high,
                pos_state,
            );
            state = state_rep(state);
        } else {
            len = get_len(
                &mut reader,
                &mut model.len_choice,
                &mut model.len_choice2,
                &mut model.len_low,
                &mut model.len_mid,
                &mut model.len_high,
                pos_state,
            );
            let dist = get_dist(&mut reader, &mut model, len)? + 1;
            if dist as usize > window {
                return None;
            }
            reps = [dist, reps[0], reps[1], reps[2]];
            state = state_match(state);
        }
        let dist = reps[0] as usize;
        if len < MIN_MATCH || dist == 0 || dist > out.len() || out.len() + len > target {
            return None;
        }
        for _ in 0..len {
            let byte = out[out.len() - dist];
            out.push(byte);
        }
    }
    if out.len() != target {
        return None;
    }
    Some(out[book.len()..].to_vec())
}

const COORD_CHAIN: usize = 64;
const COORD_MAX: usize = 1024;

fn bits_for_pos(pos: usize) -> u32 {
    if pos == 0 {
        0
    } else {
        32 - (pos as u32).leading_zeros()
    }
}

fn gamma_bits(value: u32) -> u32 {
    let bits = 32 - value.max(1).leading_zeros();
    bits * 2 - 1
}

fn put_gamma(w: &mut Writer, value: u32) {
    let value = value.max(1);
    let bits = 32 - value.leading_zeros();
    for _ in 1..bits {
        w.direct(0);
    }
    for shift in (0..bits).rev() {
        w.direct((value >> shift) & 1);
    }
}

fn get_gamma(r: &mut Reader) -> Option<u32> {
    let mut bits = 1u32;
    while bits <= 31 {
        if r.direct() == 1 {
            let mut value = 1u32;
            for _ in 1..bits {
                value = (value << 1) | r.direct();
            }
            return Some(value);
        }
        bits += 1;
    }
    None
}

fn put_fixed(w: &mut Writer, bits: u32, value: u32) {
    for shift in (0..bits).rev() {
        w.direct((value >> shift) & 1);
    }
}

fn get_fixed(r: &mut Reader, bits: u32) -> u32 {
    let mut value = 0u32;
    for _ in 0..bits {
        value = (value << 1) | r.direct();
    }
    value
}

fn put_coord_literal(w: &mut Writer, model: &mut Model, prev: u8, byte: u8) {
    put_literal(w, model, prev, byte, None);
}

fn get_coord_literal(r: &mut Reader, model: &mut Model, prev: u8) -> u8 {
    get_literal(r, model, prev, None)
}

fn run_len_at(data: &[u8], pos: usize) -> usize {
    if pos >= data.len() {
        return 0;
    }
    let byte = data[pos];
    let mut len = 1usize;
    while pos + len < data.len() && data[pos + len] == byte && len < COORD_MAX {
        len += 1;
    }
    len
}

fn hash2(data: &[u8], pos: usize) -> usize {
    data[pos] as usize | ((data[pos + 1] as usize) << 8)
}

fn terza_rima(
    data: &[u8],
    pos: usize,
    head: &[u32],
    prev: &[u32],
) -> (usize, usize) {
    if pos + 1 >= data.len() {
        return (0, 0);
    }
    let key = hash2(data, pos);
    let limit = pos.saturating_sub(WINDOW);
    let max_len = COORD_MAX.min(data.len() - pos);
    let mut best_len = 0usize;
    let mut best_at = 0usize;
    let mut cur = head[key];
    for _ in 0..COORD_CHAIN {
        if cur == u32::MAX {
            break;
        }
        let earlier = cur as usize;
        if earlier < limit || earlier >= pos {
            break;
        }
        let mut len = 0usize;
        while len < max_len && data[earlier + len] == data[pos + len] {
            len += 1;
        }
        if len > best_len {
            best_len = len;
            best_at = earlier;
            if len == max_len {
                break;
            }
        }
        cur = prev[earlier];
    }
    (best_len, best_at)
}

fn insert_coord_range(
    data: &[u8],
    from: usize,
    to: usize,
    first: &mut [usize; 256],
    head: &mut [u32],
    prev: &mut [u32],
) {
    for pos in from..to {
        let byte = data[pos] as usize;
        if first[byte] == usize::MAX {
            first[byte] = pos;
        }
        if pos + 1 < data.len() {
            let key = hash2(data, pos);
            prev[pos] = head[key];
            head[key] = pos as u32;
        }
    }
}

fn run_cost(pos: usize, len: usize) -> u32 {
    2 + bits_for_pos(pos) + gamma_bits((len - 1) as u32)
}

fn match_cost(offset: usize, len: usize) -> u32 {
    2 + gamma_bits(offset as u32) + gamma_bits((len - 1) as u32)
}

fn literal_cost(len: usize) -> u32 {
    9 * len as u32
}

pub(crate) fn pack_coord(data: &[u8]) -> Vec<u8> {
    cached_pack(1, data, || pack_coord_raw(data))
}

fn pack_coord_raw(data: &[u8]) -> Vec<u8> {
    let n = data.len();
    let mut first = [usize::MAX; 256];
    let mut head = vec![u32::MAX; 65536];
    let mut prev = vec![u32::MAX; n.max(1)];
    let mut model = Model::new();
    let mut writer = Writer::new();
    let mut pos = 0usize;

    while pos < n {
        let run = run_len_at(data, pos);
        let (matched, match_at) = terza_rima(data, pos, &head, &prev);
        let run_ok = run >= 2 && first[data[pos] as usize] < pos;
        let match_ok = matched >= 2 && match_at < pos;
        let mut take_run = false;
        let mut take_match = false;
        if run_ok || match_ok {
            let run_price = if run_ok { run_cost(pos, run) } else { u32::MAX };
            let match_price = if match_ok {
                match_cost(pos - match_at, matched)
            } else {
                u32::MAX
            };
            let run_gain = run_ok && run_price < literal_cost(run);
            let match_gain = match_ok && match_price < literal_cost(matched);
            if run_gain && match_gain {
                if run_price * (matched as u32) <= match_price * (run as u32) {
                    take_run = run >= matched || run_price <= match_price;
                    take_match = !take_run;
                } else {
                    take_match = true;
                }
            } else if run_gain {
                take_run = true;
            } else if match_gain {
                take_match = true;
            }
            if (take_run || take_match) && pos + 1 < n {
                let next_run = run_len_at(data, pos + 1);
                let (next_match, next_at) = terza_rima(data, pos + 1, &head, &prev);
                let next_run_ok = next_run >= 2 && first[data[pos + 1] as usize] < pos + 1;
                let next_match_ok = next_match >= 2 && next_at < pos + 1;
                let here = if take_run { run } else { matched };
                let next = next_run_ok
                    .then_some(next_run)
                    .into_iter()
                    .chain(next_match_ok.then_some(next_match))
                    .max()
                    .unwrap_or(0);
                if next > here + 1 {
                    take_run = false;
                    take_match = false;
                }
            }
        }

        let prev_byte = if pos == 0 { 0 } else { data[pos - 1] };
        if take_run {
            writer.bit(&mut model.is_rep[0], 1);
            writer.bit(&mut model.is_rep_g0[0], 1);
            let coord = first[data[pos] as usize] as u32;
            put_fixed(&mut writer, bits_for_pos(pos), coord);
            put_gamma(&mut writer, (run - 1) as u32);
            insert_coord_range(data, pos, pos + run, &mut first, &mut head, &mut prev);
            pos += run;
            continue;
        }
        if take_match {
            writer.bit(&mut model.is_rep[0], 1);
            writer.bit(&mut model.is_rep_g0[0], 0);
            put_gamma(&mut writer, (pos - match_at) as u32);
            put_gamma(&mut writer, (matched - 1) as u32);
            insert_coord_range(data, pos, pos + matched, &mut first, &mut head, &mut prev);
            pos += matched;
            continue;
        }

        writer.bit(&mut model.is_rep[0], 0);
        put_coord_literal(&mut writer, &mut model, prev_byte, data[pos]);
        insert_coord_range(data, pos, pos + 1, &mut first, &mut head, &mut prev);
        pos += 1;
    }

    let bits = writer.finish();
    let mut out = Vec::with_capacity(16 + bits.len());
    out.extend_from_slice(b"KAC1");
    out.extend_from_slice(&(n as u32).to_le_bytes());
    out.extend_from_slice(&(WINDOW as u32).to_le_bytes());
    out.extend_from_slice(&(bits.len() as u32).to_le_bytes());
    out.extend_from_slice(&bits);
    out
}

pub(crate) fn open_coord(payload: &[u8]) -> Option<Vec<u8>> {
    if payload.len() < 16 || &payload[..4] != b"KAC1" {
        return None;
    }
    let n = u32::from_le_bytes(payload[4..8].try_into().ok()?) as usize;
    let window = u32::from_le_bytes(payload[8..12].try_into().ok()?) as usize;
    let bit_len = u32::from_le_bytes(payload[12..16].try_into().ok()?) as usize;
    if n > 64 * 1024 * 1024 || window == 0 || 16 + bit_len > payload.len() {
        return None;
    }
    let mut reader = Reader::new(&payload[16..16 + bit_len]);
    let mut model = Model::new();
    let mut first = [usize::MAX; 256];
    let mut out = Vec::with_capacity(n);
    while out.len() < n {
        let pos = out.len();
        if reader.bit(&mut model.is_rep[0]) == 0 {
            let prev = if pos == 0 { 0 } else { out[pos - 1] };
            let byte = get_coord_literal(&mut reader, &mut model, prev);
            if first[byte as usize] == usize::MAX {
                first[byte as usize] = pos;
            }
            out.push(byte);
            continue;
        }
        if reader.bit(&mut model.is_rep_g0[0]) == 1 {
            let bits = bits_for_pos(pos);
            if bits == 0 {
                return None;
            }
            let coord = get_fixed(&mut reader, bits) as usize;
            let len = get_gamma(&mut reader)? as usize + 1;
            if coord >= pos || len < 2 || out.len() + len > n {
                return None;
            }
            let byte = out[coord];
            if first[byte as usize] != coord {
                return None;
            }
            for _ in 0..len {
                if first[byte as usize] == usize::MAX {
                    first[byte as usize] = out.len();
                }
                out.push(byte);
            }
            continue;
        }
        let offset = get_gamma(&mut reader)? as usize;
        let len = get_gamma(&mut reader)? as usize + 1;
        if offset == 0 || offset > pos || offset > window || len < 2 || out.len() + len > n {
            return None;
        }
        for _ in 0..len {
            let byte = out[out.len() - offset];
            if first[byte as usize] == usize::MAX {
                first[byte as usize] = out.len();
            }
            out.push(byte);
        }
    }
    (out.len() == n).then_some(out)
}

fn vector_forecast(prev2: u8, prev: u8) -> u8 {
    let rule = match (prev2, prev) {
        (_, b'q') => b'u',
        (b' ', b't') | (b'\n', b't') | (b'\r', b't') => b'h',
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
        (_, b'\n') | (_, b'\r') => b' ',
        _ => prev,
    };
    if rule != prev {
        return rule;
    }
    prev.wrapping_add(prev.wrapping_sub(prev2))
}

fn prefix_forecast(data: &[u8], pos: usize) -> u8 {
    let prev = if pos == 0 { 0 } else { data[pos - 1] };
    let prev2 = if pos < 2 { 0 } else { data[pos - 2] };
    vector_forecast(prev2, prev)
}

fn vector_source(addr: usize, step: usize, dir: u32, index: usize) -> Option<usize> {
    if step == 0 {
        return Some(addr);
    }
    let delta = step.checked_mul(index)?;
    if dir == 0 {
        addr.checked_add(delta)
    } else {
        addr.checked_sub(delta)
    }
}

fn vector_span(data: &[u8], pos: usize, addr: usize, step: usize, dir: u32, cap: usize) -> usize {
    let mut len = 0usize;
    while len < cap {
        let Some(src) = vector_source(addr, step, dir, len) else {
            break;
        };
        if src >= pos + len || data[src] != data[pos + len] {
            break;
        }
        len += 1;
    }
    len
}

fn find_vector(data: &[u8], pos: usize, first: &[usize; 256], head: &[u32], prev: &[u32]) -> (usize, usize, usize, u32) {
    let n = data.len();
    let cap = COORD_MAX.min(n - pos);
    let mut best_len = 0usize;
    let mut best_addr = 0usize;
    let mut best_step = 1usize;
    let mut best_dir = 0u32;

    let run = run_len_at(data, pos);
    let first_at = first[data[pos] as usize];
    if run >= 2 && first_at < pos {
        best_len = run;
        best_addr = first_at;
        best_step = 0;
        best_dir = 0;
    }

    if pos + 1 < n {
        let (matched, match_at) = terza_rima(data, pos, head, prev);
        if matched > best_len {
            best_len = matched;
            best_addr = match_at;
            best_step = 1;
            best_dir = 0;
        }
        if pos > 0 {
            let back = vector_span(data, pos, pos - 1, 1, 1, cap);
            if back > best_len {
                best_len = back;
                best_addr = pos - 1;
                best_step = 1;
                best_dir = 1;
            }
        }
    }

    (best_len, best_addr, best_step, best_dir)
}

fn put_vector(w: &mut Writer, pos: usize, addr: usize, len: usize, step: usize, dir: u32) {
    put_fixed(w, bits_for_pos(pos), addr as u32);
    put_gamma(w, (len - 1) as u32);
    put_gamma(w, (step + 1) as u32);
    w.direct(dir);
}

fn get_vector(r: &mut Reader, pos: usize) -> Option<(usize, usize, usize, u32)> {
    let bits = bits_for_pos(pos);
    if bits == 0 {
        return None;
    }
    let addr = get_fixed(r, bits) as usize;
    let len = get_gamma(r)? as usize + 1;
    let step = get_gamma(r)? as usize - 1;
    let dir = r.direct();
    Some((addr, len, step, dir))
}

pub(crate) fn pack_vector(data: &[u8]) -> Vec<u8> {
    cached_pack(2, data, || pack_vector_raw(data))
}

fn pack_vector_raw(data: &[u8]) -> Vec<u8> {
    let n = data.len();
    let mut first = [usize::MAX; 256];
    let mut head = vec![u32::MAX; 65536];
    let mut prev = vec![u32::MAX; n.max(1)];
    let mut model = Model::new();
    let mut writer = Writer::new();
    let mut pos = 0usize;

    while pos < n {
        let forecast = prefix_forecast(data, pos);
        if data[pos] == forecast {
            writer.bit(&mut model.is_rep[1], 1);
            insert_coord_range(data, pos, pos + 1, &mut first, &mut head, &mut prev);
            pos += 1;
            continue;
        }
        writer.bit(&mut model.is_rep[1], 0);

        let (len, addr, step, dir) = find_vector(data, pos, &first, &head, &prev);
        let vector_ok = len >= 2 && addr < pos;
        if vector_ok {
            writer.bit(&mut model.is_rep_g0[1], 1);
            put_vector(&mut writer, pos, addr, len, step, dir);
            insert_coord_range(data, pos, pos + len, &mut first, &mut head, &mut prev);
            pos += len;
            continue;
        }

        writer.bit(&mut model.is_rep_g0[1], 0);
        let prev_byte = if pos == 0 { 0 } else { data[pos - 1] };
        put_coord_literal(&mut writer, &mut model, prev_byte, data[pos]);
        insert_coord_range(data, pos, pos + 1, &mut first, &mut head, &mut prev);
        pos += 1;
    }

    let bits = writer.finish();
    let mut out = Vec::with_capacity(16 + bits.len());
    out.extend_from_slice(b"KAV1");
    out.extend_from_slice(&(n as u32).to_le_bytes());
    out.extend_from_slice(&(WINDOW as u32).to_le_bytes());
    out.extend_from_slice(&(bits.len() as u32).to_le_bytes());
    out.extend_from_slice(&bits);
    out
}

pub(crate) fn open_vector(payload: &[u8]) -> Option<Vec<u8>> {
    if payload.len() < 16 || &payload[..4] != b"KAV1" {
        return None;
    }
    let n = u32::from_le_bytes(payload[4..8].try_into().ok()?) as usize;
    let window = u32::from_le_bytes(payload[8..12].try_into().ok()?) as usize;
    let bit_len = u32::from_le_bytes(payload[12..16].try_into().ok()?) as usize;
    if n > 64 * 1024 * 1024 || window == 0 || 16 + bit_len > payload.len() {
        return None;
    }
    let mut reader = Reader::new(&payload[16..16 + bit_len]);
    let mut model = Model::new();
    let mut out = Vec::with_capacity(n);
    while out.len() < n {
        let pos = out.len();
        if reader.bit(&mut model.is_rep[1]) == 1 {
            let prev = if pos == 0 { 0 } else { out[pos - 1] };
            let prev2 = if pos < 2 { 0 } else { out[pos - 2] };
            out.push(vector_forecast(prev2, prev));
            continue;
        }
        if reader.bit(&mut model.is_rep_g0[1]) == 1 {
            let (addr, len, step, dir) = get_vector(&mut reader, pos)?;
            if addr >= pos || len < 2 || out.len() + len > n {
                return None;
            }
            if step > 0 && addr >= window.saturating_add(pos) {
                return None;
            }
            for index in 0..len {
                let src = vector_source(addr, step, dir, index)?;
                if src >= out.len() {
                    return None;
                }
                out.push(out[src]);
            }
            continue;
        }
        let prev = if pos == 0 { 0 } else { out[pos - 1] };
        out.push(get_coord_literal(&mut reader, &mut model, prev));
    }
    (out.len() == n).then_some(out)
}

fn first_pair_match(data: &[u8], pos: usize, first_pair: &[u32]) -> (usize, usize) {
    if pos + 1 >= data.len() {
        return (0, 0);
    }
    let key = hash2(data, pos);
    let earlier = first_pair[key];
    if earlier == u32::MAX {
        return (0, 0);
    }
    let addr = earlier as usize;
    if addr >= pos {
        return (0, 0);
    }
    let cap = COORD_MAX.min(data.len() - pos);
    let mut len = 0usize;
    while len < cap && addr + len < data.len() && data[addr + len] == data[pos + len] {
        len += 1;
    }
    if len >= 2 && data[addr] == data[pos] && data[addr + 1] == data[pos + 1] {
        (len, addr)
    } else {
        (0, 0)
    }
}

fn remember_pair(data: &[u8], pos: usize, first_pair: &mut [u32]) {
    if pos + 1 < data.len() {
        let key = hash2(data, pos);
        if first_pair[key] == u32::MAX {
            first_pair[key] = pos as u32;
        }
    }
}

fn put_shift(w: &mut Writer, pos: usize, addr: usize, len: usize, sequence: u32) {
    put_fixed(w, bits_for_pos(pos), addr as u32);
    put_gamma(w, len as u32);
    w.direct(sequence);
    w.direct(1);
}

fn get_shift(r: &mut Reader, pos: usize) -> Option<(usize, usize, u32)> {
    let bits = bits_for_pos(pos);
    if bits == 0 {
        return None;
    }
    let addr = get_fixed(r, bits) as usize;
    let len = get_gamma(r)? as usize;
    let sequence = r.direct();
    let repeat = r.direct();
    if repeat != 1 || len == 0 {
        return None;
    }
    Some((addr, len, sequence))
}

pub(crate) fn pack_shift(data: &[u8]) -> Vec<u8> {
    cached_pack(3, data, || pack_shift_raw(data))
}

fn pack_shift_raw(data: &[u8]) -> Vec<u8> {
    let n = data.len();
    let mut first = [usize::MAX; 256];
    let mut first_pair = vec![u32::MAX; 65536];
    let mut head = vec![u32::MAX; 65536];
    let mut prev = vec![u32::MAX; n.max(1)];
    let mut model = Model::new();
    let mut writer = Writer::new();
    let mut pos = 0usize;

    while pos < n {
        let byte = data[pos];
        if first[byte as usize] == usize::MAX {
            writer.bit(&mut model.is_rep[2], 0);
            let prev_byte = if pos == 0 { 0 } else { data[pos - 1] };
            put_coord_literal(&mut writer, &mut model, prev_byte, byte);
            first[byte as usize] = pos;
            remember_pair(data, pos, &mut first_pair);
            insert_coord_range(data, pos, pos + 1, &mut first, &mut head, &mut prev);
            pos += 1;
            continue;
        }

        writer.bit(&mut model.is_rep[2], 1);
        let (vec_len, vec_addr, vec_step, _) = find_vector(data, pos, &first, &head, &prev);
        let (pair_len, pair_addr) = first_pair_match(data, pos, &first_pair);
        let run = run_len_at(data, pos);
        let mut addr = first[byte as usize];
        let mut len = run.max(1);
        let mut sequence = 0u32;
        if pair_len > len {
            addr = pair_addr;
            len = pair_len;
            sequence = 1;
        }
        if vec_len > len && vec_addr < pos {
            addr = vec_addr;
            len = vec_len;
            sequence = if vec_step == 0 { 0 } else { 1 };
        }
        put_shift(&mut writer, pos, addr, len, sequence);
        for at in pos..pos + len {
            remember_pair(data, at, &mut first_pair);
        }
        insert_coord_range(data, pos, pos + len, &mut first, &mut head, &mut prev);
        pos += len;
    }

    let bits = writer.finish();
    let mut out = Vec::with_capacity(16 + bits.len());
    out.extend_from_slice(b"KAS1");
    out.extend_from_slice(&(n as u32).to_le_bytes());
    out.extend_from_slice(&(WINDOW as u32).to_le_bytes());
    out.extend_from_slice(&(bits.len() as u32).to_le_bytes());
    out.extend_from_slice(&bits);
    out
}

pub(crate) fn open_shift(payload: &[u8]) -> Option<Vec<u8>> {
    if payload.len() < 16 || &payload[..4] != b"KAS1" {
        return None;
    }
    let n = u32::from_le_bytes(payload[4..8].try_into().ok()?) as usize;
    let window = u32::from_le_bytes(payload[8..12].try_into().ok()?) as usize;
    let bit_len = u32::from_le_bytes(payload[12..16].try_into().ok()?) as usize;
    if n > 64 * 1024 * 1024 || window == 0 || 16 + bit_len > payload.len() {
        return None;
    }
    let mut reader = Reader::new(&payload[16..16 + bit_len]);
    let mut model = Model::new();
    let mut first = [usize::MAX; 256];
    let mut out = Vec::with_capacity(n);
    while out.len() < n {
        let pos = out.len();
        if reader.bit(&mut model.is_rep[2]) == 0 {
            let prev = if pos == 0 { 0 } else { out[pos - 1] };
            let byte = get_coord_literal(&mut reader, &mut model, prev);
            if first[byte as usize] != usize::MAX {
                return None;
            }
            first[byte as usize] = pos;
            out.push(byte);
            continue;
        }
        let (addr, len, sequence) = get_shift(&mut reader, pos)?;
        if addr >= pos || out.len() + len > n {
            return None;
        }
        if sequence == 0 {
            let byte = out[addr];
            if first[byte as usize] == usize::MAX {
                return None;
            }
            for _ in 0..len {
                out.push(byte);
            }
        } else {
            for index in 0..len {
                let src = addr + index;
                if src >= out.len() {
                    return None;
                }
                let byte = out[src];
                if first[byte as usize] == usize::MAX {
                    first[byte as usize] = out.len();
                }
                out.push(byte);
            }
        }
    }
    (out.len() == n).then_some(out)
}

pub(crate) struct TextLayers {
    pub window: Vec<u8>,
    pub coord: Vec<u8>,
    pub vector: Vec<u8>,
    pub shift: Vec<u8>,
    pub utf_codes: Option<Vec<u8>>,
    pub utf_window: Option<Vec<u8>>,
    pub utf_shift: Option<Vec<u8>>,
}

pub(crate) fn pack_text_once(data: &[u8]) -> TextLayers {
    let window = cached_pack(0, data, || dante(data, &[]));
    let coord = cached_pack(1, data, || pack_coord_raw(data));
    let vector = cached_pack(2, data, || pack_vector_raw(data));
    let shift = cached_pack(3, data, || pack_shift_raw(data));
    let utf_codes = crate::utf_table::pack_text(data).filter(|codes| codes.as_slice() != data);
    let (utf_window, utf_shift) = if let Some(codes) = utf_codes.as_ref() {
        (
            Some(cached_pack(0, codes, || dante(codes, &[]))),
            Some(cached_pack(3, codes, || pack_shift_raw(codes))),
        )
    } else {
        (None, None)
    };
    TextLayers {
        window,
        coord,
        vector,
        shift,
        utf_codes,
        utf_window,
        utf_shift,
    }
}
