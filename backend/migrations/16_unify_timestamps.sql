-- Унификация временных меток: все прикладные *_at — BIGINT unix-секунды UTC.
-- Чат (5 таблиц) переводится с TIMESTAMPTZ на BIGINT, дефолты всех таблиц
-- сводятся к unix_now(), триггеры updated_at — к тому же источнику времени.

BEGIN;

-- Единый источник времени для DEFAULT и триггеров
CREATE OR REPLACE FUNCTION unix_now() RETURNS BIGINT
LANGUAGE sql STABLE AS $$
    SELECT EXTRACT(EPOCH FROM now())::BIGINT
$$;

-- ─── Чат: TIMESTAMPTZ → BIGINT ─────────────────────────────────────────────

ALTER TABLE rooms
    ALTER COLUMN created_at DROP DEFAULT,
    ALTER COLUMN created_at TYPE BIGINT USING EXTRACT(EPOCH FROM created_at)::BIGINT,
    ALTER COLUMN created_at SET DEFAULT unix_now(),
    ALTER COLUMN updated_at DROP DEFAULT,
    ALTER COLUMN updated_at TYPE BIGINT USING EXTRACT(EPOCH FROM updated_at)::BIGINT,
    ALTER COLUMN updated_at SET DEFAULT unix_now();

ALTER TABLE room_members
    ALTER COLUMN joined_at    DROP DEFAULT,
    ALTER COLUMN joined_at    TYPE BIGINT USING EXTRACT(EPOCH FROM joined_at)::BIGINT,
    ALTER COLUMN joined_at    SET DEFAULT unix_now(),
    ALTER COLUMN last_read_at DROP DEFAULT,
    ALTER COLUMN last_read_at TYPE BIGINT USING EXTRACT(EPOCH FROM last_read_at)::BIGINT,
    ALTER COLUMN last_read_at SET DEFAULT unix_now();

-- Порядковый номер сообщения: секундной точности created_at недостаточно,
-- чтобы стабильно сортировать сообщения, отправленные в одну секунду.
-- Заполняем до конвертации, пока created_at ещё хранит микросекунды.
ALTER TABLE messages ADD COLUMN seq BIGINT;

WITH ordered AS (
    SELECT id, row_number() OVER (ORDER BY created_at, id) AS rn
    FROM messages
)
UPDATE messages m SET seq = o.rn FROM ordered o WHERE m.id = o.id;

CREATE SEQUENCE messages_seq_seq OWNED BY messages.seq;
ALTER TABLE messages ALTER COLUMN seq SET DEFAULT nextval('messages_seq_seq');
ALTER TABLE messages ALTER COLUMN seq SET NOT NULL;
SELECT setval('messages_seq_seq', COALESCE((SELECT MAX(seq) FROM messages), 0) + 1, false);

ALTER TABLE messages
    ALTER COLUMN created_at DROP DEFAULT,
    ALTER COLUMN created_at TYPE BIGINT USING EXTRACT(EPOCH FROM created_at)::BIGINT,
    ALTER COLUMN created_at SET DEFAULT unix_now(),
    ALTER COLUMN deleted_at TYPE BIGINT USING EXTRACT(EPOCH FROM deleted_at)::BIGINT;

ALTER TABLE deleted_messages
    ALTER COLUMN deleted_at DROP DEFAULT,
    ALTER COLUMN deleted_at TYPE BIGINT USING EXTRACT(EPOCH FROM deleted_at)::BIGINT,
    ALTER COLUMN deleted_at SET DEFAULT unix_now();

ALTER TABLE message_attachments
    ALTER COLUMN created_at DROP DEFAULT,
    ALTER COLUMN created_at TYPE BIGINT USING EXTRACT(EPOCH FROM created_at)::BIGINT,
    ALTER COLUMN created_at SET DEFAULT unix_now();

DROP INDEX IF EXISTS idx_messages_room_created;
CREATE INDEX idx_messages_room_created ON messages(room_id, created_at DESC, seq DESC);

-- ─── Уже BIGINT-колонки: единые дефолты ────────────────────────────────────

ALTER TABLE users         ALTER COLUMN created_at SET DEFAULT unix_now(),
                          ALTER COLUMN updated_at SET DEFAULT unix_now();
ALTER TABLE posts         ALTER COLUMN created_at SET DEFAULT unix_now(),
                          ALTER COLUMN updated_at SET DEFAULT unix_now();
ALTER TABLE comments      ALTER COLUMN created_at SET DEFAULT unix_now(),
                          ALTER COLUMN updated_at SET DEFAULT unix_now();
ALTER TABLE wiki_types    ALTER COLUMN created_at SET DEFAULT unix_now(),
                          ALTER COLUMN updated_at SET DEFAULT unix_now();
ALTER TABLE wiki_articles ALTER COLUMN created_at SET DEFAULT unix_now(),
                          ALTER COLUMN updated_at SET DEFAULT unix_now();
ALTER TABLE wiki_stars    ALTER COLUMN created_at SET DEFAULT unix_now(),
                          ALTER COLUMN updated_at SET DEFAULT unix_now();
ALTER TABLE auth_tokens   ALTER COLUMN created_at SET DEFAULT unix_now();

-- ─── Триггеры updated_at: тот же источник времени ──────────────────────────

CREATE OR REPLACE FUNCTION update_updated_at_column() RETURNS TRIGGER AS $$
BEGIN
    NEW.updated_at = unix_now();
    RETURN NEW;
END;
$$ LANGUAGE plpgsql;

CREATE OR REPLACE FUNCTION trigger_set_timestamp_bi() RETURNS TRIGGER AS $$
BEGIN
    NEW.updated_at = unix_now();
    RETURN NEW;
END;
$$ LANGUAGE plpgsql;

COMMIT;
