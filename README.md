# Agora RU

Форум для русскоязычных жителей Греции и Кипра: посты с рейтингом, комментарии, статьи, профили пользователей и чат с вложениями.

Монорепозиторий: фронтенд на Nuxt 4 и бэкенд на Rust (actix-web) с PostgreSQL и MinIO.

## Возможности

- Лента постов: создание, лайки/дизлайки, пагинация, поиск.
- Комментарии к постам и статьям.
- Статьи с типами, звёздами, изображениями и Markdown-редактором.
- Профили пользователей: аватар, описание, поиск и фильтры.
- Чат: комнаты, участники, сообщения в реальном времени (WebSocket), вложения.
- Вход через Telegram.

## Технологии

- **Фронтенд:** [Nuxt 4](https://nuxt.com/) (Vue 3, TypeScript), [Nuxt UI](https://ui.nuxt.com/), Tailwind CSS, SCSS.
- **Бэкенд:** Rust, [actix-web 4](https://actix.rs/), `sqlx`, JWT, `actix-ws`, Telegram Login.
- **База данных:** PostgreSQL 16 (миграции применяются при старте бэкенда).
- **Хранилище:** MinIO (S3) — аватары, медиа статей, файлы чата.
- **Оркестрация:** Docker Compose.

## Структура

```
agora-ru/
├── frontend/                  # Nuxt 4
│   ├── pages/                 # страницы (главная, статьи, чат, пользователи, настройки)
│   ├── components/            # компоненты по доменам
│   ├── composables/           # useApi, useChat, useAuthUser и др.
│   ├── models/                # api-контракты и сущности
│   ├── plugins/               # auth, chat
│   ├── server/api/[...path].ts# проксирование /api/* в бэкенд
│   └── nuxt.config.ts
├── backend/
│   ├── src/handlers/          # HTTP-ручки
│   ├── src/db/                # SQL-запросы (sqlx)
│   ├── src/models/            # структуры запросов/ответов
│   ├── src/helpers/           # auth, S3, изображения, Telegram
│   ├── migrations/            # SQL-миграции
│   ├── config/config.toml
│   └── src/main.rs
├── docker-compose.yml
└── shared.env                 # публичные имена бакетов MinIO
```

## Запуск

### Docker Compose (рекомендуется)

Создайте корневой `.env` (он в `.gitignore`):

```dotenv
DB_NAME=agora
DB_USER=agora
DB_PASSWORD=change-me

MINIO_ROOT_USER=minioadmin
MINIO_ROOT_PASSWORD=change-me
S3_ACCESS_KEY=minioadmin
S3_SECRET_KEY=change-me
S3_REGION=us-east-1
S3_ENDPOINT=http://minio:9000
S3_PUBLIC_URL=http://localhost:9000

TELEGRAM_TOKEN=...
JWT_SECRET=...
COOKIE_SECURE=false
```

Затем:

```bash
docker compose up --build
```

| Сервис            | URL                          |
| ----------------- | ---------------------------- |
| Фронтенд          | http://localhost             |
| Бэкенд            | http://localhost:6080        |
| MinIO Console     | http://localhost:9001        |
| PostgreSQL        | `localhost:5432`             |

В dev-режиме изменения синхронизируются автоматически (`docker compose watch`): фронтенд перезапускается Nuxt, бэкенд собирается через `cargo watch`.

### Локально

**Фронтенд:**

```bash
cd frontend
npm install
npm run dev
```

**Бэкенд:**

```bash
cd backend
cargo run
```

Бэкенд читает корневой `.env` (см. `build.rs`). Для работы SQL-запросов с compile-time проверкой нужен запущенный PostgreSQL; при изменении схемы или запросов обновите кэш `backend/.sqlx` командой `cargo sqlx prepare`.

## API

Все ручки доступны по префиксу `/api`. Примеры:

| Метод  | Путь                       | Назначение                     |
| ------ | -------------------------- | ------------------------------ |
| POST   | `/api/auth/telegram`       | Вход через Telegram            |
| GET    | `/api/auth/me`             | Текущий пользователь           |
| GET    | `/api/post`                | Лента постов (пагинация)       |
| POST   | `/api/post`                | Создать пост                   |
| GET    | `/api/comments`            | Комментарии                    |
| GET    | `/api/articles`           | Список статей                  |
| GET    | `/api/listings`           | Барахолка: список объявлений   |
| POST   | `/api/listings`           | Создать объявление             |
| GET    | `/api/users`               | Список пользователей           |
| GET    | `/api/ws/chat`             | WebSocket чата                 |

Аутентификация: JWT в HttpOnly cookie `auth_token` (браузер) или заголовок `Authorization: Bearer <token>` (API-клиенты).

## Подключение к БД

```bash
docker compose exec postgres psql -U "$DB_USER" -d "$DB_NAME"
```
