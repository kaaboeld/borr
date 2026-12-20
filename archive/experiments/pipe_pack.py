#!/usr/bin/env python3
"""One-pass compressor: distance-2 delta, context model, range coder."""

from __future__ import annotations

import struct
import sys
import time
from pathlib import Path

MAGIC = b"PCK1"
ORDER = 6
RESCALE = 1 << 14
TOP = 1 << 24


class RangeEnc:
    def __init__(self) -> None:
        self.low = 0
        self.range = 0xFFFFFFFF
        self.cache = 0
        self.cache_size = 1
        self.out = bytearray()

    def shift_low(self) -> None:
        if self.low < 0xFF000000 or self.low > 0xFFFFFFFF:
            carry = self.low >> 32
            self.out.append((self.cache + carry) & 0xFF)
            fill = (0xFF + carry) & 0xFF
            for _ in range(self.cache_size - 1):
                self.out.append(fill)
            self.cache = (self.low >> 24) & 0xFF
            self.cache_size = 1
        else:
            self.cache_size += 1
        self.low = (self.low << 8) & 0xFFFFFFFF

    def encode(self, start: int, size: int, total: int) -> None:
        self.range //= total
        self.low += start * self.range
        self.range *= size
        while self.range < TOP:
            self.shift_low()
            self.range = (self.range << 8) & 0xFFFFFFFF

    def finish(self) -> bytes:
        for _ in range(5):
            self.shift_low()
        return bytes(self.out)


class RangeDec:
    def __init__(self, data: bytes) -> None:
        self.data = data
        self.pos = 0
        self.range = 0xFFFFFFFF
        self.code = 0
        for _ in range(5):
            self.code = ((self.code << 8) | self._byte()) & 0xFFFFFFFF

    def _byte(self) -> int:
        if self.pos >= len(self.data):
            return 0
        b = self.data[self.pos]
        self.pos += 1
        return b

    def target(self, total: int) -> int:
        self.range //= total
        return self.code // self.range

    def decode(self, start: int, size: int) -> None:
        self.code -= start * self.range
        self.range *= size
        while self.range < TOP:
            self.code = ((self.code << 8) | self._byte()) & 0xFFFFFFFF
            self.range = (self.range << 8) & 0xFFFFFFFF


class Node:
    __slots__ = ("freq", "total")

    def __init__(self) -> None:
        self.freq = [0] * 256
        self.total = 0

    def rescale(self) -> None:
        total = 0
        for i in range(256):
            half = (self.freq[i] + 1) >> 1
            self.freq[i] = half
            total += half
        self.total = total


class Model:
    def __init__(self) -> None:
        self.nodes: dict[bytes, Node] = {}

    def node(self, ctx: bytes) -> Node:
        n = self.nodes.get(ctx)
        if n is None:
            n = Node()
            self.nodes[ctx] = n
        return n

    def observe(self, hist: bytes, sym: int) -> None:
        limit = min(ORDER, len(hist))
        for order in range(limit + 1):
            ctx = hist[len(hist) - order :] if order else b""
            n = self.node(ctx)
            n.freq[sym] += 1
            n.total += 1
            if n.total >= RESCALE:
                n.rescale()


def contexts(hist: bytes) -> list[bytes]:
    limit = min(ORDER, len(hist))
    return [hist[len(hist) - order :] if order else b"" for order in range(limit, -1, -1)]


def encode_sym(enc: RangeEnc, model: Model, hist: bytes, sym: int) -> None:
    masked = [False] * 256
    masked_n = 0
    for ctx in contexts(hist):
        node = model.nodes.get(ctx)
        if node is None or node.total == 0:
            continue
        avail_total = 0
        for s in range(256):
            if not masked[s]:
                avail_total += node.freq[s]
        if avail_total == 0:
            continue
        esc = 1
        total = avail_total + esc
        if not masked[sym] and node.freq[sym] > 0:
            cum = 0
            for s in range(sym):
                if not masked[s]:
                    cum += node.freq[s]
            enc.encode(cum, node.freq[sym], total)
            return
        enc.encode(avail_total, esc, total)
        for s in range(256):
            if not masked[s] and node.freq[s] > 0:
                masked[s] = True
                masked_n += 1
    remain = 256 - masked_n
    rank = 0
    for s in range(sym):
        if not masked[s]:
            rank += 1
    enc.encode(rank, 1, remain)


def decode_sym(dec: RangeDec, model: Model, hist: bytes) -> int:
    masked = [False] * 256
    masked_n = 0
    for ctx in contexts(hist):
        node = model.nodes.get(ctx)
        if node is None or node.total == 0:
            continue
        avail_total = 0
        for s in range(256):
            if not masked[s]:
                avail_total += node.freq[s]
        if avail_total == 0:
            continue
        esc = 1
        total = avail_total + esc
        target = dec.target(total)
        if target < avail_total:
            cum = 0
            for s in range(256):
                if masked[s] or node.freq[s] == 0:
                    continue
                nxt = cum + node.freq[s]
                if target < nxt:
                    dec.decode(cum, node.freq[s])
                    return s
                cum = nxt
            raise RuntimeError("symbol")
        dec.decode(avail_total, esc)
        for s in range(256):
            if not masked[s] and node.freq[s] > 0:
                masked[s] = True
                masked_n += 1
    remain = 256 - masked_n
    target = dec.target(remain)
    rank = 0
    for s in range(256):
        if masked[s]:
            continue
        if rank == target:
            dec.decode(rank, 1)
            return s
        rank += 1
    raise RuntimeError("escape")


def delta_encode(data: bytes) -> bytes:
    out = bytearray(len(data))
    prev0 = 0
    prev1 = 0
    for i, b in enumerate(data):
        if (i & 1) == 0:
            out[i] = (b - prev0) & 255
            prev0 = b
        else:
            out[i] = (b - prev1) & 255
            prev1 = b
    return bytes(out)


def delta_decode(data: bytes) -> bytes:
    out = bytearray(len(data))
    prev0 = 0
    prev1 = 0
    for i, b in enumerate(data):
        if (i & 1) == 0:
            prev0 = (b + prev0) & 255
            out[i] = prev0
        else:
            prev1 = (b + prev1) & 255
            out[i] = prev1
    return bytes(out)


def pack(data: bytes) -> bytes:
    transformed = delta_encode(data)
    model = Model()
    enc = RangeEnc()
    hist = bytearray()
    for sym in transformed:
        encode_sym(enc, model, bytes(hist), sym)
        model.observe(bytes(hist), sym)
        hist.append(sym)
        if len(hist) > ORDER:
            del hist[0]
    payload = enc.finish()
    return MAGIC + struct.pack("<I", len(data)) + payload


def unpack(blob: bytes) -> bytes:
    if blob[:4] != MAGIC:
        raise ValueError("magic")
    n = struct.unpack_from("<I", blob, 4)[0]
    dec = RangeDec(blob[8:])
    model = Model()
    hist = bytearray()
    out = bytearray(n)
    for i in range(n):
        sym = decode_sym(dec, model, bytes(hist))
        model.observe(bytes(hist), sym)
        out[i] = sym
        hist.append(sym)
        if len(hist) > ORDER:
            del hist[0]
    return delta_decode(bytes(out))


def main() -> None:
    if len(sys.argv) != 4 or sys.argv[1] not in ("pack", "unpack"):
        print("usage: pipe_pack.py pack|unpack SRC DST")
        sys.exit(2)
    cmd, src, dst = sys.argv[1], Path(sys.argv[2]), Path(sys.argv[3])
    raw = src.read_bytes()
    t0 = time.perf_counter()
    out = pack(raw) if cmd == "pack" else unpack(raw)
    t1 = time.perf_counter()
    dst.write_bytes(out)
    print(f"{cmd} {len(raw)} -> {len(out)} {(t1 - t0) * 1000:.1f} ms")


if __name__ == "__main__":
    main()
