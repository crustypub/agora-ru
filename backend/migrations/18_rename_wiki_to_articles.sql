ALTER TABLE wiki_types RENAME TO article_types;
ALTER TABLE wiki_articles RENAME TO articles;
ALTER TABLE wiki_stars RENAME TO article_stars;

ALTER TABLE articles RENAME COLUMN wiki_type_id TO article_type_id;
ALTER TABLE article_stars RENAME COLUMN wiki_id TO article_id;

UPDATE comments SET entity_type = 'article' WHERE entity_type = 'wiki';
ALTER TABLE comments DROP CONSTRAINT chk_entity_type;
ALTER TABLE comments ADD CONSTRAINT chk_entity_type CHECK (entity_type IN ('post', 'article'));

DROP TRIGGER trg_update_wiki_stars_count ON article_stars;
DROP FUNCTION update_wiki_stars_count();

CREATE OR REPLACE FUNCTION update_article_stars_count()
RETURNS TRIGGER AS $$
BEGIN
    IF TG_OP = 'INSERT' THEN
        UPDATE articles SET stars_count = stars_count + 1 WHERE id = NEW.article_id;
    ELSIF TG_OP = 'DELETE' THEN
        UPDATE articles SET stars_count = stars_count - 1 WHERE id = OLD.article_id;
    END IF;
    RETURN NULL;
END;
$$ LANGUAGE plpgsql;

CREATE TRIGGER trg_update_article_stars_count
    AFTER INSERT OR DELETE ON article_stars
    FOR EACH ROW
    EXECUTE FUNCTION update_article_stars_count();

CREATE OR REPLACE FUNCTION update_post_comments_count()
RETURNS TRIGGER AS $$
BEGIN
    IF TG_OP = 'INSERT' THEN
        IF NEW.entity_type = 'post' THEN
            UPDATE posts    SET comments_count = comments_count + 1 WHERE id = NEW.entity_id;
        ELSIF NEW.entity_type = 'article' THEN
            UPDATE articles SET comment_count  = comment_count  + 1 WHERE id = NEW.entity_id;
        END IF;
    ELSIF TG_OP = 'DELETE' THEN
        IF OLD.entity_type = 'post' THEN
            UPDATE posts    SET comments_count = comments_count - 1 WHERE id = OLD.entity_id;
        ELSIF OLD.entity_type = 'article' THEN
            UPDATE articles SET comment_count  = comment_count  - 1 WHERE id = OLD.entity_id;
        END IF;
    END IF;
    RETURN NULL;
END;
$$ LANGUAGE plpgsql;
