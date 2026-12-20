# BORR

BORR хранит смысл файла и пишет один запечатанный архив `.borr`.
Ключ обязателен: без ключа архив нельзя ни собрать, ни открыть.

Текущая версия: [`VERSION`](VERSION). История изменений: [`CHANGELOG.md`](CHANGELOG.md).

Сайт: [creacl.co](https://creacl.co).
Репозиторий сайта: [github.com/kaaboeld/borr-site](https://github.com/kaaboeld/borr-site).

## Структура

```text
VERSION                 номер версии X.Y.Z
CHANGELOG.md            история релизов
scripts/build.sh        сборка borr-pack и borr-unpack
scripts/release.sh      git-релиз: версия, changelog, тег, dist/
borr-desktop/           крейт упаковщика и распаковщика
borr-desktop/src/       исходники ядра
borr-desktop/release/   собранные бинарники для CLI
borr-desktop/docs/BORR-METRICS.md
                        таблица размеров
tools/styx.py           Стикс, постоянный слой ядра
archive/                снятые части проекта, в сборку не входят
```

Локально рядом лежит сайт:

```text
Work/expo/borr/
  borr/                 этот проект
  site/                 отдельный репозиторий лендинга
```

Стикс не отключается. Новые слои упаковки получают следующее свободное имя из «Божественной комедии».

## Сборка

Нужны Rust и Node.js.

```sh
scripts/build.sh
```

Скрипт собирает release-бинарники и кладёт их в `borr-desktop/release/`.
Если рядом лежит папка `../site/`, те же файлы копируются в `../site/bin/`.

Проверка версии:

```sh
borr-desktop/release/borr-pack --version
borr-desktop/release/borr-unpack --version
```

## Командная строка

`--key` обязателен.

```sh
borr-desktop/release/borr-pack путь/к/файлу --key 'пароль'
borr-desktop/release/borr-unpack файл.borr --key 'пароль'
```

Упаковщик пишет только архив. Распаковщик пишет файлы и `unpack.log`.
Прогон останавливается через один час.

## Сайт

Сайт вынесен в отдельный репозиторий, чтобы его можно было опубликовать на Vercel.

```sh
cd ../site
npm install
npm run dev
```

Подробности: [`../site/README.md`](../site/README.md).

## Версии и релизы

Версия архиватора одна. Её держат `VERSION` и `borr-desktop/Cargo.toml`.

Перед первым релизом нужен git-репозиторий и чистый коммит.

```sh
git init
git add .
git commit -m "Initial BORR tree"
```

Черновик следующего номера:

```sh
scripts/release.sh patch --dry-run
```

Релиз:

```sh
scripts/release.sh patch
scripts/release.sh minor
scripts/release.sh major
scripts/release.sh 1.0.0
```

`scripts/release.sh`:

1. поднимает версию
2. переносит `[Unreleased]` в новую секцию `CHANGELOG.md` и дописывает коммиты с прошлого тега
3. собирает бинарники
4. создаёт коммит `Release X.Y.Z` и тег `vX.Y.Z`
5. кладёт архив и `SHA256SUMS` в `dist/`

Дополнительно:

```sh
scripts/release.sh patch --push      # отправить коммит и тег
scripts/release.sh patch --github    # создать GitHub Release через gh
```

Пока в `CHANGELOG.md` есть секция `[Unreleased]`, туда пишут изменения до следующего релиза.

## Замер размеров

Таблица живёт в [`borr-desktop/docs/BORR-METRICS.md`](borr-desktop/docs/BORR-METRICS.md).
Официальный мегабайт: байты / 1 000 000.

## Архив

Старая игра, опыты и снятые иллюстрации описаны в [`archive/README.md`](archive/README.md).
