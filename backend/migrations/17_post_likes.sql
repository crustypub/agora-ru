-- Рейтинг постов → только лайки в отдельной таблице.
-- Дизлайки и массивы UUID удаляются безвозвратно.

BEGIN;

CREATE TABLE IF NOT EXISTS post_likes (
    post_id    UUID NOT NULL REFERENCES posts(id) ON DELETE CASCADE,
    user_id    UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    created_at BIGINT NOT NULL DEFAULT unix_now(),
    PRIMARY KEY (post_id, user_id)
);

-- Перенос лайков; JOIN users отсекает id уже удалённых пользователей
INSERT INTO post_likes (post_id, user_id)
SELECT p.id, u.user_id
FROM posts p
CROSS JOIN LATERAL unnest(p.rating_plus) AS u(user_id)
JOIN users us ON us.id = u.user_id
ON CONFLICT DO NOTHING;

DROP TRIGGER IF EXISTS trg_enforce_unique_rating_arrays ON posts;

DROP FUNCTION IF EXISTS enforce_unique_rating_arrays();
DROP FUNCTION IF EXISTS array_unique_uuid(UUID[]);

ALTER TABLE posts DROP COLUMN rating_plus, DROP COLUMN rating_minus;

COMMIT;
