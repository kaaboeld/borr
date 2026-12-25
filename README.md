# BORR

BORR keeps the meaning of a file and writes one sealed archive. The key is required to pack and to open.

## What BORR does

BORR is a procedural archiver. It stores what the content means, then seals the archive. A text file of 2.10 MB becomes 0.15 MB. On the same text, 7-zip writes 0.62 MB and ZIP writes 0.79 MB.

Text restore keeps the meaning. The wording may change. On the combined set of text, PNG, WAV, and MP4, the archive is 3.37 MB from 15.15 MB. 7-zip writes 11.32 MB and ZIP writes 12.06 MB. Image and video restore a file of the same format. Audio stays byte-identical.

## Privacy and the key

BORR does not know what you store. There is no back door. Nobody else gets the content.

The key is mandatory. BORR cannot pack without a key and cannot open without a key. You hand the key to your recipient. They unpack the archive. Without the key, the archive is worthless.

The sealed file uses AES-256-CTR and HMAC-SHA256. The key is derived from the password with PBKDF2-HMAC-SHA256.

## The passage

The core is named after Dante. Each layer keeps a different part of the meaning.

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
borr pack <path> [--key <password>] [--out file.borr]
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

Flags may be written as `--key value` or `--key=value`, and the same for `--out`, `--video`, and `--text`. `--video original` keeps the source video. `--video 1` to `--video 9` re-encodes it. `--text progressive` compresses the meaning of text and is the default. `--text asis` keeps the text as packed. An empty key is rejected. A wrong key does not open the archive.

### Result and limits

- A successful pack prints the archive path and size.
- A successful unpack prints the output folder, the log path, and the restored files.
- Exit code 0 means success. Exit code 1 means the run failed. Exit code 2 means the command line was incomplete.
- A run stops after one hour.
