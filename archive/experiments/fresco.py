#!/usr/bin/env python3
"""Fresco — lossy graphics codec (.frsc).

An image is a sum of affine color panes on a quadtree:

    color(x, y) = c + gx * x + gy * y

x and y are centered on the pane, so a flat card is just c and a soft
blob is a small gradient. A pane is kept when its mean squared error is
under tau; otherwise it splits. Colors are clamped back into bytes
(the normalization step). The typeface and photographs are not stored:
they survive only as whatever the panes can still describe.

Magic FRSC. Ground truth for error is the decoded source image.
"""

from __future__ import annotations

import argparse
import math
import struct
import sys
import time
from pathlib import Path

import numpy as np
from PIL import Image

MAGIC = b"FRSC"
VERSION = 1


def _fit(block: np.ndarray) -> tuple[np.ndarray, np.ndarray, np.ndarray, float, float]:
    """Return mean, gx, gy, flat MSE, affine MSE. Coordinates run -1..1."""
    h, w, _ = block.shape
    mean = block.mean(axis=(0, 1))
    flat = float(((block - mean) ** 2).mean())
    if h < 2 or w < 2:
        z = np.zeros(3, dtype=np.float64)
        return mean, z, z, flat, flat
    xs = np.linspace(-1.0, 1.0, w, dtype=np.float64)
    ys = np.linspace(-1.0, 1.0, h, dtype=np.float64)
    gx = (block * xs[None, :, None]).sum(axis=(0, 1)) / ((xs * xs).sum() * h)
    gy = (block * ys[:, None, None]).sum(axis=(0, 1)) / ((ys * ys).sum() * w)
    recon = mean + gx * xs[None, :, None] + gy * ys[:, None, None]
    affine = float(((block - recon) ** 2).mean())
    return mean, gx, gy, flat, affine


def _q8(v: np.ndarray) -> np.ndarray:
    return np.clip(np.rint(v), 0, 255).astype(np.uint8)


def _qi(v: np.ndarray) -> np.ndarray:
    return np.clip(np.rint(v), -127, 127).astype(np.int8)


def _paint(dst: np.ndarray, x: int, y: int, w: int, h: int, mean: np.ndarray, gx: np.ndarray, gy: np.ndarray) -> None:
    xs = np.linspace(-1.0, 1.0, w, dtype=np.float64) if w > 1 else np.zeros(1)
    ys = np.linspace(-1.0, 1.0, h, dtype=np.float64) if h > 1 else np.zeros(1)
    plane = mean + gx * xs[None, :, None] + gy * ys[:, None, None]
    dst[y : y + h, x : x + w] = np.clip(np.rint(plane), 0, 255).astype(np.uint8)


class Writer:
    def __init__(self) -> None:
        self.buf = bytearray()
        self.leaves = 0
        self.affine = 0

    def u8(self, v: int) -> None:
        self.buf.append(v & 0xFF)

    def bytes(self, b: bytes) -> None:
        self.buf += b


def _encode(img: np.ndarray, tau: float, min_side: int, wr: Writer, x: int, y: int, w: int, h: int) -> None:
    block = img[y : y + h, x : x + w]
    mean, gx, gy, flat, affine = _fit(block)
    gx_q = _qi(gx)
    gy_q = _qi(gy)
    use_affine = affine <= tau and affine + 4 < flat and int(np.max(np.abs(gx_q)) + np.max(np.abs(gy_q))) > 0
    tiny = w <= min_side or h <= min_side
    if use_affine and not (tiny and flat <= tau):
        wr.u8(2)  # affine leaf
        wr.bytes(_q8(mean).tobytes())
        wr.bytes(gx_q.tobytes())
        wr.bytes(gy_q.tobytes())
        wr.leaves += 1
        wr.affine += 1
        return
    if flat <= tau or tiny:
        wr.u8(1)  # flat leaf
        wr.bytes(_q8(mean).tobytes())
        wr.leaves += 1
        return
    wr.u8(0)  # split into 4
    mw, mh = w // 2, h // 2
    boxes = (
        (x, y, mw, mh),
        (x + mw, y, w - mw, mh),
        (x, y + mh, mw, h - mh),
        (x + mw, y + mh, w - mw, h - mh),
    )
    for bx, by, bw, bh in boxes:
        if bw > 0 and bh > 0:
            _encode(img, tau, min_side, wr, bx, by, bw, bh)
        else:
            wr.u8(1)
            wr.bytes(b"\x00\x00\x00")
            wr.leaves += 1


def pack(img: np.ndarray, tau: float, min_side: int = 4) -> tuple[bytes, int, int]:
    h, w, _ = img.shape
    wr = Writer()
    _encode(img, tau, min_side, wr, 0, 0, w, h)
    blob = bytearray(MAGIC)
    blob.append(VERSION)
    blob += struct.pack(">HHH", w, h, min_side)
    blob += struct.pack(">f", float(tau))
    blob += wr.buf
    return bytes(blob), wr.leaves, wr.affine


class Reader:
    def __init__(self, data: bytes) -> None:
        self.data = data
        self.i = 0

    def u8(self) -> int:
        v = self.data[self.i]
        self.i += 1
        return v

    def take(self, n: int) -> bytes:
        b = self.data[self.i : self.i + n]
        self.i += n
        return b


def _decode(rd: Reader, dst: np.ndarray, x: int, y: int, w: int, h: int) -> None:
    tag = rd.u8()
    if tag == 0:
        mw, mh = w // 2, h // 2
        boxes = (
            (x, y, mw, mh),
            (x + mw, y, w - mw, mh),
            (x, y + mh, mw, h - mh),
            (x + mw, y + mh, w - mw, h - mh),
        )
        for bx, by, bw, bh in boxes:
            if bw > 0 and bh > 0:
                _decode(rd, dst, bx, by, bw, bh)
            else:
                rd.u8()
                rd.take(3)
        return
    mean = np.frombuffer(rd.take(3), dtype=np.uint8).astype(np.float64)
    if tag == 2:
        gx = np.frombuffer(rd.take(3), dtype=np.int8).astype(np.float64)
        gy = np.frombuffer(rd.take(3), dtype=np.int8).astype(np.float64)
    else:
        gx = np.zeros(3)
        gy = np.zeros(3)
    if w > 0 and h > 0:
        _paint(dst, x, y, w, h, mean, gx, gy)


def unpack(blob: bytes) -> np.ndarray:
    if blob[:4] != MAGIC or blob[4] != VERSION:
        raise ValueError("not a fresco archive")
    w, h, _min_side = struct.unpack(">HHH", blob[5:11])
    rd = Reader(blob[15:])  # skip tau float at 11:15
    dst = np.zeros((h, w, 3), dtype=np.uint8)
    _decode(rd, dst, 0, 0, w, h)
    return dst


def psnr(a: np.ndarray, b: np.ndarray) -> float:
    mse = float(((a.astype(np.float64) - b.astype(np.float64)) ** 2).mean())
    if mse <= 1e-12:
        return 99.0
    return 10.0 * math.log10((255.0 * 255.0) / mse)


def load_rgb(path: Path) -> np.ndarray:
    return np.asarray(Image.open(path).convert("RGB"))


def _rgb_ycbcr(img: np.ndarray) -> tuple[np.ndarray, np.ndarray, np.ndarray]:
    r = img[..., 0].astype(np.float64)
    g = img[..., 1].astype(np.float64)
    b = img[..., 2].astype(np.float64)
    y = 0.299 * r + 0.587 * g + 0.114 * b
    cb = 128 - 0.168736 * r - 0.331264 * g + 0.5 * b
    cr = 128 + 0.5 * r - 0.418688 * g - 0.081312 * b
    return y, cb, cr


def _ycbcr_rgb(y: np.ndarray, cb: np.ndarray, cr: np.ndarray) -> np.ndarray:
    cb = cb - 128
    cr = cr - 128
    r = y + 1.402 * cr
    g = y - 0.344136 * cb - 0.714136 * cr
    b = y + 1.772 * cb
    return np.clip(np.stack((r, g, b), axis=-1), 0, 255).astype(np.uint8)


def _next_pow2(n: int) -> int:
    p = 1
    while p < n:
        p *= 2
    return p


def _pad_edge(a: np.ndarray, multiple: int = 0) -> np.ndarray:
    h, w = a.shape
    H, W = _next_pow2(h), _next_pow2(w)
    if H == h and W == w:
        return np.ascontiguousarray(a, dtype=np.float64)
    out = np.empty((H, W), dtype=np.float64)
    out[:h, :w] = a
    if W > w:
        out[:h, w:] = out[:h, w - 1 : w]
    if H > h:
        out[h:, :] = out[h - 1 : h, :]
    return out


def _levels(h: int, w: int) -> list[tuple[int, int]]:
    levels = []
    while h >= 2 and w >= 2:
        levels.append((h, w))
        h //= 2
        w //= 2
    return levels


def _haar(a: np.ndarray) -> np.ndarray:
    out = np.ascontiguousarray(a, dtype=np.float64)
    for hh, ww in _levels(*out.shape):
        even = out[:hh, 0:ww:2].copy()
        odd = out[:hh, 1:ww:2].copy()
        out[:hh, : ww // 2] = (even + odd) * 0.5
        out[:hh, ww // 2 : ww] = (even - odd) * 0.5
        even = out[0:hh:2, :ww].copy()
        odd = out[1:hh:2, :ww].copy()
        out[: hh // 2, :ww] = (even + odd) * 0.5
        out[hh // 2 : hh, :ww] = (even - odd) * 0.5
    return out


def _ihaar(a: np.ndarray) -> np.ndarray:
    out = np.ascontiguousarray(a, dtype=np.float64)
    for hh, ww in reversed(_levels(*out.shape)):
        avg = out[: hh // 2, :ww].copy()
        diff = out[hh // 2 : hh, :ww].copy()
        out[0:hh:2, :ww] = avg + diff
        out[1:hh:2, :ww] = avg - diff
        avg = out[:hh, : ww // 2].copy()
        diff = out[:hh, ww // 2 : ww].copy()
        out[:hh, 0:ww:2] = avg + diff
        out[:hh, 1:ww:2] = avg - diff
    return out


def _quant(coeff: np.ndarray, step: float) -> np.ndarray:
    dead = step * 0.35
    mag = np.maximum(0.0, np.abs(coeff) - dead)
    q = np.sign(coeff) * np.rint(mag / step)
    return np.clip(q, -32767, 32767).astype(np.int16)


def _rle(vals: np.ndarray) -> bytes:
    out = bytearray()
    flat = np.ascontiguousarray(vals, dtype=np.int16).ravel()
    n = int(flat.size)
    i = 0
    while i < n:
        if flat[i] == 0:
            j = i + 1
            limit = min(n, i + 65535)
            while j < limit and flat[j] == 0:
                j += 1
            out += struct.pack(">HH", 0, j - i)
            i = j
        else:
            out += struct.pack(">h", int(flat[i]))
            i += 1
    return bytes(out)


def _unrle(blob: bytes, n: int) -> np.ndarray:
    out = np.zeros(n, dtype=np.int16)
    i = 0
    k = 0
    while k < n:
        (v,) = struct.unpack_from(">h", blob, i)
        i += 2
        if v == 0:
            (run,) = struct.unpack_from(">H", blob, i)
            i += 2
            k += run
        else:
            out[k] = v
            k += 1
    return out


def _subsample(plane: np.ndarray) -> np.ndarray:
    h, w = plane.shape
    hh, ww = h - (h % 2), w - (w % 2)
    return plane[:hh, :ww].reshape(hh // 2, 2, ww // 2, 2).mean(axis=(1, 3))


def pack_haar(img: np.ndarray, step: float) -> bytes:
    y, cb, cr = _rgb_ycbcr(img)
    planes = ((y, step), (_subsample(cb), step * 2), (_subsample(cr), step * 2))
    coded_planes = []
    for plane, qstep in planes:
        padded = _pad_edge(plane, 32)
        coded_planes.append((padded.shape, qstep, _rle(_quant(_haar(padded), qstep))))
    blob = bytearray(MAGIC)
    blob.append(2)
    blob += struct.pack(">HH", img.shape[1], img.shape[0])
    for (H, W), qstep, coded in coded_planes:
        blob += struct.pack(">IIfI", H, W, qstep, len(coded))
        blob += coded
    return bytes(blob)


def unpack_haar(blob: bytes) -> np.ndarray:
    if blob[:4] != MAGIC or blob[4] != 2:
        raise ValueError("not a fresco haar archive")
    w, h = struct.unpack(">HH", blob[5:9])
    pos = 9
    rec = []
    for _ in range(3):
        H, W, qstep, n = struct.unpack(">IIfI", blob[pos : pos + 16])
        pos += 16
        q = _unrle(blob[pos : pos + n], H * W).reshape(H, W).astype(np.float64) * qstep
        pos += n
        rec.append(_ihaar(q))
    y = rec[0][:h, :w]
    cb = np.repeat(np.repeat(rec[1], 2, axis=0), 2, axis=1)[:h, :w]
    cr = np.repeat(np.repeat(rec[2], 2, axis=0), 2, axis=1)[:h, :w]
    return _ycbcr_rgb(y, cb, cr)


def _dct_matrix() -> np.ndarray:
    c = np.zeros((8, 8), dtype=np.float64)
    for k in range(8):
        for n in range(8):
            c[k, n] = np.cos(np.pi * k * (2 * n + 1) / 16.0)
    c[0] *= 1.0 / np.sqrt(2.0)
    c *= np.sqrt(2.0 / 8.0)
    return c


_DCT = _dct_matrix()
_ZIG = np.array([
    0, 1, 8, 16, 9, 2, 3, 10, 17, 24, 32, 25, 18, 11, 4, 5,
    12, 19, 26, 33, 40, 48, 41, 34, 27, 20, 13, 6, 7, 14, 21, 28,
    35, 42, 49, 56, 57, 50, 43, 36, 29, 22, 15, 23, 30, 37, 44, 51,
    58, 59, 52, 45, 38, 31, 39, 46, 53, 60, 61, 54, 47, 55, 62, 63,
], dtype=np.int32)
_QBASE = np.array([
    16, 11, 10, 16, 24, 40, 51, 61,
    12, 12, 14, 19, 26, 58, 60, 55,
    14, 13, 16, 24, 40, 57, 69, 56,
    14, 17, 22, 29, 51, 87, 80, 62,
    18, 22, 37, 56, 68, 109, 103, 77,
    24, 35, 55, 64, 81, 104, 113, 92,
    49, 64, 78, 87, 103, 121, 120, 101,
    72, 92, 95, 98, 112, 100, 103, 99,
], dtype=np.float64)


def _block_dct(channel: np.ndarray) -> np.ndarray:
    h, w = channel.shape
    bh, bw = h // 8, w // 8
    tiles = channel[: bh * 8, : bw * 8].reshape(bh, 8, bw, 8).transpose(0, 2, 1, 3)
    return np.einsum("ij,abjk,kl->abil", _DCT, tiles, _DCT.T, optimize=True)


def _block_idct(coeff: np.ndarray) -> np.ndarray:
    tiles = np.einsum("ij,abjk,kl->abil", _DCT.T, coeff, _DCT, optimize=True)
    bh, bw = tiles.shape[:2]
    img = tiles.transpose(0, 2, 1, 3).reshape(bh * 8, bw * 8)
    return img


def pack_dct(img: np.ndarray, scale: float) -> bytes:
    y, cb, cr = _rgb_ycbcr(img)
    h, w = y.shape
    planes = []
    qtabs = []
    for plane, mul in ((y, 1.0), (_subsample(cb), 1.4), (_subsample(cr), 1.4)):
        H = (plane.shape[0] + 7) // 8 * 8
        W = (plane.shape[1] + 7) // 8 * 8
        padded = np.zeros((H, W), dtype=np.float64)
        padded[: plane.shape[0], : plane.shape[1]] = plane
        if plane.shape[1] < W:
            padded[:, plane.shape[1] :] = padded[:, plane.shape[1] - 1 : plane.shape[1]]
        if plane.shape[0] < H:
            padded[plane.shape[0] :, :] = padded[plane.shape[0] - 1 : plane.shape[0], :]
        coeff = _block_dct(padded)
        q = np.maximum(1.0, _QBASE.reshape(8, 8) * scale * mul)
        qcoeff = np.clip(np.rint(coeff / q), -32767, 32767).astype(np.int16)
        bh, bw = qcoeff.shape[:2]
        flat = qcoeff.reshape(bh * bw, 64)[:, _ZIG]
        planes.append(_rle(flat.astype(np.int16)))
        qtabs.append((H, W, q))
    blob = bytearray(MAGIC)
    blob.append(3)
    blob += struct.pack(">HH", w, h)
    blob += struct.pack(">f", float(scale))
    for (H, W, _q), coded in zip(qtabs, planes):
        blob += struct.pack(">III", H, W, len(coded))
        blob += coded
    return bytes(blob)


def unpack_dct(blob: bytes) -> np.ndarray:
    if blob[:4] != MAGIC or blob[4] != 3:
        raise ValueError("not a fresco dct archive")
    w, h = struct.unpack(">HH", blob[5:9])
    (scale,) = struct.unpack(">f", blob[9:13])
    pos = 13
    rec = []
    for mul in (1.0, 1.4, 1.4):
        H, W, n = struct.unpack(">III", blob[pos : pos + 12])
        pos += 12
        nblocks = (H // 8) * (W // 8)
        flat = _unrle(blob[pos : pos + n], nblocks * 64).astype(np.float64).reshape(nblocks, 64)
        pos += n
        raster = np.zeros_like(flat)
        raster[:, _ZIG] = flat
        q = np.maximum(1.0, _QBASE * scale * mul)
        coeff = (raster * q).reshape(H // 8, W // 8, 8, 8)
        rec.append(_block_idct(coeff))
    y = rec[0][:h, :w]
    cb = np.repeat(np.repeat(rec[1], 2, axis=0), 2, axis=1)[:h, :w]
    cr = np.repeat(np.repeat(rec[2], 2, axis=0), 2, axis=1)[:h, :w]
    return _ycbcr_rgb(y, cb, cr)


def main(argv: list[str]) -> int:
    p = argparse.ArgumentParser(description="Fresco graphics codec (.frsc)")
    sub = p.add_subparsers(dest="cmd", required=True)
    s = sub.add_parser("sweep")
    s.add_argument("image")
    s.add_argument("--out", type=Path, required=True)
    hs = sub.add_parser("haar")
    hs.add_argument("image")
    hs.add_argument("--out", type=Path, required=True)
    ds = sub.add_parser("dct")
    ds.add_argument("image")
    ds.add_argument("--out", type=Path, required=True)
    pk = sub.add_parser("pack")
    pk.add_argument("image")
    pk.add_argument("-o", type=Path, required=True)
    pk.add_argument("--tau", type=float, default=80)
    pk.add_argument("--min-side", type=int, default=4)
    up = sub.add_parser("unpack")
    up.add_argument("archive")
    up.add_argument("-o", type=Path, required=True)
    args = p.parse_args(argv)

    if args.cmd == "pack":
        img = load_rgb(Path(args.image))
        t0 = time.perf_counter()
        blob, leaves, affine = pack(img, args.tau, args.min_side)
        dt = time.perf_counter() - t0
        args.o.write_bytes(blob)
        back = unpack(blob)
        print(f"wrote {args.o} ({len(blob)} B) leaves={leaves} affine={affine} psnr={psnr(img, back):.2f} pack={dt*1e3:.0f}ms")
        return 0
    if args.cmd == "unpack":
        img = unpack(Path(args.archive).read_bytes())
        Image.fromarray(img, "RGB").save(args.o)
        print(f"wrote {args.o} {img.shape[1]}x{img.shape[0]}")
        return 0

    if args.cmd == "haar":
        img = load_rgb(Path(args.image))
        args.out.mkdir(parents=True, exist_ok=True)
        print(f"{'step':>6} {'bytes':>8} {'psnr':>7} {'pack_ms':>8}")
        for step in (4, 6, 8, 12, 18, 28):
            t0 = time.perf_counter()
            blob = pack_haar(img, step)
            dt = (time.perf_counter() - t0) * 1e3
            back = unpack_haar(blob)
            score = psnr(img, back)
            (args.out / f"haar_{step}.frsc").write_bytes(blob)
            Image.fromarray(back, "RGB").save(args.out / f"haar_{step}.png")
            print(f"{step:6} {len(blob):8d} {score:7.2f} {dt:8.0f}")
        return 0

    if args.cmd == "dct":
        img = load_rgb(Path(args.image))
        args.out.mkdir(parents=True, exist_ok=True)
        print(f"{'scale':>6} {'bytes':>8} {'psnr':>7} {'pack_ms':>8}")
        for scale in (0.4, 0.7, 1.0, 1.6, 2.5, 4.0):
            t0 = time.perf_counter()
            blob = pack_dct(img, scale)
            dt = (time.perf_counter() - t0) * 1e3
            back = unpack_dct(blob)
            score = psnr(img, back)
            (args.out / f"dct_{scale}.frsc").write_bytes(blob)
            Image.fromarray(back, "RGB").save(args.out / f"dct_{scale}.png")
            print(f"{scale:6.1f} {len(blob):8d} {score:7.2f} {dt:8.0f}")
        return 0

    img = load_rgb(Path(args.image))
    args.out.mkdir(parents=True, exist_ok=True)
    print(f"source {img.shape[1]}x{img.shape[0]}")
    print(f"{'tau':>6} {'min':>4} {'bytes':>8} {'leaves':>7} {'affine':>7} {'psnr':>7} {'pack_ms':>8}")
    for tau, side in ((12, 2), (30, 2), (40, 4), (80, 4), (150, 4), (400, 8)):
        t0 = time.perf_counter()
        blob, leaves, affine = pack(img, tau, side)
        dt = (time.perf_counter() - t0) * 1e3
        back = unpack(blob)
        score = psnr(img, back)
        name = f"tau{tau}_s{side}.frsc"
        (args.out / name).write_bytes(blob)
        Image.fromarray(back, "RGB").save(args.out / f"tau{tau}_s{side}.png")
        print(f"{tau:6} {side:4} {len(blob):8d} {leaves:7d} {affine:7d} {score:7.2f} {dt:8.0f}")
    return 0


if __name__ == "__main__":
    sys.setrecursionlimit(10000)
    sys.exit(main(sys.argv[1:]))
