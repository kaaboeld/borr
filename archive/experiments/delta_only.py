#!/usr/bin/env python3
"""Standalone compressor: distance-2 byte delta, then two order-1 streams."""

from __future__ import annotations

import struct
import sys
import time
from pathlib import Path

MAGIC = b"DLT2"
LIMIT = 1 << 14


class Model:
    def __init__(self) -> None:
        self.freq = [[1] * 256 for _ in range(256)]
        self.total = [256] * 256

    def rescale(self, ctx: int) -> None:
        row = self.freq[ctx]
        total = 0
        for i in range(256):
            half = (row[i] + 1) >> 1
            row[i] = half if half else 1
            total += row[i]
        self.total[ctx] = total

    def observe(self, ctx: int, sym: int) -> None:
        self.freq[ctx][sym] += 1
        self.total[ctx] += 1
        if self.total[ctx] >= LIMIT:
            self.rescale(ctx)

    def find(self, ctx: int, sym: int) -> tuple[int, int, int]:
        row = self.freq[ctx]
        cum = 0
        for i in range(sym):
            cum += row[i]
        return cum, row[sym], self.total[ctx]

    def lookup(self, ctx: int, target: int) -> tuple[int, int, int, int]:
        row = self.freq[ctx]
        cum = 0
        for sym in range(256):
            nxt = cum + row[sym]
            if target < nxt:
                return sym, cum, row[sym], self.total[ctx]
            cum = nxt
        raise RuntimeError("symbol")


class BitWriter:
    def __init__(self) -> None:
        self.out = bytearray()
        self.acc = 0
        self.n = 0

    def bit(self, b: int) -> None:
        self.acc = (self.acc << 1) | b
        self.n += 1
        if self.n == 8:
            self.out.append(self.acc)
            self.acc = 0
            self.n = 0

    def finish(self) -> bytes:
        if self.n:
            self.out.append(self.acc << (8 - self.n))
        return bytes(self.out)


class BitReader:
    def __init__(self, data: bytes) -> None:
        self.data = data
        self.i = 0
        self.acc = 0
        self.n = 0

    def bit(self) -> int:
        if self.n == 0:
            self.acc = self.data[self.i] if self.i < len(self.data) else 0
            self.i += 1
            self.n = 8
        self.n -= 1
        return (self.acc >> self.n) & 1


class Encoder:
    def __init__(self) -> None:
        self.low = 0
        self.high = 0xFFFFFFFF
        self.pending = 0
        self.bits = BitWriter()

    def _emit(self, bit: int) -> None:
        self.bits.bit(bit)
        while self.pending:
            self.bits.bit(1 - bit)
            self.pending -= 1

    def encode(self, cum: int, freq: int, total: int) -> None:
        span = self.high - self.low + 1
        self.high = self.low + (span * (cum + freq) // total) - 1
        self.low = self.low + (span * cum // total)
        while True:
            if self.high < 0x80000000:
                self._emit(0)
            elif self.low >= 0x80000000:
                self._emit(1)
                self.low -= 0x80000000
                self.high -= 0x80000000
            elif self.low >= 0x40000000 and self.high < 0xC0000000:
                self.pending += 1
                self.low -= 0x40000000
                self.high -= 0x40000000
            else:
                break
            self.low = (self.low << 1) & 0xFFFFFFFF
            self.high = ((self.high << 1) | 1) & 0xFFFFFFFF

    def finish(self) -> bytes:
        self.pending += 1
        if self.low < 0x40000000:
            self._emit(0)
        else:
            self._emit(1)
        return self.bits.finish()


class Decoder:
    def __init__(self, data: bytes) -> None:
        self.bits = BitReader(data)
        self.low = 0
        self.high = 0xFFFFFFFF
        self.code = 0
        for _ in range(32):
            self.code = ((self.code << 1) | self.bits.bit()) & 0xFFFFFFFF

    def target(self, total: int) -> int:
        span = self.high - self.low + 1
        return ((self.code - self.low + 1) * total - 1) // span

    def decode(self, cum: int, freq: int, total: int) -> None:
        span = self.high - self.low + 1
        self.high = self.low + (span * (cum + freq) // total) - 1
        self.low = self.low + (span * cum // total)
        while True:
            if self.high < 0x80000000:
                pass
            elif self.low >= 0x80000000:
                self.low -= 0x80000000
                self.high -= 0x80000000
                self.code -= 0x80000000
            elif self.low >= 0x40000000 and self.high < 0xC0000000:
                self.low -= 0x40000000
                self.high -= 0x40000000
                self.code -= 0x40000000
            else:
                break
            self.low = (self.low << 1) & 0xFFFFFFFF
            self.high = ((self.high << 1) | 1) & 0xFFFFFFFF
            self.code = ((self.code << 1) | self.bits.bit()) & 0xFFFFFFFF


def delta2(data: bytes) -> bytes:
    out = bytearray(len(data))
    for i, b in enumerate(data):
        prev = data[i - 2] if i >= 2 else 0
        out[i] = (b - prev) & 255
    return bytes(out)


def undelta2(data: bytes) -> bytes:
    out = bytearray(len(data))
    for i, b in enumerate(data):
        prev = out[i - 2] if i >= 2 else 0
        out[i] = (b + prev) & 255
    return bytes(out)


def encode_stream(data: bytes) -> bytes:
    model = Model()
    enc = Encoder()
    ctx = 0
    for sym in data:
        cum, freq, total = model.find(ctx, sym)
        enc.encode(cum, freq, total)
        model.observe(ctx, sym)
        ctx = sym
    return enc.finish()


def decode_stream(blob: bytes, n: int) -> bytes:
    model = Model()
    dec = Decoder(blob)
    out = bytearray(n)
    ctx = 0
    for i in range(n):
        target = dec.target(model.total[ctx])
        sym, cum, freq, total = model.lookup(ctx, target)
        dec.decode(cum, freq, total)
        model.observe(ctx, sym)
        out[i] = sym
        ctx = sym
    return bytes(out)


def pack(data: bytes) -> bytes:
    transformed = delta2(data)
    even = encode_stream(transformed[0::2])
    odd = encode_stream(transformed[1::2])
    return MAGIC + struct.pack("<III", len(data), len(even), len(odd)) + even + odd


def unpack(blob: bytes) -> bytes:
    if blob[:4] != MAGIC:
        raise ValueError("magic")
    n, even_n, odd_n = struct.unpack_from("<III", blob, 4)
    even_blob = blob[16 : 16 + even_n]
    odd_blob = blob[16 + even_n : 16 + even_n + odd_n]
    even = decode_stream(even_blob, (n + 1) // 2)
    odd = decode_stream(odd_blob, n // 2)
    transformed = bytearray(n)
    transformed[0::2] = even
    transformed[1::2] = odd
    return undelta2(bytes(transformed))


def main() -> None:
    if len(sys.argv) < 3:
        print("usage: delta_only.py pack|unpack SRC DST")
        sys.exit(2)
    cmd, src, dst = sys.argv[1], Path(sys.argv[2]), Path(sys.argv[3])
    raw = src.read_bytes()
    t0 = time.perf_counter()
    if cmd == "pack":
        out = pack(raw)
    elif cmd == "unpack":
        out = unpack(raw)
    else:
        sys.exit(2)
    t1 = time.perf_counter()
    dst.write_bytes(out)
    print(f"{cmd} {len(raw)} -> {len(out)} {(t1 - t0) * 1000:.1f} ms")


if __name__ == "__main__":
    main()
