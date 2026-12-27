# BORR

BORR seals a file or a folder into one archive. The key is required to pack and to open.

## What BORR does

Exact mode is the default. The file you open is the file you packed. Meaning mode is optional: it keeps the sense of text and rebuilds the rest, so the wording and the picture bytes may change.

ZIP and 7-zip store the bytes. They can pack a folder with no password, and anyone who gets that archive can open it. BORR always seals the archive. Without the key the archive is worthless.

The size win is Meaning mode, plus audio. On the published set below, BORR writes 3.37 MB where 7-zip writes 11.32 MB and ZIP writes 12.06 MB. Exact mode is lossless and returns the original bytes. The table is Meaning mode, except audio, which stays unchanged.

## Comparison

Each file is packed on its own. Sizes are MB.

| content | source | BORR | 7-zip | ZIP | BORR vs source |
|---|---:|---:|---:|---:|---:|
| text | 2.10 | 0.15 | 0.62 | 0.79 | 14× |
| picture | 0.61 | 0.06 | 0.61 | 0.61 | 10× |
| audio | 2.61 | 0.69 | 0.87 | 1.44 | 3.8× |
| video | 9.84 | 2.43 | 9.23 | 9.22 | 4.0× |
| total | 15.15 | 3.37 | 11.32 | 12.06 | 4.5× |

Text is 2 MiB of the Silesia corpus. The picture is PNG. Audio is WAV. Video is MP4 packed with `--video 5`. Text comes back with the meaning and about a sixth of the words. The picture and the video come back re-encoded. Audio comes back byte-identical. 7-zip and ZIP are lossless. Full figures: [`borr-desktop/docs/BORR-METRICS.md`](borr-desktop/docs/BORR-METRICS.md).

## Privacy and the key

BORR does not know what you store. There is no back door. Nobody else gets the content.

The key is mandatory. BORR cannot pack without a key and cannot open without a key. You hand the key to your recipient. They unpack the archive. Without the key, the archive is worthless.

The sealed file uses AES-256-CTR and HMAC-SHA256. The key is derived from the password with PBKDF2-HMAC-SHA256.

## The passage

The core is named after Dante. Each layer keeps a different part of the archive.

- **Styx** is the meaning capsule. It holds the rule that restores the content.
- **Charon** carries the stream across Styx. The tokens are the fare.
- **Dante** is the main packing pass.
- **Virgil** leads the significant layout.
- **Beatrice** keeps the residual layout.
- **Minos** judges the stream at the entrance.
- **Canto** finds a repeated span.
- **Terza Rima** finds a repeat by coordinate.
- **Purgatorio** packs the leftover.
- **Paradiso** normalizes the residual.
- **Inferno** mixes the weights. The circles of canon run from Limbo to Violence.
- **Malebolge** gathers the words of the text into a dictionary.

## Build

Rust is required. The desktop app also needs Swift.

```sh
scripts/build.sh
```

The script builds the CLI binary `borr` and the desktop app `BORR.app`, then places them in `borr-desktop/release/`.

## Command line

One program does the work. `borr pack` packs. `borr unpack` unpacks.

### Pack

```sh
borr pack <path> [--key <password>] [--out file.borr] [--video original|1-9] [--text exact|meaning]
```

Without `--key`, BORR makes a new random key and prints it once, after packing. It does not keep the key. With `--key`, BORR uses your own. The path may be a file or a folder. If you omit `--out`, BORR writes `<name>.borr` next to the source. The packer writes only the archive.

```sh
borr pack ./notes
borr pack ./notes --key "your-key"
borr pack ./notes --key "your-key" --out ./notes.borr
```

### Unpack

```sh
borr unpack <file.borr> --key <password> [--out folder]
```

`--key` is required. If you omit `--out`, BORR writes a folder named `<archive-stem>-unpacked` next to the archive. The unpacker always writes `unpack.log` in that folder.

```sh
borr unpack ./notes.borr --key "your-key"
borr unpack ./notes.borr --key "your-key" --out ./restored
```

### Help and flags

```sh
borr --help
borr pack --help
borr unpack --help
```

Flags may be written as `--key value` or `--key=value`, and the same for `--out`, `--video`, and `--text`. `--video original` keeps the source video and is the default. `--video 1` to `--video 9` re-encodes it. `--text exact` keeps the original bytes and is the default. `--text meaning` compresses the meaning of text. An empty key is rejected. A wrong key does not open the archive.

### Result and limits

- A successful pack prints the archive path and size.
- A successful unpack prints the output folder, the log path, and the restored files.
- Exit code 0 means success. Exit code 1 means the run failed. Exit code 2 means the command line was incomplete.
- A run stops after one hour.
