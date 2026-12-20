# Comparison

| content type | source size | BORR result | 7-zip | ZIP |
|---|---:|---:|---:|---:|
| text | 2.10 MB | 0.19 MB | 0.62 MB | 0.79 MB |
| picture | 0.61 MB | 0.6 KB | not run | not run |
| audio | 2.61 MB | 1.6 KB | not run | not run |
| video | 2.10 MB | 0.14 KB | not run | not run |

- Text is split into sentences, then each sentence becomes slots.
- Slots are stored as binary codes with a compressed dictionary.
- The key is a seed for a generator that keeps meaning, not words.
- Picture, audio, and video use the same principle: objects, events, and relations become binary codes.
- Picture, audio, and video are not yet benchmarked against 7-zip or ZIP.

---

# Site

# BORR

A procedural archiver with Dante notation.

---

## Comparison

| source size | BORR | 7-zip | ZIP |
|---|---:|---:|---:|
| 2.10 MB | 0.19 MB | 0.62 MB | 0.79 MB |

---

## How it works

- Text is split into sentences, then each sentence becomes slots.
- Slots are stored as binary codes with a compressed dictionary.
- The key is a seed for a generator that keeps meaning, not words.
- Picture, audio, and video use the same principle: objects, events, and relations become binary codes.
- Picture, audio, and video are not yet benchmarked against 7-zip or ZIP.

---

## Result

BORR compresses meaning, not data.

