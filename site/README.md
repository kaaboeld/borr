# BORR site

Лендинг, документация и локальное приложение BORR.

Версия сайта совпадает с корневым [`VERSION`](../VERSION).

## Запуск

Сначала соберите бинарники из корня репозитория:

```sh
scripts/build.sh
```

Потом:

```sh
cd site
npm install
npm run dev
```

Приложение на `/app` вызывает `../borr-desktop/release/borr-pack` и `borr-unpack`.

## Страницы

- `/` — главная
- `/docs` — документация
- `/app` — пакер и анпакер

Сохранённый фон прохода лежит в `saved/passage/world.jpg` и на страницы не выводится.
