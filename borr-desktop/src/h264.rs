//! In-tree H.264 High decoder for progressive 4:2:0 CABAC streams.
//! Used only while packing video. The archive stores a separate procedural packet.

use crate::h264_tables::{INIT_I, INIT_PB};

const RANGE_LPS: [[u8; 4]; 64] = [
    [128, 176, 208, 240], [128, 167, 197, 227], [128, 158, 187, 216], [123, 150, 178, 205],
    [116, 142, 169, 195], [111, 135, 160, 185], [105, 128, 152, 175], [100, 122, 144, 166],
    [95, 116, 137, 158], [90, 110, 130, 150], [85, 104, 123, 142], [81, 99, 117, 135],
    [77, 94, 111, 128], [73, 89, 105, 122], [69, 85, 100, 116], [66, 80, 95, 110],
    [62, 76, 90, 104], [59, 72, 86, 99], [56, 69, 81, 94], [53, 65, 77, 89],
    [51, 62, 73, 85], [48, 59, 69, 80], [46, 56, 66, 76], [43, 53, 63, 72],
    [41, 50, 59, 69], [39, 48, 56, 65], [37, 45, 54, 62], [35, 43, 51, 59],
    [33, 41, 48, 56], [32, 39, 46, 53], [30, 37, 43, 50], [29, 35, 41, 48],
    [27, 33, 39, 45], [26, 31, 37, 43], [24, 30, 35, 41], [23, 28, 33, 39],
    [22, 27, 32, 37], [21, 26, 30, 35], [20, 24, 29, 33], [19, 23, 27, 31],
    [18, 22, 26, 30], [17, 21, 25, 28], [16, 20, 23, 27], [15, 19, 22, 25],
    [14, 18, 21, 24], [14, 17, 20, 23], [13, 16, 19, 22], [12, 15, 18, 21],
    [12, 14, 17, 20], [11, 14, 16, 19], [11, 13, 15, 18], [10, 12, 15, 17],
    [10, 12, 14, 16], [9, 11, 13, 15], [9, 11, 12, 14], [8, 10, 12, 14],
    [8, 9, 11, 13], [7, 9, 11, 12], [7, 9, 10, 12], [7, 8, 10, 11],
    [6, 8, 9, 11], [6, 7, 9, 10], [6, 7, 8, 9], [2, 2, 2, 2],
];
const TRANS_LPS: [u8; 64] = [
    0, 0, 1, 2, 2, 4, 4, 5, 6, 7, 8, 9, 9, 11, 11, 12, 13, 13, 15, 15, 16, 16, 18, 18, 19, 19, 21, 21,
    22, 22, 23, 24, 24, 25, 26, 26, 27, 27, 28, 29, 29, 30, 30, 30, 31, 32, 32, 33, 33, 33, 34, 34, 35,
    35, 35, 36, 36, 36, 37, 37, 37, 38, 38, 63,
];
const TRANS_MPS: [u8; 64] = [
    1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27,
    28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 50, 51, 52,
    53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 62, 63,
];
const SCAN4: [usize; 16] = [0, 1, 4, 8, 5, 2, 3, 6, 9, 12, 13, 10, 7, 11, 14, 15];
const SCAN8: [usize; 64] = [
    0, 1, 8, 16, 9, 2, 3, 10, 17, 24, 32, 25, 18, 11, 4, 5, 12, 19, 26, 33, 40, 48, 41, 34, 27, 20, 13,
    6, 7, 14, 21, 28, 35, 42, 49, 56, 57, 50, 43, 36, 29, 22, 15, 23, 30, 37, 44, 51, 58, 59, 52, 45,
    38, 31, 39, 46, 53, 60, 61, 54, 47, 55, 62, 63,
];
const SIG8: [u8; 63] = [
    0, 1, 2, 3, 4, 5, 5, 4, 4, 3, 3, 4, 4, 4, 5, 5, 4, 4, 4, 4, 3, 3, 6, 7, 7, 7, 8, 9, 10, 9, 8, 7, 7,
    6, 11, 12, 13, 11, 6, 7, 8, 9, 14, 10, 9, 8, 6, 11, 12, 13, 11, 6, 9, 14, 10, 9, 11, 12, 13, 11,
    14, 10, 12,
];
const LAST8: [u8; 63] = [
    0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 3, 3,
    3, 3, 3, 3, 3, 3, 4, 4, 4, 4, 4, 4, 4, 4, 5, 5, 5, 5, 6, 6, 6, 6, 7, 7, 7, 7, 8, 8, 8,
];
const LEVEL4: [[i32; 3]; 6] = [
    [10, 16, 13],
    [11, 18, 14],
    [13, 20, 16],
    [14, 23, 18],
    [16, 25, 20],
    [18, 29, 23],
];
const NORM8: [[i32; 6]; 6] = [
    [20, 18, 32, 19, 25, 24],
    [22, 19, 35, 21, 28, 26],
    [26, 23, 42, 24, 33, 31],
    [28, 25, 45, 26, 35, 33],
    [32, 28, 51, 30, 40, 38],
    [36, 32, 58, 34, 46, 43],
];
const QPC: [u8; 22] = [
    29, 30, 31, 32, 32, 33, 34, 34, 35, 35, 36, 36, 37, 37, 37, 38, 38, 38, 39, 39, 39, 39,
];
const ALPHA: [i32; 52] = [
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 4, 4, 5, 6, 7, 8, 9, 10, 12, 13, 15, 17, 20, 22, 25,
    28, 32, 36, 40, 45, 50, 56, 63, 71, 80, 90, 101, 113, 127, 144, 162, 182, 203, 226, 255, 255,
];
const BETA: [i32; 52] = [
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 6, 6, 7, 7, 8, 8, 9, 9,
    10, 10, 11, 11, 12, 12, 13, 13, 14, 14, 15, 15, 16, 16, 17, 17, 18, 18,
];
const TC0: [[i32; 52]; 3] = [
    [
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
        2, 2, 2, 2, 3, 3, 3, 4, 4, 4, 5, 6, 6, 7, 8, 9, 10, 11, 13,
    ],
    [
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2,
        2, 2, 3, 3, 3, 4, 4, 5, 5, 6, 7, 8, 8, 10, 11, 12, 13, 15, 17,
    ],
    [
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3,
        3, 4, 4, 4, 5, 6, 6, 7, 8, 9, 10, 11, 13, 14, 16, 18, 20, 23, 25,
    ],
];
const BLK_XY: [(usize, usize); 16] = [
    (0, 0), (1, 0), (0, 1), (1, 1), (2, 0), (3, 0), (2, 1), (3, 1), (0, 2), (1, 2), (0, 3), (1, 3),
    (2, 2), (3, 2), (2, 3), (3, 3),
];

pub struct Video {
    pub width: usize,
    pub height: usize,
    pub frames: Vec<Frame>,
}

#[derive(Clone)]
pub struct Frame {
    pub y: Vec<u8>,
    pub u: Vec<u8>,
    pub v: Vec<u8>,
}

pub fn mp4_profile_idc(data: &[u8]) -> Option<u8> {
    let (sps, _, _) = demux_mp4(data)?;
    let rbsp = unescape(sps.get(1..)?);
    rbsp.first().copied()
}

pub fn decode_mp4(data: &[u8]) -> Option<Video> {
    let (sps, pps, samples) = demux_mp4(data).or_else(|| {
        None
    })?;
    let sps = parse_sps(&sps).or_else(|| {
        None
    })?;
    let pps = parse_pps(&pps).or_else(|| {
        None
    })?;
    if !pps.cabac || sps.chroma != 1 || !sps.frame_mbs_only {
        return None;
    }
    let mut dec = Decoder::new(sps, pps);
    for sample in &samples {
        // A broken sample is dropped; later samples still decode.
        let _ = dec.decode_sample(sample);
    }
    dec.finish()
}

struct BitReader<'a> {
    data: &'a [u8],
    bit: usize,
}

impl<'a> BitReader<'a> {
    fn new(data: &'a [u8]) -> Self {
        Self { data, bit: 0 }
    }
    fn u(&mut self, n: u32) -> Option<u32> {
        let mut v = 0u32;
        for _ in 0..n {
            let byte = *self.data.get(self.bit / 8)?;
            v = (v << 1) | u32::from((byte >> (7 - (self.bit % 8))) & 1);
            self.bit += 1;
        }
        Some(v)
    }
    fn ue(&mut self) -> Option<u32> {
        let mut z = 0u32;
        while self.u(1)? == 0 {
            z += 1;
            if z > 31 {
                return None;
            }
        }
        if z == 0 {
            Some(0)
        } else {
            Some((1 << z) - 1 + self.u(z)?)
        }
    }
    fn se(&mut self) -> Option<i32> {
        let k = self.ue()?;
        Some(if k & 1 == 1 {
            ((k + 1) / 2) as i32
        } else {
            -((k / 2) as i32)
        })
    }
    fn aligned(&self) -> bool {
        self.bit % 8 == 0
    }
    fn byte_pos(&self) -> usize {
        self.bit.div_ceil(8)
    }
}

#[derive(Clone)]
struct Cabac<'a> {
    data: &'a [u8],
    bit: usize,
    range: u32,
    offset: u32,
    state: [u8; 460],
    mps: [u8; 460],
}

impl<'a> Cabac<'a> {
    fn new(data: &'a [u8], bit: usize, qp: i32, i_slice: bool, init_idc: usize) -> Option<Self> {
        let mut cab = Self {
            data,
            bit,
            range: 510,
            offset: 0,
            state: [0; 460],
            mps: [0; 460],
        };
        cab.offset = cab.read_bits(9)?;
        let qp = qp.clamp(0, 51);
        for idx in 0..460 {
            if idx == 276 {
                continue;
            }
            let pair = if i_slice {
                INIT_I[idx]
            } else {
                INIT_PB[init_idc.min(2)][idx]
            };
            let (m, n) = (pair[0], pair[1]);
            let pre = (((m as i32) * qp) >> 4) + n as i32;
            let pre = pre.clamp(1, 126);
            if pre <= 63 {
                cab.state[idx] = (63 - pre) as u8;
                cab.mps[idx] = 0;
            } else {
                cab.state[idx] = (pre - 64) as u8;
                cab.mps[idx] = 1;
            }
        }
        Some(cab)
    }
    fn read_bit(&mut self) -> Option<u32> {
        let byte = *self.data.get(self.bit / 8)?;
        let v = u32::from((byte >> (7 - (self.bit % 8))) & 1);
        self.bit += 1;
        Some(v)
    }
    fn read_bits(&mut self, n: u32) -> Option<u32> {
        let mut v = 0;
        for _ in 0..n {
            v = (v << 1) | self.read_bit()?;
        }
        Some(v)
    }
    fn decision(&mut self, ctx: usize) -> Option<u32> {
        let state = self.state[ctx] as usize;
        let q = ((self.range >> 6) & 3) as usize;
        let lps = u32::from(RANGE_LPS[state][q]);
        self.range -= lps;
        let bin;
        if self.offset >= self.range {
            bin = 1 - self.mps[ctx];
            self.offset -= self.range;
            self.range = lps;
            if state == 0 {
                self.mps[ctx] ^= 1;
            }
            self.state[ctx] = TRANS_LPS[state];
        } else {
            bin = self.mps[ctx];
            self.state[ctx] = TRANS_MPS[state];
        }
        while self.range < 256 {
            self.range <<= 1;
            self.offset = (self.offset << 1) | self.read_bit()?;
        }
        Some(u32::from(bin))
    }
    fn bypass(&mut self) -> Option<u32> {
        self.offset = (self.offset << 1) | self.read_bit()?;
        if self.offset >= self.range {
            self.offset -= self.range;
            Some(1)
        } else {
            Some(0)
        }
    }
    fn terminate(&mut self) -> Option<u32> {
        self.range -= 2;
        if self.offset >= self.range {
            Some(1)
        } else {
            while self.range < 256 {
                self.range <<= 1;
                self.offset = (self.offset << 1) | self.read_bit()?;
            }
            Some(0)
        }
    }
    fn bypass_bits(&mut self, n: u32) -> Option<u32> {
        let mut v = 0;
        for _ in 0..n {
            v = (v << 1) | self.bypass()?;
        }
        Some(v)
    }
    fn align_pcm(&mut self) -> Option<()> {
        // DecodeTerminate leaves codIOffset holding bits already read from the
        // stream. PCM samples start at the next byte boundary of the logical
        // position, which sits behind the raw read cursor.
        while self.bit % 8 != 0 {
            let _ = self.read_bit()?;
        }
        Some(())
    }
    fn read_pcm_byte(&mut self) -> Option<u8> {
        Some(self.read_bits(8)? as u8)
    }
    fn reinit_engine(&mut self) -> Option<()> {
        self.range = 510;
        self.offset = self.read_bits(9)?;
        Some(())
    }
}

#[derive(Clone)]
struct Sps {
    chroma: u32,
    log2_max_frame_num: u32,
    poc_type: u32,
    log2_max_poc_lsb: u32,
    max_refs: u32,
    mb_w: usize,
    mb_h: usize,
    frame_mbs_only: bool,
    direct_8x8: bool,
    crop: (usize, usize, usize, usize),
}

#[derive(Clone)]
struct Pps {
    cabac: bool,
    ref_l0: u32,
    ref_l1: u32,
    weighted_pred: bool,
    weighted_bipred: u32,
    init_qp: i32,
    chroma_qp: i32,
    chroma_qp2: i32,
    deblock_ctrl: bool,
    transform_8x8: bool,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum SliceKind {
    P,
    B,
    I,
}

struct Slice {
    kind: SliceKind,
    first_mb: usize,
    frame_num: u32,
    poc: i32,
    nal_ref_idc: u8,
    idr: bool,
    num_l0: u32,
    num_l1: u32,
    cabac_init: usize,
    qp: i32,
    disable_deblock: u32,
    alpha_off: i32,
    beta_off: i32,
    direct_spatial: bool,
    weights: Weights,
    list0: Vec<usize>,
    list1: Vec<usize>,
    poc0: Vec<i32>,
    poc1: Vec<i32>,
}

#[derive(Clone)]
struct Weights {
    luma_denom: u32,
    chroma_denom: u32,
    luma: [[(i32, i32); 32]; 2],
    chroma: [[[(i32, i32); 2]; 32]; 2],
    explicit: bool,
}

impl Weights {
    fn plain() -> Self {
        Self {
            luma_denom: 0,
            chroma_denom: 0,
            luma: [[(1, 0); 32]; 2],
            chroma: [[[(1, 0); 2]; 32]; 2],
            explicit: false,
        }
    }
}

#[derive(Clone)]
struct Mb {
    skip: bool,
    intra: bool,
    pcm: bool,
    i16: bool,
    i8x8: bool,
    i4: bool,
    pred16: u8,
    chroma_pred: u8,
    cbp_l: u8,
    cbp_c: u8,
    qp: i32,
    transform8: bool,
    modes: [u8; 16],
    nnz_l: [u8; 16],
    nnz_c: [[u8; 4]; 2],
    nnz_ldc: u8,
    nnz_cdc: [u8; 2],
    mvd: [[[i16; 2]; 2]; 16],
    refi: [[i8; 2]; 4],
    mv: [[[i16; 2]; 2]; 16],
    ref4: [[i8; 2]; 16],
    ref_pic: [[i32; 2]; 16],
    pred_flag: [[bool; 2]; 16],
    slice_id: u16,
    mb_type_bdirect: bool,
    small_sub: bool,
    direct: [bool; 16],
}

impl Mb {
    fn empty() -> Self {
        Self {
            skip: false,
            intra: false,
            pcm: false,
            i16: false,
            i8x8: false,
            i4: false,
            pred16: 2,
            chroma_pred: 0,
            cbp_l: 0,
            cbp_c: 0,
            qp: 26,
            transform8: false,
            modes: [2; 16],
            nnz_l: [0; 16],
            nnz_c: [[0; 4]; 2],
            nnz_ldc: 0,
            nnz_cdc: [0; 2],
            mvd: [[[0; 2]; 2]; 16],
            refi: [[-1; 2]; 4],
            mv: [[[0; 2]; 2]; 16],
            ref4: [[-1; 2]; 16],
            ref_pic: [[-1; 2]; 16],
            pred_flag: [[false; 2]; 16],
            slice_id: 0,
            mb_type_bdirect: false,
            small_sub: false,
            direct: [false; 16],
        }
    }
}

#[derive(Clone)]
struct Pic {
    y: Vec<u8>,
    u: Vec<u8>,
    v: Vec<u8>,
    poc: i32,
    epoch: i32,
    frame_num: u32,
    reference: bool,
    mbs: Vec<Mb>,
    decoded: bool,
}

struct Decoder {
    sps: Sps,
    pps: Pps,
    width: usize,
    height: usize,
    pics: Vec<Pic>,
    dpb: Vec<usize>,
    prev_poc_lsb: i32,
    prev_poc_msb: i32,
    poc_epoch: i32,
    seen_idr: bool,
    slice_seq: u16,
}

impl Decoder {
    fn new(sps: Sps, pps: Pps) -> Self {
        let width = sps.mb_w * 16;
        let height = sps.mb_h * 16;
        Self {
            sps,
            pps,
            width,
            height,
            pics: Vec::new(),
            dpb: Vec::new(),
            prev_poc_lsb: 0,
            prev_poc_msb: 0,
            poc_epoch: 0,
            seen_idr: false,
            slice_seq: 0,
        }
    }

    fn decode_sample(&mut self, sample: &[u8]) -> Option<()> {
        let mut at = 0usize;
        while at + 4 <= sample.len() {
            let Some(len_bytes) = sample.get(at..at + 4) else {
                break;
            };
            let len = u32::from_be_bytes(len_bytes.try_into().ok()?) as usize;
            at += 4;
            let Some(nal) = sample.get(at..at + len) else {
                break;
            };
            at += len;
            if nal.is_empty() {
                continue;
            }
            let nal_type = nal[0] & 31;
            let nal_ref_idc = nal[0] >> 5;
            if nal_type == 1 || nal_type == 5 {
                let _ = self.decode_slice(nal, nal_ref_idc, nal_type == 5);
            }
        }
        Some(())
    }

    fn decode_slice(&mut self, nal: &[u8], nal_ref_idc: u8, idr: bool) -> Option<()> {
        let rbsp = unescape(&nal[1..]);
        let mut br = BitReader::new(&rbsp);
        let first_mb = br.ue()? as usize;
        let slice_type = br.ue()? % 5;
        let kind = match slice_type {
            0 => SliceKind::P,
            1 => SliceKind::B,
            2 => SliceKind::I,
            _ => return None,
        };
        let _pps_id = br.ue()?;
        let frame_num = br.u(self.sps.log2_max_frame_num)?;
        if idr {
            let _ = br.ue()?;
            self.dpb.clear();
            for pic in &mut self.pics {
                pic.reference = false;
            }
            self.prev_poc_lsb = 0;
            self.prev_poc_msb = 0;
            // POC restarts at each IDR. Display order is GOP, then POC.
            if self.seen_idr {
                self.poc_epoch += 1;
            }
            self.seen_idr = true;
        }
        let poc_lsb = br.u(self.sps.log2_max_poc_lsb)? as i32;
        let poc = self.derive_poc(poc_lsb, idr, nal_ref_idc != 0);
        let mut direct_spatial = true;
        if kind == SliceKind::B {
            direct_spatial = br.u(1)? == 1;
        }
        let mut num_l0 = self.pps.ref_l0;
        let mut num_l1 = self.pps.ref_l1;
        let mut mods0 = Vec::new();
        let mut mods1 = Vec::new();
        if kind != SliceKind::I {
            if br.u(1)? == 1 {
                num_l0 = br.ue()? + 1;
                if kind == SliceKind::B {
                    num_l1 = br.ue()? + 1;
                }
            }
            mods0 = read_list_mods(&mut br)?;
            if kind == SliceKind::B {
                mods1 = read_list_mods(&mut br)?;
            }
        }
        let mut weights = Weights::plain();
        if (kind == SliceKind::P && self.pps.weighted_pred)
            || (kind == SliceKind::B && self.pps.weighted_bipred == 1)
        {
            weights = parse_weights(&mut br, kind, num_l0, num_l1)?;
        }
        if nal_ref_idc != 0 {
            if idr {
                let _ = br.u(1)?;
                let _ = br.u(1)?;
            } else if br.u(1)? == 1 {
                loop {
                    let op = br.ue()?;
                    if op == 0 {
                        break;
                    }
                    match op {
                        1 | 3 => {
                            let _ = br.ue()?;
                            if op == 3 {
                                let _ = br.ue()?;
                            }
                        }
                        2 => {
                            let _ = br.ue()?;
                        }
                        4 => {
                            let _ = br.ue()?;
                        }
                        5 => {}
                        6 => {
                            let _ = br.ue()?;
                        }
                        _ => return None,
                    }
                }
            }
        }
        let cabac_init = if kind != SliceKind::I { br.ue()? as usize } else { 0 };
        let qp = self.pps.init_qp + br.se()?;
        let mut disable_deblock = 0;
        let mut alpha_off = 0;
        let mut beta_off = 0;
        if self.pps.deblock_ctrl {
            disable_deblock = br.ue()?;
            if disable_deblock != 1 {
                alpha_off = br.se()? * 2;
                beta_off = br.se()? * 2;
            }
        }
        while !br.aligned() {
            if br.u(1)? != 1 {
                return None;
            }
        }
        let mut cab = Cabac::new(&rbsp, br.bit, qp, kind == SliceKind::I, cabac_init)?;
        let pic_idx = self.ensure_pic(frame_num, poc, self.poc_epoch, idr, nal_ref_idc != 0);
        let (mut list0, mut list1) = self.build_lists(kind, frame_num, poc, num_l0, num_l1);
        apply_list_mods(
            &mut list0,
            &mods0,
            &self.pics,
            &self.dpb,
            frame_num,
            self.sps.log2_max_frame_num,
            num_l0,
        );
        apply_list_mods(
            &mut list1,
            &mods1,
            &self.pics,
            &self.dpb,
            frame_num,
            self.sps.log2_max_frame_num,
            num_l1,
        );
        let mut slice = Slice {
            kind,
            first_mb,
            frame_num,
            poc,
            nal_ref_idc,
            idr,
            num_l0,
            num_l1,
            cabac_init,
            qp,
            disable_deblock,
            alpha_off,
            beta_off,
            direct_spatial,
            weights,
            poc0: list0.iter().map(|&i| self.pics[i].poc).collect(),
            poc1: list1.iter().map(|&i| self.pics[i].poc).collect(),
            list0,
            list1,
        };
        self.slice_seq = self.slice_seq.wrapping_add(1);
        let mut mb_addr = first_mb;
        let mb_count = self.sps.mb_w * self.sps.mb_h;
        let mut prev_qp_delta_nz = false;
        while mb_addr < mb_count {
            let skip = if kind != SliceKind::I {
                cab.decision(skip_ctx(kind, &self.pics[pic_idx], mb_addr, self.sps.mb_w))? == 1
            } else {
                false
            };
            if skip {
                self.decode_skip(pic_idx, mb_addr, &slice)?;
                prev_qp_delta_nz = false;
            } else {
                let qp_now = self.decode_mb(pic_idx, mb_addr, &mut slice, &mut cab, prev_qp_delta_nz)?;
                prev_qp_delta_nz = qp_now;
            }
            if cab.terminate()? == 1 {
                break;
            }
            mb_addr += 1;
        }
        if mb_addr + 1 >= mb_count || self.slice_done(pic_idx) {
            self.deblock(pic_idx, &slice);
            self.pics[pic_idx].decoded = true;
            if nal_ref_idc != 0 {
                self.store_ref(pic_idx);
            }
        }
        Some(())
    }

    fn slice_done(&self, pic_idx: usize) -> bool {
        self.pics[pic_idx].mbs.iter().all(|mb| mb.slice_id != 0)
    }

    fn derive_poc(&mut self, poc_lsb: i32, idr: bool, is_ref: bool) -> i32 {
        let max = 1i32 << self.sps.log2_max_poc_lsb;
        let msb = if idr {
            0
        } else if poc_lsb < self.prev_poc_lsb && self.prev_poc_lsb - poc_lsb >= max / 2 {
            self.prev_poc_msb + max
        } else if poc_lsb > self.prev_poc_lsb && poc_lsb - self.prev_poc_lsb > max / 2 {
            self.prev_poc_msb - max
        } else {
            self.prev_poc_msb
        };
        if is_ref {
            self.prev_poc_lsb = poc_lsb;
            self.prev_poc_msb = msb;
        }
        msb + poc_lsb
    }

    fn ensure_pic(&mut self, frame_num: u32, poc: i32, epoch: i32, idr: bool, reference: bool) -> usize {
        if let Some(idx) = self
            .pics
            .iter()
            .position(|p| p.epoch == epoch && p.poc == poc && !p.decoded)
        {
            return idx;
        }
        let mb_count = self.sps.mb_w * self.sps.mb_h;
        self.pics.push(Pic {
            y: vec![0; self.width * self.height],
            u: vec![0; self.width * self.height / 4],
            v: vec![0; self.width * self.height / 4],
            poc,
            epoch,
            frame_num,
            reference,
            mbs: vec![Mb::empty(); mb_count],
            decoded: false,
        });
        let _ = idr;
        self.pics.len() - 1
    }

    fn build_lists(
        &self,
        kind: SliceKind,
        frame_num: u32,
        poc: i32,
        num_l0: u32,
        num_l1: u32,
    ) -> (Vec<usize>, Vec<usize>) {
        let mut refs: Vec<usize> = self
            .dpb
            .iter()
            .copied()
            .filter(|&i| self.pics[i].reference)
            .collect();
        if kind == SliceKind::P {
            let max = 1u32 << self.sps.log2_max_frame_num;
            refs.sort_by_key(|&i| std::cmp::Reverse(frame_pic_num(self.pics[i].frame_num, frame_num, max)));
            refs.truncate(num_l0 as usize);
            return (refs, Vec::new());
        }
        if kind != SliceKind::B {
            return (Vec::new(), Vec::new());
        }
        let mut before: Vec<usize> = refs.iter().copied().filter(|&i| self.pics[i].poc < poc).collect();
        let mut after: Vec<usize> = refs.iter().copied().filter(|&i| self.pics[i].poc > poc).collect();
        before.sort_by_key(|&i| std::cmp::Reverse(self.pics[i].poc));
        after.sort_by_key(|&i| self.pics[i].poc);
        let mut l0 = before.clone();
        l0.extend(after.iter().copied());
        let mut l1 = after;
        l1.extend(before);
        if l0.len() > 1 && l0 == l1 {
            l1.swap(0, 1);
        }
        l0.truncate(num_l0 as usize);
        l1.truncate(num_l1 as usize);
        let _ = frame_num;
        (l0, l1)
    }

    fn store_ref(&mut self, pic_idx: usize) {
        self.pics[pic_idx].reference = true;
        if !self.dpb.contains(&pic_idx) {
            self.dpb.push(pic_idx);
        }
        while self.dpb.len() > self.sps.max_refs as usize {
            let old = self.dpb.remove(0);
            self.pics[old].reference = false;
        }
    }

    fn finish(self) -> Option<Video> {
        let mut pics = self.pics;
        pics.retain(|p| p.decoded);
        pics.sort_by_key(|p| (p.epoch, p.poc));
        let (cl, cr, ct, cb) = self.sps.crop;
        let width = self.width - cl - cr;
        let height = self.height - ct - cb;
        let mut frames = Vec::new();
        for pic in pics {
            frames.push(crop_frame(&pic, self.width, self.height, cl, cr, ct, cb));
        }
        if frames.is_empty() {
            return None;
        }
        Some(Video { width, height, frames })
    }
}

fn crop_frame(pic: &Pic, width: usize, height: usize, cl: usize, cr: usize, ct: usize, cb: usize) -> Frame {
    let ow = width - cl - cr;
    let oh = height - ct - cb;
    let mut y = vec![0u8; ow * oh];
    for row in 0..oh {
        let src = (row + ct) * width + cl;
        y[row * ow..(row + 1) * ow].copy_from_slice(&pic.y[src..src + ow]);
    }
    let cw = width / 2;
    let ch = height / 2;
    let ocw = ow / 2;
    let och = oh / 2;
    let mut u = vec![0u8; ocw * och];
    let mut v = vec![0u8; ocw * och];
    for row in 0..och {
        let src = (row + ct / 2) * cw + cl / 2;
        u[row * ocw..(row + 1) * ocw].copy_from_slice(&pic.u[src..src + ocw]);
        v[row * ocw..(row + 1) * ocw].copy_from_slice(&pic.v[src..src + ocw]);
    }
    let _ = (ch, cb);
    Frame { y, u, v }
}

fn unescape(data: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(data.len());
    let mut i = 0;
    while i < data.len() {
        if i + 2 < data.len() && data[i] == 0 && data[i + 1] == 0 && data[i + 2] == 3 {
            out.extend_from_slice(&data[i..i + 2]);
            i += 3;
        } else {
            out.push(data[i]);
            i += 1;
        }
    }
    out
}

fn parse_sps(nal: &[u8]) -> Option<Sps> {
    let rbsp = unescape(nal.get(1..)?);
    let mut br = BitReader::new(&rbsp);
    let profile = br.u(8)?;
    let _ = br.u(8)?;
    let _ = br.u(8)?;
    let _ = br.ue()?;
    let mut chroma = 1;
    if matches!(profile, 100 | 110 | 122 | 244 | 44 | 83 | 86 | 118 | 128 | 138 | 139 | 134 | 135) {
        chroma = br.ue()?;
        if chroma == 3 {
            let _ = br.u(1)?;
        }
        let _ = br.ue()?;
        let _ = br.ue()?;
        let _ = br.u(1)?;
        if br.u(1)? == 1 {
            return None;
        }
    }
    let log2_max_frame_num = br.ue()? + 4;
    let poc_type = br.ue()?;
    if poc_type != 0 {
        return None;
    }
    let log2_max_poc_lsb = br.ue()? + 4;
    let max_refs = br.ue()?;
    let _ = br.u(1)?;
    let mb_w = br.ue()? as usize + 1;
    let mb_h = br.ue()? as usize + 1;
    let frame_mbs_only = br.u(1)? == 1;
    if !frame_mbs_only {
        let _ = br.u(1)?;
    }
    let direct_8x8 = br.u(1)? == 1;
    let mut crop = (0, 0, 0, 0);
    if br.u(1)? == 1 {
        let sub_w = 2;
        let sub_h = 2;
        crop = (
            br.ue()? as usize * sub_w,
            br.ue()? as usize * sub_w,
            br.ue()? as usize * sub_h,
            br.ue()? as usize * sub_h,
        );
    }
    Some(Sps {
        chroma,
        log2_max_frame_num,
        poc_type,
        log2_max_poc_lsb,
        max_refs,
        mb_w,
        mb_h,
        frame_mbs_only,
        direct_8x8,
        crop,
    })
}

fn parse_pps(nal: &[u8]) -> Option<Pps> {
    let rbsp = unescape(nal.get(1..)?);
    let mut br = BitReader::new(&rbsp);
    let _ = br.ue()?;
    let _ = br.ue()?;
    let cabac = br.u(1)? == 1;
    let _ = br.u(1)?;
    if br.ue()? != 0 {
        return None;
    }
    let ref_l0 = br.ue()? + 1;
    let ref_l1 = br.ue()? + 1;
    let weighted_pred = br.u(1)? == 1;
    let weighted_bipred = br.u(2)?;
    let init_qp = br.se()? + 26;
    let _ = br.se()?;
    let chroma_qp = br.se()?;
    let deblock_ctrl = br.u(1)? == 1;
    let _ = br.u(1)?;
    let _ = br.u(1)?;
    let mut transform_8x8 = false;
    let mut chroma_qp2 = chroma_qp;
    if br.bit < rbsp.len() * 8 {
        transform_8x8 = br.u(1)? == 1;
        if br.u(1)? == 1 {
            return None;
        }
        chroma_qp2 = br.se()?;
    }
    Some(Pps {
        cabac,
        ref_l0,
        ref_l1,
        weighted_pred,
        weighted_bipred,
        init_qp,
        chroma_qp,
        chroma_qp2,
        deblock_ctrl,
        transform_8x8,
    })
}

fn parse_weights(br: &mut BitReader, kind: SliceKind, n0: u32, n1: u32) -> Option<Weights> {
    let mut w = Weights::plain();
    w.explicit = true;
    w.luma_denom = br.ue()?;
    w.chroma_denom = br.ue()?;
    let lists = if kind == SliceKind::B { 2 } else { 1 };
    let counts = [n0, n1];
    for lx in 0..lists {
        for i in 0..counts[lx] as usize {
            if br.u(1)? == 1 {
                w.luma[lx][i] = (br.se()?, br.se()?);
            } else {
                w.luma[lx][i] = (1 << w.luma_denom, 0);
            }
            if br.u(1)? == 1 {
                w.chroma[lx][i][0] = (br.se()?, br.se()?);
                w.chroma[lx][i][1] = (br.se()?, br.se()?);
            } else {
                w.chroma[lx][i] = [(1 << w.chroma_denom, 0); 2];
            }
        }
    }
    Some(w)
}

fn demux_mp4(data: &[u8]) -> Option<(Vec<u8>, Vec<u8>, Vec<Vec<u8>>)> {
    let trak = video_trak(data)?;
    let mut sps = None;
    let mut pps = None;
    walk_boxes(trak, 0, trak.len(), &mut |kind, body| {
        if kind == b"avcC" && body.len() > 6 {
            let mut p = 5usize;
            let nsps = body[p] & 31;
            p += 1;
            if nsps > 0 && p + 2 <= body.len() {
                let ln = u16::from_be_bytes(body[p..p + 2].try_into().ok()?) as usize;
                p += 2;
                sps = Some(body.get(p..p + ln)?.to_vec());
                p += ln;
            }
            if p < body.len() {
                let npps = body[p];
                p += 1;
                if npps > 0 && p + 2 <= body.len() {
                    let ln = u16::from_be_bytes(body[p..p + 2].try_into().ok()?) as usize;
                    p += 2;
                    pps = Some(body.get(p..p + ln)?.to_vec());
                }
            }
        }
        Some(())
    })?;
    let stsz = find_box_body(trak, b"stsz")?.to_vec();
    let stco = find_box_body(trak, b"stco")?.to_vec();
    let mdat = find_box_body(data, b"mdat");
    let mdat_body_start = find_mdat_payload(data)?;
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
    let stsc = find_box_body(trak, b"stsc")?;
    let nstsc = u32::from_be_bytes(stsc.get(4..8)?.try_into().ok()?) as usize;
    let mut stsc_rows = Vec::new();
    for i in 0..nstsc {
        let at = 8 + i * 12;
        stsc_rows.push((
            u32::from_be_bytes(stsc.get(at..at + 4)?.try_into().ok()?) as usize,
            u32::from_be_bytes(stsc.get(at + 4..at + 8)?.try_into().ok()?) as usize,
        ));
    }
    let mut samples = Vec::new();
    let mut sample_i = 0usize;
    for (chunk_i, &chunk_off) in chunks.iter().enumerate() {
        let chunk_no = chunk_i + 1;
        let mut per = stsc_rows.first().map(|r| r.1).unwrap_or(1);
        for &(first, count) in &stsc_rows {
            if chunk_no >= first {
                per = count;
            }
        }
        let mut off = chunk_off;
        for _ in 0..per {
            let size = *sizes.get(sample_i)?;
            samples.push(data.get(off..off + size)?.to_vec());
            off += size;
            sample_i += 1;
        }
    }
    if sample_i != sizes.len() {
        return None;
    }
    let _ = (mdat, mdat_body_start);
    Some((sps?, pps?, samples))
}

fn video_trak(data: &[u8]) -> Option<&[u8]> {
    let moov = find_box_body(data, b"moov")?;
    let mut at = 0usize;
    while at + 8 <= moov.len() {
        let size = u32::from_be_bytes(moov[at..at + 4].try_into().ok()?) as usize;
        let kind = moov.get(at + 4..at + 8)?;
        if size < 8 || at + size > moov.len() {
            return None;
        }
        if kind == b"trak" {
            let body = &moov[at + 8..at + size];
            if find_box_body(body, b"hdlr").and_then(|hdlr| hdlr.get(8..12)) == Some(&b"vide"[..]) {
                return Some(body);
            }
        }
        at += size;
    }
    None
}

fn find_box_body<'a>(data: &'a [u8], want: &[u8]) -> Option<&'a [u8]> {
    fn walk<'a>(data: &'a [u8], start: usize, end: usize, want: &[u8]) -> Option<&'a [u8]> {
        let mut at = start;
        while at + 8 <= end {
            let size = u32::from_be_bytes(data[at..at + 4].try_into().ok()?) as usize;
            let kind = data.get(at + 4..at + 8)?;
            if size < 8 || at + size > end {
                return None;
            }
            let body = &data[at + 8..at + size];
            if kind == want {
                return Some(body);
            }
            if matches!(kind, b"moov" | b"trak" | b"mdia" | b"minf" | b"stbl") {
                if let Some(found) = walk(body, 0, body.len(), want) {
                    return Some(found);
                }
            }
            at += size;
        }
        None
    }
    walk(data, 0, data.len(), want)
}

fn find_mdat_payload(data: &[u8]) -> Option<usize> {
    let mut at = 0usize;
    while at + 8 <= data.len() {
        let size = u32::from_be_bytes(data[at..at + 4].try_into().ok()?) as usize;
        let kind = &data[at + 4..at + 8];
        if kind == b"mdat" {
            return Some(at + 8);
        }
        if size < 8 {
            return None;
        }
        at += size;
    }
    None
}

fn walk_boxes(data: &[u8], start: usize, end: usize, f: &mut dyn FnMut(&[u8], &[u8]) -> Option<()>) -> Option<()> {
    let mut at = start;
    while at + 8 <= end {
        let mut size = u32::from_be_bytes(data[at..at + 4].try_into().ok()?) as usize;
        let kind = data.get(at + 4..at + 8)?;
        let mut hdr = 8usize;
        if size == 1 {
            size = u64::from_be_bytes(data.get(at + 8..at + 16)?.try_into().ok()?) as usize;
            hdr = 16;
        }
        if size < hdr || at + size > end {
            return None;
        }
        let body = &data[at + hdr..at + size];
        f(kind, body)?;
        if matches!(kind, b"moov" | b"trak" | b"mdia" | b"minf" | b"stbl" | b"stsd") {
            let inner = if kind == b"stsd" { 8 } else { 0 };
            if body.len() >= inner {
                walk_boxes(body, inner, body.len(), f)?;
            }
        } else if kind == b"avc1" && body.len() > 78 {
            walk_boxes(body, 78, body.len(), f)?;
        }
        at += size;
    }
    Some(())
}

fn skip_ctx(kind: SliceKind, pic: &Pic, mb: usize, mb_w: usize) -> usize {
    let base = if kind == SliceKind::B { 24 } else { 11 };
    let left = mb % mb_w != 0 && pic.mbs[mb - 1].slice_id != 0 && !pic.mbs[mb - 1].skip;
    let up = mb >= mb_w && pic.mbs[mb - mb_w].slice_id != 0 && !pic.mbs[mb - mb_w].skip;
    base + usize::from(left) + usize::from(up)
}

fn chroma_qp(qpy: i32, off: i32) -> i32 {
    let qpi = (qpy + off).clamp(0, 51);
    if qpi < 30 {
        qpi
    } else {
        i32::from(QPC[(qpi - 30) as usize])
    }
}

fn clip8(v: i32) -> u8 {
    v.clamp(0, 255) as u8
}

fn median3(a: i32, b: i32, c: i32) -> i32 {
    a + b + c - a.min(b).min(c) - a.max(b).max(c)
}

impl Decoder {
    fn decode_skip(&mut self, pic_idx: usize, mb_addr: usize, slice: &Slice) -> Option<()> {
        let mut mb = Mb::empty();
        mb.skip = true;
        mb.slice_id = self.slice_seq;
        mb.qp = if mb_addr == 0 {
            slice.qp
        } else {
            self.pics[pic_idx].mbs[mb_addr - 1].qp
        };
        if slice.kind == SliceKind::P {
            let mv = self.p_skip_mv(pic_idx, mb_addr);
            for i in 0..16 {
                mb.mv[i][0] = mv;
                mb.ref4[i][0] = 0;
                mb.pred_flag[i][0] = true;
            }
        } else {
            mb.mb_type_bdirect = true;
            if self.fill_direct(pic_idx, mb_addr, slice, &mut mb).is_none() {
                self.conceal_direct(slice, &mut mb);
            }
        }
        self.pics[pic_idx].mbs[mb_addr] = mb;
        self.bind_refs(pic_idx, mb_addr, slice);
        self.reconstruct_inter(pic_idx, mb_addr, slice)?;
        Some(())
    }

    fn bind_refs(&mut self, pic_idx: usize, mb_addr: usize, slice: &Slice) {
        let mb = &mut self.pics[pic_idx].mbs[mb_addr];
        for i in 0..16 {
            for list in 0..2 {
                mb.ref_pic[i][list] = if mb.pred_flag[i][list] {
                    let refs = if list == 0 { &slice.list0 } else { &slice.list1 };
                    let refi = mb.ref4[i][list];
                    if refi >= 0 {
                        refs.get(refi as usize).map(|&pic| pic as i32).unwrap_or(-1)
                    } else {
                        -1
                    }
                } else {
                    -1
                };
            }
        }
    }

    fn conceal_direct(&self, slice: &Slice, mb: &mut Mb) {
        let use0 = !slice.list0.is_empty();
        let use1 = !slice.list1.is_empty();
        for i in 0..16 {
            mb.mv[i] = [[0, 0], [0, 0]];
            mb.ref4[i] = [0, 0];
            mb.pred_flag[i] = [use0, use1];
            mb.direct[i] = true;
        }
        if !use0 && !use1 {
            mb.pred_flag = [[false; 2]; 16];
        }
    }

    fn decode_pcm(
        &mut self,
        pic_idx: usize,
        mb_addr: usize,
        slice: &mut Slice,
        cab: &mut Cabac,
    ) -> Option<bool> {
        if cab.align_pcm().is_none() {
            return None;
        }
        let mb_x = (mb_addr % self.sps.mb_w) * 16;
        let mb_y = (mb_addr / self.sps.mb_w) * 16;
        let width = self.width;
        for y in 0..16 {
            for x in 0..16 {
                let sample = cab.read_pcm_byte()?;
                let px = mb_x + x;
                let py = mb_y + y;
                if px < width && py < self.height {
                    self.pics[pic_idx].y[py * width + px] = sample;
                }
            }
        }
        let cw = width / 2;
        for y in 0..8 {
            for x in 0..8 {
                let sample = cab.read_pcm_byte()?;
                let px = mb_x / 2 + x;
                let py = mb_y / 2 + y;
                if px < cw && py < self.height / 2 {
                    self.pics[pic_idx].u[py * cw + px] = sample;
                }
            }
        }
        for y in 0..8 {
            for x in 0..8 {
                let sample = cab.read_pcm_byte()?;
                let px = mb_x / 2 + x;
                let py = mb_y / 2 + y;
                if px < cw && py < self.height / 2 {
                    self.pics[pic_idx].v[py * cw + px] = sample;
                }
            }
        }
        cab.reinit_engine()?;
        let mut mb = Mb::empty();
        mb.slice_id = self.slice_seq;
        mb.intra = true;
        mb.pcm = true;
        mb.qp = 0;
        mb.nnz_l = [16; 16];
        mb.nnz_c = [[16; 4]; 2];
        mb.nnz_ldc = 16;
        mb.nnz_cdc = [16; 2];
        mb.modes = [2; 16];
        self.pics[pic_idx].mbs[mb_addr] = mb;
        slice.qp = 0;
        Some(false)
    }

    fn decode_mb(
        &mut self,
        pic_idx: usize,
        mb_addr: usize,
        slice: &mut Slice,
        cab: &mut Cabac,
        prev_qp_nz: bool,
    ) -> Option<bool> {
        let mut mb = Mb::empty();
        mb.slice_id = self.slice_seq;
        let mb_type = read_mb_type(cab, slice.kind, &self.pics[pic_idx], mb_addr, self.sps.mb_w)?;
        let intra_cut = intra_base(slice.kind);
        if slice.kind == SliceKind::I || mb_type >= intra_cut {
            let intra_type = mb_type - if slice.kind == SliceKind::I { 0 } else { intra_cut };
            mb.intra = true;
            if intra_type == 25 {
                return self.decode_pcm(pic_idx, mb_addr, slice, cab);
            }
            if intra_type == 0 {
                if self.pps.transform_8x8 {
                    mb.transform8 =
                        cab.decision(399 + t8_inc(&self.pics[pic_idx], mb_addr, self.sps.mb_w))? == 1;
                }
                mb.i8x8 = mb.transform8;
                mb.i4 = !mb.transform8;
                read_intra_modes(cab, &self.pics[pic_idx], mb_addr, self.sps.mb_w, &mut mb)?;
                mb.chroma_pred = read_chroma_pred(cab, &self.pics[pic_idx], mb_addr, self.sps.mb_w)?;
                let cbp = read_cbp(cab, &self.pics[pic_idx], mb_addr, self.sps.mb_w)?;
                mb.cbp_l = cbp & 15;
                mb.cbp_c = cbp >> 4;
            } else {
                mb.i16 = true;
                let t = intra_type - 1;
                mb.pred16 = (t % 4) as u8;
                mb.cbp_c = ((t / 4) % 3) as u8;
                mb.cbp_l = if t / 12 == 1 { 15 } else { 0 };
                mb.chroma_pred = read_chroma_pred(cab, &self.pics[pic_idx], mb_addr, self.sps.mb_w)?;
            }
        } else {
            read_inter(self, pic_idx, mb_addr, slice, cab, &mut mb, mb_type)?;
            let cbp = read_cbp(cab, &self.pics[pic_idx], mb_addr, self.sps.mb_w)?;
            mb.cbp_l = cbp & 15;
            mb.cbp_c = cbp >> 4;
            if self.pps.transform_8x8 && mb.cbp_l != 0 && allows_8x8(&mb, self.sps.direct_8x8) {
                mb.transform8 =
                    cab.decision(399 + t8_inc(&self.pics[pic_idx], mb_addr, self.sps.mb_w))? == 1;
            }
        }
        let mut qp_delta = 0;
        if mb.cbp_l != 0 || mb.cbp_c != 0 || mb.i16 {
            qp_delta = read_qp_delta(cab, prev_qp_nz)?;
        }
        let prev_qp = if mb_addr == 0 {
            slice.qp
        } else {
            self.pics[pic_idx].mbs[mb_addr - 1].qp
        };
        mb.qp = (prev_qp + qp_delta).rem_euclid(52);
        slice.qp = mb.qp;
        let mut dc_l = [0i32; 16];
        let mut coeff4 = [[0i32; 16]; 16];
        let mut coeff8 = [[0i32; 64]; 4];
        self.pics[pic_idx].mbs[mb_addr] = mb.clone();
        if mb.i16 {
            let mut raw = [0i32; 16];
            mb.nnz_ldc = read_residual(cab, 0, &self.pics[pic_idx], mb_addr, self.sps.mb_w, 0, &mut raw)?;
            self.pics[pic_idx].mbs[mb_addr].nnz_ldc = mb.nnz_ldc;
            dc_l = inverse_scan4(&raw);
        }
        if mb.transform8 {
            for g in 0..4 {
                if mb.cbp_l & (1 << g) != 0 {
                    let mut raw = [0i32; 64];
                    let nnz = read_residual8(cab, &mut raw)?;
                    coeff8[g] = inverse_scan8(&raw);
                    for b in 0..4 {
                        let flag = if nnz > 0 { 1 } else { 0 };
                        mb.nnz_l[group_blocks(g)[b]] = flag;
                        self.pics[pic_idx].mbs[mb_addr].nnz_l[group_blocks(g)[b]] = flag;
                    }
                }
            }
        } else {
            for i4 in 0..16 {
                let (bx, by) = BLK_XY[i4];
                let g = (by / 2) * 2 + (bx / 2);
                if mb.cbp_l & (1 << g) == 0 {
                    continue;
                }
                let mut raw = [0i32; 16];
                let cat = if mb.i16 { 1 } else { 2 };
                let nnz = read_residual(cab, cat, &self.pics[pic_idx], mb_addr, self.sps.mb_w, i4, &mut raw)?;
                mb.nnz_l[i4] = nnz;
                self.pics[pic_idx].mbs[mb_addr].nnz_l[i4] = nnz;
                coeff4[i4] = inverse_scan4(&raw);
            }
        }
        let mut dc_c = [[0i32; 4]; 2];
        let mut ac_c = [[[0i32; 16]; 4]; 2];
        if mb.cbp_c != 0 {
            for c in 0..2 {
                let mut raw = [0i32; 16];
                mb.nnz_cdc[c] = read_residual(cab, 3, &self.pics[pic_idx], mb_addr, self.sps.mb_w, c, &mut raw)?;
                self.pics[pic_idx].mbs[mb_addr].nnz_cdc[c] = mb.nnz_cdc[c];
                dc_c[c].copy_from_slice(&raw[..4]);
            }
        }
        if mb.cbp_c == 2 {
            for c in 0..2 {
                for i4 in 0..4 {
                    let mut raw = [0i32; 16];
                    mb.nnz_c[c][i4] =
                        read_residual(cab, 4, &self.pics[pic_idx], mb_addr, self.sps.mb_w, c * 4 + i4, &mut raw)?;
                    self.pics[pic_idx].mbs[mb_addr].nnz_c[c][i4] = mb.nnz_c[c][i4];
                    ac_c[c][i4] = inverse_scan4(&raw);
                }
            }
        }
        let intra = mb.intra;
        self.pics[pic_idx].mbs[mb_addr] = mb;
        if intra {
            if self.reconstruct_intra(pic_idx, mb_addr, &dc_l, &coeff4, &coeff8, &dc_c, &ac_c).is_none() {
                return None;
            }
        } else {
            self.bind_refs(pic_idx, mb_addr, slice);
            if self.reconstruct_inter(pic_idx, mb_addr, slice).is_none() {
                return None;
            }
            self.add_inter_residual(pic_idx, mb_addr, &coeff4, &coeff8, &dc_c, &ac_c)?;
        }
        Some(qp_delta != 0)
    }

    fn p_skip_mv(&self, pic_idx: usize, mb_addr: usize) -> [i16; 2] {
        let mb_w = self.sps.mb_w;
        let pic = &self.pics[pic_idx];
        let left_ok = mb_addr % mb_w != 0 && pic.mbs[mb_addr - 1].slice_id != 0;
        let up_ok = mb_addr >= mb_w && pic.mbs[mb_addr - mb_w].slice_id != 0;
        if !left_ok || !up_ok {
            return [0, 0];
        }
        let left = neighbour_mv(pic, mb_addr, mb_w, 0, 0, -1, 0, 0);
        let up = neighbour_mv(pic, mb_addr, mb_w, 0, 0, 0, -1, 0);
        if (left.2 == 0 && left.0 == [0, 0]) || (up.2 == 0 && up.0 == [0, 0]) {
            return [0, 0];
        }
        self.predict_mv(pic_idx, mb_addr, 0, 0, 0, 0, None)
    }

    fn predict_mv(
        &self,
        pic_idx: usize,
        mb_addr: usize,
        bx: usize,
        by: usize,
        list: usize,
        refi: i8,
        part: Option<(usize, usize, usize, usize)>,
    ) -> [i16; 2] {
        let mb_w = self.sps.mb_w;
        let pic = &self.pics[pic_idx];
        let a = neighbour_mv(pic, mb_addr, mb_w, bx, by, -1, 0, list);
        let mut b = neighbour_mv(pic, mb_addr, mb_w, bx, by, 0, -1, list);
        let c_dx = part_width(part);
        let c_available = neighbour_part_available(pic, mb_addr, mb_w, bx, by, c_dx, -1, list);
        let mut c = if c_available {
            neighbour_mv(pic, mb_addr, mb_w, bx, by, c_dx, -1, list)
        } else {
            neighbour_mv(pic, mb_addr, mb_w, bx, by, -1, -1, list)
        };
        let b_available = neighbour_part_available(pic, mb_addr, mb_w, bx, by, 0, -1, list);
        let c_after = c_available || neighbour_part_available(pic, mb_addr, mb_w, bx, by, -1, -1, list);
        let a_available = neighbour_part_available(pic, mb_addr, mb_w, bx, by, -1, 0, list);
        if !b_available && !c_after && a_available {
            b = a;
            c = a;
        }
        if let Some((px, py, pw, ph)) = part {
            if pw == 16 && ph == 8 && py == 0 && b.2 == refi {
                return b.0;
            }
            if pw == 16 && ph == 8 && py == 8 && a.2 == refi {
                return a.0;
            }
            if pw == 8 && ph == 16 && px == 0 && a.2 == refi {
                return a.0;
            }
            if pw == 8 && ph == 16 && px == 8 && c.2 == refi {
                return c.0;
            }
        }
        let refs = [a.2, b.2, c.2];
        let mvs = [a.0, b.0, c.0];
        let matches = refs.iter().filter(|&&r| r == refi).count();
        if matches == 1 {
            let i = refs.iter().position(|&r| r == refi).unwrap();
            return mvs[i];
        }
        [
            median3(mvs[0][0] as i32, mvs[1][0] as i32, mvs[2][0] as i32) as i16,
            median3(mvs[0][1] as i32, mvs[1][1] as i32, mvs[2][1] as i32) as i16,
        ]
    }

    fn fill_direct(&self, pic_idx: usize, mb_addr: usize, slice: &Slice, mb: &mut Mb) -> Option<()> {
        if slice.direct_spatial {
            self.spatial_direct(pic_idx, mb_addr, slice, mb)
        } else {
            self.temporal_direct(pic_idx, mb_addr, slice, mb)
        }
    }

    fn spatial_direct(&self, pic_idx: usize, mb_addr: usize, slice: &Slice, mb: &mut Mb) -> Option<()> {
        let mb_w = self.sps.mb_w;
        let pic = &self.pics[pic_idx];
        let mut refs = [-1i8; 2];
        let mut mvs = [[0i16; 2]; 2];
        for list in 0..2 {
            let a = neighbour_mv(pic, mb_addr, mb_w, 0, 0, -1, 0, list);
            let b = neighbour_mv(pic, mb_addr, mb_w, 0, 0, 0, -1, list);
            let mut c = neighbour_mv(pic, mb_addr, mb_w, 0, 0, 4, -1, list);
            if !neighbour_part_available(pic, mb_addr, mb_w, 0, 0, 4, -1, list) {
                c = neighbour_mv(pic, mb_addr, mb_w, 0, 0, -1, -1, list);
            }
            refs[list] = min_positive(a.2, min_positive(b.2, c.2));
            let rr = [a.2, b.2, c.2];
            let mm = [a.0, b.0, c.0];
            let matches = rr.iter().filter(|&&r| r == refs[list] && r >= 0).count();
            mvs[list] = if refs[list] < 0 {
                [0, 0]
            } else if matches == 1 {
                mm[rr.iter().position(|&r| r == refs[list]).unwrap()]
            } else {
                [
                    median3(mm[0][0] as i32, mm[1][0] as i32, mm[2][0] as i32) as i16,
                    median3(mm[0][1] as i32, mm[1][1] as i32, mm[2][1] as i32) as i16,
                ]
            };
        }
        let mut zero = refs[0] < 0 && refs[1] < 0;
        if zero {
            refs = [0, 0];
        }
        let col = *slice.list1.first()?;
        let col_mb = &self.pics[col].mbs[mb_addr];
        for i in 0..16 {
            let mut mv0 = mvs[0];
            let mut mv1 = mvs[1];
            let mut r0 = refs[0];
            let mut r1 = refs[1];
            if !zero && !col_mb.intra {
                let col_ref = if col_mb.pred_flag[i][0] {
                    col_mb.ref4[i][0]
                } else {
                    col_mb.ref4[i][1]
                };
                let col_mv = if col_mb.pred_flag[i][0] {
                    col_mb.mv[i][0]
                } else {
                    col_mb.mv[i][1]
                };
                let stationary = col_ref == 0 && col_mv[0].abs() <= 1 && col_mv[1].abs() <= 1;
                if stationary {
                    if r0 == 0 {
                        mv0 = [0, 0];
                    }
                    if r1 == 0 {
                        mv1 = [0, 0];
                    }
                }
            }
            if r0 < 0 || r0 as usize >= slice.list0.len() {
                r0 = if slice.list0.is_empty() { -1 } else { 0 };
                if r0 < 0 {
                    mv0 = [0, 0];
                }
            }
            if r1 < 0 || r1 as usize >= slice.list1.len() {
                r1 = if slice.list1.is_empty() { -1 } else { 0 };
                if r1 < 0 {
                    mv1 = [0, 0];
                }
            }
            mb.ref4[i][0] = r0;
            mb.ref4[i][1] = r1;
            mb.mv[i][0] = mv0;
            mb.mv[i][1] = mv1;
            mb.pred_flag[i][0] = refs[0] >= 0 || zero;
            mb.pred_flag[i][1] = refs[1] >= 0 || zero;
            if !mb.pred_flag[i][0] && !mb.pred_flag[i][1] {
                mb.pred_flag[i][0] = true;
                mb.pred_flag[i][1] = true;
            }
            mb.direct[i] = true;
        }
        Some(())
    }

    fn temporal_direct(&self, _pic_idx: usize, mb_addr: usize, slice: &Slice, mb: &mut Mb) -> Option<()> {
        let col = *slice.list1.first()?;
        if slice.list0.is_empty() {
            return None;
        }
        let col_pic = &self.pics[col];
        let col_mb = col_pic.mbs.get(mb_addr)?;
        let poc1 = col_pic.poc;
        let curr = slice.poc;
        for i in 0..16 {
            let (col_mv, col_ref_pic) = if col_mb.intra || col_mb.slice_id == 0 {
                ([0, 0], -1)
            } else if col_mb.pred_flag[i][0] {
                (col_mb.mv[i][0], col_mb.ref_pic[i][0])
            } else if col_mb.pred_flag[i][1] {
                (col_mb.mv[i][1], col_mb.ref_pic[i][1])
            } else {
                ([0, 0], -1)
            };
            // The collocated index belongs to that picture's list. Map the same
            // reference picture into the current slice's list 0.
            let ref0 = if col_ref_pic >= 0 {
                slice
                    .list0
                    .iter()
                    .position(|&pic| pic as i32 == col_ref_pic)
                    .unwrap_or(0) as i8
            } else {
                0
            };
            let poc0 = self.pics[slice.list0[ref0 as usize]].poc;
            let (mv0, mv1) = scale_direct(col_mv, curr, poc0, poc1);
            mb.mv[i][0] = mv0;
            mb.mv[i][1] = mv1;
            mb.ref4[i][0] = ref0;
            mb.ref4[i][1] = 0;
            mb.pred_flag[i] = [true, slice.list1.first().is_some()];
            mb.direct[i] = true;
        }
        Some(())
    }

    fn reconstruct_intra(
        &mut self,
        pic_idx: usize,
        mb_addr: usize,
        dc_l: &[i32; 16],
        coeff4: &[[i32; 16]; 16],
        coeff8: &[[i32; 64]; 4],
        dc_c: &[[i32; 4]; 2],
        ac_c: &[[[i32; 16]; 4]; 2],
    ) -> Option<()> {
        let mb = self.pics[pic_idx].mbs[mb_addr].clone();
        let mb_x = (mb_addr % self.sps.mb_w) * 16;
        let mb_y = (mb_addr / self.sps.mb_w) * 16;
        if mb.i16 {
            let pred = self.predict_i16(pic_idx, mb_addr, mb.pred16)?;
            let dc = hadamard_luma_dc(dc_l, mb.qp);
            for i4 in 0..16 {
                let (bx, by) = BLK_XY[i4];
                let mut block = coeff4[i4];
                block[0] = dc[by * 4 + bx];
                let res = transform4(&block, mb.qp, true);
                for y in 0..4 {
                    for x in 0..4 {
                        let px = mb_x + bx * 4 + x;
                        let py = mb_y + by * 4 + y;
                        let v = pred[(by * 4 + y) * 16 + bx * 4 + x] as i32 + res[y * 4 + x];
                        self.pics[pic_idx].y[py * self.width + px] = clip8(v);
                    }
                }
            }
        } else if mb.i8x8 {
            for g in 0..4 {
                let ox = (g % 2) * 8;
                let oy = (g / 2) * 8;
                let mode = mb.modes[group_blocks(g)[0]];
                let pred = self.predict_i8(pic_idx, mb_x + ox, mb_y + oy, mode)?;
                let res = if mb.cbp_l & (1 << g) != 0 {
                    transform8(&coeff8[g], mb.qp)
                } else {
                    [0; 64]
                };
                for y in 0..8 {
                    for x in 0..8 {
                        let px = mb_x + ox + x;
                        let py = mb_y + oy + y;
                        self.pics[pic_idx].y[py * self.width + px] = clip8(pred[y * 8 + x] as i32 + res[y * 8 + x]);
                    }
                }
            }
        } else {
            for i4 in 0..16 {
                let (bx, by) = BLK_XY[i4];
                let px = mb_x + bx * 4;
                let py = mb_y + by * 4;
                let pred = self.predict_i4(pic_idx, px, py, mb.modes[i4])?;
                let res = if mb.nnz_l[i4] > 0 || (mb.cbp_l & (1 << ((by / 2) * 2 + bx / 2))) != 0 {
                    transform4(&coeff4[i4], mb.qp, false)
                } else {
                    [0; 16]
                };
                for y in 0..4 {
                    for x in 0..4 {
                        self.pics[pic_idx].y[(py + y) * self.width + px + x] =
                            clip8(pred[y * 4 + x] as i32 + res[y * 4 + x]);
                    }
                }
            }
        }
        self.reconstruct_chroma(pic_idx, mb_addr, dc_c, ac_c, true)
    }

    fn reconstruct_inter(&mut self, pic_idx: usize, mb_addr: usize, slice: &Slice) -> Option<()> {
        let mb = self.pics[pic_idx].mbs[mb_addr].clone();
        let mb_x = (mb_addr % self.sps.mb_w) * 16;
        let mb_y = (mb_addr / self.sps.mb_w) * 16;
        for i4 in 0..16 {
            let (bx, by) = BLK_XY[i4];
            for y in 0..4 {
                for x in 0..4 {
                    let px = mb_x + bx * 4 + x;
                    let py = mb_y + by * 4 + y;
                    let sample = self.predict_inter_luma(pic_idx, slice, &mb, i4, px, py)?;
                    self.pics[pic_idx].y[py * self.width + px] = sample;
                }
            }
        }
        let cw = self.width / 2;
        for c in 0..2 {
            for i4 in 0..4 {
                let bx = i4 % 2;
                let by = i4 / 2;
                for y in 0..4 {
                    for x in 0..4 {
                        let px = mb_x / 2 + bx * 4 + x;
                        let py = mb_y / 2 + by * 4 + y;
                        let luma_blk = (by * 2) * 4 + (bx * 2); // approximate via corresponding luma 8x8 origin
                        let src_blk = ((by * 8) / 4) * 2 + (bx * 8) / 4;
                        let _ = (luma_blk, src_blk);
                        let i4l = ((by * 2) << 1) + bx * 2; // not exact index; use pixel
                        let _ = i4l;
                        let sample = self.predict_inter_chroma(pic_idx, slice, &mb, px, py, c)?;
                        if c == 0 {
                            self.pics[pic_idx].u[py * cw + px] = sample;
                        } else {
                            self.pics[pic_idx].v[py * cw + px] = sample;
                        }
                    }
                }
            }
        }
        Some(())
    }

    fn add_inter_residual(
        &mut self,
        pic_idx: usize,
        mb_addr: usize,
        coeff4: &[[i32; 16]; 16],
        coeff8: &[[i32; 64]; 4],
        dc_c: &[[i32; 4]; 2],
        ac_c: &[[[i32; 16]; 4]; 2],
    ) -> Option<()> {
        let mb = self.pics[pic_idx].mbs[mb_addr].clone();
        let mb_x = (mb_addr % self.sps.mb_w) * 16;
        let mb_y = (mb_addr / self.sps.mb_w) * 16;
        if mb.transform8 {
            for g in 0..4 {
                if mb.cbp_l & (1 << g) == 0 {
                    continue;
                }
                let res = transform8(&coeff8[g], mb.qp);
                let ox = (g % 2) * 8;
                let oy = (g / 2) * 8;
                for y in 0..8 {
                    for x in 0..8 {
                        let i = (mb_y + oy + y) * self.width + mb_x + ox + x;
                        self.pics[pic_idx].y[i] = clip8(self.pics[pic_idx].y[i] as i32 + res[y * 8 + x]);
                    }
                }
            }
        } else {
            for i4 in 0..16 {
                let (bx, by) = BLK_XY[i4];
                let g = (by / 2) * 2 + bx / 2;
                if mb.cbp_l & (1 << g) == 0 {
                    continue;
                }
                let res = transform4(&coeff4[i4], mb.qp, false);
                for y in 0..4 {
                    for x in 0..4 {
                        let i = (mb_y + by * 4 + y) * self.width + mb_x + bx * 4 + x;
                        self.pics[pic_idx].y[i] = clip8(self.pics[pic_idx].y[i] as i32 + res[y * 4 + x]);
                    }
                }
            }
        }
        self.reconstruct_chroma(pic_idx, mb_addr, dc_c, ac_c, false)
    }

    fn reconstruct_chroma(
        &mut self,
        pic_idx: usize,
        mb_addr: usize,
        dc_c: &[[i32; 4]; 2],
        ac_c: &[[[i32; 16]; 4]; 2],
        intra: bool,
    ) -> Option<()> {
        let mb = self.pics[pic_idx].mbs[mb_addr].clone();
        let mb_x = (mb_addr % self.sps.mb_w) * 8;
        let mb_y = (mb_addr / self.sps.mb_w) * 8;
        let cw = self.width / 2;
        for c in 0..2 {
            let qp = chroma_qp(mb.qp, if c == 0 { self.pps.chroma_qp } else { self.pps.chroma_qp2 });
            let dc = chroma_dc(&dc_c[c], qp);
            let pred = if intra && mb.chroma_pred != 0 {
                self.predict_chroma(pic_idx, mb_addr, c, mb.chroma_pred)?
            } else {
                [0u8; 64]
            };
            for i4 in 0..4 {
                let bx = i4 % 2;
                let by = i4 / 2;
                let mut block = ac_c[c][i4];
                block[0] = dc[i4];
                let res = if mb.cbp_c != 0 {
                    transform4(&block, qp, true)
                } else {
                    [0; 16]
                };
                let dc_pred = if intra && mb.chroma_pred == 0 {
                    self.predict_chroma_dc_block(pic_idx, mb_addr, c, bx, by)
                } else {
                    0
                };
                for y in 0..4 {
                    for x in 0..4 {
                        let px = mb_x + bx * 4 + x;
                        let py = mb_y + by * 4 + y;
                        let base = if intra && mb.chroma_pred == 0 {
                            dc_pred as i32
                        } else if intra {
                            pred[(by * 4 + y) * 8 + bx * 4 + x] as i32
                        } else if c == 0 {
                            self.pics[pic_idx].u[py * cw + px] as i32
                        } else {
                            self.pics[pic_idx].v[py * cw + px] as i32
                        };
                        let v = clip8(base + res[y * 4 + x]);
                        if c == 0 {
                            self.pics[pic_idx].u[py * cw + px] = v;
                        } else {
                            self.pics[pic_idx].v[py * cw + px] = v;
                        }
                    }
                }
            }
        }
        Some(())
    }

    fn predict_inter_luma(
        &self,
        pic_idx: usize,
        slice: &Slice,
        mb: &Mb,
        i4: usize,
        px: usize,
        py: usize,
    ) -> Option<u8> {
        let mut preds = [0i32; 2];
        let mut used = [false; 2];
        for list in 0..2 {
            if !mb.pred_flag[i4][list] {
                continue;
            }
            let refi = mb.ref4[i4][list];
            let refs = if list == 0 { &slice.list0 } else { &slice.list1 };
            if refs.is_empty() {
                continue;
            }
            let refi = if refi < 0 || refi as usize >= refs.len() {
                0
            } else {
                refi as usize
            };
            let ref_idx = refs[refi];
            let mv = mb.mv[i4][list];
            preds[list] = sample_luma(&self.pics[ref_idx], self.width, self.height, px, py, mv) as i32;
            used[list] = true;
        }
        Some(combine_pred(slice, mb, i4, used, preds, true, 0))
    }

    fn predict_inter_chroma(
        &self,
        _pic_idx: usize,
        slice: &Slice,
        mb: &Mb,
        px: usize,
        py: usize,
        comp: usize,
    ) -> Option<u8> {
        let lx = (px % 8) / 4;
        let ly = (py % 8) / 4;
        let i4 = (ly * 2) * 4 + lx * 2;
        let i4 = {
            let (bx, by) = ((px % 8) / 4 * 2, (py % 8) / 4 * 2);
            BLK_XY.iter().position(|&(x, y)| x == bx && y == by).unwrap_or(i4)
        };
        let mut preds = [0i32; 2];
        let mut used = [false; 2];
        for list in 0..2 {
            if !mb.pred_flag[i4][list] {
                continue;
            }
            let refi = mb.ref4[i4][list];
            let refs = if list == 0 { &slice.list0 } else { &slice.list1 };
            if refs.is_empty() {
                continue;
            }
            let refi = if refi < 0 || refi as usize >= refs.len() {
                0
            } else {
                refi as usize
            };
            let ref_idx = refs[refi];
            let mv = mb.mv[i4][list];
            let plane = if comp == 0 { &self.pics[ref_idx].u } else { &self.pics[ref_idx].v };
            preds[list] = sample_chroma(plane, self.width / 2, self.height / 2, px, py, mv) as i32;
            used[list] = true;
        }
        Some(combine_pred(slice, mb, i4, used, preds, false, comp))
    }
}

fn intra_base(kind: SliceKind) -> u32 {
    match kind {
        SliceKind::I => 0,
        SliceKind::P => 5,
        SliceKind::B => 23,
    }
}

fn t8_inc(pic: &Pic, mb: usize, mb_w: usize) -> usize {
    let left = mb % mb_w != 0 && pic.mbs[mb - 1].slice_id != 0 && pic.mbs[mb - 1].transform8;
    let up = mb >= mb_w && pic.mbs[mb - mb_w].slice_id != 0 && pic.mbs[mb - mb_w].transform8;
    usize::from(left) + usize::from(up)
}

fn allows_8x8(mb: &Mb, direct_8x8: bool) -> bool {
    if mb.intra || mb.small_sub {
        return false;
    }
    if mb.mb_type_bdirect && !direct_8x8 {
        return false;
    }
    true
}

fn group_blocks(g: usize) -> [usize; 4] {
    let base = match g {
        0 => 0,
        1 => 4,
        2 => 8,
        _ => 12,
    };
    [base, base + 1, base + 2, base + 3]
}

fn read_mb_type(cab: &mut Cabac, kind: SliceKind, pic: &Pic, mb: usize, mb_w: usize) -> Option<u32> {
    match kind {
        SliceKind::I => read_i_mb_type(cab, pic, mb, mb_w),
        SliceKind::P => {
            if cab.decision(14)? == 0 {
                if cab.decision(15)? == 0 {
                    Some(if cab.decision(16)? == 0 { 0 } else { 3 })
                } else {
                    Some(if cab.decision(17)? == 0 { 2 } else { 1 })
                }
            } else if cab.decision(17)? == 0 {
                Some(5)
            } else if cab.terminate()? == 1 {
                Some(30)
            } else {
                Some(5 + read_i_suffix_ctx(cab, 18, 19, 19, 20, 20, 20)?)
            }
        }
        SliceKind::B => read_b_mb_type(cab, pic, mb, mb_w),
    }
}

fn read_i_mb_type(cab: &mut Cabac, pic: &Pic, mb: usize, mb_w: usize) -> Option<u32> {
    let left = mb % mb_w != 0 && pic.mbs[mb - 1].slice_id != 0 && !pic.mbs[mb - 1].i4 && !pic.mbs[mb - 1].i8x8;
    let up = mb >= mb_w && pic.mbs[mb - mb_w].slice_id != 0 && !pic.mbs[mb - mb_w].i4 && !pic.mbs[mb - mb_w].i8x8;
    let inc = usize::from(left) + usize::from(up);
    let b0 = cab.decision(3 + inc)?;
    if mb < 3 {
    }
    if b0 == 0 {
        return Some(0);
    }
    if cab.terminate()? == 1 {
        return Some(25);
    }
    let t = read_i_suffix_ctx(cab, 6, 7, 8, 9, 9, 10)?;
    if mb < 3 {
    }
    Some(t)
}

fn read_i_suffix_ctx(
    cab: &mut Cabac,
    cbp_l_ctx: usize,
    cbp_c_ctx: usize,
    cbp_c2_if: usize,
    cbp_c2_else: usize,
    pred0_if: usize,
    pred_rest: usize,
) -> Option<u32> {
    let cbp_l = cab.decision(cbp_l_ctx)?;
    let cbp_c_flag = cab.decision(cbp_c_ctx)?;
    let cbp_c = if cbp_c_flag == 0 {
        0
    } else if cab.decision(if cbp_c_flag != 0 { cbp_c2_if } else { cbp_c2_else })? == 0 {
        1
    } else {
        2
    };
    let p0 = cab.decision(pred0_if)?;
    let p1 = cab.decision(pred_rest)?;
    Some(1 + ((p0 << 1) | p1) + 4 * cbp_c + 12 * cbp_l)
}

fn read_b_mb_type(cab: &mut Cabac, pic: &Pic, mb: usize, mb_w: usize) -> Option<u32> {
    let cond = |n: Option<&Mb>| match n {
        Some(m) if m.slice_id != 0 && !m.skip && !m.mb_type_bdirect => 1usize,
        _ => 0,
    };
    let left = if mb % mb_w != 0 { cond(pic.mbs.get(mb - 1)) } else { 0 };
    let up = if mb >= mb_w { cond(pic.mbs.get(mb - mb_w)) } else { 0 };
    let b0 = cab.decision(27 + left + up)?;
    if b0 == 0 {
        if mb <= 22 {
        }
        return Some(0);
    }
    let b1 = cab.decision(30)?;
    if b1 == 0 {
        let b2 = cab.decision(32)?;
        if mb <= 22 {
        }
        return Some(1 + b2);
    }
    let b2 = cab.decision(31)?;
    let b3 = cab.decision(32)?;
    let b4 = cab.decision(32)?;
    let b5 = cab.decision(32)?;
    let mut bits = (b2 << 3) | (b3 << 2) | (b4 << 1) | b5;
    if mb <= 22 {
    }
    if bits < 8 {
        return Some(bits + 3);
    }
    if bits == 13 {
        if cab.decision(32)? == 0 {
            return Some(23);
        }
        if cab.terminate()? == 1 {
            return Some(48);
        }
        return Some(23 + read_i_suffix_ctx(cab, 33, 34, 34, 35, 35, 35)?);
    }
    if bits == 14 {
        return Some(11);
    }
    if bits == 15 {
        return Some(22);
    }
    bits = (bits << 1) | cab.decision(32)?;
    Some(bits - 4)
}

fn read_intra_modes(cab: &mut Cabac, pic: &Pic, mb_addr: usize, mb_w: usize, mb: &mut Mb) -> Option<()> {
    let count = if mb.i8x8 { 4 } else { 16 };
    for i in 0..count {
        let pred = predicted_intra_mode(pic, mb_addr, mb_w, mb, i, mb.i8x8);
        let mode = if cab.decision(68)? == 1 {
            pred
        } else {
            let rem = (cab.decision(69)? | (cab.decision(69)? << 1) | (cab.decision(69)? << 2)) as u8;
            if rem < pred { rem } else { rem + 1 }
        };
        if mb.i8x8 {
            for b in group_blocks(i) {
                mb.modes[b] = mode;
            }
        } else {
            mb.modes[i] = mode;
        }
    }
    Some(())
}

fn predicted_intra_mode(pic: &Pic, mb_addr: usize, mb_w: usize, mb: &Mb, idx: usize, i8: bool) -> u8 {
    let (bx, by) = if i8 {
        ((idx % 2) * 2, (idx / 2) * 2)
    } else {
        BLK_XY[idx]
    };
    let left = intra_mode_at(pic, mb_addr, mb_w, mb, bx as i32 - 1, by as i32);
    let up = intra_mode_at(pic, mb_addr, mb_w, mb, bx as i32, by as i32 - 1);
    match (left, up) {
        (Some(a), Some(b)) => a.min(b),
        _ => 2,
    }
}

fn intra_mode_at(pic: &Pic, mb_addr: usize, mb_w: usize, cur: &Mb, bx: i32, by: i32) -> Option<u8> {
    let mut mb = mb_addr as i32;
    let mut x = bx;
    let mut y = by;
    if x < 0 {
        if mb_addr % mb_w == 0 {
            return None;
        }
        mb -= 1;
        x += 4;
    }
    if y < 0 {
        if mb_addr < mb_w {
            return None;
        }
        mb -= mb_w as i32;
        y += 4;
    }
    let src = if mb as usize == mb_addr { cur } else { pic.mbs.get(mb as usize)? };
    if src.slice_id == 0 {
        return None;
    }
    if src.i4 || src.i8x8 {
        let blk = BLK_XY.iter().position(|&(px, py)| px == x as usize && py == y as usize)?;
        Some(src.modes[blk])
    } else if src.intra {
        Some(2)
    } else {
        Some(2)
    }
}

fn read_chroma_pred(cab: &mut Cabac, pic: &Pic, mb: usize, mb_w: usize) -> Option<u8> {
    let cond = |n: Option<&Mb>| match n {
        Some(m) if m.slice_id != 0 && m.intra && !m.pcm && m.chroma_pred != 0 => 1usize,
        _ => 0,
    };
    let left = if mb % mb_w != 0 { cond(pic.mbs.get(mb - 1)) } else { 0 };
    let up = if mb >= mb_w { cond(pic.mbs.get(mb - mb_w)) } else { 0 };
    if cab.decision(64 + left + up)? == 0 {
        return Some(0);
    }
    if cab.decision(67)? == 0 {
        Some(1)
    } else if cab.decision(67)? == 0 {
        Some(2)
    } else {
        Some(3)
    }
}

fn read_cbp(cab: &mut Cabac, pic: &Pic, mb: usize, mb_w: usize) -> Option<u8> {
    let mut luma = 0u8;
    for bin in 0..4 {
        let inc = cbp_luma_inc(pic, mb, mb_w, bin, luma);
        if cab.decision(73 + inc)? == 1 {
            luma |= 1 << bin;
        }
    }
    let mut chroma = 0u8;
    let inc0 = cbp_chroma_inc(pic, mb, mb_w, 0);
    if cab.decision(77 + inc0)? == 1 {
        chroma = 1;
        let inc1 = cbp_chroma_inc(pic, mb, mb_w, 1);
        if cab.decision(77 + inc1)? == 1 {
            chroma = 2;
        }
    }
    Some(luma | (chroma << 4))
}

fn cbp_luma_inc(pic: &Pic, mb: usize, mb_w: usize, bin: usize, cur: u8) -> usize {
    let (ax, ay, bx, by) = (-1, 0, 0, -1);
    let a = cbp_luma_neighbor(pic, mb, mb_w, bin, ax, ay, cur);
    let b = cbp_luma_neighbor(pic, mb, mb_w, bin, bx, by, cur);
    a + 2 * b
}

fn cbp_luma_neighbor(pic: &Pic, mb: usize, mb_w: usize, bin: usize, dx: i32, dy: i32, cur: u8) -> usize {
    let gx = (bin % 2) as i32 + dx;
    let gy = (bin / 2) as i32 + dy;
    if gx >= 0 && gy >= 0 && gx < 2 && gy < 2 {
        let nbin = (gy * 2 + gx) as usize;
        return if cur & (1 << nbin) != 0 { 0 } else { 1 };
    }
    let mut nmb = mb as i32;
    let mut ngx = gx;
    let mut ngy = gy;
    if ngx < 0 {
        if mb % mb_w == 0 {
            return 0;
        }
        nmb -= 1;
        ngx += 2;
    }
    if ngy < 0 {
        if mb < mb_w {
            return 0;
        }
        nmb -= mb_w as i32;
        ngy += 2;
    }
    let other = match pic.mbs.get(nmb as usize) {
        Some(m) if m.slice_id != 0 => m,
        _ => return 0,
    };
    if other.pcm {
        return 0;
    }
    if other.skip {
        return 1;
    }
    let nbin = (ngy * 2 + ngx) as usize;
    if other.cbp_l & (1 << nbin) != 0 { 0 } else { 1 }
}

fn cbp_chroma_inc(pic: &Pic, mb: usize, mb_w: usize, bin: usize) -> usize {
    let term = |n: Option<&Mb>| match n {
        Some(m) if m.slice_id != 0 && m.pcm => 1usize,
        Some(m) if m.slice_id != 0 && !m.skip && ((bin == 0 && m.cbp_c != 0) || (bin == 1 && m.cbp_c == 2)) => 1usize,
        _ => 0,
    };
    let left = if mb % mb_w != 0 { term(pic.mbs.get(mb - 1)) } else { 0 };
    let up = if mb >= mb_w { term(pic.mbs.get(mb - mb_w)) } else { 0 };
    left + 2 * up + if bin == 1 { 4 } else { 0 }
}

fn read_qp_delta(cab: &mut Cabac, prev_nz: bool) -> Option<i32> {
    let mut ctx = if prev_nz { 1 } else { 0 };
    let mut k = 0u32;
    loop {
        let bin = cab.decision(60 + ctx)?;
        if cab.bit < 90 {
        }
        if bin == 0 {
            break;
        }
        k += 1;
        ctx = if k == 1 { 2 } else { 3 };
        if k > 52 {
            return None;
        }
    }
    Some(if k == 0 {
        0
    } else if k & 1 == 1 {
        ((k + 1) / 2) as i32
    } else {
        -((k / 2) as i32)
    })
}

fn read_residual(
    cab: &mut Cabac,
    cat: usize,
    pic: &Pic,
    mb: usize,
    mb_w: usize,
    blk: usize,
    out: &mut [i32; 16],
) -> Option<u8> {
    let maxc = match cat {
        0 | 2 => 16,
        1 | 4 => 15,
        3 => 4,
        _ => return None,
    };
    if cat != 5 && cat != 0 && cat != 3 {
        let inc = cbf_inc(pic, mb, mb_w, cat, blk);
        if mb == 81 && cat == 4 {
            let left = mb.checked_sub(1).map(|n| pic.mbs[n].nnz_c);
        }
        let cbf_off = 85 + cbf_cat_off(cat);
        let cbf = cab.decision(cbf_off + inc)?;
        if mb == 81 && (cat == 3 || cat == 4) {
        }
        if cbf == 0 {
            return Some(0);
        }
    } else if cat == 0 || cat == 3 {
        let inc = cbf_inc(pic, mb, mb_w, cat, blk);
        let cbf = cab.decision(85 + cbf_cat_off(cat) + inc)?;
        if mb == 81 && cat == 3 {
        }
        if cbf == 0 {
            return Some(0);
        }
    }
    let sig_off = 105 + sig_cat_off(cat);
    let last_off = 166 + sig_cat_off(cat);
    let mut sig = [false; 16];
    let mut last = maxc - 1;
    for i in 0..maxc - 1 {
        let ctx = if cat == 3 { (i / 1).min(2) } else { i };
        if cab.decision(sig_off + ctx)? == 1 {
            sig[i] = true;
            if cab.decision(last_off + i.min(if cat == 3 { 2 } else { i }))? == 1 {
                last = i;
                break;
            }
        }
    }
    if last == maxc - 1 {
        sig[last] = true;
    }
    let mut eq1 = 0;
    let mut gt1 = 0;
    let level_off = 227 + level_cat_off(cat);
    for i in (0..=last).rev() {
        if !sig[i] {
            continue;
        }
        let ctx0 = if gt1 != 0 { 0 } else { (1 + eq1).min(4) };
        let mut abs = 1i32;
        if cab.decision(level_off + ctx0)? == 1 {
            abs = 2;
            let ctxn = 5 + gt1.min(4);
            while abs < 15 && cab.decision(level_off + ctxn)? == 1 {
                abs += 1;
            }
            if abs >= 15 {
                abs = 14 + read_eg0(cab)? + 1;
            }
            gt1 += 1;
        } else {
            eq1 += 1;
        }
        let sign = cab.bypass()?;
        let level = if sign == 1 { -abs } else { abs };
        let dst = if cat == 1 || cat == 4 { i + 1 } else { i };
        if dst < 16 {
            out[dst] = level;
        }
    }
    if mb == 82 && cat == 2 && blk == 0 {
    }
    Some(sig.iter().filter(|v| **v).count() as u8)
}

fn read_residual8(cab: &mut Cabac, out: &mut [i32; 64]) -> Option<u8> {
    let mut sig = [false; 64];
    let mut last = 63;
    for i in 0..63 {
        if cab.decision(402 + SIG8[i] as usize)? == 1 {
            sig[i] = true;
            if cab.decision(417 + LAST8[i] as usize)? == 1 {
                last = i;
                break;
            }
        }
    }
    if last == 63 {
        sig[63] = true;
    }
    let mut eq1 = 0;
    let mut gt1 = 0;
    let mut nnz = 0u8;
    for i in (0..=last).rev() {
        if !sig[i] {
            continue;
        }
        nnz += 1;
        let ctx0 = if gt1 != 0 { 0 } else { (1 + eq1).min(4) };
        let mut abs = 1i32;
        if cab.decision(426 + ctx0)? == 1 {
            abs = 2;
            let ctxn = 5 + gt1.min(4);
            while abs < 15 && cab.decision(426 + ctxn)? == 1 {
                abs += 1;
            }
            if abs >= 15 {
                abs = 14 + read_eg0(cab)? + 1;
            }
            gt1 += 1;
        } else {
            eq1 += 1;
        }
        let sign = cab.bypass()?;
        out[i] = if sign == 1 { -abs } else { abs };
    }
    Some(nnz)
}

fn read_eg0(cab: &mut Cabac) -> Option<i32> {
    let mut k = 0u32;
    while cab.bypass()? == 1 {
        k += 1;
        if k > 20 {
            return None;
        }
    }
    let mut v = 0i32;
    for _ in 0..k {
        v = (v << 1) | cab.bypass()? as i32;
    }
    Some(((1 << k) - 1) + v)
}

fn cbf_cat_off(cat: usize) -> usize {
    match cat {
        0 => 0,
        1 => 4,
        2 => 8,
        3 => 12,
        4 => 16,
        _ => 0,
    }
}
fn sig_cat_off(cat: usize) -> usize {
    match cat {
        0 => 0,
        1 => 15,
        2 => 29,
        3 => 44,
        4 => 47,
        _ => 0,
    }
}
fn level_cat_off(cat: usize) -> usize {
    match cat {
        0 => 0,
        1 => 10,
        2 => 20,
        3 => 30,
        4 => 39,
        _ => 0,
    }
}

fn cbf_inc(pic: &Pic, mb: usize, mb_w: usize, cat: usize, blk: usize) -> usize {
    let (a, b) = cbf_neighbors(pic, mb, mb_w, cat, blk);
    a + 2 * b
}

fn cbf_neighbors(pic: &Pic, mb: usize, mb_w: usize, cat: usize, blk: usize) -> (usize, usize) {
    let cur_intra = pic.mbs[mb].intra;
    let get = |nmb: Option<usize>, nblk: usize, avail: bool| -> usize {
        if !avail {
            return usize::from(cur_intra);
        }
        let other = &pic.mbs[nmb.unwrap()];
        if other.slice_id == 0 {
            return usize::from(cur_intra);
        }
        if other.pcm {
            return 1;
        }
        match cat {
            0 => usize::from(other.nnz_ldc > 0),
            3 => usize::from(other.nnz_cdc[nblk] > 0),
            4 => {
                let c = nblk / 4;
                let i = nblk % 4;
                usize::from(other.nnz_c[c][i] > 0)
            }
            _ => usize::from(other.nnz_l[nblk] > 0),
        }
    };
    match cat {
        0 | 3 => {
            let left = mb % mb_w != 0;
            let up = mb >= mb_w;
            (
                get(if left { Some(mb - 1) } else { None }, blk, left),
                get(if up { Some(mb - mb_w) } else { None }, blk, up),
            )
        }
        4 => {
            let c = blk / 4;
            let i = blk % 4;
            let x = i % 2;
            let y = i / 2;
            let left = if x > 0 {
                usize::from(pic.mbs[mb].nnz_c[c][i - 1] > 0)
            } else if mb % mb_w != 0 {
                get(Some(mb - 1), c * 4 + y * 2 + 1, true)
            } else {
                usize::from(cur_intra)
            };
            let up = if y > 0 {
                usize::from(pic.mbs[mb].nnz_c[c][i - 2] > 0)
            } else if mb >= mb_w {
                get(Some(mb - mb_w), c * 4 + 2 + x, true)
            } else {
                usize::from(cur_intra)
            };
            (left, up)
        }
        _ => {
            let (bx, by) = BLK_XY[blk];
            let left = if bx > 0 {
                let n = BLK_XY.iter().position(|&(x, y)| x + 1 == bx && y == by).unwrap();
                usize::from(pic.mbs[mb].nnz_l[n] > 0)
            } else if mb % mb_w != 0 {
                let n = BLK_XY.iter().position(|&(x, y)| x == 3 && y == by).unwrap();
                get(Some(mb - 1), n, true)
            } else {
                usize::from(cur_intra)
            };
            let up = if by > 0 {
                let n = BLK_XY.iter().position(|&(x, y)| x == bx && y + 1 == by).unwrap();
                usize::from(pic.mbs[mb].nnz_l[n] > 0)
            } else if mb >= mb_w {
                let n = BLK_XY.iter().position(|&(x, y)| x == bx && y == 3).unwrap();
                get(Some(mb - mb_w), n, true)
            } else {
                usize::from(cur_intra)
            };
            (left, up)
        }
    }
}

fn inverse_scan4(list: &[i32; 16]) -> [i32; 16] {
    let mut out = [0i32; 16];
    for (i, &pos) in SCAN4.iter().enumerate() {
        out[pos] = list[i];
    }
    out
}
fn inverse_scan8(list: &[i32; 64]) -> [i32; 64] {
    let mut out = [0i32; 64];
    for (i, &pos) in SCAN8.iter().enumerate() {
        out[pos] = list[i];
    }
    out
}

fn publish_mb(dec: &mut Decoder, pic_idx: usize, mb_addr: usize, mb: &Mb) {
    dec.pics[pic_idx].mbs[mb_addr] = mb.clone();
}

fn read_inter(
    dec: &mut Decoder,
    pic_idx: usize,
    mb_addr: usize,
    slice: &Slice,
    cab: &mut Cabac,
    mb: &mut Mb,
    mb_type: u32,
) -> Option<()> {
    if slice.kind == SliceKind::P {
        read_p_inter(dec, pic_idx, mb_addr, slice, cab, mb, mb_type)
    } else {
        read_b_inter(dec, pic_idx, mb_addr, slice, cab, mb, mb_type)
    }
}

fn read_p_inter(
    dec: &mut Decoder,
    pic_idx: usize,
    mb_addr: usize,
    slice: &Slice,
    cab: &mut Cabac,
    mb: &mut Mb,
    mb_type: u32,
) -> Option<()> {
    let parts: &[(usize, usize, usize, usize)] = match mb_type {
        0 => &[(0, 0, 16, 16)],
        1 => &[(0, 0, 16, 8), (0, 8, 16, 8)],
        2 => &[(0, 0, 8, 16), (8, 0, 8, 16)],
        3 => &[],
        _ => return None,
    };
    if mb_type == 3 {
        let mut sub = [0u32; 4];
        for s in 0..4 {
            sub[s] = read_p_sub(cab)?;
            if sub[s] != 0 {
                mb.small_sub = true;
            }
        }
        let mut refs = [0i8; 4];
        for s in 0..4 {
            refs[s] = read_ref(cab, dec, pic_idx, mb_addr, slice, 0, (s % 2) * 2, (s / 2) * 2)?;
            fill_part(mb, (s % 2) * 8, (s / 2) * 8, 8, 8, 0, refs[s], [0, 0], [0, 0]);
            publish_mb(dec, pic_idx, mb_addr, mb);
        }
        for s in 0..4 {
            let blocks = sub_blocks_p(sub[s]);
            for &(sx, sy, sw, sh) in blocks {
                let bx = (s % 2) * 8 + sx;
                let by = (s / 2) * 8 + sy;
                let mvp = dec.predict_mv(pic_idx, mb_addr, bx / 4, by / 4, 0, refs[s], Some((bx, by, sw, sh)));
                let mvd = [read_mvd(cab, dec, pic_idx, mb_addr, bx / 4, by / 4, 0, 0)?, read_mvd(cab, dec, pic_idx, mb_addr, bx / 4, by / 4, 0, 1)?];
                fill_part(mb, bx, by, sw, sh, 0, refs[s], [mvp[0] + mvd[0], mvp[1] + mvd[1]], mvd);
                publish_mb(dec, pic_idx, mb_addr, mb);
            }
        }
        return Some(());
    }
    let mut refs = [0i8; 4];
    for (i, &(px, py, pw, ph)) in parts.iter().enumerate() {
        refs[i] = read_ref(cab, dec, pic_idx, mb_addr, slice, 0, px / 4, py / 4)?;
        fill_part(mb, px, py, pw, ph, 0, refs[i], [0, 0], [0, 0]);
        publish_mb(dec, pic_idx, mb_addr, mb);
    }
    for (i, &(px, py, pw, ph)) in parts.iter().enumerate() {
        let mvp = dec.predict_mv(pic_idx, mb_addr, px / 4, py / 4, 0, refs[i], Some((px, py, pw, ph)));
        let mvd = [
            read_mvd(cab, dec, pic_idx, mb_addr, px / 4, py / 4, 0, 0)?,
            read_mvd(cab, dec, pic_idx, mb_addr, px / 4, py / 4, 0, 1)?,
        ];
        fill_part(mb, px, py, pw, ph, 0, refs[i], [mvp[0] + mvd[0], mvp[1] + mvd[1]], mvd);
        publish_mb(dec, pic_idx, mb_addr, mb);
    }
    Some(())
}

fn read_b_inter(
    dec: &mut Decoder,
    pic_idx: usize,
    mb_addr: usize,
    slice: &Slice,
    cab: &mut Cabac,
    mb: &mut Mb,
    mb_type: u32,
) -> Option<()> {
    if mb_type == 0 {
        mb.mb_type_bdirect = true;
        return dec.fill_direct(pic_idx, mb_addr, slice, mb);
    }
    if mb_type == 22 {
        let mut sub = [0u32; 4];
        for s in 0..4 {
            sub[s] = read_b_sub(cab)?;
            let big = matches!(sub[s], 1 | 2 | 3) || (sub[s] == 0 && dec.sps.direct_8x8);
            if !big {
                mb.small_sub = true;
            }
        }
        // refs then mvds, direct parts skipped
        let mut refs = [[-1i8; 2]; 4];
        for list in 0..2 {
            for s in 0..4 {
                if sub_uses(sub[s], list) {
                    refs[s][list] = read_ref_b(cab, dec, pic_idx, mb_addr, slice, list, (s % 2) * 2, (s / 2) * 2)?;
                    fill_part(mb, (s % 2) * 8, (s / 2) * 8, 8, 8, list, refs[s][list], [0, 0], [0, 0]);
                    publish_mb(dec, pic_idx, mb_addr, mb);
                }
            }
        }
        for s in 0..4 {
            if sub[s] != 0 {
                continue;
            }
            let mut tmp = Mb::empty();
            dec.fill_direct(pic_idx, mb_addr, slice, &mut tmp)?;
            let ox = (s % 2) * 2;
            let oy = (s / 2) * 2;
            for y in 0..2 {
                for x in 0..2 {
                    let dst = blk_index(ox + x, oy + y);
                    mb.mv[dst] = tmp.mv[dst];
                    mb.ref4[dst] = tmp.ref4[dst];
                    mb.pred_flag[dst] = tmp.pred_flag[dst];
                    mb.direct[dst] = true;
                }
            }
            publish_mb(dec, pic_idx, mb_addr, mb);
        }
        // Spec 7.3.5.2: every list-0 difference, then every list-1 difference.
        for list in 0..2 {
            for s in 0..4 {
                if sub[s] == 0 || !sub_uses(sub[s], list) {
                    continue;
                }
                for &(sx, sy, sw, sh) in sub_blocks_b(sub[s]) {
                    let bx = (s % 2) * 8 + sx;
                    let by = (s / 2) * 8 + sy;
                    let mvp = dec.predict_mv(pic_idx, mb_addr, bx / 4, by / 4, list, refs[s][list], Some((bx, by, sw, sh)));
                    let mvd = [
                        read_mvd(cab, dec, pic_idx, mb_addr, bx / 4, by / 4, list, 0)?,
                        read_mvd(cab, dec, pic_idx, mb_addr, bx / 4, by / 4, list, 1)?,
                    ];
                    fill_part(mb, bx, by, sw, sh, list, refs[s][list], [mvp[0] + mvd[0], mvp[1] + mvd[1]], mvd);
                    publish_mb(dec, pic_idx, mb_addr, mb);
                }
            }
        }
        return Some(());
    }
    let parts = b_parts(mb_type)?;
    let mut refs = [[-1i8; 2]; 2];
    for list in 0..2 {
        for (i, part) in parts.iter().enumerate() {
            if part.2[list] {
                refs[i][list] = read_ref_b(cab, dec, pic_idx, mb_addr, slice, list, part.0 / 4, part.1 / 4)?;
                fill_part(mb, part.0, part.1, part.3, part.4, list, refs[i][list], [0, 0], [0, 0]);
                publish_mb(dec, pic_idx, mb_addr, mb);
            }
        }
    }
    // Spec 7.3.5.1: every list-0 difference, then every list-1 difference.
    for list in 0..2 {
        for (i, part) in parts.iter().enumerate() {
            if !part.2[list] {
                continue;
            }
            let mvp = dec.predict_mv(pic_idx, mb_addr, part.0 / 4, part.1 / 4, list, refs[i][list], Some((part.0, part.1, part.3, part.4)));
            let mvd = [
                read_mvd(cab, dec, pic_idx, mb_addr, part.0 / 4, part.1 / 4, list, 0)?,
                read_mvd(cab, dec, pic_idx, mb_addr, part.0 / 4, part.1 / 4, list, 1)?,
            ];
            fill_part(mb, part.0, part.1, part.3, part.4, list, refs[i][list], [mvp[0] + mvd[0], mvp[1] + mvd[1]], mvd);
            publish_mb(dec, pic_idx, mb_addr, mb);
        }
    }
    Some(())
}

fn b_parts(mb_type: u32) -> Option<Vec<(usize, usize, [bool; 2], usize, usize)>> {
    // returns x, y, use lists, w, h — stored awkwardly; handle common types
    let both = |a: u32, b: u32| [matches!(a, 1 | 3), matches!(b, 1 | 3)];
    let _ = both;
    Some(match mb_type {
        1 => vec![(0, 0, [true, false], 16, 16)],
        2 => vec![(0, 0, [false, true], 16, 16)],
        3 => vec![(0, 0, [true, true], 16, 16)],
        4 => vec![(0, 0, [true, false], 16, 8), (0, 8, [true, false], 16, 8)],
        5 => vec![(0, 0, [true, false], 8, 16), (8, 0, [true, false], 8, 16)],
        6 => vec![(0, 0, [false, true], 16, 8), (0, 8, [false, true], 16, 8)],
        7 => vec![(0, 0, [false, true], 8, 16), (8, 0, [false, true], 8, 16)],
        8 => vec![(0, 0, [true, false], 16, 8), (0, 8, [false, true], 16, 8)],
        9 => vec![(0, 0, [true, false], 8, 16), (8, 0, [false, true], 8, 16)],
        10 => vec![(0, 0, [false, true], 16, 8), (0, 8, [true, false], 16, 8)],
        11 => vec![(0, 0, [false, true], 8, 16), (8, 0, [true, false], 8, 16)],
        12 => vec![(0, 0, [true, false], 16, 8), (0, 8, [true, true], 16, 8)],
        13 => vec![(0, 0, [true, false], 8, 16), (8, 0, [true, true], 8, 16)],
        14 => vec![(0, 0, [false, true], 16, 8), (0, 8, [true, true], 16, 8)],
        15 => vec![(0, 0, [false, true], 8, 16), (8, 0, [true, true], 8, 16)],
        16 => vec![(0, 0, [true, true], 16, 8), (0, 8, [true, false], 16, 8)],
        17 => vec![(0, 0, [true, true], 8, 16), (8, 0, [true, false], 8, 16)],
        18 => vec![(0, 0, [true, true], 16, 8), (0, 8, [false, true], 16, 8)],
        19 => vec![(0, 0, [true, true], 8, 16), (8, 0, [false, true], 8, 16)],
        20 => vec![(0, 0, [true, true], 16, 8), (0, 8, [true, true], 16, 8)],
        21 => vec![(0, 0, [true, true], 8, 16), (8, 0, [true, true], 8, 16)],
        _ => return None,
    })
}

fn read_p_sub(cab: &mut Cabac) -> Option<u32> {
    if cab.decision(21)? == 1 {
        Some(0)
    } else if cab.decision(22)? == 0 {
        Some(1)
    } else if cab.decision(23)? == 1 {
        Some(2)
    } else {
        Some(3)
    }
}

fn read_b_sub(cab: &mut Cabac) -> Option<u32> {
    if cab.decision(36)? == 0 {
        return Some(0);
    }
    if cab.decision(37)? == 0 {
        return Some(1 + cab.decision(39)?);
    }
    if cab.decision(38)? == 0 {
        let a = cab.decision(39)?;
        let b = cab.decision(39)?;
        return Some(3 + ((a << 1) | b));
    }
    if cab.decision(39)? == 0 {
        let a = cab.decision(39)?;
        let b = cab.decision(39)?;
        return Some(7 + ((a << 1) | b));
    }
    Some(11 + cab.decision(39)?)
}

fn sub_uses(sub: u32, list: usize) -> bool {
    match sub {
        0 => false,
        1 | 4 | 5 | 10 => list == 0,
        2 | 6 | 7 | 11 => list == 1,
        3 | 8 | 9 | 12 => true,
        _ => false,
    }
}

fn sub_blocks_p(sub: u32) -> &'static [(usize, usize, usize, usize)] {
    match sub {
        0 => &[(0, 0, 8, 8)],
        1 => &[(0, 0, 8, 4), (0, 4, 8, 4)],
        2 => &[(0, 0, 4, 8), (4, 0, 4, 8)],
        _ => &[(0, 0, 4, 4), (4, 0, 4, 4), (0, 4, 4, 4), (4, 4, 4, 4)],
    }
}
fn sub_blocks_b(sub: u32) -> &'static [(usize, usize, usize, usize)] {
    match sub {
        1 | 2 | 3 => &[(0, 0, 8, 8)],
        4 | 6 | 8 => &[(0, 0, 8, 4), (0, 4, 8, 4)],
        5 | 7 | 9 => &[(0, 0, 4, 8), (4, 0, 4, 8)],
        _ => &[(0, 0, 4, 4), (4, 0, 4, 4), (0, 4, 4, 4), (4, 4, 4, 4)],
    }
}

fn read_ref(
    cab: &mut Cabac,
    dec: &Decoder,
    pic_idx: usize,
    mb_addr: usize,
    slice: &Slice,
    list: usize,
    bx: usize,
    by: usize,
) -> Option<i8> {
    if slice.num_l0 <= 1 {
        return Some(0);
    }
    read_ref_b(cab, dec, pic_idx, mb_addr, slice, list, bx, by)
}

fn read_ref_b(
    cab: &mut Cabac,
    dec: &Decoder,
    pic_idx: usize,
    mb_addr: usize,
    slice: &Slice,
    list: usize,
    bx: usize,
    by: usize,
) -> Option<i8> {
    let max = if list == 0 { slice.num_l0 } else { slice.num_l1 };
    if max <= 1 {
        return Some(0);
    }
    let ref_a = neighbour_ref(dec, pic_idx, mb_addr, bx, by, -1, 0, list);
    let ref_b = neighbour_ref(dec, pic_idx, mb_addr, bx, by, 0, -1, list);
    let mut ctx = usize::from(ref_a > 0) + 2 * usize::from(ref_b > 0);
    let mut refi = 0i8;
    // CABAC ref_idx uses unary binarization, including the terminating 0.
    loop {
        let bin = cab.decision(54 + ctx)?;
        if bin == 0 {
            return Some(refi);
        }
        refi += 1;
        if refi as u32 >= max || refi >= 32 {
            return None;
        }
        ctx = if refi == 1 { 4 } else { 5 };
    }
}

fn neighbour_ref(
    dec: &Decoder,
    pic_idx: usize,
    mb_addr: usize,
    bx: usize,
    by: usize,
    dx: i32,
    dy: i32,
    list: usize,
) -> i8 {
    let pic = &dec.pics[pic_idx];
    let mut x = bx as i32 + dx;
    let mut y = by as i32 + dy;
    let mut nmb = mb_addr as i32;
    let mb_w = dec.sps.mb_w;
    if x < 0 {
        if mb_addr % mb_w == 0 {
            return -1;
        }
        nmb -= 1;
        x += 4;
    } else if x > 3 {
        return -1;
    }
    if y < 0 {
        if mb_addr < mb_w {
            return -1;
        }
        nmb -= mb_w as i32;
        y += 4;
    }
    if let Some(other) = pic.mbs.get(nmb as usize) {
        // Spec 9.3.3.1.1.6: B_Skip, B_Direct_16x16, and direct 8x8 neighbours do not raise the ref context.
        if other.slice_id != 0 && (other.skip || other.mb_type_bdirect) {
            return -1;
        }
        if other.slice_id != 0 && x >= 0 && y >= 0 && x < 4 && y < 4 && other.direct[blk_index(x as usize, y as usize)] {
            return -1;
        }
    }
    match neighbour_mv_raw(pic, mb_addr, mb_w, bx, by, dx, dy, list) {
        Some((_, refi, _, true)) => refi,
        _ => -1,
    }
}

fn read_mvd(
    cab: &mut Cabac,
    dec: &Decoder,
    pic_idx: usize,
    mb_addr: usize,
    bx: usize,
    by: usize,
    list: usize,
    comp: usize,
) -> Option<i16> {
    let pic = &dec.pics[pic_idx];
    let a = neighbour_mvd(pic, mb_addr, dec.sps.mb_w, bx, by, -1, 0, list, comp);
    let b = neighbour_mvd(pic, mb_addr, dec.sps.mb_w, bx, by, 0, -1, list, comp);
    let sum = a + b;
    let inc0 = if sum > 32 { 2 } else if sum > 2 { 1 } else { 0 };
    let off = if comp == 0 { 40 } else { 47 };
    let mut abs = 0i32;
    let first = cab.decision(off + inc0)?;
    if first == 1 {
        abs = 1;
        let mut ctx = 3;
        while abs < 9 && cab.decision(off + ctx)? == 1 {
            abs += 1;
            ctx = (ctx + 1).min(6);
        }
        if abs >= 9 {
            abs = 9 + read_eg3(cab)?;
        }
    }
    if abs == 0 {
        return Some(0);
    }
    let sign = cab.bypass()?;
    Some(if sign == 1 { -(abs as i16) } else { abs as i16 })
}

fn read_eg3(cab: &mut Cabac) -> Option<i32> {
    let mut k = 3u32;
    let mut prefix = 0u32;
    while cab.bypass()? == 1 {
        prefix += 1;
        k += 1;
        if k > 16 {
            return None;
        }
    }
    let mut info = 0i32;
    for _ in 0..k {
        info = (info << 1) | cab.bypass()? as i32;
    }
    Some((((1i32 << prefix) - 1) << 3) + info)
}

fn neighbour_mvd(pic: &Pic, mb: usize, mb_w: usize, bx: usize, by: usize, dx: i32, dy: i32, list: usize, comp: usize) -> i32 {
    let mv = neighbour_mv_raw(pic, mb, mb_w, bx, by, dx, dy, list);
    mv.map(|m| m.2[comp].abs() as i32).unwrap_or(0)
}

fn neighbour_part_available(pic: &Pic, mb: usize, mb_w: usize, bx: usize, by: usize, dx: i32, dy: i32, list: usize) -> bool {
    neighbour_mv_raw(pic, mb, mb_w, bx, by, dx, dy, list).is_some()
}

fn neighbour_mv(pic: &Pic, mb: usize, mb_w: usize, bx: usize, by: usize, dx: i32, dy: i32, list: usize) -> ([i16; 2], i8, i8, bool) {
    match neighbour_mv_raw(pic, mb, mb_w, bx, by, dx, dy, list) {
        Some((mv, refi, mvd, true)) => (mv, refi, refi, true),
        Some((_, _, _, false)) | None => ([0, 0], -1, -1, false),
    }
}

fn neighbour_mv_raw(
    pic: &Pic,
    mb: usize,
    mb_w: usize,
    bx: usize,
    by: usize,
    dx: i32,
    dy: i32,
    list: usize,
) -> Option<([i16; 2], i8, [i16; 2], bool)> {
    let mut x = bx as i32 + dx;
    let mut y = by as i32 + dy;
    let mut nmb = mb as i32;
    if x < 0 {
        if mb % mb_w == 0 {
            return None;
        }
        nmb -= 1;
        x += 4;
    } else if x > 3 {
        if mb % mb_w + 1 == mb_w {
            return None;
        }
        nmb += 1;
        x -= 4;
    }
    if y < 0 {
        if mb < mb_w {
            return None;
        }
        nmb -= mb_w as i32;
        y += 4;
    }
    let other = pic.mbs.get(nmb as usize)?;
    if other.slice_id == 0 {
        return None;
    }
    let blk = blk_index(x as usize, y as usize);
    if other.intra || !other.pred_flag[blk][list] {
        return Some(([0, 0], -1, [0, 0], false));
    }
    Some((other.mv[blk][list], other.ref4[blk][list], other.mvd[blk][list], true))
}

fn blk_index(bx: usize, by: usize) -> usize {
    BLK_XY.iter().position(|&(x, y)| x == bx && y == by).unwrap_or(0)
}

fn fill_part(mb: &mut Mb, px: usize, py: usize, pw: usize, ph: usize, list: usize, refi: i8, mv: [i16; 2], mvd: [i16; 2]) {
    for by in (py / 4)..((py + ph) / 4) {
        for bx in (px / 4)..((px + pw) / 4) {
            let i = blk_index(bx, by);
            mb.mv[i][list] = mv;
            mb.mvd[i][list] = mvd;
            mb.ref4[i][list] = refi;
            mb.pred_flag[i][list] = true;
        }
    }
}

fn part_width(part: Option<(usize, usize, usize, usize)>) -> i32 {
    part.map(|p| (p.2 / 4) as i32).unwrap_or(4)
}

fn min_positive(a: i8, b: i8) -> i8 {
    match (a >= 0, b >= 0) {
        (true, true) => a.min(b),
        (true, false) => a,
        (false, true) => b,
        _ => -1,
    }
}

fn scale_direct(mv: [i16; 2], curr: i32, poc0: i32, poc1: i32) -> ([i16; 2], [i16; 2]) {
    let td = (poc1 - poc0).clamp(-128, 127);
    let tb = (curr - poc0).clamp(-128, 127);
    if td == 0 {
        return (mv, [0, 0]);
    }
    let tx = (16384 + (td / 2).abs()) / td;
    let df = ((tb * tx + 32) >> 6).clamp(-1024, 1023);
    let mv0 = [
        (((df * mv[0] as i32) + 128) >> 8) as i16,
        (((df * mv[1] as i32) + 128) >> 8) as i16,
    ];
    (mv0, [mv0[0] - mv[0], mv0[1] - mv[1]])
}

fn read_list_mods(br: &mut BitReader) -> Option<Vec<(u32, u32)>> {
    let mut out = Vec::new();
    if br.u(1)? == 0 {
        return Some(out);
    }
    loop {
        let idc = br.ue()?;
        if idc == 3 {
            break;
        }
        if idc > 2 {
            return None;
        }
        out.push((idc, br.ue()?));
        if out.len() > 32 {
            return None;
        }
    }
    Some(out)
}

fn apply_list_mods(
    list: &mut Vec<usize>,
    mods: &[(u32, u32)],
    pics: &[Pic],
    dpb: &[usize],
    curr: u32,
    log2: u32,
    count: u32,
) {
    if mods.is_empty() {
        list.truncate(count as usize);
        return;
    }
    let max = 1i32 << log2;
    let curr_i = curr as i32;
    let mut pred = curr_i;
    let mut idx = 0usize;
    for &(idc, val) in mods {
        if idc > 1 {
            continue;
        }
        let mut nowrap = if idc == 0 {
            pred - (val as i32 + 1)
        } else {
            pred + (val as i32 + 1)
        };
        if nowrap < 0 {
            nowrap += max;
        } else if nowrap >= max {
            nowrap -= max;
        }
        pred = nowrap;
        let pic_num = if nowrap > curr_i { nowrap - max } else { nowrap };
        let found = dpb.iter().copied().find(|&i| {
            pics[i].reference && frame_pic_num(pics[i].frame_num, curr, max as u32) == pic_num
        });
        if let Some(pic) = found {
            if idx <= list.len() {
                list.insert(idx, pic);
            } else {
                list.push(pic);
            }
            let mut n = idx + 1;
            while n < list.len() {
                if list[n] == pic {
                    list.remove(n);
                } else {
                    n += 1;
                }
            }
            idx += 1;
        }
    }
    list.truncate(count as usize);
}

fn frame_pic_num(frame_num: u32, curr: u32, max: u32) -> i32 {
    let frame_num = frame_num as i32;
    let curr = curr as i32;
    let max = max as i32;
    if frame_num > curr {
        frame_num - max
    } else {
        frame_num
    }
}

fn combine_pred(slice: &Slice, mb: &Mb, i4: usize, used: [bool; 2], preds: [i32; 2], luma: bool, comp: usize) -> u8 {
    if used[0] && used[1] {
        if slice.kind == SliceKind::B && slice.weights.explicit {
            let w0 = if luma { slice.weights.luma[0][mb.ref4[i4][0].max(0) as usize] } else { slice.weights.chroma[0][mb.ref4[i4][0].max(0) as usize][comp] };
            let w1 = if luma { slice.weights.luma[1][mb.ref4[i4][1].max(0) as usize] } else { slice.weights.chroma[1][mb.ref4[i4][1].max(0) as usize][comp] };
            let denom = if luma { slice.weights.luma_denom } else { slice.weights.chroma_denom };
            let off = ((w0.1 + w1.1 + 1) >> 1);
            return clip8(((preds[0] * w0.0 + preds[1] * w1.0 + (off << denom) + (1 << denom)) >> (denom + 1)));
        }
        if slice.kind == SliceKind::B && !slice.weights.explicit {
            // implicit bipred
            let r0 = mb.ref4[i4][0].max(0) as usize;
            let r1 = mb.ref4[i4][1].max(0) as usize;
            if let (Some(&p0), Some(&p1)) = (slice.list0.get(r0), slice.list1.get(r1)) {
                let poc0 = slice.poc0.get(r0).copied().unwrap_or(0);
                let poc1 = slice.poc1.get(r1).copied().unwrap_or(0);
                let (w0, w1) = implicit_weights(slice.poc, poc0, poc1);
                let _ = (p0, p1);
                return clip8((preds[0] * w0 + preds[1] * w1 + 32) >> 6);
            }
        }
        return clip8((preds[0] + preds[1] + 1) >> 1);
    }
    let list = if used[0] { 0 } else { 1 };
    let mut sample = preds[list];
    if slice.weights.explicit {
        let refi = mb.ref4[i4][list].max(0) as usize;
        let (w, o) = if luma { slice.weights.luma[list][refi] } else { slice.weights.chroma[list][refi][comp] };
        let denom = if luma { slice.weights.luma_denom } else { slice.weights.chroma_denom };
        sample = if denom >= 1 {
            ((sample * w + (1 << (denom - 1))) >> denom) + o
        } else {
            sample * w + o
        };
    }
    clip8(sample)
}

fn slice_poc_of(_pic: usize) -> i32 {
    0
}

fn implicit_weights(curr: i32, poc0: i32, poc1: i32) -> (i32, i32) {
    let td = (poc1 - poc0).clamp(-128, 127);
    let tb = (curr - poc0).clamp(-128, 127);
    if td == 0 {
        return (32, 32);
    }
    let tx = (16384 + (td / 2).abs()) / td;
    let df = ((tb * tx + 32) >> 6).clamp(-1024, 1023);
    if !(-64..=128).contains(&df) {
        return (32, 32);
    }
    let w1 = df >> 2;
    (64 - w1, w1)
}

fn sample_luma(pic: &Pic, width: usize, height: usize, px: usize, py: usize, mv: [i16; 2]) -> u8 {
    let x = px as i32 * 4 + mv[0] as i32;
    let y = py as i32 * 4 + mv[1] as i32;
    let xi = x >> 2;
    let yi = y >> 2;
    let xf = (x & 3) as usize;
    let yf = (y & 3) as usize;
    let g = |dx: i32, dy: i32| -> i32 {
        let sx = (xi + dx).clamp(0, width as i32 - 1) as usize;
        let sy = (yi + dy).clamp(0, height as i32 - 1) as usize;
        pic.y[sy * width + sx] as i32
    };
    let hfilter = |dx: i32, dy: i32| g(dx - 2, dy) - 5 * g(dx - 1, dy) + 20 * g(dx, dy) + 20 * g(dx + 1, dy) - 5 * g(dx + 2, dy) + g(dx + 3, dy);
    let vfilter = |dx: i32, dy: i32| g(dx, dy - 2) - 5 * g(dx, dy - 1) + 20 * g(dx, dy) + 20 * g(dx, dy + 1) - 5 * g(dx, dy + 2) + g(dx, dy + 3);
    let b = clip8((hfilter(0, 0) + 16) >> 5) as i32;
    let h = clip8((vfilter(0, 0) + 16) >> 5) as i32;
    let j = {
        let mut tmp = [0i32; 6];
        for (k, dy) in (-2..=3).enumerate() {
            tmp[k] = hfilter(0, dy);
        }
        clip8((tmp[0] - 5 * tmp[1] + 20 * tmp[2] + 20 * tmp[3] - 5 * tmp[4] + tmp[5] + 512) >> 10) as i32
    };
    let s = clip8((hfilter(0, 1) + 16) >> 5) as i32;
    let m = clip8((vfilter(1, 0) + 16) >> 5) as i32;
    let full = g(0, 0);
    let right = g(1, 0);
    let down = g(0, 1);
    let val = match (xf, yf) {
        (0, 0) => full,
        (1, 0) => (full + b + 1) >> 1,
        (2, 0) => b,
        (3, 0) => (right + b + 1) >> 1,
        (0, 1) => (full + h + 1) >> 1,
        (1, 1) => (b + h + 1) >> 1,
        (2, 1) => (b + j + 1) >> 1,
        (3, 1) => (b + m + 1) >> 1,
        (0, 2) => h,
        (1, 2) => (h + j + 1) >> 1,
        (2, 2) => j,
        (3, 2) => (j + m + 1) >> 1,
        (0, 3) => (down + h + 1) >> 1,
        (1, 3) => (h + s + 1) >> 1,
        (2, 3) => (j + s + 1) >> 1,
        _ => (m + s + 1) >> 1,
    };
    clip8(val)
}

fn sample_chroma(plane: &[u8], width: usize, height: usize, px: usize, py: usize, mv: [i16; 2]) -> u8 {
    let x = px as i32 * 8 + mv[0] as i32;
    let y = py as i32 * 8 + mv[1] as i32;
    let xi = x >> 3;
    let yi = y >> 3;
    let xf = x & 7;
    let yf = y & 7;
    let at = |dx: i32, dy: i32| {
        let sx = (xi + dx).clamp(0, width as i32 - 1) as usize;
        let sy = (yi + dy).clamp(0, height as i32 - 1) as usize;
        plane[sy * width + sx] as i32
    };
    let a = at(0, 0);
    let b = at(1, 0);
    let c = at(0, 1);
    let d = at(1, 1);
    clip8(((8 - xf) * (8 - yf) * a + xf * (8 - yf) * b + (8 - xf) * yf * c + xf * yf * d + 32) >> 6)
}

fn level_scale4(qp: i32, i: usize, j: usize) -> i32 {
    let m = (qp % 6) as usize;
    let class = if i % 2 == 0 && j % 2 == 0 {
        0
    } else if i % 2 == 1 && j % 2 == 1 {
        1
    } else {
        2
    };
    LEVEL4[m][class] * 16
}

pub(crate) fn transform4(coeff: &[i32; 16], qp: i32, dc_already: bool) -> [i32; 16] {
    let mut d = [0i32; 16];
    for i in 0..4 {
        for j in 0..4 {
            let c = coeff[i * 4 + j];
            if dc_already && i == 0 && j == 0 {
                d[0] = c;
                continue;
            }
            let scale = level_scale4(qp, i, j);
            d[i * 4 + j] = if qp >= 24 {
                (c * scale) << (qp / 6 - 4)
            } else {
                (c * scale + (1 << (3 - qp / 6))) >> (4 - qp / 6)
            };
        }
    }
    let mut f = [0i32; 16];
    for i in 0..4 {
        let e0 = d[i * 4] + d[i * 4 + 2];
        let e1 = d[i * 4] - d[i * 4 + 2];
        let e2 = (d[i * 4 + 1] >> 1) - d[i * 4 + 3];
        let e3 = d[i * 4 + 1] + (d[i * 4 + 3] >> 1);
        f[i * 4] = e0 + e3;
        f[i * 4 + 1] = e1 + e2;
        f[i * 4 + 2] = e1 - e2;
        f[i * 4 + 3] = e0 - e3;
    }
    let mut r = [0i32; 16];
    for j in 0..4 {
        let g0 = f[j] + f[8 + j];
        let g1 = f[j] - f[8 + j];
        let g2 = (f[4 + j] >> 1) - f[12 + j];
        let g3 = f[4 + j] + (f[12 + j] >> 1);
        r[j] = (g0 + g3 + 32) >> 6;
        r[4 + j] = (g1 + g2 + 32) >> 6;
        r[8 + j] = (g1 - g2 + 32) >> 6;
        r[12 + j] = (g0 - g3 + 32) >> 6;
    }
    r
}

pub(crate) fn hadamard_luma_dc(levels: &[i32; 16], qp: i32) -> [i32; 16] {
    let mut c = *levels;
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
    let scale = level_scale4(qp, 0, 0);
    let mut out = [0i32; 16];
    for i in 0..16 {
        out[i] = if qp >= 36 {
            (g[i] * scale) << (qp / 6 - 6)
        } else {
            (g[i] * scale + (1 << (5 - qp / 6))) >> (6 - qp / 6)
        };
    }
    out
}

pub(crate) fn chroma_dc(levels: &[i32; 4], qp: i32) -> [i32; 4] {
    let c00 = levels[0];
    let c01 = levels[1];
    let c10 = levels[2];
    let c11 = levels[3];
    let f = [c00 + c01 + c10 + c11, c00 - c01 + c10 - c11, c00 + c01 - c10 - c11, c00 - c01 - c10 + c11];
    let scale = level_scale4(qp, 0, 0);
    let mut out = [0i32; 4];
    for i in 0..4 {
        out[i] = ((f[i] * scale) << (qp / 6)) >> 5;
    }
    out
}

fn norm8(m: usize, i: usize, j: usize) -> i32 {
    let class = if i % 4 == 0 && j % 4 == 0 {
        0
    } else if i % 2 == 1 && j % 2 == 1 {
        1
    } else if i % 4 == 2 && j % 4 == 2 {
        2
    } else if (i % 4 == 0 && j % 2 == 1) || (i % 2 == 1 && j % 4 == 0) {
        3
    } else if (i % 4 == 0 && j % 4 == 2) || (i % 4 == 2 && j % 4 == 0) {
        4
    } else {
        5
    };
    NORM8[m][class] * 16
}

fn transform8(coeff: &[i32; 64], qp: i32) -> [i32; 64] {
    let mut d = [0i32; 64];
    let m = (qp % 6) as usize;
    for i in 0..8 {
        for j in 0..8 {
            let scale = norm8(m, i, j);
            let c = coeff[i * 8 + j];
            d[i * 8 + j] = if qp >= 36 {
                (c * scale) << (qp / 6 - 6)
            } else {
                (c * scale + (1 << (5 - qp / 6))) >> (6 - qp / 6)
            };
        }
    }
    let mut tmp = [0i32; 64];
    for i in 0..8 {
        let row = idct8_row(&d[i * 8..i * 8 + 8]);
        tmp[i * 8..i * 8 + 8].copy_from_slice(&row);
    }
    let mut out = [0i32; 64];
    for j in 0..8 {
        let mut col = [0i32; 8];
        for i in 0..8 {
            col[i] = tmp[i * 8 + j];
        }
        let res = idct8_row(&col);
        for i in 0..8 {
            out[i * 8 + j] = (res[i] + 32) >> 6;
        }
    }
    out
}

fn idct8_row(d: &[i32]) -> [i32; 8] {
    let e0 = d[0] + d[4];
    let e1 = -d[3] + d[5] - d[7] - (d[7] >> 1);
    let e2 = d[0] - d[4];
    let e3 = d[1] + d[7] - d[3] - (d[3] >> 1);
    let e4 = (d[2] >> 1) - d[6];
    let e5 = -d[1] + d[7] + d[5] + (d[5] >> 1);
    let e6 = d[2] + (d[6] >> 1);
    let e7 = d[3] + d[5] + d[1] + (d[1] >> 1);
    let f0 = e0 + e6;
    let f1 = e1 + (e7 >> 2);
    let f2 = e2 + e4;
    let f3 = e3 + (e5 >> 2);
    let f4 = e2 - e4;
    let f5 = (e3 >> 2) - e5;
    let f6 = e0 - e6;
    let f7 = e7 - (e1 >> 2);
    [
        f0 + f7,
        f2 + f5,
        f4 + f3,
        f6 + f1,
        f6 - f1,
        f4 - f3,
        f2 - f5,
        f0 - f7,
    ]
}

impl Decoder {
    fn predict_i16(&self, pic_idx: usize, mb_addr: usize, mode: u8) -> Option<[u8; 256]> {
        let mb_x = (mb_addr % self.sps.mb_w) * 16;
        let mb_y = (mb_addr / self.sps.mb_w) * 16;
        let left_ok = mb_x > 0;
        let up_ok = mb_y > 0;
        let mut pred = [0u8; 256];
        match mode {
            0 if up_ok => {
                for y in 0..16 {
                    for x in 0..16 {
                        pred[y * 16 + x] = self.pics[pic_idx].y[(mb_y - 1) * self.width + mb_x + x];
                    }
                }
            }
            1 if left_ok => {
                for y in 0..16 {
                    let v = self.pics[pic_idx].y[(mb_y + y) * self.width + mb_x - 1];
                    for x in 0..16 {
                        pred[y * 16 + x] = v;
                    }
                }
            }
            2 => {
                let mut sum = 0;
                let mut n = 0;
                if up_ok {
                    for x in 0..16 {
                        sum += self.pics[pic_idx].y[(mb_y - 1) * self.width + mb_x + x] as i32;
                        n += 1;
                    }
                }
                if left_ok {
                    for y in 0..16 {
                        sum += self.pics[pic_idx].y[(mb_y + y) * self.width + mb_x - 1] as i32;
                        n += 1;
                    }
                }
                let v = if n == 0 { 128 } else { (sum + n / 2) / n } as u8;
                pred.fill(v);
            }
            3 if left_ok && up_ok => {
                let mut h = 0;
                let mut v = 0;
                for i in 0..8 {
                    h += (i as i32 + 1) * (self.pics[pic_idx].y[(mb_y - 1) * self.width + mb_x + 8 + i] as i32
                        - self.pics[pic_idx].y[(mb_y - 1) * self.width + mb_x + 6 - i] as i32);
                    v += (i as i32 + 1) * (self.pics[pic_idx].y[(mb_y + 8 + i) * self.width + mb_x - 1] as i32
                        - self.pics[pic_idx].y[(mb_y + 6 - i) * self.width + mb_x - 1] as i32);
                }
                let a = 16 * (self.pics[pic_idx].y[(mb_y - 1) * self.width + mb_x + 15] as i32
                    + self.pics[pic_idx].y[(mb_y + 15) * self.width + mb_x - 1] as i32);
                let b = (5 * h + 32) >> 6;
                let c = (5 * v + 32) >> 6;
                for y in 0..16 {
                    for x in 0..16 {
                        pred[y * 16 + x] = clip8((a + b * (x as i32 - 7) + c * (y as i32 - 7) + 16) >> 5);
                    }
                }
            }
            _ => pred.fill(128),
        }
        Some(pred)
    }

    fn luma_intra_sample(&self, pic_idx: usize, x: isize, y: isize, cur_mb: usize, cur_blk: usize) -> Option<u8> {
        if x < 0 || y < 0 || x >= self.width as isize || y >= self.height as isize {
            return None;
        }
        let x = x as usize;
        let y = y as usize;
        let mb = (y / 16) * self.sps.mb_w + (x / 16);
        let bx = (x % 16) / 4;
        let by = (y % 16) / 4;
        let blk = BLK_XY.iter().position(|&(px, py)| px == bx && py == by)?;
        if mb == cur_mb {
            if blk >= cur_blk {
                return None;
            }
        } else if self.pics[pic_idx].mbs.get(mb)?.slice_id == 0 {
            return None;
        }
        Some(self.pics[pic_idx].y[y * self.width + x])
    }

    fn predict_i4(&self, pic_idx: usize, px: usize, py: usize, mode: u8) -> Option<[u8; 16]> {
        let cur_mb = (py / 16) * self.sps.mb_w + (px / 16);
        let bx = (px % 16) / 4;
        let by = (py % 16) / 4;
        let cur_blk = BLK_XY.iter().position(|&(x, y)| x == bx && y == by)?;
        let sample = |x: isize, y: isize| self.luma_intra_sample(pic_idx, x, y, cur_mb, cur_blk);
        let up_ok = sample(px as isize, py as isize - 1).is_some();
        let left_ok = sample(px as isize - 1, py as isize).is_some();
        let mut up_s = [128u8; 8];
        let mut left_s = [128u8; 4];
        if up_ok {
            for i in 0..4 {
                up_s[i] = sample(px as isize + i as isize, py as isize - 1).unwrap_or(128);
            }
            if sample(px as isize + 4, py as isize - 1).is_some() {
                for i in 4..8 {
                    up_s[i] = sample(px as isize + i as isize, py as isize - 1).unwrap_or(up_s[3]);
                }
            } else {
                for i in 4..8 {
                    up_s[i] = up_s[3];
                }
            }
        }
        if left_ok {
            for i in 0..4 {
                left_s[i] = sample(px as isize - 1, py as isize + i as isize).unwrap_or(128);
            }
        }
        let ul_s = if up_ok && left_ok {
            sample(px as isize - 1, py as isize - 1).unwrap_or(128)
        } else {
            128
        };
        let up = |x: isize| -> u8 {
            if !up_ok {
                128
            } else if x < 0 {
                ul_s
            } else {
                up_s[x.min(7) as usize]
            }
        };
        let left = |y: isize| -> u8 {
            if !left_ok {
                128
            } else if y < 0 {
                ul_s
            } else {
                left_s[y.min(3) as usize]
            }
        };
        let mut p = [0u8; 16];
        match mode {
            0 => {
                for y in 0..4 {
                    for x in 0..4 {
                        p[y * 4 + x] = up(x as isize);
                    }
                }
            }
            1 => {
                for y in 0..4 {
                    for x in 0..4 {
                        p[y * 4 + x] = left(y as isize);
                    }
                }
            }
            2 => {
                let mut sum = 0;
                let mut n = 0;
                if up_ok {
                    for x in 0..4 {
                        sum += up(x) as i32;
                        n += 1;
                    }
                }
                if left_ok {
                    for y in 0..4 {
                        sum += left(y) as i32;
                        n += 1;
                    }
                }
                p.fill(if n == 0 { 128 } else { ((sum + n / 2) / n) as u8 });
            }
            _ => {
                // diagonal and directional modes
                let u = |i: isize| up(i) as i32;
                let l = |i: isize| left(i) as i32;
                let ul = if up_ok && left_ok {
                    sample(px as isize - 1, py as isize - 1).unwrap_or(128) as i32
                } else {
                    128
                };
                for y in 0..4isize {
                    for x in 0..4isize {
                        let v = match mode {
                            3 => {
                                if x == 3 && y == 3 {
                                    (u(6) + 3 * u(7) + 2) >> 2
                                } else {
                                    (u(x + y) + 2 * u(x + y + 1) + u(x + y + 2) + 2) >> 2
                                }
                            }
                            4 => {
                                if x > y {
                                    (u(x - y - 2) + 2 * u(x - y - 1) + u(x - y) + 2) >> 2
                                } else if x < y {
                                    (l(y - x - 2) + 2 * l(y - x - 1) + l(y - x) + 2) >> 2
                                } else {
                                    (u(0) + 2 * ul + l(0) + 2) >> 2
                                }
                            }
                            5 => {
                                let z = 2 * x as i32 - y as i32;
                                if z >= 0 && z % 2 == 0 {
                                    (u(x as isize - (y as isize) / 2 - 1) + u(x as isize - (y as isize) / 2) + 1) >> 1
                                } else if z >= 0 {
                                    (u(x as isize - (y as isize) / 2 - 2) + 2 * u(x as isize - (y as isize) / 2 - 1) + u(x as isize - (y as isize) / 2) + 2) >> 2
                                } else if z == -1 {
                                    (l(0) + 2 * ul + u(0) + 2) >> 2
                                } else {
                                    (l(y as isize - 1) + 2 * l(y as isize - 2) + l(y as isize - 3) + 2) >> 2
                                }
                            }
                            6 => {
                                let z = 2 * y as i32 - x as i32;
                                if z >= 0 && z % 2 == 0 {
                                    (l(y as isize - (x as isize) / 2 - 1) + l(y as isize - (x as isize) / 2) + 1) >> 1
                                } else if z >= 0 {
                                    (l(y as isize - (x as isize) / 2 - 2) + 2 * l(y as isize - (x as isize) / 2 - 1) + l(y as isize - (x as isize) / 2) + 2) >> 2
                                } else if z == -1 {
                                    (l(0) + 2 * ul + u(0) + 2) >> 2
                                } else {
                                    (u(x as isize - 1) + 2 * u(x as isize - 2) + u(x as isize - 3) + 2) >> 2
                                }
                            }
                            7 => {
                                if y % 2 == 0 {
                                    (u(x as isize + (y as isize) / 2) + u(x as isize + (y as isize) / 2 + 1) + 1) >> 1
                                } else {
                                    (u(x as isize + (y as isize) / 2) + 2 * u(x as isize + (y as isize) / 2 + 1) + u(x as isize + (y as isize) / 2 + 2) + 2) >> 2
                                }
                            }
                            _ => {
                                let z = x as i32 + 2 * y as i32;
                                if z < 5 && z % 2 == 0 {
                                    (l(y as isize + (x as isize) / 2) + l(y as isize + (x as isize) / 2 + 1) + 1) >> 1
                                } else if z < 5 {
                                    (l(y as isize + (x as isize) / 2) + 2 * l(y as isize + (x as isize) / 2 + 1) + l(y as isize + (x as isize) / 2 + 2) + 2) >> 2
                                } else if z == 5 {
                                    (l(2) + 3 * l(3) + 2) >> 2
                                } else {
                                    l(3)
                                }
                            }
                        };
                        p[(y * 4 + x) as usize] = clip8(v);
                    }
                }
            }
        }
        Some(p)
    }

    fn luma_i8_sample(&self, pic_idx: usize, x: isize, y: isize, cur_mb: usize, cur_g: usize) -> Option<u8> {
        if x < 0 || y < 0 || x >= self.width as isize || y >= self.height as isize {
            return None;
        }
        let x = x as usize;
        let y = y as usize;
        let mb = (y / 16) * self.sps.mb_w + (x / 16);
        if mb == cur_mb {
            let g = ((y % 16) / 8) * 2 + ((x % 16) / 8);
            if g >= cur_g {
                return None;
            }
        } else if self.pics[pic_idx].mbs.get(mb)?.slice_id == 0 {
            return None;
        }
        Some(self.pics[pic_idx].y[y * self.width + x])
    }

    fn predict_i8(&self, pic_idx: usize, px: usize, py: usize, mode: u8) -> Option<[u8; 64]> {
        let cur_mb = (py / 16) * self.sps.mb_w + (px / 16);
        let cur_g = ((py % 16) / 8) * 2 + ((px % 16) / 8);
        let sample = |x: isize, y: isize| self.luma_i8_sample(pic_idx, x, y, cur_mb, cur_g);
        let mut up_raw = [0u8; 16];
        let mut left_raw = [0u8; 8];
        let mut up_ok = true;
        let mut left_ok = true;
        for i in 0..8 {
            match sample(px as isize + i, py as isize - 1) {
                Some(v) => up_raw[i as usize] = v,
                None => up_ok = false,
            }
            match sample(px as isize - 1, py as isize + i) {
                Some(v) => left_raw[i as usize] = v,
                None => left_ok = false,
            }
        }
        let ul_raw = sample(px as isize - 1, py as isize - 1);
        let mut up_right_ok = true;
        for i in 8..16 {
            match sample(px as isize + i, py as isize - 1) {
                Some(v) => up_raw[i as usize] = v,
                None => up_right_ok = false,
            }
        }
        if !up_right_ok && up_ok {
            for i in 8..16 {
                up_raw[i] = up_raw[7];
            }
            up_right_ok = true;
        }
        let mut up = [0i32; 16];
        let mut left = [0i32; 8];
        let mut ul = 128i32;
        if up_ok {
            up[0] = if let Some(c) = ul_raw {
                (c as i32 + 2 * up_raw[0] as i32 + up_raw[1] as i32 + 2) >> 2
            } else {
                (3 * up_raw[0] as i32 + up_raw[1] as i32 + 2) >> 2
            };
            for i in 1..15 {
                up[i] = (up_raw[i - 1] as i32 + 2 * up_raw[i] as i32 + up_raw[i + 1] as i32 + 2) >> 2;
            }
            up[15] = (up_raw[14] as i32 + 3 * up_raw[15] as i32 + 2) >> 2;
        }
        if left_ok {
            left[0] = if let Some(c) = ul_raw {
                (c as i32 + 2 * left_raw[0] as i32 + left_raw[1] as i32 + 2) >> 2
            } else {
                (3 * left_raw[0] as i32 + left_raw[1] as i32 + 2) >> 2
            };
            for i in 1..7 {
                left[i] = (left_raw[i - 1] as i32 + 2 * left_raw[i] as i32 + left_raw[i + 1] as i32 + 2) >> 2;
            }
            left[7] = (left_raw[6] as i32 + 3 * left_raw[7] as i32 + 2) >> 2;
        }
        if let Some(c) = ul_raw {
            ul = match (up_ok, left_ok) {
                (true, true) => (up_raw[0] as i32 + 2 * c as i32 + left_raw[0] as i32 + 2) >> 2,
                (true, false) => (3 * c as i32 + up_raw[0] as i32 + 2) >> 2,
                (false, true) => (3 * c as i32 + left_raw[0] as i32 + 2) >> 2,
                (false, false) => c as i32,
            };
        }
        let u = |i: isize| -> i32 {
            if i < 0 {
                ul
            } else {
                up[i.min(15) as usize]
            }
        };
        let l = |i: isize| -> i32 {
            if i < 0 {
                ul
            } else {
                left[i.min(7) as usize]
            }
        };
        let mut out = [0u8; 64];
        match mode {
            0 if up_ok => {
                for y in 0..8 {
                    for x in 0..8 {
                        out[y * 8 + x] = up[x] as u8;
                    }
                }
            }
            1 if left_ok => {
                for y in 0..8 {
                    for x in 0..8 {
                        out[y * 8 + x] = left[y] as u8;
                    }
                }
            }
            2 => {
                let v = if up_ok && left_ok {
                    let mut s = 8;
                    for i in 0..8 {
                        s += up[i] + left[i];
                    }
                    s >> 4
                } else if left_ok {
                    let mut s = 4;
                    for i in 0..8 {
                        s += left[i];
                    }
                    s >> 3
                } else if up_ok {
                    let mut s = 4;
                    for i in 0..8 {
                        s += up[i];
                    }
                    s >> 3
                } else {
                    128
                };
                out.fill(v as u8);
            }
            _ => {
                for y in 0..8isize {
                    for x in 0..8isize {
                        let v = match mode {
                            3 => {
                                if x == 7 && y == 7 {
                                    (u(14) + 3 * u(15) + 2) >> 2
                                } else {
                                    (u(x + y) + 2 * u(x + y + 1) + u(x + y + 2) + 2) >> 2
                                }
                            }
                            4 => {
                                if x > y {
                                    (u(x - y - 2) + 2 * u(x - y - 1) + u(x - y) + 2) >> 2
                                } else if x < y {
                                    (l(y - x - 2) + 2 * l(y - x - 1) + l(y - x) + 2) >> 2
                                } else {
                                    (u(0) + 2 * ul + l(0) + 2) >> 2
                                }
                            }
                            5 => {
                                let z = 2 * x as i32 - y as i32;
                                if z >= 0 && z % 2 == 0 {
                                    (u(x - y / 2 - 1) + u(x - y / 2) + 1) >> 1
                                } else if z >= 0 {
                                    (u(x - y / 2 - 2) + 2 * u(x - y / 2 - 1) + u(x - y / 2) + 2) >> 2
                                } else if z == -1 {
                                    (l(0) + 2 * ul + u(0) + 2) >> 2
                                } else {
                                    (l(y - 2 * x - 1) + 2 * l(y - 2 * x - 2) + l(y - 2 * x - 3) + 2) >> 2
                                }
                            }
                            6 => {
                                let z = 2 * y as i32 - x as i32;
                                if z >= 0 && z % 2 == 0 {
                                    (l(y - x / 2 - 1) + l(y - x / 2) + 1) >> 1
                                } else if z >= 0 {
                                    (l(y - x / 2 - 2) + 2 * l(y - x / 2 - 1) + l(y - x / 2) + 2) >> 2
                                } else if z == -1 {
                                    (l(0) + 2 * ul + u(0) + 2) >> 2
                                } else {
                                    (u(x - 2 * y - 1) + 2 * u(x - 2 * y - 2) + u(x - 2 * y - 3) + 2) >> 2
                                }
                            }
                            7 => {
                                if y % 2 == 0 {
                                    (u(x + y / 2) + u(x + y / 2 + 1) + 1) >> 1
                                } else {
                                    (u(x + y / 2) + 2 * u(x + y / 2 + 1) + u(x + y / 2 + 2) + 2) >> 2
                                }
                            }
                            _ => {
                                let z = x as i32 + 2 * y as i32;
                                if z < 13 && z % 2 == 0 {
                                    (l(y + x / 2) + l(y + x / 2 + 1) + 1) >> 1
                                } else if z < 13 {
                                    (l(y + x / 2) + 2 * l(y + x / 2 + 1) + l(y + x / 2 + 2) + 2) >> 2
                                } else if z == 13 {
                                    (l(6) + 3 * l(7) + 2) >> 2
                                } else {
                                    l(7)
                                }
                            }
                        };
                        out[(y * 8 + x) as usize] = clip8(v);
                    }
                }
            }
        }
        let _ = up_right_ok;
        Some(out)
    }

    fn predict_chroma_dc_block(&self, pic_idx: usize, mb_addr: usize, comp: usize, bx: usize, by: usize) -> u8 {
        let mb_x = (mb_addr % self.sps.mb_w) * 8;
        let mb_y = (mb_addr / self.sps.mb_w) * 8;
        let cw = self.width / 2;
        let plane = if comp == 0 { &self.pics[pic_idx].u } else { &self.pics[pic_idx].v };
        let x_o = bx * 4;
        let y_o = by * 4;
        let top_ok = mb_y > 0;
        let left_ok = mb_x > 0;
        let mut top = 0i32;
        let mut left = 0i32;
        if top_ok {
            for x in 0..4 {
                top += plane[(mb_y - 1) * cw + mb_x + x_o + x] as i32;
            }
        }
        if left_ok {
            for y in 0..4 {
                left += plane[(mb_y + y_o + y) * cw + mb_x - 1] as i32;
            }
        }
        let prefer_top = x_o > 0 && y_o == 0;
        let prefer_left = x_o == 0 && y_o > 0;
        if prefer_top {
            if top_ok {
                ((top + 2) >> 2) as u8
            } else if left_ok {
                ((left + 2) >> 2) as u8
            } else {
                128
            }
        } else if prefer_left {
            if left_ok {
                ((left + 2) >> 2) as u8
            } else if top_ok {
                ((top + 2) >> 2) as u8
            } else {
                128
            }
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

    fn predict_chroma(&self, pic_idx: usize, mb_addr: usize, comp: usize, mode: u8) -> Option<[u8; 64]> {
        let mb_x = (mb_addr % self.sps.mb_w) * 8;
        let mb_y = (mb_addr / self.sps.mb_w) * 8;
        let cw = self.width / 2;
        let plane = if comp == 0 { &self.pics[pic_idx].u } else { &self.pics[pic_idx].v };
        let left_ok = mb_x > 0;
        let up_ok = mb_y > 0;
        let mut pred = [128u8; 64];
        match mode {
            1 if left_ok => {
                for y in 0..8 {
                    let v = plane[(mb_y + y) * cw + mb_x - 1];
                    for x in 0..8 {
                        pred[y * 8 + x] = v;
                    }
                }
            }
            2 if up_ok => {
                for y in 0..8 {
                    for x in 0..8 {
                        pred[y * 8 + x] = plane[(mb_y - 1) * cw + mb_x + x];
                    }
                }
            }
            3 if left_ok && up_ok => {
                let mut h = 0;
                let mut v = 0;
                for i in 0..4 {
                    h += (i as i32 + 1) * (plane[(mb_y - 1) * cw + mb_x + 4 + i] as i32 - plane[(mb_y - 1) * cw + mb_x + 2 - i] as i32);
                    v += (i as i32 + 1) * (plane[(mb_y + 4 + i) * cw + mb_x - 1] as i32 - plane[(mb_y + 2 - i) * cw + mb_x - 1] as i32);
                }
                let a = 16 * (plane[(mb_y - 1) * cw + mb_x + 7] as i32 + plane[(mb_y + 7) * cw + mb_x - 1] as i32);
                let b = (34 * h + 32) >> 6;
                let c = (34 * v + 32) >> 6;
                for y in 0..8 {
                    for x in 0..8 {
                        pred[y * 8 + x] = clip8((a + b * (x as i32 - 3) + c * (y as i32 - 3) + 16) >> 5);
                    }
                }
            }
            _ => {
                for by in 0..2 {
                    for bx in 0..2 {
                        let mut sum = 0;
                        let mut n = 0;
                        if up_ok {
                            for x in 0..4 {
                                sum += plane[(mb_y - 1) * cw + mb_x + bx * 4 + x] as i32;
                                n += 1;
                            }
                        }
                        if left_ok {
                            for y in 0..4 {
                                sum += plane[(mb_y + by * 4 + y) * cw + mb_x - 1] as i32;
                                n += 1;
                            }
                        }
                        let v = if n == 0 { 128 } else { ((sum + n / 2) / n) as u8 };
                        for y in 0..4 {
                            for x in 0..4 {
                                pred[(by * 4 + y) * 8 + bx * 4 + x] = v;
                            }
                        }
                    }
                }
            }
        }
        Some(pred)
    }

    fn deblock(&mut self, pic_idx: usize, slice: &Slice) {
        if slice.disable_deblock == 1 {
            return;
        }
        let mb_w = self.sps.mb_w;
        let mb_h = self.sps.mb_h;
        for mb_addr in 0..mb_w * mb_h {
            if self.pics[pic_idx].mbs[mb_addr].slice_id == 0 {
                continue;
            }
            self.deblock_mb(pic_idx, mb_addr, slice);
        }
    }

    fn deblock_mb(&mut self, pic_idx: usize, mb_addr: usize, slice: &Slice) {
        let mb_w = self.sps.mb_w;
        let mb_x = (mb_addr % mb_w) * 16;
        let mb_y = (mb_addr / mb_w) * 16;
        let transform8 = self.pics[pic_idx].mbs[mb_addr].transform8;
        for vertical in [true, false] {
            for edge in 0..4 {
                if edge == 0 && ((vertical && mb_x == 0) || (!vertical && mb_y == 0)) {
                    continue;
                }
                if transform8 && (edge == 1 || edge == 3) {
                    continue;
                }
                if edge == 0 && slice.disable_deblock == 2 {
                    let nmb = if vertical { mb_addr - 1 } else { mb_addr - mb_w };
                    if self.pics[pic_idx].mbs[nmb].slice_id != self.pics[pic_idx].mbs[mb_addr].slice_id {
                        continue;
                    }
                }
                let qp = self.edge_qp(pic_idx, mb_addr, edge, vertical, false);
                for k in 0..16 {
                    let bs = self.boundary_strength(pic_idx, mb_addr, edge, k / 4, vertical);
                    if bs == 0 {
                        continue;
                    }
                    let (x, y) = if vertical {
                        (mb_x + edge * 4, mb_y + k)
                    } else {
                        (mb_x + k, mb_y + edge * 4)
                    };
                    self.filter_luma_edge(pic_idx, x, y, vertical, bs, qp, slice);
                }
            }
        }
        let cw = self.width / 2;
        for vertical in [true, false] {
            for edge in [0usize, 2] {
                if edge == 0 && ((vertical && mb_x == 0) || (!vertical && mb_y == 0)) {
                    continue;
                }
                if edge == 0 && slice.disable_deblock == 2 {
                    let nmb = if vertical { mb_addr - 1 } else { mb_addr - mb_w };
                    if self.pics[pic_idx].mbs[nmb].slice_id != self.pics[pic_idx].mbs[mb_addr].slice_id {
                        continue;
                    }
                }
                for c in 0..2 {
                    let qp = self.edge_qp(pic_idx, mb_addr, edge, vertical, true);
                    let qp = if c == 0 { qp } else { self.edge_qp_cr(pic_idx, mb_addr, edge, vertical) };
                    for k in 0..8 {
                        let bs = self.boundary_strength(pic_idx, mb_addr, edge, k / 2, vertical);
                        if bs == 0 {
                            continue;
                        }
                        let (x, y) = if vertical {
                            (mb_x / 2 + edge * 2, mb_y / 2 + k)
                        } else {
                            (mb_x / 2 + k, mb_y / 2 + edge * 2)
                        };
                        self.filter_chroma_edge(pic_idx, c, x, y, vertical, bs, qp, slice, cw);
                    }
                }
            }
        }
    }

    fn edge_qp(&self, pic_idx: usize, mb_addr: usize, edge: usize, vertical: bool, chroma: bool) -> i32 {
        let mb_w = self.sps.mb_w;
        let q = self.pics[pic_idx].mbs[mb_addr].qp;
        let p = if edge != 0 {
            q
        } else if vertical {
            self.pics[pic_idx].mbs[mb_addr - 1].qp
        } else {
            self.pics[pic_idx].mbs[mb_addr - mb_w].qp
        };
        if chroma {
            let pc = chroma_qp(p, self.pps.chroma_qp);
            let qc = chroma_qp(q, self.pps.chroma_qp);
            (pc + qc + 1) >> 1
        } else {
            (p + q + 1) >> 1
        }
    }

    fn edge_qp_cr(&self, pic_idx: usize, mb_addr: usize, edge: usize, vertical: bool) -> i32 {
        let mb_w = self.sps.mb_w;
        let q = self.pics[pic_idx].mbs[mb_addr].qp;
        let p = if edge != 0 {
            q
        } else if vertical {
            self.pics[pic_idx].mbs[mb_addr - 1].qp
        } else {
            self.pics[pic_idx].mbs[mb_addr - mb_w].qp
        };
        let pc = chroma_qp(p, self.pps.chroma_qp2);
        let qc = chroma_qp(q, self.pps.chroma_qp2);
        (pc + qc + 1) >> 1
    }

    fn boundary_strength(&self, pic_idx: usize, mb_addr: usize, edge: usize, pos: usize, vertical: bool) -> i32 {
        let mb_w = self.sps.mb_w;
        let (qbx, qby) = if vertical { (edge, pos) } else { (pos, edge) };
        let (pmb, pbx, pby) = if edge != 0 {
            if vertical {
                (mb_addr, edge - 1, pos)
            } else {
                (mb_addr, pos, edge - 1)
            }
        } else if vertical {
            (mb_addr - 1, 3, pos)
        } else {
            (mb_addr - mb_w, pos, 3)
        };
        let q = &self.pics[pic_idx].mbs[mb_addr];
        let p = &self.pics[pic_idx].mbs[pmb];
        let qi = blk_index(qbx, qby);
        let pi = blk_index(pbx, pby);
        if p.intra || q.intra {
            return if edge == 0 { 4 } else { 3 };
        }
        if p.nnz_l[pi] > 0 || q.nnz_l[qi] > 0 {
            return 2;
        }
        for list in 0..2 {
            if p.pred_flag[pi][list] != q.pred_flag[qi][list] {
                return 1;
            }
            if p.pred_flag[pi][list]
                && (p.ref4[pi][list] != q.ref4[qi][list]
                    || (p.mv[pi][list][0] - q.mv[pi][list][0]).abs() >= 4
                    || (p.mv[pi][list][1] - q.mv[pi][list][1]).abs() >= 4)
            {
                return 1;
            }
        }
        0
    }

    fn filter_luma_edge(&mut self, pic_idx: usize, x: usize, y: usize, vertical: bool, bs: i32, qp: i32, slice: &Slice) {
        let index_a = (qp + slice.alpha_off).clamp(0, 51) as usize;
        let index_b = (qp + slice.beta_off).clamp(0, 51) as usize;
        let alpha = ALPHA[index_a];
        let beta = BETA[index_b];
        let w = self.width;
        let at = |d: i32| -> usize {
            if vertical {
                y * w + (x as i32 + d) as usize
            } else {
                (y as i32 + d) as usize * w + x
            }
        };
        let ypic = &self.pics[pic_idx].y;
        let p0 = ypic[at(-1)] as i32;
        let q0 = ypic[at(0)] as i32;
        let p1 = ypic[at(-2)] as i32;
        let q1 = ypic[at(1)] as i32;
        if (p0 - q0).abs() >= alpha || (p1 - p0).abs() >= beta || (q1 - q0).abs() >= beta {
            return;
        }
        let p2 = ypic[at(-3)] as i32;
        let q2 = ypic[at(2)] as i32;
        if bs < 4 {
            let tc0 = TC0[(bs - 1) as usize][index_a];
            let ap = (p2 - p0).abs() < beta;
            let aq = (q2 - q0).abs() < beta;
            let tc = tc0 + i32::from(ap) + i32::from(aq);
            if ap {
                let v = p1 + (((p2 + ((p0 + q0 + 1) >> 1) - (p1 << 1)) >> 1).clamp(-tc0, tc0));
                self.pics[pic_idx].y[at(-2)] = clip8(v);
            }
            if aq {
                let v = q1 + (((q2 + ((p0 + q0 + 1) >> 1) - (q1 << 1)) >> 1).clamp(-tc0, tc0));
                self.pics[pic_idx].y[at(1)] = clip8(v);
            }
            let delta = ((((q0 - p0) << 2) + (p1 - q1) + 4) >> 3).clamp(-tc, tc);
            self.pics[pic_idx].y[at(-1)] = clip8(p0 + delta);
            self.pics[pic_idx].y[at(0)] = clip8(q0 - delta);
        } else {
            let strong = (p0 - q0).abs() < ((alpha >> 2) + 2);
            if (p2 - p0).abs() < beta && strong {
                let p3 = self.pics[pic_idx].y[at(-4)] as i32;
                self.pics[pic_idx].y[at(-1)] = clip8((p2 + 2 * p1 + 2 * p0 + 2 * q0 + q1 + 4) >> 3);
                self.pics[pic_idx].y[at(-2)] = clip8((p2 + p1 + p0 + q0 + 2) >> 2);
                self.pics[pic_idx].y[at(-3)] = clip8((2 * p3 + 3 * p2 + p1 + p0 + q0 + 4) >> 3);
            } else {
                self.pics[pic_idx].y[at(-1)] = clip8((2 * p1 + p0 + q1 + 2) >> 2);
            }
            if (q2 - q0).abs() < beta && strong {
                let q3 = self.pics[pic_idx].y[at(3)] as i32;
                self.pics[pic_idx].y[at(0)] = clip8((p1 + 2 * p0 + 2 * q0 + 2 * q1 + q2 + 4) >> 3);
                self.pics[pic_idx].y[at(1)] = clip8((p0 + q0 + q1 + q2 + 2) >> 2);
                self.pics[pic_idx].y[at(2)] = clip8((2 * q3 + 3 * q2 + q1 + q0 + p0 + 4) >> 3);
            } else {
                self.pics[pic_idx].y[at(0)] = clip8((2 * q1 + q0 + p1 + 2) >> 2);
            }
        }
    }

    fn filter_chroma_edge(
        &mut self,
        pic_idx: usize,
        plane: usize,
        x: usize,
        y: usize,
        vertical: bool,
        bs: i32,
        qp: i32,
        slice: &Slice,
        cw: usize,
    ) {
        let index_a = (qp + slice.alpha_off).clamp(0, 51) as usize;
        let index_b = (qp + slice.beta_off).clamp(0, 51) as usize;
        let alpha = ALPHA[index_a];
        let beta = BETA[index_b];
        let at = |d: i32| -> usize {
            if vertical {
                y * cw + (x as i32 + d) as usize
            } else {
                (y as i32 + d) as usize * cw + x
            }
        };
        let data = if plane == 0 { &self.pics[pic_idx].u } else { &self.pics[pic_idx].v };
        let p0 = data[at(-1)] as i32;
        let q0 = data[at(0)] as i32;
        let p1 = data[at(-2)] as i32;
        let q1 = data[at(1)] as i32;
        if (p0 - q0).abs() >= alpha || (p1 - p0).abs() >= beta || (q1 - q0).abs() >= beta {
            return;
        }
        let (np0, nq0) = if bs < 4 {
            let tc = TC0[(bs - 1) as usize][index_a] + 1;
            let delta = ((((q0 - p0) << 2) + (p1 - q1) + 4) >> 3).clamp(-tc, tc);
            (clip8(p0 + delta), clip8(q0 - delta))
        } else {
            (clip8((2 * p1 + p0 + q1 + 2) >> 2), clip8((2 * q1 + q0 + p1 + 2) >> 2))
        };
        let data = if plane == 0 { &mut self.pics[pic_idx].u } else { &mut self.pics[pic_idx].v };
        data[at(-1)] = np0;
        data[at(0)] = nq0;
    }
}

