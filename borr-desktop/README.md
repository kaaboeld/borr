# BORR crate

Упаковщик и распаковщик BORR.

Полное описание проекта, версии и релизов: корневой [`README.md`](../README.md).

## Сборка

Из корня репозитория:

```sh
scripts/build.sh
```

Или только крейт:

```sh
cargo build --release --bin borr-pack --bin borr-unpack
```

`package.sh` вызывает `scripts/build.sh`.

## Запуск

```sh
release/borr-pack путь --key 'пароль'
release/borr-unpack архив.borr --key 'пароль'
release/borr-pack --version
```

`--key` обязателен.

## Замер

Таблица размеров: [`docs/BORR-METRICS.md`](docs/BORR-METRICS.md).

Ручной текстовый бенч:

```sh
./bench-text.sh chunk
```
