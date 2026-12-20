//! Deflate writer used to rebuild ZIP members byte for byte.
//! Level 6 lazy matching, one final block.

const MIN_MATCH: usize = 3;
const MAX_MATCH: usize = 258;
const MIN_LOOKAHEAD: usize = MAX_MATCH + MIN_MATCH + 1;
const W_SIZE: usize = 32768;
const MAX_DIST: usize = W_SIZE - MIN_LOOKAHEAD;
const HASH_MASK: usize = 32767;
const HASH_SHIFT: usize = 5;
const NIL: usize = 0;
const TOO_FAR: usize = 4096;
const GOOD: usize = 8;
const LAZY: usize = 16;
const NICE: usize = 128;
const CHAIN: usize = 128;

const L_CODES: usize = 286;
const D_CODES: usize = 30;
const BL_CODES: usize = 19;
const HEAP_SIZE: usize = 2 * L_CODES + 1;
const MAX_BITS: usize = 15;
const MAX_BL_BITS: usize = 7;
const END_BLOCK: usize = 256;

const EXTRA_L: [u8; 29] = [0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0];
const EXTRA_D: [u8; 30] = [0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12, 13, 13];
const BL_ORDER: [usize; 19] = [16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15];
const LEN_BASE: [u16; 29] = [3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115, 131, 163, 195, 227, 258];
const DIST_BASE: [u16; 30] = [1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537, 2049, 3073, 4097, 6145, 8193, 12289, 16385, 24577];

pub fn deflate_level6(data: &[u8]) -> Vec<u8> {
    let tokens = lazy_tokens(data);
    encode_block(data, &tokens)
}

#[derive(Clone, Copy)]
enum Tok {
    Lit(u8),
    Match(u16, u16),
}

fn lazy_tokens(data: &[u8]) -> Vec<Tok> {
    let n = data.len();
    let mut tokens = Vec::new();
    if n == 0 {
        return tokens;
    }
    let mut head = vec![NIL; HASH_MASK + 1];
    let mut prev = vec![NIL; n];
    let mut ins_h = 0usize;
    if n >= MIN_MATCH {
        ins_h = data[0] as usize;
        ins_h = ((ins_h << HASH_SHIFT) ^ data[1] as usize) & HASH_MASK;
    }
    let mut strstart = 0usize;
    let mut lookahead = n;
    let mut match_length = MIN_MATCH - 1;
    let mut prev_length = MIN_MATCH - 1;
    let mut match_available = false;
    let mut match_start = 0usize;
    let mut prev_match = 0usize;

    loop {
        if lookahead == 0 {
            break;
        }
        let mut hash_head = NIL;
        if lookahead >= MIN_MATCH && strstart + 2 < n {
            ins_h = ((ins_h << HASH_SHIFT) ^ data[strstart + 2] as usize) & HASH_MASK;
            hash_head = head[ins_h];
            prev[strstart] = hash_head;
            head[ins_h] = strstart;
        }
        prev_length = match_length;
        prev_match = match_start;
        match_length = MIN_MATCH - 1;
        if hash_head != NIL && prev_length < LAZY && strstart - hash_head <= MAX_DIST {
            let found = longest_match(data, strstart, hash_head, prev_length, lookahead, &prev);
            match_length = found.0;
            match_start = found.1;
            if match_length == MIN_MATCH && strstart - match_start > TOO_FAR {
                match_length = MIN_MATCH - 1;
            }
        }
        if prev_length >= MIN_MATCH && match_length <= prev_length {
            let dist = strstart - 1 - prev_match;
            tokens.push(Tok::Match(prev_length as u16, dist as u16));
            let max_insert = strstart + lookahead - MIN_MATCH;
            lookahead -= prev_length - 1;
            let mut left = prev_length - 2;
            loop {
                strstart += 1;
                if strstart <= max_insert && strstart + 2 < n {
                    ins_h = ((ins_h << HASH_SHIFT) ^ data[strstart + 2] as usize) & HASH_MASK;
                    prev[strstart] = head[ins_h];
                    head[ins_h] = strstart;
                }
                left -= 1;
                if left == 0 {
                    break;
                }
            }
            match_available = false;
            match_length = MIN_MATCH - 1;
            strstart += 1;
        } else if match_available {
            tokens.push(Tok::Lit(data[strstart - 1]));
            strstart += 1;
            lookahead -= 1;
        } else {
            match_available = true;
            strstart += 1;
            lookahead -= 1;
        }
    }
    if match_available {
        tokens.push(Tok::Lit(data[strstart - 1]));
    }
    tokens
}

fn longest_match(
    data: &[u8],
    strstart: usize,
    mut cur: usize,
    prev_length: usize,
    lookahead: usize,
    prev: &[usize],
) -> (usize, usize) {
    let mut chain = CHAIN;
    let mut best_len = prev_length;
    let mut match_start = 0usize;
    let mut nice = NICE;
    if nice > lookahead {
        nice = lookahead;
    }
    let limit = if strstart > MAX_DIST { strstart - MAX_DIST } else { NIL };
    if prev_length >= GOOD {
        chain >>= 2;
    }
    let max_len = lookahead.min(MAX_MATCH);
    loop {
        if cur >= strstart {
            break;
        }
        let mut len = 0usize;
        while len < max_len && data[cur + len] == data[strstart + len] {
            len += 1;
        }
        if len > best_len {
            match_start = cur;
            best_len = len;
            if len >= nice {
                break;
            }
        }
        cur = prev[cur];
        if cur <= limit {
            break;
        }
        chain -= 1;
        if chain == 0 {
            break;
        }
    }
    if best_len > lookahead {
        best_len = lookahead;
    }
    (best_len, match_start)
}

#[derive(Clone, Copy, Default)]
struct Node {
    freq: u16,
    code: u16,
    dad: u16,
    len: u16,
}

struct Bits {
    out: Vec<u8>,
    buf: u32,
    valid: u32,
}

impl Bits {
    fn new() -> Self {
        Self { out: Vec::new(), buf: 0, valid: 0 }
    }

    fn send(&mut self, value: u32, length: u32) {
        if length == 0 {
            return;
        }
        self.buf |= value << self.valid;
        self.valid += length;
        while self.valid >= 8 {
            self.out.push(self.buf as u8);
            self.buf >>= 8;
            self.valid -= 8;
        }
    }

    fn finish(mut self) -> Vec<u8> {
        if self.valid > 0 {
            self.out.push(self.buf as u8);
        }
        self.out
    }
}

fn encode_block(data: &[u8], tokens: &[Tok]) -> Vec<u8> {
    let mut lit = vec![Node::default(); HEAP_SIZE];
    let mut dist = vec![Node::default(); 2 * D_CODES + 1];
    lit[END_BLOCK].freq = 1;
    for tok in tokens {
        match *tok {
            Tok::Lit(byte) => lit[byte as usize].freq += 1,
            Tok::Match(len, distance) => {
                lit[length_symbol(len)].freq += 1;
                dist[dist_symbol(distance)].freq += 1;
            }
        }
    }
    let mut opt_len = 0u32;
    let mut static_len = 0u32;
    let lit_max = build_tree(&mut lit, L_CODES, Kind::Lit, MAX_BITS, &mut opt_len, &mut static_len);
    let dist_max = build_tree(&mut dist, D_CODES, Kind::Dist, MAX_BITS, &mut opt_len, &mut static_len);
    let mut bl = vec![Node::default(); 2 * BL_CODES + 1];
    scan_tree(&lit, lit_max, &mut bl);
    scan_tree(&dist, dist_max, &mut bl);
    let mut bl_opt = 0u32;
    let mut bl_static = 0u32;
    let _bl_max = build_tree(&mut bl, BL_CODES, Kind::Bits, MAX_BL_BITS, &mut bl_opt, &mut bl_static);
    opt_len += bl_opt;
    let mut max_blindex = BL_CODES - 1;
    while max_blindex >= 3 && bl[BL_ORDER[max_blindex]].len == 0 {
        max_blindex -= 1;
    }
    opt_len += 3 * (max_blindex as u32 + 1) + 5 + 5 + 4;

    let opt_lenb = (opt_len + 3 + 7) >> 3;
    let mut static_lenb = (static_len + 3 + 7) >> 3;
    if static_lenb <= opt_lenb {
        static_lenb = static_lenb;
    }
    let stored_len = data.len() as u32;
    let mut chosen = opt_lenb;
    if static_lenb <= opt_lenb {
        chosen = static_lenb;
    }
    let mut bits = Bits::new();
    if stored_len + 4 <= chosen {
        bits.send(1, 3);
        while bits.valid > 0 {
            bits.send(0, 1);
        }
        bits.out.extend_from_slice(&(stored_len as u16).to_le_bytes());
        bits.out.extend_from_slice(&(!(stored_len as u16)).to_le_bytes());
        bits.out.extend_from_slice(data);
        return bits.out;
    }
    if static_lenb == chosen {
        bits.send((1 << 1) + 1, 3);
        let (slit, sdist) = static_trees();
        compress_block(&mut bits, tokens, &slit, &sdist);
        return bits.finish();
    }
    bits.send((2 << 1) + 1, 3);
    let lcodes = lit_max + 1;
    let dcodes = dist_max + 1;
    let blcodes = max_blindex + 1;
    bits.send((lcodes as u32).saturating_sub(257), 5);
    bits.send((dcodes as u32).saturating_sub(1), 5);
    bits.send((blcodes as u32).saturating_sub(4), 4);
    for rank in 0..blcodes {
        bits.send(bl[BL_ORDER[rank]].len as u32, 3);
    }
    send_tree(&mut bits, &lit, lit_max, &bl);
    send_tree(&mut bits, &dist, dist_max, &bl);
    compress_block(&mut bits, tokens, &lit, &dist);
    bits.finish()
}

fn static_trees() -> (Vec<Node>, Vec<Node>) {
    let mut lit = vec![Node::default(); L_CODES + 2];
    let mut bl_count = [0u16; MAX_BITS + 1];
    for n in 0..=143 {
        lit[n].len = 8;
        bl_count[8] += 1;
    }
    for n in 144..=255 {
        lit[n].len = 9;
        bl_count[9] += 1;
    }
    for n in 256..=279 {
        lit[n].len = 7;
        bl_count[7] += 1;
    }
    for n in 280..=287 {
        lit[n].len = 8;
        bl_count[8] += 1;
    }
    gen_codes(&mut lit, L_CODES + 1, &bl_count);
    let mut dist = vec![Node::default(); D_CODES];
    for n in 0..D_CODES {
        dist[n].len = 5;
        dist[n].code = reverse_bits(n as u32, 5) as u16;
    }
    (lit, dist)
}

#[derive(Clone, Copy)]
enum Kind {
    Lit,
    Dist,
    Bits,
}

fn build_tree(tree: &mut [Node], elems: usize, kind: Kind, max_length: usize, opt_len: &mut u32, static_len: &mut u32) -> usize {
    let mut heap = [0usize; HEAP_SIZE];
    let mut depth = [0u8; HEAP_SIZE];
    let mut heap_len = 0usize;
    let mut heap_max = HEAP_SIZE;
    let mut max_code: isize = -1;
    for n in 0..elems {
        if tree[n].freq != 0 {
            heap_len += 1;
            heap[heap_len] = n;
            max_code = n as isize;
            depth[n] = 0;
        } else {
            tree[n].len = 0;
        }
    }
    while heap_len < 2 {
        heap_len += 1;
        let node = if max_code < 2 {
            max_code += 1;
            max_code as usize
        } else {
            0
        };
        heap[heap_len] = node;
        tree[node].freq = 1;
        depth[node] = 0;
        *opt_len = opt_len.wrapping_sub(1);
        match kind {
            Kind::Lit => *static_len = static_len.wrapping_sub(static_lit_len(node) as u32),
            Kind::Dist => *static_len = static_len.wrapping_sub(5),
            Kind::Bits => {}
        }
    }
    let max_code = max_code as usize;
    let mut n = heap_len / 2;
    while n >= 1 {
        downheap(tree, &mut heap, &depth, heap_len, n);
        n -= 1;
    }
    let mut node = elems;
    loop {
        let n = heap[1];
        heap[1] = heap[heap_len];
        heap_len -= 1;
        downheap(tree, &mut heap, &depth, heap_len, 1);
        let m = heap[1];
        heap_max -= 1;
        heap[heap_max] = n;
        heap_max -= 1;
        heap[heap_max] = m;
        tree[node].freq = tree[n].freq + tree[m].freq;
        depth[node] = depth[n].max(depth[m]) + 1;
        tree[n].dad = node as u16;
        tree[m].dad = node as u16;
        heap[1] = node;
        node += 1;
        downheap(tree, &mut heap, &depth, heap_len, 1);
        if heap_len < 2 {
            break;
        }
    }
    heap_max -= 1;
    heap[heap_max] = heap[1];
    let mut bl_count = [0u16; MAX_BITS + 1];
    gen_bitlen(tree, &heap, heap_max, max_code, kind, max_length, &mut bl_count, opt_len, static_len);
    gen_codes(tree, max_code, &bl_count);
    max_code
}

fn static_lit_len(sym: usize) -> u8 {
    if sym <= 143 { 8 } else if sym <= 255 { 9 } else if sym <= 279 { 7 } else { 8 }
}

fn smaller(tree: &[Node], depth: &[u8], n: usize, m: usize) -> bool {
    tree[n].freq < tree[m].freq || (tree[n].freq == tree[m].freq && depth[n] <= depth[m])
}

fn downheap(tree: &[Node], heap: &mut [usize; HEAP_SIZE], depth: &[u8], heap_len: usize, mut k: usize) {
    let v = heap[k];
    let mut j = k << 1;
    while j <= heap_len {
        if j < heap_len && smaller(tree, depth, heap[j + 1], heap[j]) {
            j += 1;
        }
        if smaller(tree, depth, v, heap[j]) {
            break;
        }
        heap[k] = heap[j];
        k = j;
        j <<= 1;
    }
    heap[k] = v;
}

fn gen_bitlen(
    tree: &mut [Node],
    heap: &[usize; HEAP_SIZE],
    heap_max: usize,
    max_code: usize,
    kind: Kind,
    max_length: usize,
    bl_count: &mut [u16; MAX_BITS + 1],
    opt_len: &mut u32,
    static_len: &mut u32,
) {
    for bits in 0..=MAX_BITS {
        bl_count[bits] = 0;
    }
    tree[heap[heap_max]].len = 0;
    let mut overflow = 0i32;
    let mut h = heap_max + 1;
    while h < HEAP_SIZE {
        let n = heap[h];
        let mut bits = tree[tree[n].dad as usize].len as usize + 1;
        if bits > max_length {
            bits = max_length;
            overflow += 1;
        }
        tree[n].len = bits as u16;
        if n <= max_code {
            bl_count[bits] += 1;
            let extra = extra_bits(n, kind);
            let freq = tree[n].freq as u32;
            *opt_len += freq * (bits as u32 + extra as u32);
            match kind {
                Kind::Lit => *static_len += freq * (static_lit_len(n) as u32 + extra as u32),
                Kind::Dist => *static_len += freq * (5 + extra as u32),
                Kind::Bits => {}
            }
        }
        h += 1;
    }
    if overflow == 0 {
        return;
    }
    loop {
        let mut bits = max_length - 1;
        while bl_count[bits] == 0 {
            bits -= 1;
        }
        bl_count[bits] -= 1;
        bl_count[bits + 1] += 2;
        bl_count[max_length] -= 1;
        overflow -= 2;
        if overflow <= 0 {
            break;
        }
    }
    let mut h = HEAP_SIZE;
    let mut bits = max_length;
    while bits != 0 {
        let mut n = bl_count[bits];
        while n != 0 {
            h -= 1;
            let m = heap[h];
            if m > max_code {
                continue;
            }
            if tree[m].len as usize != bits {
                *opt_len += (bits as u32 - tree[m].len as u32) * tree[m].freq as u32;
                tree[m].len = bits as u16;
            }
            n -= 1;
        }
        bits -= 1;
    }
}

fn extra_bits(sym: usize, kind: Kind) -> u8 {
    match kind {
        Kind::Lit if sym >= 257 && sym - 257 < EXTRA_L.len() => EXTRA_L[sym - 257],
        Kind::Dist if sym < D_CODES => EXTRA_D[sym],
        Kind::Bits if sym == 16 => 2,
        Kind::Bits if sym == 17 => 3,
        Kind::Bits if sym == 18 => 7,
        _ => 0,
    }
}

fn gen_codes(tree: &mut [Node], max_code: usize, bl_count: &[u16; MAX_BITS + 1]) {
    let mut next = [0u16; MAX_BITS + 1];
    let mut code = 0u16;
    for bits in 1..=MAX_BITS {
        code = (code + bl_count[bits - 1]) << 1;
        next[bits] = code;
    }
    for n in 0..=max_code {
        let len = tree[n].len;
        if len == 0 {
            continue;
        }
        tree[n].code = reverse_bits(next[len as usize] as u32, len as u32) as u16;
        next[len as usize] += 1;
    }
}

fn reverse_bits(mut code: u32, mut len: u32) -> u32 {
    let mut res = 0u32;
    loop {
        res |= code & 1;
        code >>= 1;
        res <<= 1;
        len -= 1;
        if len == 0 {
            break;
        }
    }
    res >> 1
}

fn scan_tree(tree: &[Node], max_code: usize, bl: &mut [Node]) {
    let mut prevlen = -1i32;
    let mut nextlen = tree[0].len as i32;
    let mut count = 0i32;
    let mut max_count = 7i32;
    let mut min_count = 4i32;
    if nextlen == 0 {
        max_count = 138;
        min_count = 3;
    }
    for n in 0..=max_code {
        let curlen = nextlen;
        nextlen = if n + 1 <= max_code { tree[n + 1].len as i32 } else { 0xffff };
        count += 1;
        if count < max_count && curlen == nextlen {
            continue;
        } else if count < min_count {
            bl[curlen as usize].freq += count as u16;
        } else if curlen != 0 {
            if curlen != prevlen {
                bl[curlen as usize].freq += 1;
            }
            bl[16].freq += 1;
        } else if count <= 10 {
            bl[17].freq += 1;
        } else {
            bl[18].freq += 1;
        }
        count = 0;
        prevlen = curlen;
        if nextlen == 0 {
            max_count = 138;
            min_count = 3;
        } else if curlen == nextlen {
            max_count = 6;
            min_count = 3;
        } else {
            max_count = 7;
            min_count = 4;
        }
    }
}

fn send_tree(bits: &mut Bits, tree: &[Node], max_code: usize, bl: &[Node]) {
    let mut prevlen = -1i32;
    let mut nextlen = tree[0].len as i32;
    let mut count = 0i32;
    let mut max_count = 7i32;
    let mut min_count = 4i32;
    if nextlen == 0 {
        max_count = 138;
        min_count = 3;
    }
    for n in 0..=max_code {
        let curlen = nextlen;
        nextlen = if n + 1 <= max_code { tree[n + 1].len as i32 } else { 0xffff };
        count += 1;
        if count < max_count && curlen == nextlen {
            continue;
        } else if count < min_count {
            loop {
                bits.send(bl[curlen as usize].code as u32, bl[curlen as usize].len as u32);
                count -= 1;
                if count == 0 {
                    break;
                }
            }
        } else if curlen != 0 {
            if curlen != prevlen {
                bits.send(bl[curlen as usize].code as u32, bl[curlen as usize].len as u32);
                count -= 1;
            }
            bits.send(bl[16].code as u32, bl[16].len as u32);
            bits.send((count - 3) as u32, 2);
        } else if count <= 10 {
            bits.send(bl[17].code as u32, bl[17].len as u32);
            bits.send((count - 3) as u32, 3);
        } else {
            bits.send(bl[18].code as u32, bl[18].len as u32);
            bits.send((count - 11) as u32, 7);
        }
        count = 0;
        prevlen = curlen;
        if nextlen == 0 {
            max_count = 138;
            min_count = 3;
        } else if curlen == nextlen {
            max_count = 6;
            min_count = 3;
        } else {
            max_count = 7;
            min_count = 4;
        }
    }
}

fn compress_block(bits: &mut Bits, tokens: &[Tok], lit: &[Node], dist: &[Node]) {
    for tok in tokens {
        match *tok {
            Tok::Lit(byte) => {
                let node = lit[byte as usize];
                bits.send(node.code as u32, node.len as u32);
            }
            Tok::Match(len, distance) => {
                let lc = (len - 3) as usize;
                let code = length_code(lc);
                let sym = code + 257;
                bits.send(lit[sym].code as u32, lit[sym].len as u32);
                let extra = EXTRA_L[code];
                if extra != 0 {
                    bits.send((len - LEN_BASE[code]) as u32, extra as u32);
                }
                let d = (distance - 1) as usize;
                let dcode = dist_code(d);
                bits.send(dist[dcode].code as u32, dist[dcode].len as u32);
                let dextra = EXTRA_D[dcode];
                if dextra != 0 {
                    bits.send((distance - DIST_BASE[dcode]) as u32, dextra as u32);
                }
            }
        }
    }
    bits.send(lit[END_BLOCK].code as u32, lit[END_BLOCK].len as u32);
}

fn length_code(lc: usize) -> usize {
    let len = lc + 3;
    for (i, &start) in LEN_BASE.iter().enumerate() {
        let end = if i + 1 < LEN_BASE.len() { LEN_BASE[i + 1] - 1 } else { 258 };
        if len >= start as usize && len <= end as usize {
            return i;
        }
    }
    28
}

fn length_symbol(len: u16) -> usize {
    length_code((len - 3) as usize) + 257
}

fn dist_code(dist: usize) -> usize {
    let mut table = [0usize; 512];
    let mut at = 0usize;
    for code in 0..16 {
        for _ in 0..(1usize << EXTRA_D[code]) {
            table[at] = code;
            at += 1;
        }
    }
    at >>= 7;
    for code in 16..30 {
        for _ in 0..(1usize << (EXTRA_D[code] - 7)) {
            table[256 + at] = code;
            at += 1;
        }
    }
    if dist < 256 {
        table[dist]
    } else {
        table[256 + (dist >> 7)]
    }
}

fn dist_symbol(distance: u16) -> usize {
    dist_code((distance - 1) as usize)
}

pub fn token_lines(data: &[u8]) -> String {
    let mut lines = Vec::new();
    for tok in lazy_tokens(data) {
        match tok {
            Tok::Lit(byte) => lines.push(format!("L {byte}")),
            Tok::Match(len, dist) => lines.push(format!("M {len} {dist}")),
        }
    }
    lines.join("\n")
}
