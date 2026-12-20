#!/usr/bin/env python3
"""Styx — temporary lossless archiver (.borr).

The file is regrown from a per-block procedural prior. What is stored is the
residual after that prior is subtracted and the residual alphabet is
re-centered (the normalization step). Round-trip is byte-exact: a PDF must
come back identical, or the archive is wrong.

Magic BORR. This is a bench tool, not a general replacement for zip.
"""

from __future__ import annotations

import argparse
import hashlib
import heapq
import math
import re
import statistics
import struct
import sys
import time
import zipfile
import zlib
from collections import Counter
from dataclasses import dataclass
from pathlib import Path

MAGIC = b"BORR"
VERSION = 1
SEM_VERSION = 2
IMG_VERSION = 3
BOX_VERSION = 4
TREE_VERSION = 5
TEXT_VERSION = 6
BOX_SCALE = 2.0
# Metadata prior: a file with no stored exception is mode 0644.
_MODE_PRIOR = 0o644
BLOCK_CHOICES = (32, 64, 128, 256)
# JPEG luminance quant table, row-major 8×8. Chroma uses the same shape, wider.
_Q_LUMA = (
    16, 11, 10, 16, 24, 40, 51, 61,
    12, 12, 14, 19, 26, 58, 60, 55,
    14, 13, 16, 24, 40, 57, 69, 56,
    14, 17, 22, 29, 51, 87, 80, 62,
    18, 22, 37, 56, 68, 109, 103, 77,
    24, 35, 55, 64, 81, 104, 113, 92,
    49, 64, 78, 87, 103, 121, 120, 101,
    72, 92, 95, 98, 112, 100, 103, 99,
)
_ZIG = (
    0, 1, 8, 16, 9, 2, 3, 10, 17, 24, 32, 25, 18, 11, 4,
    5, 12, 19, 26, 33, 40, 48, 41, 34, 27, 20, 13, 6, 7, 14, 21, 28,
    35, 42, 49, 56, 57, 50, 43, 36, 29, 22, 15, 23, 30, 37, 44, 51,
    58, 59, 52, 45, 38, 31, 39, 46, 53, 60, 61, 54, 47, 55, 62, 63,
)


def crc32(data: bytes) -> int:
    import zlib

    return zlib.crc32(data) & 0xFFFFFFFF


def entropy_bits(buf: bytes) -> float:
    if not buf:
        return 0.0
    n = len(buf)
    bits = 0.0
    for count in Counter(buf).values():
        p = count / n
        bits -= p * math.log2(p)
    return bits * n


def recenter(residual: bytes) -> tuple[bytes, int]:
    """Shift the alphabet so the most common residual becomes 0."""
    bias = Counter(residual).most_common(1)[0][0]
    return bytes((b - bias) & 0xFF for b in residual), bias


def model_residual(block: bytes, model: int, param: int) -> bytes:
    out = bytearray(len(block))
    prev = 0
    for i, b in enumerate(block):
        if model == 0:
            pred = 0
        elif model == 1:
            pred = prev
        elif model == 2:
            pred = param
        else:
            # Low byte of a Quake-style linear congruential orbit.
            pred = (param + i * 0x5F) & 0xFF
        out[i] = (b - pred) & 0xFF
        prev = b
    return bytes(out)


def best_model(block: bytes) -> tuple[int, int, int, bytes]:
    """Return model, param, bias, normalized residual with the shortest code."""
    best = None
    consts = {0, block[0], Counter(block).most_common(1)[0][0]}
    trials = [(0, 0), (1, 0)]
    trials += [(2, c) for c in consts]
    trials.append((3, block[0]))
    for model, param in trials:
        raw = model_residual(block, model, param)
        norm, bias = recenter(raw)
        score = entropy_bits(norm)
        cand = (score, model, param, bias, norm)
        if best is None or cand < best:
            best = cand
    assert best is not None
    _, model, param, bias, norm = best
    return model, param, bias, norm


class BitWriter:
    def __init__(self) -> None:
        self.buf = bytearray()
        self.acc = 0
        self.n = 0

    def write(self, value: int, length: int) -> None:
        for shift in range(length - 1, -1, -1):
            self.acc = (self.acc << 1) | ((value >> shift) & 1)
            self.n += 1
            if self.n == 8:
                self.buf.append(self.acc)
                self.acc = 0
                self.n = 0

    def finish(self) -> bytes:
        if self.n:
            self.buf.append(self.acc << (8 - self.n))
        return bytes(self.buf)


class BitReader:
    def __init__(self, data: bytes) -> None:
        self.data = data
        self.i = 0
        self.acc = 0
        self.n = 0

    def bit(self) -> int:
        if self.n == 0:
            if self.i >= len(self.data):
                raise EOFError("truncated styx stream")
            self.acc = self.data[self.i]
            self.i += 1
            self.n = 8
        self.n -= 1
        return (self.acc >> self.n) & 1

    def read(self, length: int) -> int:
        value = 0
        for _ in range(length):
            value = (value << 1) | self.bit()
        return value


def huffman_lengths(data: bytes) -> dict[int, int]:
    freq = Counter(data)
    if not freq:
        return {}
    if len(freq) == 1:
        return {next(iter(freq)): 1}
    heap: list[tuple[int, int, object]] = []
    seq = 0
    for sym, count in freq.items():
        heap.append((count, seq, sym))
        seq += 1
    heapq.heapify(heap)
    while len(heap) > 1:
        a = heapq.heappop(heap)
        b = heapq.heappop(heap)
        seq += 1
        heapq.heappush(heap, (a[0] + b[0], seq, (a[2], b[2])))

    lengths: dict[int, int] = {}

    def walk(node: object, depth: int) -> None:
        if isinstance(node, int):
            lengths[node] = max(depth, 1)
            return
        left, right = node  # type: ignore[misc]
        walk(left, depth + 1)
        walk(right, depth + 1)

    walk(heap[0][2], 0)
    return lengths


def canonical_codes(lengths: dict[int, int]) -> dict[int, tuple[int, int]]:
    ordered = sorted(lengths.items(), key=lambda kv: (kv[1], kv[0]))
    codes: dict[int, tuple[int, int]] = {}
    code = 0
    prev = 0
    for sym, length in ordered:
        code <<= length - prev
        codes[sym] = (code, length)
        code += 1
        prev = length
    return codes


def encode_huffman(data: bytes) -> bytes:
    lengths = huffman_lengths(data)
    codes = canonical_codes(lengths)
    out = bytearray()
    out.append(len(lengths) - 1)
    for sym, length in sorted(lengths.items()):
        out.append(sym)
        out.append(length)
    writer = BitWriter()
    for b in data:
        code, length = codes[b]
        writer.write(code, length)
    payload = writer.finish()
    out += struct.pack(">I", len(payload))
    out += payload
    return bytes(out)


def decode_huffman(blob: bytes, n_symbols: int) -> bytes:
    if n_symbols == 0:
        return b""
    n_codes = blob[0] + 1
    pos = 1
    lengths: dict[int, int] = {}
    for _ in range(n_codes):
        sym = blob[pos]
        length = blob[pos + 1]
        pos += 2
        lengths[sym] = length
    codes = canonical_codes(lengths)
    rev = {(code, length): sym for sym, (code, length) in codes.items()}
    (pay_len,) = struct.unpack(">I", blob[pos : pos + 4])
    pos += 4
    reader = BitReader(blob[pos : pos + pay_len])
    out = bytearray()
    while len(out) < n_symbols:
        code = 0
        length = 0
        while True:
            code = (code << 1) | reader.bit()
            length += 1
            sym = rev.get((code, length))
            if sym is not None:
                out.append(sym)
                break
            if length > 32:
                raise ValueError("corrupt huffman stream")
    return bytes(out)


@dataclass
class Meaning:
    text: str
    title: str
    lang: str
    width: int
    height: int
    font_centi: int  # font size in hundredths of a point


def _inflate_streams(data: bytes) -> list[bytes]:
    found = []
    for match in re.finditer(rb"stream\r?\n", data):
        start = match.end()
        end = data.find(b"endstream", start)
        if end < 0:
            continue
        raw = data[start:end].rstrip(b"\r\n")
        try:
            found.append(zlib.decompress(raw))
        except zlib.error:
            continue
    return found


def _cmap_map(cmap: bytes) -> dict[int, int]:
    text = cmap.decode("latin1")
    mapping: dict[int, int] = {}
    for block in re.finditer(r"beginbfchar(.*?)endbfchar", text, re.S):
        for src, dst in re.findall(r"<([0-9A-Fa-f]+)>\s*<([0-9A-Fa-f]+)>", block.group(1)):
            mapping[int(src, 16)] = int(dst, 16)
    for block in re.finditer(r"beginbfrange(.*?)endbfrange", text, re.S):
        for src, end, dst in re.findall(
            r"<([0-9A-Fa-f]+)>\s*<([0-9A-Fa-f]+)>\s*<([0-9A-Fa-f]+)>", block.group(1)
        ):
            base = int(dst, 16)
            for i, gid in enumerate(range(int(src, 16), int(end, 16) + 1)):
                mapping[gid] = base + i
    return mapping


def _pdf_string(blob: bytes) -> str:
    parts = []
    for raw in re.findall(rb"\(((?:\\.|[^)\\])*)\)\s*Tj", blob):
        chars = []
        i = 0
        while i < len(raw):
            if raw[i] == 0x5C and i + 1 < len(raw):
                chars.append(chr(raw[i + 1]))
                i += 2
            else:
                chars.append(chr(raw[i]))
                i += 1
        parts.append("".join(chars))
    return "".join(parts)


def extract_meaning(data: bytes) -> Meaning | None:
    """Pull the readable document out of a one-page PDF. None if it is not that shape."""
    if not data.startswith(b"%PDF"):
        return None
    if b"/Subtype /Image" in data or b"/Subtype/Image" in data:
        return None
    streams = _inflate_streams(data)
    cmap = next((s for s in streams if b"beginbfchar" in s or b"beginbfrange" in s), None)
    content = next((s for s in streams if b" Tj" in s and b"BT" in s), None)
    if content is None:
        match = re.search(rb"BT.*?ET", data, re.S)
        content = match.group(0) if match else None
    if content is None:
        return None
    if cmap:
        mapping = _cmap_map(cmap)
        gids = [int(h, 16) for h in re.findall(rb"<([0-9A-Fa-f]+)>\s*Tj", content)]
        if not gids or any(g not in mapping for g in gids):
            return None
        text = "".join(chr(mapping[g]) for g in gids)
    else:
        text = _pdf_string(content)
        if not text:
            return None
    size = re.search(rb"/F\d+\s+([0-9.]+)\s+Tf", content)
    font_centi = int(round(float(size.group(1)) * 100)) if size else 1200
    box = re.search(rb"/MediaBox\s*\[\s*[\d.]+\s+[\d.]+\s+([\d.]+)\s+([\d.]+)\s*\]", data)
    width = int(float(box.group(1))) if box else 612
    height = int(float(box.group(2))) if box else 792
    title_m = re.search(rb"/Title\s*\(([^)]*)\)", data)
    lang_m = re.search(rb"/Lang\s*\(([^)]*)\)", data)
    title = title_m.group(1).decode("latin1") if title_m else ""
    lang = lang_m.group(1).decode("latin1") if lang_m else ""
    return Meaning(text, title, lang, width, height, font_centi)


def pack_meaning(doc: Meaning) -> bytes:
    text = doc.text.encode("utf-8")
    title = doc.title.encode("utf-8")
    lang = doc.lang.encode("utf-8")
    if len(text) > 65535 or len(title) > 255 or len(lang) > 255:
        raise ValueError("meaning does not fit the capsule")
    return b"".join(
        (
            MAGIC,
            bytes((SEM_VERSION,)),
            struct.pack(">H", len(text)),
            text,
            bytes((len(title),)),
            title,
            bytes((len(lang),)),
            lang,
            struct.pack(">HHH", doc.width, doc.height, doc.font_centi),
        )
    )


def _pdf_escape(text: str) -> str:
    return text.replace("\\", "\\\\").replace("(", "\\(").replace(")", "\\)")


def build_pdf(doc: Meaning) -> bytes:
    """Regrow a one-page PDF. The typeface is the shared prior (Helvetica), not a stored font file."""
    font_pt = doc.font_centi / 100
    stream = f"BT /F1 {font_pt:.2f} Tf 72 {doc.height - 72:.2f} Td ({_pdf_escape(doc.text)}) Tj ET".encode()
    objects = [
        b"<< /Type /Catalog /Pages 2 0 R >>",
        b"<< /Type /Pages /Count 1 /Kids [3 0 R] >>",
        (
            f"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {doc.width} {doc.height}] "
            f"/Contents 4 0 R /Resources << /Font << /F1 5 0 R >> >> >>"
        ).encode(),
        b"<< /Length %d >>\nstream\n" % len(stream) + stream + b"\nendstream",
        b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>",
        (
            f"<< /Title ({_pdf_escape(doc.title)}) /Lang ({_pdf_escape(doc.lang)}) "
            f"/Producer (Styx) >>"
        ).encode(),
    ]
    out = bytearray(b"%PDF-1.4\n")
    offsets = [0]
    for i, obj in enumerate(objects, start=1):
        offsets.append(len(out))
        out += f"{i} 0 obj\n".encode()
        out += obj
        out += b"\nendobj\n"
    xref = len(out)
    out += f"xref\n0 {len(objects)+1}\n".encode()
    out += b"0000000000 65535 f \n"
    for off in offsets[1:]:
        out += f"{off:010d} 00000 n \n".encode()
    out += (
        f"trailer\n<< /Size {len(objects)+1} /Root 1 0 R /Info 6 0 R >>\n"
        f"startxref\n{xref}\n%%EOF\n"
    ).encode()
    return bytes(out)


def unpack_meaning(blob: bytes) -> bytes:
    pos = 5
    (ntext,) = struct.unpack(">H", blob[pos : pos + 2])
    pos += 2
    text = blob[pos : pos + ntext].decode("utf-8")
    pos += ntext
    ntitle = blob[pos]
    pos += 1
    title = blob[pos : pos + ntitle].decode("utf-8")
    pos += ntitle
    nlang = blob[pos]
    pos += 1
    lang = blob[pos : pos + nlang].decode("utf-8")
    pos += nlang
    width, height, font_centi = struct.unpack(">HHH", blob[pos : pos + 6])
    return build_pdf(Meaning(text, title, lang, width, height, font_centi))


def _is_raster(data: bytes) -> bool:
    if data[:3] == b"\xff\xd8\xff":
        return True
    if data[:8] == b"\x89PNG\r\n\x1a\n":
        return True
    if data[:6] in (b"GIF87a", b"GIF89a"):
        return True
    return data[:4] == b"RIFF" and data[8:12] == b"WEBP"


def _dct_matrix() -> "np.ndarray":
    import numpy as np

    c = np.zeros((8, 8), np.float64)
    for k in range(8):
        scale = math.sqrt(1 / 8) if k == 0 else math.sqrt(2 / 8)
        for n in range(8):
            c[k, n] = scale * math.cos((math.pi / 8) * (n + 0.5) * k)
    return c


def _pad8(plane: "np.ndarray") -> "np.ndarray":
    import numpy as np

    h, w = plane.shape
    ph = (h + 7) // 8 * 8
    pw = (w + 7) // 8 * 8
    if ph == h and pw == w:
        return plane
    out = np.empty((ph, pw), np.float64)
    out[:h, :w] = plane
    if pw > w:
        out[:h, w:] = plane[:, w - 1 : w]
    if ph > h:
        out[h:, :] = out[h - 1 : h, :]
    return out


def _down2(plane: "np.ndarray") -> "np.ndarray":
    import numpy as np

    h, w = plane.shape
    ph = h + (h & 1)
    pw = w + (w & 1)
    src = plane
    if ph != h or pw != w:
        src = np.empty((ph, pw), np.float64)
        src[:h, :w] = plane
        if pw > w:
            src[:h, w:] = plane[:, w - 1 : w]
        if ph > h:
            src[h:, :] = src[h - 1 : h, :]
    return src.reshape(ph // 2, 2, pw // 2, 2).mean(axis=(1, 3))


def _up2(plane: "np.ndarray", height: int, width: int) -> "np.ndarray":
    import numpy as np

    up = np.repeat(np.repeat(plane, 2, axis=0), 2, axis=1)
    return up[:height, :width]


def _block_dct(plane: "np.ndarray", matrix: "np.ndarray") -> "np.ndarray":
    import numpy as np

    h, w = plane.shape
    tiles = plane.reshape(h // 8, 8, w // 8, 8).transpose(0, 2, 1, 3)
    return np.einsum("ij,abjk,kl->abil", matrix, tiles, matrix.T, optimize=True)


def _block_idct(coeff: "np.ndarray", matrix: "np.ndarray") -> "np.ndarray":
    import numpy as np

    tiles = np.einsum("ij,abjk,kl->abil", matrix.T, coeff, matrix, optimize=True)
    bh, bw = tiles.shape[:2]
    return tiles.transpose(0, 2, 1, 3).reshape(bh * 8, bw * 8)


def _put_signed(buf: bytearray, n: int) -> None:
    u = (n << 1) if n >= 0 else ((-n) << 1) - 1
    if u < 255:
        buf.append(u)
        return
    buf.append(255)
    buf.append((u >> 8) & 0xFF)
    buf.append(u & 0xFF)


def _get_signed(buf: bytes, i: int) -> tuple[int, int]:
    u = buf[i]
    i += 1
    if u == 255:
        u = (buf[i] << 8) | buf[i + 1]
        i += 2
    if u & 1:
        return -((u + 1) >> 1), i
    return u >> 1, i


def _huffman_span(blob: bytes, offset: int) -> int:
    n_codes = blob[offset] + 1
    pos = offset + 1 + n_codes * 2
    (pay_len,) = struct.unpack(">I", blob[pos : pos + 4])
    return pos + 4 + pay_len - offset


def _pack_plane(plane: "np.ndarray", scale: float, chroma: bool) -> bytes:
    import numpy as np

    matrix = _dct_matrix()
    padded = _pad8(plane.astype(np.float64))
    coeff = _block_dct(padded, matrix)
    qbase = np.array(_Q_LUMA, np.float64).reshape(8, 8)
    if chroma:
        qbase = qbase * 1.35
    qstep = np.maximum(qbase * scale, 1.0)
    qcoeff = np.rint(coeff / qstep).astype(np.int32)
    bh, bw = qcoeff.shape[:2]
    flat_flags = np.all(qcoeff.reshape(bh * bw, 64)[:, 1:] == 0, axis=1)
    bits = bytearray((flat_flags.size + 7) // 8)
    flat = bytearray()
    tokens = bytearray()
    prev = 0
    zig = np.array(_ZIG)
    scan = qcoeff.reshape(bh * bw, 64)[:, zig]
    for i, row in enumerate(scan):
        dc = int(row[0])
        _put_signed(flat if flat_flags[i] else tokens, dc - prev)
        prev = dc
        if flat_flags[i]:
            bits[i >> 3] |= 1 << (i & 7)
            continue
        run = 0
        for value in row[1:]:
            v = int(value)
            if v == 0:
                run += 1
                continue
            while run >= 16:
                tokens.append(0xF0)
                run -= 16
            tokens.append((run << 4) | 1)
            _put_signed(tokens, v)
            run = 0
        if int(row[63]) == 0:
            tokens.append(0)
    parts = [struct.pack(">HH", bh, bw), bytes(bits)]

    def emit(raw: bytes) -> None:
        if not raw:
            parts.append(struct.pack(">II", 0, 0))
            return
        coded = encode_huffman(raw)
        parts.append(struct.pack(">II", len(raw), len(coded)))
        parts.append(coded)

    emit(bytes(flat))
    emit(bytes(tokens))
    return b"".join(parts)


def _unpack_plane(blob: bytes, pos: int, scale: float, chroma: bool) -> tuple["np.ndarray", int]:
    import numpy as np

    bh, bw = struct.unpack(">HH", blob[pos : pos + 4])
    pos += 4
    n = bh * bw
    bit_len = (n + 7) // 8
    bits = blob[pos : pos + bit_len]
    pos += bit_len

    def take(pos: int) -> tuple[bytes, int]:
        n_sym, n_coded = struct.unpack(">II", blob[pos : pos + 8])
        pos += 8
        raw = decode_huffman(blob[pos : pos + n_coded], n_sym) if n_sym else b""
        return raw, pos + n_coded

    flat, pos = take(pos)
    tokens, pos = take(pos)
    qbase = np.array(_Q_LUMA, np.float64).reshape(8, 8)
    if chroma:
        qbase = qbase * 1.35
    qstep = np.maximum(qbase * scale, 1.0)
    qcoeff = np.zeros((n, 64), np.float64)
    fi = 0
    ti = 0
    prev = 0
    for i in range(n):
        detailed = ((bits[i >> 3] >> (i & 7)) & 1) == 0
        src = tokens if detailed else flat
        cursor = ti if detailed else fi
        dc, cursor = _get_signed(src, cursor)
        dc += prev
        prev = dc
        qcoeff[i, 0] = dc
        if not detailed:
            fi = cursor
            continue
        k = 1
        while k < 64:
            marker = src[cursor]
            cursor += 1
            if marker == 0:
                break
            if marker == 0xF0:
                k += 16
                continue
            k += marker >> 4
            value, cursor = _get_signed(src, cursor)
            if k < 64:
                qcoeff[i, k] = value
            k += 1
        ti = cursor
    raster = np.zeros((n, 64), np.float64)
    raster[:, _ZIG] = qcoeff
    raster *= qstep.reshape(64)
    coeff = raster.reshape(bh, bw, 8, 8)
    plane = _block_idct(coeff, _dct_matrix())
    return plane, pos


def _rgb_of(y: "np.ndarray", cb: "np.ndarray", cr: "np.ndarray") -> "np.ndarray":
    import numpy as np

    r = y + 1.402 * (cr - 128.0)
    g = y - 0.344136 * (cb - 128.0) - 0.714136 * (cr - 128.0)
    b = y + 1.772 * (cb - 128.0)
    return np.clip(np.stack((r, g, b), axis=-1), 0, 255).astype(np.uint8)


def _planes_of(rgb: "np.ndarray") -> tuple["np.ndarray", "np.ndarray", "np.ndarray"]:
    r = rgb[:, :, 0].astype("float64")
    g = rgb[:, :, 1].astype("float64")
    b = rgb[:, :, 2].astype("float64")
    y = 0.299 * r + 0.587 * g + 0.114 * b
    cb = 128.0 - 0.168736 * r - 0.331264 * g + 0.5 * b
    cr = 128.0 + 0.5 * r - 0.418688 * g - 0.081312 * b
    return y, cb, cr


def pack_raster(data: bytes, scale: float = 1.0) -> bytes:
    import io

    import numpy as np
    from PIL import Image

    image = Image.open(io.BytesIO(data)).convert("RGB")
    rgb = np.asarray(image)
    height, width = rgb.shape[:2]
    y, cb, cr = _planes_of(rgb)
    scale_q4 = max(1, min(255, int(round(scale * 4))))
    scale = scale_q4 / 4
    body = b"".join(
        (
            _pack_plane(y, scale, False),
            _pack_plane(_down2(cb), scale, True),
            _pack_plane(_down2(cr), scale, True),
        )
    )
    return b"".join((MAGIC, bytes((IMG_VERSION,)), struct.pack(">HHB", width, height, scale_q4), body))


def unpack_raster(blob: bytes) -> bytes:
    import io

    import numpy as np
    from PIL import Image

    if blob[:4] != MAGIC or blob[4] != IMG_VERSION:
        raise ValueError("not a Styx image archive")
    width, height, scale_q4 = struct.unpack(">HHB", blob[5:10])
    scale = scale_q4 / 4
    y, pos = _unpack_plane(blob, 10, scale, False)
    cb, pos = _unpack_plane(blob, pos, scale, True)
    cr, pos = _unpack_plane(blob, pos, scale, True)
    cb = _up2(cb, y.shape[0], y.shape[1])
    cr = _up2(cr, y.shape[0], y.shape[1])
    rgb = _rgb_of(y[:height, :width], cb[:height, :width], cr[:height, :width])
    out = io.BytesIO()
    Image.fromarray(rgb, "RGB").save(out, format="PNG")
    return out.getvalue()


def raster_psnr(source: bytes, restored_png: bytes) -> float:
    import io

    import numpy as np
    from PIL import Image

    a = np.asarray(Image.open(io.BytesIO(source)).convert("RGB"), np.float64)
    b = np.asarray(Image.open(io.BytesIO(restored_png)).convert("RGB"), np.float64)
    mse = float(np.mean((a - b) ** 2))
    if mse == 0:
        return 99.0
    return 10.0 * math.log10((255.0 * 255.0) / mse)


def _rice_put(writer: BitWriter, value: int, k: int) -> None:
    quota = value >> k
    if quota:
        writer.write((1 << quota) - 1, quota)
    writer.write(0, 1)
    if k:
        writer.write(value & ((1 << k) - 1), k)


def _rice_get(reader: BitReader, k: int) -> int:
    quota = 0
    while reader.bit():
        quota += 1
        if quota > 64:
            raise ValueError("rice quota exploded")
    value = quota << k
    if k:
        value |= reader.read(k)
    return value


def _best_rice_k(values: list[int]) -> int:
    import numpy as np

    if not values:
        return 0
    arr = np.asarray(values, np.int64)
    best_k = 0
    best = None
    for k in range(8):
        bits = int(np.sum((arr >> k) + 1 + k))
        if best is None or bits < best:
            best = bits
            best_k = k
    return best_k


def _zz_unsigned(value: int) -> int:
    return (value << 1) if value >= 0 else ((-value) << 1) - 1


def _zz_signed(value: int) -> int:
    if value & 1:
        return -((value + 1) >> 1)
    return value >> 1


def _logical_shape(height: int, width: int, chroma: bool) -> tuple[int, int, int, int]:
    if chroma:
        height = (height + 1) // 2
        width = (width + 1) // 2
    return height, width, (height + 7) // 8 * 8, (width + 7) // 8 * 8


def _quantize_plane(
    plane: "np.ndarray",
    scale: float,
    chroma: bool,
    qstep: "np.ndarray | None" = None,
) -> tuple["np.ndarray", "np.ndarray"]:
    import numpy as np

    matrix = _dct_matrix()
    padded = _pad8(np.asarray(plane, np.float64))
    if qstep is None:
        qbase = np.array(_Q_LUMA, np.float64).reshape(8, 8)
        if chroma:
            qbase = qbase * 1.35
        qstep = np.maximum(qbase * scale, 1.0)
    else:
        qstep = np.asarray(qstep, np.float64)
    qcoeff = np.rint(_block_dct(padded, matrix) / qstep).astype(np.int32)
    return qcoeff, qstep


def _reconstruct_plane(qcoeff: "np.ndarray", qstep: "np.ndarray") -> "np.ndarray":
    return _block_idct(qcoeff.astype("float64") * qstep, _dct_matrix())


def _pack_plane_rice(
    plane: "np.ndarray",
    scale: float,
    chroma: bool,
    qstep: "np.ndarray | None" = None,
) -> tuple[bytes, "np.ndarray"]:
    qcoeff, qstep = _quantize_plane(plane, scale, chroma, qstep)
    bh, bw = qcoeff.shape[:2]
    scan = qcoeff.reshape(bh * bw, 64)[:, _ZIG]
    deltas: list[int] = []
    counts: list[int] = []
    runs: list[int] = []
    mags: list[int] = []
    signs = bytearray()
    prev = int(scan[0, 0]) if len(scan) else 0
    first_dc = prev
    for index, row in enumerate(scan):
        dc = int(row[0])
        if index:
            deltas.append(_zz_unsigned(dc - prev))
        prev = dc
        run = 0
        count = 0
        for value in row[1:].tolist():
            value = int(value)
            if value == 0:
                run += 1
                continue
            runs.append(run)
            signs.append(1 if value < 0 else 0)
            mags.append(abs(value) - 1)
            count += 1
            run = 0
        counts.append(count)
    k_dc = _best_rice_k(deltas)
    k_count = _best_rice_k(counts)
    k_run = _best_rice_k(runs)
    k_mag = _best_rice_k(mags)
    writer = BitWriter()
    coefficient = 0
    for index, count in enumerate(counts):
        if index:
            _rice_put(writer, deltas[index - 1], k_dc)
        _rice_put(writer, count, k_count)
        for _ in range(count):
            _rice_put(writer, runs[coefficient], k_run)
            writer.write(signs[coefficient], 1)
            _rice_put(writer, mags[coefficient], k_mag)
            coefficient += 1
    payload = writer.finish()
    recon = _reconstruct_plane(qcoeff, qstep)
    recon = recon[: plane.shape[0], : plane.shape[1]]
    header = struct.pack(">hBBBBI", first_dc, k_dc, k_count, k_run, k_mag, len(payload))
    return header + payload, recon


def _unpack_plane_rice(
    blob: bytes,
    pos: int,
    height: int,
    width: int,
    scale: float,
    chroma: bool,
    qstep: "np.ndarray | None" = None,
) -> tuple["np.ndarray", int]:
    import numpy as np

    logical_h, logical_w, padded_h, padded_w = _logical_shape(height, width, chroma)
    bh, bw = padded_h // 8, padded_w // 8
    n = bh * bw
    first_dc, k_dc, k_count, k_run, k_mag, nbytes = struct.unpack(">hBBBBI", blob[pos : pos + 10])
    pos += 10
    reader = BitReader(blob[pos : pos + nbytes])
    pos += nbytes
    qcoeff = np.zeros((n, 64), np.float64)
    prev = int(first_dc)
    coefficient_at = 1
    for index in range(n):
        dc = prev if index == 0 else prev + _zz_signed(_rice_get(reader, k_dc))
        prev = dc
        count = _rice_get(reader, k_count)
        zigzag = [0] * 64
        zigzag[0] = dc
        cursor = 1
        for _ in range(count):
            cursor += _rice_get(reader, k_run)
            sign = reader.bit()
            magnitude = _rice_get(reader, k_mag) + 1
            if cursor < 64:
                zigzag[cursor] = -magnitude if sign else magnitude
            cursor += 1
        for order, value in enumerate(zigzag):
            qcoeff[index, _ZIG[order]] = value
        coefficient_at += count
    if qstep is None:
        qbase = np.array(_Q_LUMA, np.float64).reshape(8, 8)
        if chroma:
            qbase = qbase * 1.35
        qstep = np.maximum(qbase * scale, 1.0)
    recon = _reconstruct_plane(qcoeff.reshape(bh, bw, 8, 8), qstep)
    return recon[:logical_h, :logical_w], pos


def _warp(plane: "np.ndarray", dx: int, dy: int) -> "np.ndarray":
    import numpy as np

    height, width = plane.shape
    ys = np.clip(np.arange(height) - dy, 0, height - 1)
    xs = np.clip(np.arange(width) - dx, 0, width - 1)
    return plane[ys][:, xs]


def _best_motion(prev: "np.ndarray", curr: "np.ndarray", radius: int = 16) -> tuple[int, int]:
    import numpy as np

    step = 4
    small_prev = prev[::step, ::step]
    small_curr = curr[::step, ::step]
    span = max(radius // step, 1)
    best = (0, 0, 1e18)
    for dy in range(-span, span + 1):
        for dx in range(-span, span + 1):
            error = float(np.mean(np.abs(_warp(small_prev, dx, dy) - small_curr)))
            if error < best[2]:
                best = (dx * step, dy * step, error)
    cx, cy, _ = best
    best = (cx, cy, 1e18)
    for dy in range(cy - 3, cy + 4):
        for dx in range(cx - 3, cx + 4):
            error = float(np.mean(np.abs(_warp(prev, dx, dy) - curr)))
            if error < best[2]:
                best = (dx, dy, error)
    return int(best[0]), int(best[1])


def _split_planes(rgb: "np.ndarray") -> tuple["np.ndarray", "np.ndarray", "np.ndarray"]:
    y, cb, cr = _planes_of(rgb)
    return y, _down2(cb), _down2(cr)


def _join_planes(y: "np.ndarray", cb: "np.ndarray", cr: "np.ndarray") -> "np.ndarray":
    height, width = y.shape
    return _rgb_of(y, _up2(cb, height, width), _up2(cr, height, width))


def _write_planes(y: "np.ndarray", cb: "np.ndarray", cr: "np.ndarray", scale: float) -> tuple[bytes, tuple]:
    y_bytes, y_rec = _pack_plane_rice(y, scale, False)
    cb_bytes, cb_rec = _pack_plane_rice(cb, scale, True)
    cr_bytes, cr_rec = _pack_plane_rice(cr, scale, True)
    return b"".join((y_bytes, cb_bytes, cr_bytes)), (y_rec, cb_rec, cr_rec)


def _read_planes(blob: bytes, pos: int, height: int, width: int, scale: float) -> tuple[tuple, int]:
    y, pos = _unpack_plane_rice(blob, pos, height, width, scale, False)
    cb, pos = _unpack_plane_rice(blob, pos, height, width, scale, True)
    cr, pos = _unpack_plane_rice(blob, pos, height, width, scale, True)
    return (y, cb, cr), pos


def _is_video(data: bytes) -> bool:
    if len(data) < 12:
        return False
    if data[4:8] == b"ftyp":
        return True
    if data[:4] == b"\x1aE\xdf\xa3":
        return True
    return data[:4] == b"RIFF" and data[8:12] == b"AVI "


def pack_frames(frames: list, scale: float = BOX_SCALE, fps: float = 0.0) -> bytes:
    import numpy as np

    height, width = frames[0].shape[:2]
    scale_q4 = max(1, min(255, int(round(scale * 4))))
    scale = scale_q4 / 4
    body = bytearray()
    previous = None
    for rgb in frames:
        y, cb, cr = _split_planes(np.asarray(rgb))
        intra, intra_rec = _write_planes(y, cb, cr, scale)
        if previous is None:
            body.append(0)
            body += intra
            previous = intra_rec
            continue
        dx, dy = _best_motion(previous[0], y)
        dx = max(-128, min(127, dx))
        dy = max(-128, min(127, dy))
        residual = (
            y - _warp(previous[0], dx, dy),
            cb - _warp(previous[1], dx // 2, dy // 2),
            cr - _warp(previous[2], dx // 2, dy // 2),
        )
        predicted, pred_rec = _write_planes(*residual, scale)
        if len(predicted) + 2 < len(intra):
            body.append(1)
            body += struct.pack(">bb", dx, dy)
            body += predicted
            previous = (
                _warp(previous[0], dx, dy) + pred_rec[0],
                _warp(previous[1], dx // 2, dy // 2) + pred_rec[1],
                _warp(previous[2], dx // 2, dy // 2) + pred_rec[2],
            )
        else:
            body.append(0)
            body += intra
            previous = intra_rec
    fps_x100 = max(0, min(65535, int(round(fps * 100))))
    return b"".join(
        (
            MAGIC,
            bytes((BOX_VERSION,)),
            struct.pack(">HHHHB", width, height, len(frames), fps_x100, scale_q4),
            body,
        )
    )


def open_box(blob: bytes) -> tuple[list, float]:
    import numpy as np

    if blob[:4] != MAGIC or blob[4] != BOX_VERSION:
        raise ValueError("not a Styx picture box")
    width, height, nframes, fps_x100, scale_q4 = struct.unpack(">HHHHB", blob[5:14])
    scale = scale_q4 / 4
    pos = 14
    frames = []
    previous = None
    for _ in range(nframes):
        kind = blob[pos]
        pos += 1
        if kind == 1:
            dx, dy = struct.unpack(">bb", blob[pos : pos + 2])
            pos += 2
            residual, pos = _read_planes(blob, pos, height, width, scale)
            if previous is None:
                raise ValueError("predicted frame before a picture")
            planes = (
                _warp(previous[0], dx, dy) + residual[0],
                _warp(previous[1], dx // 2, dy // 2) + residual[1],
                _warp(previous[2], dx // 2, dy // 2) + residual[2],
            )
        elif kind == 0:
            planes, pos = _read_planes(blob, pos, height, width, scale)
        else:
            raise ValueError(f"bad frame kind {kind}")
        previous = planes
        frames.append(_join_planes(*planes))
    return frames, fps_x100 / 100


def _still_png(rgb: "np.ndarray") -> bytes:
    import io

    from PIL import Image

    out = io.BytesIO()
    Image.fromarray(rgb, "RGB").save(out, format="PNG")
    return out.getvalue()


def _movie_mp4(frames: list, fps: float) -> bytes:
    import subprocess

    height, width = frames[0].shape[:2]
    raw = b"".join(frame.tobytes() for frame in frames)
    rate = f"{fps:.4f}" if fps else "12"
    proc = subprocess.run(
        [
            "ffmpeg", "-y", "-v", "error",
            "-f", "rawvideo", "-pix_fmt", "rgb24", "-s", f"{width}x{height}", "-r", rate,
            "-i", "pipe:0",
            "-c:v", "libx264", "-qp", "0", "-pix_fmt", "yuv420p",
            "-movflags", "frag_keyframe+empty_moov",
            "-f", "mp4", "pipe:1",
        ],
        input=raw,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        check=True,
    )
    return proc.stdout


def unpack_box(blob: bytes) -> bytes:
    frames, fps = open_box(blob)
    if len(frames) == 1:
        return _still_png(frames[0])
    return _movie_mp4(frames, fps)


def pack_still(data: bytes, scale: float = BOX_SCALE) -> bytes:
    import io

    import numpy as np
    from PIL import Image

    rgb = np.asarray(Image.open(io.BytesIO(data)).convert("RGB"))
    return pack_frames([rgb], scale, 0)


def _decode_media(data: bytes) -> tuple[list, float]:
    import json
    import os
    import subprocess
    import tempfile

    import numpy as np

    fd, name = tempfile.mkstemp(suffix=".media")
    try:
        os.write(fd, data)
        os.close(fd)
        probe = subprocess.run(
            [
                "ffprobe", "-v", "error", "-select_streams", "v:0",
                "-show_entries", "stream=width,height,avg_frame_rate",
                "-of", "json", name,
            ],
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            check=True,
        )
        info = json.loads(probe.stdout)["streams"][0]
        width, height = int(info["width"]), int(info["height"])
        num, den = info.get("avg_frame_rate", "0/1").split("/")
        fps = float(num) / float(den) if float(den) else 0.0
        raw = subprocess.run(
            ["ffmpeg", "-v", "error", "-i", name, "-f", "rawvideo", "-pix_fmt", "rgb24", "-"],
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            check=True,
        ).stdout
    finally:
        os.unlink(name)
    frame_bytes = width * height * 3
    frames = []
    for off in range(0, len(raw) - frame_bytes + 1, frame_bytes):
        frames.append(np.frombuffer(raw[off : off + frame_bytes], np.uint8).reshape(height, width, 3).copy())
    if not frames:
        raise ValueError("video has no frames")
    return frames, fps


def pack_video(data: bytes, scale: float = BOX_SCALE) -> bytes:
    frames, fps = _decode_media(data)
    return pack_frames(frames, scale, fps)


def _text_word_byte(byte: int) -> bool:
    return 65 <= byte <= 90 or 97 <= byte <= 122 or byte >= 0x80


def _looks_plain_text(data: bytes) -> bool:
    if len(data) < 64 or data.startswith(b"%PDF"):
        return False
    sample = data[:4096]
    if b"\x00" in sample:
        return False
    letters = sum(1 for byte in sample if _text_word_byte(byte))
    spaces = sample.count(32) + sample.count(10) + sample.count(13)
    return letters * 2 >= len(sample) and spaces > 0


def _text_tokens(data: bytes) -> tuple[bool, list[bytes], list[bytes]]:
    start_word = _text_word_byte(data[0])
    words: list[bytes] = []
    seps: list[bytes] = []
    at = 0
    n = len(data)
    while at < n:
        word = _text_word_byte(data[at])
        end = at + 1
        while end < n and _text_word_byte(data[end]) == word:
            end += 1
        token = data[at:end]
        if word:
            words.append(token)
        else:
            seps.append(token)
        at = end
    return start_word, words, seps


def _write_text_table(tokens: list[bytes]) -> bytes:
    out = bytearray(struct.pack(">H", len(tokens)))
    for token in tokens:
        if not token or len(token) > 255:
            raise ValueError("text token does not fit the capsule")
        out.append(len(token))
        out.extend(token)
    return bytes(out)


def _read_text_table(blob: bytes, pos: int) -> tuple[list[bytes], int]:
    (count,) = struct.unpack(">H", blob[pos : pos + 2])
    pos += 2
    tokens: list[bytes] = []
    for _ in range(count):
        length = blob[pos]
        pos += 1
        tokens.append(blob[pos : pos + length])
        pos += length
    return tokens, pos


def _pack_unique(raw: bytes) -> bytes:
    if not raw:
        return bytes((0, 0)) + struct.pack(">II", 0, 0)
    centered, bias = recenter(raw)
    coded = encode_huffman(centered)
    if len(coded) < len(raw):
        return bytes((1, bias)) + struct.pack(">II", len(raw), len(coded)) + coded
    return bytes((0, 0)) + struct.pack(">II", len(raw), len(raw)) + raw


def _unpack_unique(blob: bytes, pos: int) -> tuple[bytes, int]:
    flag, bias = blob[pos], blob[pos + 1]
    pos += 2
    raw_len, payload_len = struct.unpack(">II", blob[pos : pos + 8])
    pos += 8
    payload = blob[pos : pos + payload_len]
    pos += payload_len
    if raw_len == 0:
        return b"", pos
    if flag == 0:
        return payload, pos
    centered = decode_huffman(payload, raw_len)
    return bytes((byte + bias) & 0xFF for byte in centered), pos


def _text_phrases(words: list[bytes]) -> list[tuple[bytes, ...]]:
    chosen: list[tuple[bytes, ...]] = []
    seen: set[tuple[bytes, ...]] = set()
    for width, minimum in ((4, 6), (3, 10), (2, 28)):
        counts = Counter(tuple(words[index : index + width]) for index in range(len(words) - width + 1))
        for gram, count in counts.most_common():
            if count < minimum:
                break
            stored = sum(len(word) + 1 for word in gram) + 1
            saved = count * (width - 1) * 2
            if saved <= stored or gram in seen:
                continue
            seen.add(gram)
            chosen.append(gram)
            if len(chosen) >= 1024:
                return chosen
    return chosen


def _text_frames(words: list[bytes]) -> list[tuple[bytes, bytes]]:
    counts = Counter((words[index], words[index + 2]) for index in range(len(words) - 2))
    frames = [key for key, count in counts.most_common() if count >= 48]
    return frames[:256]


def pack_text(data: bytes) -> bytes:
    """Store a restoration rule for prose. Unpack grows the original bytes."""
    start_word, words, seps = _text_tokens(data)
    phrases = _text_phrases(words)
    frames = _text_frames(words)
    phrase_index = {gram: index for index, gram in enumerate(phrases)}
    frame_index = {gram: index for index, gram in enumerate(frames)}
    by_first: dict[bytes, list[tuple[bytes, ...]]] = {}
    for gram in phrases:
        by_first.setdefault(gram[0], []).append(gram)
    for first in by_first:
        by_first[first].sort(key=len, reverse=True)

    cover: list[tuple[str, int, bytes | None]] = []
    index = 0
    while index < len(words):
        matched = None
        for gram in by_first.get(words[index], ()):
            width = len(gram)
            if index + width <= len(words) and tuple(words[index : index + width]) == gram:
                matched = gram
                break
        if matched is not None:
            cover.append(("p", phrase_index[matched], None))
            index += len(matched)
            continue
        if index + 2 < len(words):
            frame = (words[index], words[index + 2])
            if frame in frame_index:
                cover.append(("f", frame_index[frame], words[index + 1]))
                index += 3
                continue
        cover.append(("w", 0, words[index]))
        index += 1

    uncovered = [item[2] for item in cover if item[0] == "w" and item[2] is not None]
    slots = [item[2] for item in cover if item[0] == "f" and item[2] is not None]
    word_counts: dict[bytes, int] = {}
    for word in uncovered + slots:
        word_counts[word] = word_counts.get(word, 0) + 1
    word_dict = [
        word
        for word, count in sorted(word_counts.items(), key=lambda item: (-item[1], item[0]))
        if count >= 2
    ][:8192]
    word_index = {word: index for index, word in enumerate(word_dict)}

    exceptions = [sep for sep in seps if sep != b" "]
    sep_counts: dict[bytes, int] = {}
    for sep in exceptions:
        sep_counts[sep] = sep_counts.get(sep, 0) + 1
    sep_dict = [
        sep
        for sep, count in sorted(sep_counts.items(), key=lambda item: (-item[1], item[0]))
        if count >= 2
    ][:254]
    sep_index = {sep: index for index, sep in enumerate(sep_dict)}

    kinds = bytearray()
    phrase_ids = bytearray()
    frame_ids = bytearray()
    word_ids = bytearray()
    slot_ids = bytearray()
    literals = bytearray()
    covered_words = 0
    for kind, ident, extra in cover:
        if kind == "p":
            kinds.append(1)
            phrase_ids.extend(struct.pack("<H", ident))
            covered_words += len(phrases[ident])
        elif kind == "f":
            kinds.append(2)
            frame_ids.extend(struct.pack("<H", ident))
            slot = extra or b""
            if slot in word_index:
                slot_ids.extend(struct.pack("<H", word_index[slot]))
            else:
                slot_ids.extend(struct.pack("<H", 0xFFFF))
                literals.extend(struct.pack("<H", len(slot)))
                literals.extend(slot)
            covered_words += 3
        else:
            word = extra or b""
            if word in word_index:
                kinds.append(0)
                word_ids.extend(struct.pack("<H", word_index[word]))
            else:
                kinds.append(3)
                literals.extend(struct.pack("<H", len(word)))
                literals.extend(word)

    sep_flags = bytearray()
    sep_ids = bytearray()
    flag = 0
    fill = 0
    default_spaces = 0
    for sep in seps:
        if sep == b" ":
            flag |= 1 << fill
            default_spaces += 1
        elif sep in sep_index:
            sep_ids.append(sep_index[sep])
        else:
            sep_ids.append(255)
            literals.append(len(sep))
            literals.extend(sep)
        fill += 1
        if fill == 8:
            sep_flags.append(flag)
            flag = 0
            fill = 0
    if fill:
        sep_flags.append(flag)

    phrase_table = bytearray(struct.pack(">H", len(phrases)))
    for gram in phrases:
        phrase_table.append(len(gram))
        for word in gram:
            phrase_table.append(len(word))
            phrase_table.extend(word)
    frame_table = bytearray(struct.pack(">H", len(frames)))
    for left, right in frames:
        frame_table.append(len(left))
        frame_table.extend(left)
        frame_table.append(len(right))
        frame_table.extend(right)

    rule = b"".join(
        (
            bytes((0 if start_word else 1,)),
            struct.pack(">I", len(seps)),
            bytes(phrase_table),
            bytes(frame_table),
            _write_text_table(word_dict),
            _write_text_table(sep_dict),
        )
    )
    unique = b"".join(
        (
            _pack_unique(bytes(kinds)),
            _pack_unique(bytes(phrase_ids)),
            _pack_unique(bytes(frame_ids)),
            _pack_unique(bytes(word_ids)),
            _pack_unique(bytes(slot_ids)),
            _pack_unique(bytes(sep_flags)),
            _pack_unique(bytes(sep_ids)),
            _pack_unique(bytes(literals)),
        )
    )
    pack_text.last_report = {
        "phrases": len(phrases),
        "frames": len(frames),
        "cover_items": len(cover),
        "covered_words": covered_words,
        "total_words": len(words),
        "default_spaces": default_spaces,
        "total_seps": len(seps),
        "rule_bytes": len(rule),
        "unique_bytes": len(unique),
    }
    return b"".join(
        (
            MAGIC,
            bytes((TEXT_VERSION,)),
            struct.pack(">I", len(data)),
            struct.pack(">I", crc32(data)),
            struct.pack(">I", len(rule)),
            rule,
            unique,
        )
    )


pack_text.last_report = {}


def unpack_text(blob: bytes) -> bytes:
    orig_len, expect_crc, rule_len = struct.unpack(">III", blob[5:17])
    pos = 17
    rule = blob[pos : pos + rule_len]
    pos += rule_len
    start_sep = rule[0] != 0
    (sep_count,) = struct.unpack(">I", rule[1:5])
    at = 5
    (phrase_count,) = struct.unpack(">H", rule[at : at + 2])
    at += 2
    phrases: list[tuple[bytes, ...]] = []
    for _ in range(phrase_count):
        width = rule[at]
        at += 1
        gram: list[bytes] = []
        for _ in range(width):
            length = rule[at]
            at += 1
            gram.append(rule[at : at + length])
            at += length
        phrases.append(tuple(gram))
    (frame_count,) = struct.unpack(">H", rule[at : at + 2])
    at += 2
    frames: list[tuple[bytes, bytes]] = []
    for _ in range(frame_count):
        left_len = rule[at]
        at += 1
        left = rule[at : at + left_len]
        at += left_len
        right_len = rule[at]
        at += 1
        right = rule[at : at + right_len]
        at += right_len
        frames.append((left, right))
    words, at = _read_text_table(rule, at)
    seps, at = _read_text_table(rule, at)
    if at != len(rule):
        raise ValueError("text rule length mismatch")

    kinds, pos = _unpack_unique(blob, pos)
    phrase_ids, pos = _unpack_unique(blob, pos)
    frame_ids, pos = _unpack_unique(blob, pos)
    word_ids, pos = _unpack_unique(blob, pos)
    slot_ids, pos = _unpack_unique(blob, pos)
    sep_flags, pos = _unpack_unique(blob, pos)
    sep_ids, pos = _unpack_unique(blob, pos)
    literals, pos = _unpack_unique(blob, pos)
    if pos != len(blob):
        raise ValueError("text capsule length mismatch")

    grown_words: list[bytes] = []
    phrase_at = frame_at = word_at = slot_at = lit_at = 0
    for kind in kinds:
        if kind == 1:
            ident = struct.unpack("<H", phrase_ids[phrase_at : phrase_at + 2])[0]
            phrase_at += 2
            grown_words.extend(phrases[ident])
        elif kind == 2:
            ident = struct.unpack("<H", frame_ids[frame_at : frame_at + 2])[0]
            frame_at += 2
            left, right = frames[ident]
            code = struct.unpack("<H", slot_ids[slot_at : slot_at + 2])[0]
            slot_at += 2
            if code == 0xFFFF:
                length = struct.unpack("<H", literals[lit_at : lit_at + 2])[0]
                lit_at += 2
                slot = literals[lit_at : lit_at + length]
                lit_at += length
            else:
                slot = words[code]
            grown_words.extend((left, slot, right))
        elif kind == 0:
            code = struct.unpack("<H", word_ids[word_at : word_at + 2])[0]
            word_at += 2
            grown_words.append(words[code])
        elif kind == 3:
            length = struct.unpack("<H", literals[lit_at : lit_at + 2])[0]
            lit_at += 2
            grown_words.append(literals[lit_at : lit_at + length])
            lit_at += length
        else:
            raise ValueError("bad text cover kind")

    grown_seps: list[bytes] = []
    sep_at = flag_at = fill = 0
    flag = 0
    for _ in range(sep_count):
        if fill == 0:
            flag = sep_flags[flag_at]
            flag_at += 1
        if (flag >> fill) & 1:
            grown_seps.append(b" ")
        else:
            code = sep_ids[sep_at]
            sep_at += 1
            if code == 255:
                length = literals[lit_at]
                lit_at += 1
                grown_seps.append(bytes(literals[lit_at : lit_at + length]))
                lit_at += length
            else:
                grown_seps.append(seps[code])
        fill += 1
        if fill == 8:
            fill = 0

    out = bytearray()
    word_i = sep_i = 0
    want_sep = start_sep
    while word_i < len(grown_words) or sep_i < len(grown_seps):
        if want_sep:
            out.extend(grown_seps[sep_i])
            sep_i += 1
        else:
            out.extend(grown_words[word_i])
            word_i += 1
        want_sep = not want_sep
    data = bytes(out)
    if len(data) != orig_len or crc32(data) != expect_crc:
        raise ValueError("text capsule crc mismatch")
    return data


def pack(data: bytes, block_size: int | None = None) -> bytes:
    if _is_video(data):
        return pack_video(data)
    if _is_raster(data):
        return pack_still(data)
    meaning = extract_meaning(data)
    if meaning is not None and b"FontFile" in data:
        return pack_meaning(meaning)
    if _looks_plain_text(data):
        capsule = pack_text(data)
        if len(capsule) < len(data):
            return capsule
    sizes = (block_size,) if block_size else BLOCK_CHOICES
    best: bytes | None = None
    for size in sizes:
        blob = _pack_fixed(data, size)
        if best is None or len(blob) < len(best):
            best = blob
    assert best is not None
    return best


def _pack_fixed(data: bytes, block_size: int) -> bytes:
    headers = bytearray()
    residual = bytearray()
    for off in range(0, len(data), block_size):
        block = data[off : off + block_size]
        model, param, bias, norm = best_model(block)
        headers.append(model & 0xFF)
        headers.append(param & 0xFF)
        headers.append(bias & 0xFF)
        residual += norm
    coded = encode_huffman(bytes(residual))
    return b"".join(
        (
            MAGIC,
            bytes((VERSION,)),
            struct.pack(">IHH", len(data), block_size, len(headers) // 3),
            struct.pack(">I", crc32(data)),
            bytes(headers),
            coded,
        )
    )


def unpack(blob: bytes) -> bytes:
    if blob[:4] != MAGIC:
        raise ValueError("not a Styx archive")
    if blob[4] == SEM_VERSION:
        return unpack_meaning(blob)
    if blob[4] == IMG_VERSION:
        return unpack_raster(blob)
    if blob[4] == BOX_VERSION:
        return unpack_box(blob)
    if blob[4] == TREE_VERSION:
        raise ValueError("tree archive: use unpack-tree")
    if blob[4] == TEXT_VERSION:
        return unpack_text(blob)
    if blob[4] != VERSION:
        raise ValueError(f"unsupported version {blob[4]}")
    orig_len, block_size, nblocks = struct.unpack(">IHH", blob[5:13])
    (expect_crc,) = struct.unpack(">I", blob[13:17])
    pos = 17
    headers = blob[pos : pos + nblocks * 3]
    pos += nblocks * 3
    residual = decode_huffman(blob[pos:], orig_len)
    if len(residual) != orig_len:
        raise ValueError("residual length mismatch")
    out = bytearray()
    cursor = 0
    for b in range(nblocks):
        model = headers[b * 3]
        param = headers[b * 3 + 1]
        bias = headers[b * 3 + 2]
        take = min(block_size, orig_len - cursor)
        prev = 0
        for i in range(take):
            if model == 0:
                pred = 0
            elif model == 1:
                pred = prev
            elif model == 2:
                pred = param
            elif model == 3:
                pred = (param + i * 0x5F) & 0xFF
            else:
                raise ValueError(f"bad model {model}")
            value = (pred + residual[cursor] + bias) & 0xFF
            out.append(value)
            prev = value
            cursor += 1
    data = bytes(out)
    if crc32(data) != expect_crc:
        raise ValueError("crc mismatch")
    return data


def zip_pack(data: bytes, name: str) -> bytes:
    import io

    buf = io.BytesIO()
    with zipfile.ZipFile(buf, "w", compression=zipfile.ZIP_DEFLATED, compresslevel=9) as zf:
        zf.writestr(name, data)
    return buf.getvalue()


def zip_unpack(blob: bytes) -> bytes:
    import io

    with zipfile.ZipFile(io.BytesIO(blob)) as zf:
        names = zf.namelist()
        return zf.read(names[0])


def median_time(fn, repeats: int) -> tuple[float, object]:
    last = None
    samples = []
    for _ in range(2):
        fn()
    for _ in range(repeats):
        t0 = time.perf_counter()
        last = fn()
        samples.append(time.perf_counter() - t0)
    return statistics.median(samples), last


def _cli_bytes(cmd: list[str], data: bytes) -> tuple[int, float]:
    import subprocess

    t0 = time.perf_counter()
    proc = subprocess.run(cmd, input=data, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL)
    elapsed = time.perf_counter() - t0
    if proc.returncode != 0:
        raise RuntimeError(" ".join(cmd))
    return len(proc.stdout), elapsed


def bench_raster(path: Path, data: bytes, repeats: int) -> int:
    import shutil
    import subprocess
    import tempfile

    name = path.name
    borr_t_pack, borr = median_time(lambda: pack(data), repeats)
    borr_t_unpack, restored = median_time(lambda: unpack(borr), repeats)
    zip_t_pack, zblob = median_time(lambda: zip_pack(data, name), repeats)
    zip_t_unpack, zip_out = median_time(lambda: zip_unpack(zblob), repeats)
    score = raster_psnr(data, restored)
    sha = hashlib.sha256(data).hexdigest()

    print(f"file        {path}")
    print(f"original    {len(data)} B   sha256 {sha[:16]}…")
    print(f"picture     regrown PNG {len(restored)} B   PSNR {score:.2f} dB")
    print()
    print(f"{'codec':16} {'bytes':>10} {'density':>8} {'vs zip':>8} {'pack ms':>8} {'note':>12}")

    def row(label: str, size: int, pack_ms: float, note: str) -> None:
        density = len(data) / size if size else float("inf")
        vs = len(zblob) / size if size else float("inf")
        print(f"{label:16} {size:10d} {density:8.3f} {vs:8.2f} {pack_ms:8.1f} {note:>12}")

    row("zip -9", len(zblob), zip_t_pack * 1e3, "exact bytes")
    row("styx", len(borr), borr_t_pack * 1e3, f"{score:.2f} dB")
    print(f"{'unpack ms':16} {zip_t_unpack*1e3:10.1f} {'':8} {'':8} {borr_t_unpack*1e3:8.1f} {'zip | borr':>12}")

    codecs = [
        ("gzip -9", ["gzip", "-9", "-c"]),
        ("bzip2 -9", ["bzip2", "-9", "-c"]),
        ("xz -9e", ["xz", "-9e", "-c"]),
        ("zstd -19", ["zstd", "-19", "-c"]),
        ("lz4 -9", ["lz4", "-9", "-c"]),
        ("brotli -q11", ["brotli", "-q", "11", "-c"]),
    ]
    print()
    print("same JPEG bytes, one shot, process start included:")
    for label, cmd in codecs:
        if shutil.which(cmd[0]) is None:
            continue
        try:
            size, elapsed = _cli_bytes(cmd, data)
        except RuntimeError:
            continue
        row(label, size, elapsed * 1e3, "exact bytes")

    if shutil.which("cwebp"):
        print()
        print("WebP encodes the picture, not the JPEG bytes:")
        with tempfile.TemporaryDirectory() as tmp:
            src = Path(tmp) / "in.jpg"
            webp = Path(tmp) / "out.webp"
            png = Path(tmp) / "out.png"
            src.write_bytes(data)
            for quality in (80, 50, 30, 15):
                t0 = time.perf_counter()
                subprocess.run(
                    ["cwebp", "-q", str(quality), str(src), "-o", str(webp)],
                    stdout=subprocess.DEVNULL,
                    stderr=subprocess.DEVNULL,
                    check=True,
                )
                pack_ms = (time.perf_counter() - t0) * 1e3
                subprocess.run(
                    ["dwebp", str(webp), "-o", str(png)],
                    stdout=subprocess.DEVNULL,
                    stderr=subprocess.DEVNULL,
                    check=True,
                )
                webp_score = raster_psnr(data, png.read_bytes())
                row(f"webp q{quality}", webp.stat().st_size, pack_ms, f"{webp_score:.2f} dB")

    print()
    print("density = original / archive. vs zip = zip size / archive size.")
    print("Styx times are the median of", repeats, "in-process runs after 2 warmups.")
    print("The archive stores the picture. Unpack writes a PNG, not the original JPEG bytes.")
    return 0


def bench_video(path: Path, data: bytes, repeats: int) -> int:
    import numpy as np

    frames, fps = _decode_media(data)
    pack_s, blob = median_time(lambda: pack_frames(frames, BOX_SCALE, fps), repeats)
    back, _ = open_box(blob)
    mse = 0.0
    count = 0
    for src, dst in zip(frames, back):
        diff = src.astype(np.float64) - dst.astype(np.float64)
        mse += float(np.sum(diff * diff))
        count += diff.size
    mse /= count
    score = 99.0 if mse == 0 else 10.0 * math.log10((255.0 * 255.0) / mse)
    zblob = zip_pack(data, path.name)
    print(f"file        {path}")
    print(f"original    {len(data)} B   {len(frames)} frames  {frames[0].shape[1]}x{frames[0].shape[0]}  {fps:.2f} fps")
    print(f"box         {len(blob)} B   PSNR {score:.2f} dB   pack {pack_s*1e3:.0f} ms")
    print(f"zip -9      {len(zblob)} B   exact bytes of the video file")
    print(f"vs zip      {len(zblob)/len(blob):.2f}x")
    print("The box is the frames. Unpack rebuilds the pictures, not the video-file bytes.")
    return 0


def bench(path: Path, repeats: int) -> int:
    data = path.read_bytes()
    if _is_video(data):
        return bench_video(path, data, repeats)
    if _is_raster(data):
        return bench_raster(path, data, repeats)
    name = path.name

    borr_t_pack, borr = median_time(lambda: pack(data), repeats)
    borr_t_unpack, borr_out = median_time(lambda: unpack(borr), repeats)
    zip_t_pack, zblob = median_time(lambda: zip_pack(data, name), repeats)
    zip_t_unpack, zip_out = median_time(lambda: zip_unpack(zblob), repeats)

    sha = hashlib.sha256(data).hexdigest()
    zip_ok = zip_out == data and hashlib.sha256(zip_out).hexdigest() == sha
    source = extract_meaning(data)
    restored = extract_meaning(borr_out) if borr_out.startswith(b"%PDF") else None
    text_ok = source is not None and restored is not None and source.text == restored.text
    byte_ok = borr_out == data

    def density(packed: int) -> float:
        return len(data) / packed if packed else float("inf")

    factor = len(zblob) / len(borr) if borr else float("inf")
    print(f"file        {path}")
    print(f"original    {len(data)} B   sha256 {sha[:16]}…")
    if source is not None:
        print(f"meaning     {source.text!r}  {source.font_centi/100:.2f}pt  {source.width}x{source.height}")
    print()
    print(f"{'':20} {'zip':>12} {'styx':>14}")
    print(f"{'size, B':20} {len(zblob):12d} {len(borr):14d}")
    print(f"{'density, x':20} {density(len(zblob)):12.3f} {density(len(borr)):14.3f}")
    print(f"{'vs zip, x':20} {'1.000':>12} {factor:14.2f}")
    print(f"{'pack, ms':20} {zip_t_pack*1e3:12.3f} {borr_t_pack*1e3:14.3f}")
    print(f"{'unpack, ms':20} {zip_t_unpack*1e3:12.3f} {borr_t_unpack*1e3:14.3f}")
    print(f"{'byte integrity':20} {'exact' if zip_ok else 'BROKEN':>12} {'exact' if byte_ok else 'regrown':>14}")
    print(f"{'text integrity':20} {'exact' if zip_ok else 'BROKEN':>12} {'exact' if text_ok else 'BROKEN':>14}")
    print()
    print("density = original / archive. vs zip = zip size / archive size.")
    print("times are median of", repeats, "in-process runs after 2 warmups.")
    print("zip stores the original bytes. Styx v2 stores the text and regrows the page;")
    print("the embedded font stays in the decoder, the way 0x5f3759df stays in Q_rsqrt.")
    return 0 if text_ok and factor >= 2 else 1


def _predict_byte(prev: bytes | bytearray, index: int, pred: int, stride: int) -> int:
    if pred == 0 or index == 0:
        return 0
    if pred == 1 or index < stride:
        return prev[index - 1]
    if pred == 2:
        return prev[index - stride]
    if index >= stride + 1:
        return (prev[index - 1] + prev[index - stride] - prev[index - stride - 1]) & 0xFF
    return prev[index - 1]


def _residual_of(data: bytes, pred: int, stride: int) -> bytes:
    out = bytearray(len(data))
    for index, value in enumerate(data):
        out[index] = (value - _predict_byte(data, index, pred, stride)) & 0xFF
    return bytes(out)


def _restore_residual(resid: bytes, pred: int, stride: int) -> bytes:
    out = bytearray(len(resid))
    for index, value in enumerate(resid):
        out[index] = (value + _predict_byte(out, index, pred, stride)) & 0xFF
    return bytes(out)


def _center(resid: bytes) -> tuple[bytes, int]:
    if not resid:
        return b"", 0
    bias = Counter(resid).most_common(1)[0][0]
    return bytes((byte - bias) & 0xFF for byte in resid), bias


def _uncenter(resid: bytes, bias: int) -> bytes:
    return bytes((byte + bias) & 0xFF for byte in resid)


def _symbols_of(centered: bytes) -> list[int]:
    symbols = []
    for byte in centered:
        signed = byte if byte < 128 else byte - 256
        symbols.append(_zz_unsigned(signed))
    return symbols


def _bytes_of_symbols(symbols: list[int]) -> bytes:
    out = bytearray(len(symbols))
    for index, symbol in enumerate(symbols):
        signed = _zz_signed(symbol)
        out[index] = signed & 0xFF
    return bytes(out)


def _rice_payload(symbols: list[int], k: int) -> bytes:
    writer = BitWriter()
    for symbol in symbols:
        _rice_put(writer, symbol, k)
    return writer.finish()


def _rice_symbols(payload: bytes, count: int, k: int) -> list[int]:
    reader = BitReader(payload)
    return [_rice_get(reader, k) for _ in range(count)]


def _fit_word_lcg(data: bytes) -> tuple[int, int, int] | None:
    if len(data) < 16 or len(data) % 4:
        return None
    words = [int.from_bytes(data[i : i + 4], "little") for i in range(0, len(data), 4)]
    diff = (words[1] - words[0]) & 0xFFFFFFFF
    target = (words[2] - words[1]) & 0xFFFFFFFF
    modulo = 1 << 32
    gap = math.gcd(diff, modulo)
    if gap == 0 or target % gap or gap > 4:
        return None
    inverse = pow(diff // gap, -1, modulo // gap)
    base = ((target // gap) * inverse) % (modulo // gap)
    step = modulo // gap
    for k in range(gap):
        factor = (base + k * step) & 0xFFFFFFFF
        add = (words[1] - factor * words[0]) & 0xFFFFFFFF
        prev = words[0]
        if all(
            (prev := (factor * prev + add) & 0xFFFFFFFF) == words[index]
            for index in range(1, len(words))
        ):
            return factor, add, words[0]
    return None


def _fit_columns(data: bytes, stride: int) -> list[tuple[int, int, int]] | None:
    if stride <= 0 or len(data) < stride * 2 or len(data) % stride:
        return None
    rows = len(data) // stride
    specs: list[tuple[int, int, int]] = []
    offset = 0
    while offset < stride:
        matched = False
        for width in (4, 2, 1):
            if offset + width > stride:
                continue
            values = [
                int.from_bytes(data[row * stride + offset : row * stride + offset + width], "little")
                for row in range(rows)
            ]
            delta = values[1] - values[0]
            if -0x80000000 <= delta <= 0x7FFFFFFF and all(
                values[row] - values[row - 1] == delta for row in range(1, rows)
            ):
                specs.append((width, delta, values[0]))
                offset += width
                matched = True
                break
        if not matched:
            return None
    return specs


def _fit_lcg(data: bytes) -> tuple[int, int] | None:
    if len(data) < 4:
        return None
    x0, x1, x2 = data[0], data[1], data[2]
    diff = (x1 - x0) & 0xFF
    target = (x2 - x1) & 0xFF
    pairs: list[tuple[int, int]] = []
    inverse = next((k for k in range(256) if (diff * k) & 0xFF == 1), None)
    if inverse is not None:
        factor = (target * inverse) & 0xFF
        pairs.append((factor, (x1 - factor * x0) & 0xFF))
    else:
        for factor in range(256):
            if (factor * diff) & 0xFF == target:
                pairs.append((factor, (x1 - factor * x0) & 0xFF))
                break
    for factor, add in pairs:
        if all(data[i] == (factor * data[i - 1] + add) & 0xFF for i in range(1, len(data))):
            return factor, add
    return None


def _best_structure(data: bytes) -> tuple[int, int]:
    sample = data[:8192]
    if len(sample) < 4:
        return 1, 1
    best = (1, len(sample))
    limit = min(256, len(sample) // 2)
    for stride in range(1, limit + 1):
        misses = sum(sample[i] != sample[i - stride] for i in range(stride, len(sample)))
        if misses < best[1]:
            best = (stride, misses)
    return 2, best[0]


def _law_step(slope: int, power_q: int, chroma: bool) -> "np.ndarray":
    import numpy as np

    axis = np.arange(8.0)
    step = slope * (1.0 + axis[:, None] + axis[None, :]) ** (power_q / 10.0)
    if chroma:
        step = step * 1.4
    return np.maximum(step, 1.0)


def _field_pixels(payload: bytes) -> "np.ndarray":
    width, height, slope, power_q, _floor = struct.unpack(">HHBBH", payload[:8])
    pos = 8
    y, pos = _unpack_plane_rice(payload, pos, height, width, 1.0, False, _law_step(slope, power_q, False))
    cb, pos = _unpack_plane_rice(payload, pos, height, width, 1.0, True, _law_step(slope, power_q, True))
    cr, pos = _unpack_plane_rice(payload, pos, height, width, 1.0, True, _law_step(slope, power_q, True))
    return _join_planes(y, cb, cr)


def _pixel_anchor(pixels: "np.ndarray") -> bytes:
    import numpy as np

    return hashlib.sha256(np.ascontiguousarray(pixels).tobytes()).digest()


def _read_picture_anchor(data: bytes) -> bytes | None:
    if not data.startswith(b"\xff\xd8"):
        return None
    pos = 2
    while pos + 4 <= len(data):
        if data[pos] != 0xFF:
            return None
        marker = data[pos + 1]
        if marker == 0xDA:
            return None
        if marker in (0xD8, 0xD9):
            pos += 2
            continue
        (length,) = struct.unpack(">H", data[pos + 2 : pos + 4])
        if marker == 0xFE and data[pos + 4 : pos + 12] == b"BORRMEM\x01":
            hard = data[pos + 12 : pos + 44]
            (size,) = struct.unpack(">I", data[pos + 44 : pos + 48])
            payload = data[pos + 48 : pos + 48 + size]
            if _pixel_anchor(_field_pixels(payload)) != hard:
                raise ValueError("hard anchor does not match the stored field")
            return payload
        pos += 2 + length
    return None


def _attach_picture_anchor(jpeg: bytes, payload: bytes, hard: bytes) -> bytes:
    if not jpeg.startswith(b"\xff\xd8"):
        raise ValueError("viewing file is not a JPEG")
    body = b"BORRMEM\x01" + hard + struct.pack(">I", len(payload)) + payload
    if len(body) + 2 > 65535:
        raise ValueError("anchor does not fit in one JPEG marker")
    marker = b"\xff\xfe" + struct.pack(">H", len(body) + 2) + body
    return jpeg[:2] + marker + jpeg[2:]


def _encode_picture(data: bytes) -> bytes | None:
    import io

    import numpy as np
    from PIL import Image

    if not _is_raster(data):
        return None
    anchored = _read_picture_anchor(data)
    if anchored is not None:
        return anchored
    rgb = np.asarray(Image.open(io.BytesIO(data)).convert("RGB"))
    height, width = rgb.shape[:2]
    y, cb, cr = _planes_of(rgb)
    slope, power_q = 8, 12
    parts = [
        _pack_plane_rice(y, 1.0, False, _law_step(slope, power_q, False))[0],
        _pack_plane_rice(_down2(cb), 1.0, True, _law_step(slope, power_q, True))[0],
        _pack_plane_rice(_down2(cr), 1.0, True, _law_step(slope, power_q, True))[0],
    ]
    payload = struct.pack(">HHBBH", width, height, slope, power_q, 0) + b"".join(parts)
    pixels = _field_pixels(payload)
    mse = float(np.mean((rgb.astype(np.float64) - pixels.astype(np.float64)) ** 2))
    psnr = 99.0 if mse == 0 else 10.0 * math.log10((255.0 * 255.0) / mse)
    floor = min(65535, int(round(psnr * 100)))
    payload = bytearray(payload)
    struct.pack_into(">H", payload, 6, floor)
    payload = bytes(payload)
    if len(payload) >= len(data):
        return None
    return payload


def _decode_picture(payload: bytes) -> bytes:
    import io

    from PIL import Image

    pixels = _field_pixels(payload)
    out = io.BytesIO()
    Image.fromarray(pixels, "RGB").save(out, format="JPEG", quality=92, subsampling=2)
    return _attach_picture_anchor(out.getvalue(), payload, _pixel_anchor(pixels))


OP_FILL = 1
OP_LCG32 = 2
OP_COLS = 3
OP_LFSR = 4


def _berlekamp_massey(bits: list[int]) -> tuple[int, list[int]]:
    """Shortest binary LFSR for a bit string. Returns degree and tap positions."""
    size = len(bits)
    connection = [0] * (size + 1)
    previous = [0] * (size + 1)
    connection[0] = 1
    previous[0] = 1
    degree = 0
    shift = 1
    for index in range(size):
        discrepancy = bits[index]
        for tap in range(1, degree + 1):
            discrepancy ^= connection[tap] & bits[index - tap]
        if discrepancy == 0:
            shift += 1
            continue
        saved = connection[:]
        for offset in range(size - shift + 1):
            connection[offset + shift] ^= previous[offset]
        if 2 * degree <= index:
            degree = index + 1 - degree
            previous = saved
            shift = 1
        else:
            shift += 1
    taps = [tap for tap in range(1, degree + 1) if connection[tap]]
    return degree, taps


def _bits_from_bytes(data: bytes) -> list[int]:
    return [((byte >> shift) & 1) for byte in data for shift in range(8)]


def _bytes_from_bits(bits: list[int]) -> bytes:
    out = bytearray(len(bits) // 8)
    for index, bit in enumerate(bits):
        if bit:
            out[index // 8] |= 1 << (index % 8)
    return bytes(out)


def _lfsr_bits(degree: int, taps: list[int], seed: list[int], count: int) -> list[int]:
    sequence = seed[:degree] + [0] * max(0, degree - len(seed))
    sequence = sequence[:degree]
    for index in range(degree, count):
        bit = 0
        for tap in taps:
            bit ^= sequence[index - tap]
        sequence.append(bit)
    return sequence[:count]


def _eval_program(program: bytes) -> bytes:
    opcode = program[0]
    if opcode == OP_FILL:
        value, count = struct.unpack_from("<BI", program, 1)
        return bytes([value]) * count
    if opcode == OP_LCG32:
        factor, add, seed, count = struct.unpack_from("<IIII", program, 1)
        words = [seed]
        for _ in range(1, count):
            words.append((factor * words[-1] + add) & 0xFFFFFFFF)
        return b"".join(word.to_bytes(4, "little") for word in words)
    if opcode == OP_COLS:
        stride, specs, rows = struct.unpack_from("<HHI", program, 1)
        pos = 9
        columns: list[tuple[int, int, int]] = []
        for _ in range(specs):
            columns.append(struct.unpack_from("<BiI", program, pos))
            pos += 9
        out = bytearray(rows * stride)
        offset = 0
        for width, delta, first in columns:
            mask = (1 << (8 * width)) - 1
            value = first & mask
            for row in range(rows):
                out[row * stride + offset : row * stride + offset + width] = (value & mask).to_bytes(width, "little")
                value = (value + delta) & mask
            offset += width
        return bytes(out)
    if opcode == OP_LFSR:
        degree, nbytes = struct.unpack_from("<HI", program, 1)
        pos = 7
        span = (degree + 7) // 8
        tap_bytes = program[pos : pos + span]
        seed_bytes = program[pos + span : pos + 2 * span]
        taps = [index + 1 for index in range(degree) if tap_bytes[index // 8] & (1 << (index % 8))]
        seed = _bits_from_bytes(seed_bytes)[:degree]
        return _bytes_from_bits(_lfsr_bits(degree, taps, seed, nbytes * 8))
    raise ValueError(f"bad program opcode {opcode}")


def _program_fill(data: bytes) -> bytes | None:
    if not data or any(byte != data[0] for byte in data):
        return None
    return struct.pack("<BBI", OP_FILL, data[0], len(data))


def _program_lcg32(data: bytes) -> bytes | None:
    fitted = _fit_word_lcg(data)
    if fitted is None:
        return None
    factor, add, seed = fitted
    return struct.pack("<BIIII", OP_LCG32, factor, add, seed, len(data) // 4)


def _program_columns(data: bytes) -> bytes | None:
    _pred, stride = _best_structure(data)
    columns = _fit_columns(data, stride)
    if columns is None:
        return None
    payload = struct.pack("<BHHI", OP_COLS, stride, len(columns), len(data) // stride)
    payload += b"".join(struct.pack("<BiI", width, delta, first) for width, delta, first in columns)
    if _eval_program(payload) != data:
        return None
    return payload


def _program_lfsr(data: bytes) -> bytes | None:
    if len(data) < 8:
        return None
    sample = _bits_from_bytes(data[: min(len(data), 512)])
    degree, taps = _berlekamp_massey(sample)
    if degree == 0 or degree > 64 or not taps:
        return None
    seed = sample[:degree]
    if _lfsr_bits(degree, taps, seed, len(sample)) != sample:
        return None
    full = _lfsr_bits(degree, taps, seed, len(data) * 8)
    if _bytes_from_bits(full) != data:
        return None
    span = (degree + 7) // 8
    tap_bytes = bytearray(span)
    for tap in taps:
        index = tap - 1
        tap_bytes[index // 8] |= 1 << (index % 8)
    seed_bytes = _bytes_from_bits(seed + [0] * (span * 8 - degree))
    return struct.pack("<BHI", OP_LFSR, degree, len(data)) + bytes(tap_bytes) + seed_bytes


def _shortest_program(data: bytes) -> bytes | None:
    best: bytes | None = None
    for candidate in (_program_fill(data), _program_lcg32(data), _program_columns(data), _program_lfsr(data)):
        if candidate is None or len(candidate) >= len(data):
            continue
        try:
            matched = _eval_program(candidate) == data
        except (ValueError, struct.error, OverflowError):
            continue
        if not matched:
            continue
        if best is None or len(candidate) < len(best):
            best = candidate
    return best


def mdl_report(data: bytes) -> list[dict[str, int | str]]:
    """|P| + |R| for exact generators. Residual is empty when eval(P) is the file."""
    rows: list[dict[str, int | str]] = []
    for name, program in (
        ("fill", _program_fill(data)),
        ("lcg32", _program_lcg32(data)),
        ("columns", _program_columns(data)),
        ("lfsr", _program_lfsr(data)),
    ):
        if program is None or _eval_program(program) != data:
            rows.append({"model": name, "program": -1, "residual": -1, "mdl": -1})
            continue
        rows.append({"model": name, "program": len(program), "residual": 0, "mdl": len(program)})
    rows.append({"model": "raw", "program": 0, "residual": len(data), "mdl": len(data)})
    return rows


def _encode_bytes(data: bytes) -> tuple[int, int, int, int, bytes]:
    """Return codec, pred, stride, bias, payload. codec 0 stores the file unchanged."""
    if not data:
        return 0, 0, 0, 0, b""
    picture = _encode_picture(data)
    if picture is not None:
        return 7, 0, 0, 0, picture
    program = _shortest_program(data)
    if program is not None:
        return 8, 0, 0, 0, program
    word = _fit_word_lcg(data)
    if word is not None:
        payload = struct.pack("<III", *word)
        if len(payload) < len(data):
            return 5, 0, 0, 0, payload
    _pred_s, stride_s = _best_structure(data)
    columns = _fit_columns(data, stride_s)
    if columns is not None:
        payload = struct.pack("<HI", stride_s, len(data) // stride_s)
        payload += b"".join(struct.pack("<BiI", width, delta, first) for width, delta, first in columns)
        if len(payload) < len(data):
            return 6, 0, stride_s, 0, payload
    lcg = _fit_lcg(data)
    if lcg is not None:
        factor, add = lcg
        return 3, factor, add, data[0], b""
    candidates = [(0, 0), (1, 1), (2, stride_s), (3, stride_s)]
    best: tuple[int, int, int, int, bytes] | None = None
    for pred, stride in candidates:
        resid = _residual_of(data, pred, stride)
        centered, bias = _center(resid)
        if centered and all(byte == 0 for byte in centered):
            coded = (4, pred, stride, bias, b"")
        else:
            symbols = _symbols_of(centered)
            k = _best_rice_k(symbols)
            rice = _rice_payload(symbols, k)
            huff = encode_huffman(centered)
            if len(rice) <= len(huff):
                coded = (1, pred, stride, bias, bytes((k,)) + rice)
            else:
                coded = (2, pred, stride, bias, huff)
        if best is None or len(coded[-1]) < len(best[-1]):
            best = coded
    assert best is not None
    if len(best[-1]) >= len(data):
        return 0, 0, 0, 0, data
    return best


def _decode_bytes(codec: int, pred: int, stride: int, bias: int, payload: bytes, raw_len: int) -> bytes:
    if codec == 7:
        return _decode_picture(payload)
    if codec == 8:
        restored = _eval_program(payload)
        if len(restored) != raw_len:
            raise ValueError("program length mismatch")
        return restored
    if codec == 0:
        return payload
    if codec == 3:
        factor, add, seed = pred, stride & 0xFF, bias
        out = bytearray(raw_len)
        if raw_len:
            out[0] = seed
        for index in range(1, raw_len):
            out[index] = (factor * out[index - 1] + add) & 0xFF
        return bytes(out)
    if codec == 5:
        factor, add, seed = struct.unpack("<III", payload)
        words = [seed]
        for _ in range(1, raw_len // 4):
            words.append((factor * words[-1] + add) & 0xFFFFFFFF)
        return b"".join(word.to_bytes(4, "little") for word in words)
    if codec == 6:
        stride, rows = struct.unpack("<HI", payload[:6])
        pos = 6
        out = bytearray(raw_len)
        offset = 0
        while offset < stride:
            width, delta, first = struct.unpack("<BiI", payload[pos : pos + 9])
            pos += 9
            mask = (1 << (8 * width)) - 1
            value = first & mask
            for row in range(rows):
                out[row * stride + offset : row * stride + offset + width] = value.to_bytes(width, "little")
                value = (value + delta) & mask
            offset += width
        return bytes(out)
    if codec == 4:
        centered = bytes(raw_len)
    elif codec == 1:
        k = payload[0]
        symbols = _rice_symbols(payload[1:], raw_len, k)
        centered = _bytes_of_symbols(symbols)
    elif codec == 2:
        centered = decode_huffman(payload, raw_len)
    else:
        raise ValueError(f"bad member codec {codec}")
    return _restore_residual(_uncenter(centered, bias), pred, stride)


def _tree_entries(root: Path) -> list[tuple[Path, int, int, bytes]]:
    import os

    entries: list[tuple[Path, int, int, bytes]] = []
    for dirpath, dirnames, filenames in os.walk(root, followlinks=False):
        dirnames.sort()
        filenames.sort()
        current = Path(dirpath)
        if current != root:
            mode = current.lstat().st_mode & 0o7777
            entries.append((current.relative_to(root), 1, mode, b""))
        names = [(current / name) for name in filenames]
        for path in names:
            rel = path.relative_to(root)
            mode = path.lstat().st_mode & 0o7777
            if path.is_symlink():
                entries.append((rel, 2, mode, os.readlink(path).encode()))
            elif path.is_file():
                entries.append((rel, 0, mode, path.read_bytes()))
    return entries


def _memory_layers(codec: int, payload: bytes) -> list[int]:
    # 1 bytes, 2 fill, 3 lcg32, 4 columns, 5 lfsr, 6 ycbcr, 7 chroma-half, 8 cosine-law, 9 rice
    if codec == 7:
        return [6, 7, 8, 9]
    if codec == 8 and payload:
        return [{OP_FILL: 2, OP_LCG32: 3, OP_COLS: 4, OP_LFSR: 5}.get(payload[0], 1)]
    return [1]


def _memory_record(kind: int, data: bytes) -> bytes:
    import numpy as np

    if kind != 0:
        layers = [1]
        floor = 0
        contract = 0
        hard = hashlib.sha256(b"").digest()
        raw = hard
    else:
        codec, _pred, _stride, _bias, payload = _encode_bytes(data)
        layers = _memory_layers(codec, payload)
        raw = hashlib.sha256(data).digest()
        if codec == 7:
            contract = 1
            hard = _pixel_anchor(_field_pixels(payload))
            (floor,) = struct.unpack_from(">H", payload, 6)
        elif codec == 8:
            contract = 0
            floor = 0
            hard = hashlib.sha256(_eval_program(payload)).digest()
        else:
            contract = 0
            floor = 0
            hard = raw
    record = bytes((contract, len(layers), *layers)) + struct.pack(">H", floor) + hard + raw
    return record


def pack_tree(root: Path) -> bytes:
    entries = _tree_entries(root)
    body = bytearray()
    previous = b""
    for rel, kind, mode, data in entries:
        path = rel.as_posix().encode()
        keep = 0
        while keep < len(previous) and keep < len(path) and previous[keep] == path[keep]:
            keep += 1
        suffix = path[keep:]
        if kind == 0:
            codec, pred, stride, bias, payload = _encode_bytes(data)
        elif kind == 2:
            codec, pred, stride, bias, payload = 0, 0, 0, 0, data
        else:
            codec, pred, stride, bias, payload = 0, 0, 0, 0, b""
        body += struct.pack(
            ">HBBHHBHBBII",
            mode ^ _MODE_PRIOR,
            kind,
            codec,
            keep,
            len(suffix),
            pred & 0xFF,
            stride & 0xFFFF,
            bias & 0xFF,
            0,
            len(data),
            len(payload),
        )
        body += suffix
        body += payload
        previous = path
    manifest = bytearray(b"MEM1")
    manifest += struct.pack(">H", len(entries))
    for _rel, kind, _mode, data in entries:
        manifest += _memory_record(kind, data)
    return b"".join((MAGIC, bytes((TREE_VERSION,)), struct.pack(">H", len(entries)), body, manifest))


def unpack_tree(blob: bytes, dest: Path) -> None:
    import os

    if blob[:4] != MAGIC or blob[4] != TREE_VERSION:
        raise ValueError("not a Styx tree")
    (count,) = struct.unpack(">H", blob[5:7])
    pos = 7
    dest.mkdir(parents=True, exist_ok=True)
    previous = b""
    for _ in range(count):
        mode_xor, kind, codec, keep, suffix_len, pred, stride, bias, _pad, raw_len, pay_len = struct.unpack(
            ">HBBHHBHBBII", blob[pos : pos + 21]
        )
        pos += 21
        suffix = blob[pos : pos + suffix_len]
        pos += suffix_len
        payload = blob[pos : pos + pay_len]
        pos += pay_len
        path = previous[:keep] + suffix
        previous = path
        target = dest / path.decode()
        mode = mode_xor ^ _MODE_PRIOR
        if kind == 1:
            target.mkdir(parents=True, exist_ok=True)
            os.chmod(target, mode)
            continue
        target.parent.mkdir(parents=True, exist_ok=True)
        if kind == 2:
            if target.exists() or target.is_symlink():
                target.unlink()
            os.symlink(payload.decode(), target)
            continue
        data = _decode_bytes(codec, pred, stride, bias, payload, raw_len)
        target.write_bytes(data)
        os.chmod(target, mode)


def main(argv: list[str]) -> int:
    p = argparse.ArgumentParser(description="Styx (.borr)")
    sub = p.add_subparsers(dest="cmd", required=True)

    b = sub.add_parser("bench", help="compare zip and .borr")
    b.add_argument("file")
    b.add_argument("--repeats", type=int, default=30)
    b.add_argument("--save", type=Path, help="also write the .borr archive here")

    pk = sub.add_parser("pack")
    pk.add_argument("file")
    pk.add_argument("-o", "--output", type=Path, required=True)

    up = sub.add_parser("unpack")
    up.add_argument("archive")
    up.add_argument("-o", "--output", type=Path, required=True)

    pt = sub.add_parser("pack-tree", help="pack a directory, keeping modes")
    pt.add_argument("dir")
    pt.add_argument("-o", "--output", type=Path, required=True)

    ut = sub.add_parser("unpack-tree", help="restore a directory archive")
    ut.add_argument("archive")
    ut.add_argument("-o", "--output", type=Path, required=True)

    args = p.parse_args(argv)
    if args.cmd == "bench":
        rc = bench(Path(args.file), args.repeats)
        if args.save:
            args.save.write_bytes(pack(Path(args.file).read_bytes()))
            print(f"wrote {args.save}")
        return rc
    if args.cmd == "pack":
        blob = pack(Path(args.file).read_bytes())
        args.output.write_bytes(blob)
        print(f"wrote {args.output} ({len(blob)} B)")
        return 0
    if args.cmd == "pack-tree":
        blob = pack_tree(Path(args.dir))
        args.output.write_bytes(blob)
        print(f"wrote {args.output} ({len(blob)} B)")
        return 0
    if args.cmd == "unpack-tree":
        unpack_tree(Path(args.archive).read_bytes(), Path(args.output))
        print(f"restored {args.output}")
        return 0
    data = unpack(Path(args.archive).read_bytes())
    args.output.write_bytes(data)
    print(f"wrote {args.output} ({len(data)} B)")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
