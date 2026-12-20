# SQX — Seed-Query Expansion

## Problem

Arduboy FX-C gives ~29 KB of program flash, ~1.5 KB free RAM after the
frame buffer, 1 KB EEPROM, and a 4 KB FX save page. A Tamagotchi-like world
wants many unique creatures, long care histories, and many visual states.
Storing sprites and full structs does not fit.

Classical codecs (LZ, Huffman, ANS) compress *a given byte string*. They do
not create information; they remove redundancy that is already in the blob.
If the blob is not present yet, there is nothing to compress.

## Idea

**SQX stores a seed, not a payload.** Decoding is not `inflate(blob)`, but:

```
answer = expand(capsule, query)
```

The shared generator family *is* the codebook. The capsule is a tiny oracle
that answers many queries. Density comes from agreement between encoder and
decoder about the generative model, not from Shannon coding of pixels.

This is domain-coupled generative coding. On arbitrary random data it will
lose to LZ. On Tamagotchi-shaped worlds (rules + genes + sparse events) it
packs far more *usable content* per byte than storing rasters or full state.

## Capsule layout (32 bytes)

| Offset | Size | Field        | Meaning                                      |
|--------|------|--------------|----------------------------------------------|
| 0      | 2    | magic        | `0x53 0x58` (`SX`)                           |
| 2      | 1    | version      | codec version                                |
| 3      | 1    | flags        | mute, reserved                               |
| 4      | 8    | gene[8]      | identity seed for phenotype + personality    |
| 12     | 4    | birth_tick   | device tick at hatch (seconds / 8)           |
| 16     | 1    | care_folded  | folded care quality after ledger compaction  |
| 17     | 1    | stage_hint   | last known life stage (cache, re-derivable)  |
| 18     | 1    | ledger_len   | number of valid nibble-events (0..24)        |
| 19     | 12   | ledger[12]   | bit-packed care opcodes (2 per byte)         |
| 31     | 1    | crc8         | integrity over bytes 0..30                   |

Total: **32 bytes** per living pet archive.

## Queries

| Query            | Returns                                              |
|------------------|------------------------------------------------------|
| `PHENOTYPE`      | body/eye/ear/pattern/personality weights             |
| `SPRITE`         | 16×16 or 32×24 1-bpp frame for stage+mood+anim       |
| `VITALS`         | hunger, happy, health, clean (0..15 each)            |
| `STAGE`          | egg → baby → child → teen → adult → sick → ghost     |
| `NAME_GLYPHS`    | 4 glyph ids derived from gene (no string table)      |

Callers never materialize a "full game state blob" into RAM unless they want
to. They ask for the facet they need for the current frame.

## Ledger opcodes (4-bit)

| Code | Name     | Effect (on replay)              |
|------|----------|---------------------------------|
| 0    | NOP      | ignore                          |
| 1    | FEED     | hunger −3, clean −1             |
| 2    | PLAY     | happy +3, hunger +1             |
| 3    | CLEAN    | clean → 15                      |
| 4    | MEDICINE | health +4, happy −1             |
| 5    | SLEEP    | all vitals +1 (cap 15)          |
| 6    | SCOLD    | happy −2, care bias −1          |
| 7    | PET      | happy +2                        |
| 8..15| TIME_SKIP| age forward `1 << (code-8)` units |

When the ledger fills, **fold**: replay into vitals, pack a compact care
score into `care_folded`, keep the newest 8 events, clear the rest. History
is lossily summarized, phenotype identity is not.

## Expansion pipeline

```
gene ──► xorshift32 stream ──► phenotype parameters
                                     │
birth_tick + now ──► age ────────────┼──► stage
                                     │
ledger replay + decay ───────────────┴──► vitals / mood
                                     │
phenotype + stage + mood + frame ───► procedural 1-bpp sprite
```

## Why this fits FX-C

- Save footprint: 32 B capsule (+ tiny header) inside the 4 KB FX save page →
  room for many generations / archives.
- RAM: expand one sprite (~48 B) and one vitals nibble-pack per frame.
- Flash: generator code replaces sprite atlases.
- Uniqueness: 2^64 gene space → effectively endless custom creatures without
  storing art.

## Honesty bound

SQX does **not** beat information theory on arbitrary data. It relocates
information into a shared procedural prior. The win is measured as:

```
content_bits_answered_by_queries / capsule_bits
```

for a fixed query workload (sprites, vitals, names, stages over a lifetime).
See `host/sqx_demo` for a measurable ratio against a naive bitmap+struct store.

Version 2 replaces the absolute opcode ledger with a residual against this
prior, then re-centers that residual. See [SQX-RPN.md](SQX-RPN.md).
