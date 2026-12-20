# Changelog

Все заметные изменения BORR записываются в этот файл.

Формат следует [Keep a Changelog](https://keepachangelog.com/ru/1.1.0/).
Версии следуют [Semantic Versioning](https://semver.org/lang/ru/).

Источник номера версии: [`VERSION`](VERSION). Тот же номер пишется в
`borr-desktop/Cargo.toml`.

## [Unreleased]

### Changed

- Корень репозитория описывает BORR. Игра TamaTama, опыты и снятые иллюстрации сайта лежат в `archive/`.
- Сборка бинарников идёт через `scripts/build.sh`. Релиз собирает `scripts/release.sh`.
- Сайт вынесен в отдельный репозиторий `borr-site` для публикации на Vercel.

## [0.1.0] - 2026-12-20

### Added

- Упаковщик `borr-pack` и распаковщик `borr-unpack`. Ключ обязателен.
- Сайт: главная, документация и локальное приложение.
- Фавикон с головой капибары.
