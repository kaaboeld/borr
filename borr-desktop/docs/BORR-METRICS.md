# Comparison

| content type | source size | BORR result | 7-zip | ZIP |
|---|---:|---:|---:|---:|
| text | 2.10 MB | 0.15 MB | 0.62 MB | 0.79 MB |
| picture | 0.61 MB | 0.06 MB | 0.61 MB | 0.61 MB |
| audio | 2.61 MB | 0.69 MB | 0.87 MB | 1.44 MB |
| video | 9.84 MB | 9.23 MB | 9.23 MB | 9.22 MB |
| total | 15.15 MB | 10.13 MB | 11.32 MB | 12.06 MB |

- Text is split into sentences, then each sentence becomes slots.
- Slots are stored as binary codes with a compressed dictionary.
- The key is a seed for a generator that keeps meaning, not words.
- Text restore keeps the meaning. The wording may change.
- Picture restores a file of the same format. The bytes may differ.
- Audio and this video stay byte-identical.
- Combined archive excludes per-file overhead. Sizes are MB, bytes / 1 000 000, rounded.
- Video is file_example_MP4_1280_10MG.mp4. Sealed BORR archive is 9227641 bytes. Stored member is 9227432 bytes. Rounded size is 9.23 MB.

---

# Site

# BORR

A procedural archiver with Dante notation.

---

## Comparison

| source size | BORR | 7-zip | ZIP |
|---|---:|---:|---:|
| 15.15 MB | 10.13 MB | 11.32 MB | 12.06 MB |

---

## How it works

- Text is split into sentences, then each sentence becomes slots.
- Slots are stored as binary codes with a compressed dictionary.
- The key is a seed for a generator that keeps meaning, not words.
- Text restore keeps the meaning. The wording may change.
- Picture restores a file of the same format. The bytes may differ.
- Audio and this video stay byte-identical.

---

## Result

BORR compresses meaning, not data.
