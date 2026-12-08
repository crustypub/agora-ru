CREATE TABLE IF NOT EXISTS listings (
    id          UUID         PRIMARY KEY DEFAULT gen_random_uuid(),
    title       VARCHAR(100) NOT NULL,
    description TEXT         NOT NULL,
    images      TEXT[]       NOT NULL CHECK (cardinality(images) BETWEEN 1 AND 3),
    created_by  UUID         NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    created_at  BIGINT       NOT NULL DEFAULT unix_now(),
    updated_at  BIGINT       NOT NULL DEFAULT unix_now()
);

CREATE INDEX IF NOT EXISTS idx_listings_created_at ON listings(created_at DESC);

CREATE TRIGGER update_listings_updated_at
    BEFORE UPDATE ON listings
    FOR EACH ROW
    EXECUTE FUNCTION update_updated_at_column();
