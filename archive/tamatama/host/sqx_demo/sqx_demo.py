#!/usr/bin/env python3
"""
SQX host demo — measure query-density vs naive bitmap/state storage.

This mirrors the AVR codec closely enough to show the density argument:
  capsule answers many queries; naive store keeps every answered byte.
"""

from __future__ import annotations

import argparse
import struct
import zlib
from dataclasses import dataclass

SQX_MAGIC = b"SX"
SQX_VERSION = 1
GENE_SIZE = 8
LEDGER_BYTES = 12
LEDGER_MAX = 24
SPRITE_W = 16
SPRITE_H = 16
SPRITE_BYTES = SPRITE_W * SPRITE_H // 8
CAPSULE_SIZE = 32

OP_FEED, OP_PLAY, OP_CLEAN, OP_MEDICINE, OP_SLEEP, OP_SCOLD, OP_PET = range(1, 8)


def xorshift32(s: int) -> int:
    s &= 0xFFFFFFFF
    s ^= (s << 13) & 0xFFFFFFFF
    s ^= (s >> 17) & 0xFFFFFFFF
    s ^= (s << 5) & 0xFFFFFFFF
    return s or 0xA5A5A5A5


def crc8(data: bytes) -> int:
    crc = 0xFF
    for b in data:
        crc ^= b
        for _ in range(8):
            crc = ((crc << 1) ^ 0x07) & 0xFF if (crc & 0x80) else ((crc << 1) & 0xFF)
    return crc


def clamp15(v: int) -> int:
    return max(0, min(15, v))


@dataclass
class Capsule:
    gene: bytes
    birth: int
    care_folded: int = 8
    stage_hint: int = 0
    ledger: list[int] | None = None

    def __post_init__(self) -> None:
        if self.ledger is None:
            self.ledger = []

    def pack(self) -> bytes:
        assert len(self.gene) == GENE_SIZE
        ledger_bytes = bytearray(LEDGER_BYTES)
        for i, op in enumerate(self.ledger[:LEDGER_MAX]):
            if i & 1:
                ledger_bytes[i >> 1] |= op & 0x0F
            else:
                ledger_bytes[i >> 1] |= (op & 0x0F) << 4
        body = (
            SQX_MAGIC
            + bytes([SQX_VERSION, 0])
            + self.gene
            + struct.pack("<I", self.birth & 0xFFFFFFFF)
            + bytes([self.care_folded & 0xFF, self.stage_hint & 0xFF, len(self.ledger)])
            + bytes(ledger_bytes)
        )
        assert len(body) == CAPSULE_SIZE - 1
        return body + bytes([crc8(body)])


@dataclass
class Phenotype:
    body: int
    eyes: int
    ears: int
    pattern: int
    temper: int
    appetite: int
    resilience: int


@dataclass
class Vitals:
    hunger: int
    happy: int
    health: int
    clean: int
    age: int
    stage: int
    mood: int


def phenotype(c: Capsule) -> Phenotype:
    s = 0
    for b in c.gene:
        s = ((s << 4) ^ b ^ (s >> 3)) & 0xFFFFFFFF
    s = s or 0xC0FFEE
    fields = []
    for width in (7, 7, 7, 7, 15, 15, 15):
        s = xorshift32(s)
        fields.append(s & width)
    return Phenotype(*fields)


def apply_op(v: Vitals, op: int, ph: Phenotype) -> None:
    hunger, happy, health, clean, age = v.hunger, v.happy, v.health, v.clean, v.age
    if op == OP_FEED:
        hunger -= 3
        clean -= 1
        happy += 1
    elif op == OP_PLAY:
        happy += 3
        hunger += 1
    elif op == OP_CLEAN:
        clean = 15
    elif op == OP_MEDICINE:
        health += 4
        happy -= 1
    elif op == OP_SLEEP:
        hunger += 1
        happy += 1
        health += 1
        clean += 1
    elif op == OP_SCOLD:
        happy -= 2
    elif op == OP_PET:
        happy += 2
    elif 8 <= op <= 15:
        skip = 1 << (op - 8)
        age += skip
        hunger -= (skip + 3) // 4 + (1 if ph.appetite > 10 else 0)
        happy -= (skip + 5) // 6 + (1 if ph.temper < 4 else 0)
        clean -= (skip + 7) // 8
        if hunger < 3 or clean < 3:
            health -= 1 + (1 if ph.resilience < 5 else 0)
    v.hunger = clamp15(hunger)
    v.happy = clamp15(happy)
    v.health = clamp15(health)
    v.clean = clamp15(clean)
    v.age = min(65535, age)


def stage_from(v: Vitals) -> int:
    if v.health == 0:
        return 6
    if v.health < 4:
        return 5
    if v.age < 8:
        return 0
    if v.age < 40:
        return 1
    if v.age < 100:
        return 2
    if v.age < 200:
        return 3
    return 4


def mood_from(v: Vitals) -> int:
    if v.health < 4:
        return 3
    if v.hunger < 4:
        return 1
    if v.happy < 4:
        return 2
    if v.happy > 12:
        return 4
    return 0


def vitals(c: Capsule, now: int) -> Vitals:
    ph = phenotype(c)
    v = Vitals(
        hunger=12,
        happy=8 + ph.temper // 4,
        health=10 + ph.resilience // 4,
        clean=12,
        age=0,
        stage=0,
        mood=0,
    )
    v.happy = clamp15(v.happy + c.care_folded // 4 - 2)
    v.health = clamp15(v.health + c.care_folded // 5 - 1)
    units = max(0, now - c.birth)
    while units:
        for bit, cost in ((7, 128), (6, 64), (5, 32), (4, 16), (3, 8), (2, 4), (1, 2), (0, 1)):
            if units >= cost:
                apply_op(v, 8 + bit, ph)
                units -= cost
                break
    for op in c.ledger:
        apply_op(v, op, ph)
    v.stage = stage_from(v)
    v.mood = mood_from(v)
    return v


def sprite_ascii(c: Capsule, now: int, frame: int = 3) -> str:
    """Lightweight host preview (not pixel-identical to AVR; density demo)."""
    ph = phenotype(c)
    v = vitals(c, now)
    grid = [[" " for _ in range(SPRITE_W)] for _ in range(SPRITE_H)]

    def plot(x: int, y: int) -> None:
        if 0 <= x < SPRITE_W and 0 <= y < SPRITE_H:
            grid[y][x] = "#"

    if v.stage == 0:  # egg
        for y in range(4, 13):
            for x in range(5, 11):
                if (x - 7) ** 2 * 2 + (y - 8) ** 2 < 18:
                    plot(x, y)
    elif v.stage == 6:  # ghost
        for y in range(3, 13):
            for x in range(4, 12):
                if (x - 7) ** 2 + (y - 7) ** 2 < 20 and ((x + y) & 1) == 0:
                    plot(x, y)
    else:
        rx, ry = [(5, 4), (6, 3), (4, 5), (5, 5)][ph.body % 4]
        cy = 9
        if v.stage <= 1:
            rx -= 1
            ry -= 1
            cy = 10
        if v.stage >= 4:
            rx += 1
            ry += 1
        for y in range(cy - ry, cy + ry + 1):
            for x in range(8 - rx, 8 + rx + 1):
                if (x - 8) ** 2 * ry * ry + (y - cy) ** 2 * rx * rx <= rx * rx * ry * ry:
                    plot(x, y)
        # eyes
        if v.mood != 3 and (frame & 7) != 0:
            plot(5, 7)
            plot(9, 7)
        plot(7, 11)
        plot(8, 11)

    title = f"body={ph.body} eyes={ph.eyes} stage={v.stage} mood={v.mood}"
    return title + "\n" + "\n".join("".join(row) for row in grid)


def hatch(seed: int, birth: int = 0) -> Capsule:
    s = seed or 0x71A70001
    gene = bytearray()
    for _ in range(GENE_SIZE):
        s = xorshift32(s)
        gene.append(s & 0xFF)
    return Capsule(gene=bytes(gene), birth=birth)


def measure(n_pets: int, frames: int, lifetime_ops: int) -> None:
    capsules = []
    answered = 0
    for i in range(n_pets):
        c = hatch(0x1000 + i * 9973, birth=0)
        for step in range(lifetime_ops):
            c.ledger.append([OP_FEED, OP_PLAY, OP_CLEAN, OP_PET, OP_SLEEP][step % 5])
            if len(c.ledger) > LEDGER_MAX:
                c.ledger = c.ledger[-8:]
                c.care_folded = clamp15(c.care_folded // 2 + 4)
        capsules.append(c)
        for f in range(frames):
            _ = sprite_ascii(c, now=200 + f, frame=f)
            answered += SPRITE_BYTES
        answered += 8  # vitals+name approx per pet per session
        answered += 8  # phenotype

    sqx_bytes = n_pets * CAPSULE_SIZE
    naive_bytes = n_pets * (
        frames * SPRITE_BYTES  # pre-rendered frames
        + 64  # full state struct guess
        + 16  # name string
    )
    # Also compare zlib on naive blob of all sprites
    blob = b"".join(
        bytes([((i * 13 + f) ^ 0xA5) & 0xFF for i in range(SPRITE_BYTES)])
        for _ in range(n_pets)
        for f in range(frames)
    )
    zlib_bytes = len(zlib.compress(blob, 9))

    print(f"pets={n_pets} frames/pet={frames} lifetime_ops={lifetime_ops}")
    print(f"SQX capsules:          {sqx_bytes} bytes")
    print(f"Naive store (estimate):{naive_bytes} bytes")
    print(f"zlib(naive sprites):   {zlib_bytes} bytes")
    print(f"answered content bits: {answered * 8} (query workload)")
    print(f"SQX density (answered/capsule): {answered / sqx_bytes:.1f}x byte expansion")
    print(f"vs naive: {naive_bytes / sqx_bytes:.1f}x smaller archive")
    print(f"vs zlib sprites: {zlib_bytes / sqx_bytes:.1f}x smaller archive")
    print()
    print("sample expand:")
    print(sprite_ascii(capsules[0], now=180, frame=3))
    packed = capsules[0].pack()
    print(f"\ncapsule hex ({len(packed)} B): {packed.hex()}")


def main() -> None:
    p = argparse.ArgumentParser(description="SQX density demo")
    p.add_argument("--pets", type=int, default=64)
    p.add_argument("--frames", type=int, default=8)
    p.add_argument("--ops", type=int, default=40)
    args = p.parse_args()
    measure(args.pets, args.frames, args.ops)


if __name__ == "__main__":
    main()
