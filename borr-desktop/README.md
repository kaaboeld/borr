# BORR crate

BORR packer and unpacker.

Full project description: root [`README.md`](../README.md).

## Build

From the repository root:

```sh
scripts/build.sh
```

Or the crate only:

```sh
cargo build --release --bin borr
```

The official `scripts/build.sh` also builds the desktop app `BORR.app`.

`package.sh` calls `scripts/build.sh`.

## Run

```sh
release/borr pack path
release/borr unpack archive.borr --key 'key'
release/borr --version
```

`pack` makes a new key and prints it once. Pass `--key` to use your own. `unpack` requires `--key`.

## Measurement

Size table: [`docs/BORR-METRICS.md`](docs/BORR-METRICS.md).

Manual text bench:

```sh
./bench-text.sh chunk
```
