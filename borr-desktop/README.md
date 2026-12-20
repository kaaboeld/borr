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
cargo build --release --bin borr-pack --bin borr-unpack
```

`package.sh` calls `scripts/build.sh`.

## Run

```sh
release/borr-pack path --key 'password'
release/borr-unpack archive.borr --key 'password'
release/borr-pack --version
```

`--key` is required.

## Measurement

Size table: [`docs/BORR-METRICS.md`](docs/BORR-METRICS.md).

Manual text bench:

```sh
./bench-text.sh chunk
```
