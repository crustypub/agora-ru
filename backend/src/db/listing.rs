use sqlx::PgPool;
use uuid::Uuid;
use crate::models::listing::ListingListItem;

pub async fn get_listings_paginated(
    pool: &PgPool,
    limit: i64,
    offset: i64,
) -> Result<(Vec<ListingListItem>, i64), sqlx::Error> {
    let listings = sqlx::query_as::<_, ListingListItem>(
        r#"
        SELECT
            l.id,
            l.title,
            l.description,
            l.price,
            l.images,
            l.created_at,
            l.updated_at,
            json_build_object(
                'id',         u.id,
                'username',   u.username,
                'first_name', u.first_name,
                'last_name',  u.last_name,
                'avatar_url', u.avatar_url
            ) AS created_by
        FROM listings l
        JOIN users u ON u.id = l.created_by
        ORDER BY l.created_at DESC
        LIMIT $1 OFFSET $2
        "#,
    )
    .bind(limit)
    .bind(offset)
    .fetch_all(pool)
    .await?;

    let count = sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM listings")
        .fetch_one(pool)
        .await?;

    Ok((listings, count))
}

pub async fn create_listing(
    pool: &PgPool,
    author_id: Uuid,
    title: &str,
    description: &str,
    price: i32,
    images: &[String],
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar::<_, Uuid>(
        "INSERT INTO listings (title, description, price, images, created_by) VALUES ($1, $2, $3, $4, $5) RETURNING id",
    )
    .bind(title)
    .bind(description)
    .bind(price)
    .bind(images)
    .bind(author_id)
    .fetch_one(pool)
    .await
}

pub async fn update_listing(
    pool: &PgPool,
    id: Uuid,
    author_id: Uuid,
    title: &str,
    description: &str,
    price: i32,
    images: &[String],
) -> Result<Option<Vec<String>>, sqlx::Error> {
    sqlx::query_scalar::<_, Vec<String>>(
        r#"
        WITH old AS (SELECT images FROM listings WHERE id = $1 AND created_by = $2)
        UPDATE listings
        SET title = $3, description = $4, price = $5, images = $6
        WHERE id = $1 AND created_by = $2
        RETURNING (SELECT images FROM old)
        "#,
    )
    .bind(id)
    .bind(author_id)
    .bind(title)
    .bind(description)
    .bind(price)
    .bind(images)
    .fetch_optional(pool)
    .await
}

pub async fn delete_listing(
    pool: &PgPool,
    id: Uuid,
    author_id: Uuid,
) -> Result<Option<Vec<String>>, sqlx::Error> {
    sqlx::query_scalar::<_, Vec<String>>(
        "DELETE FROM listings WHERE id = $1 AND created_by = $2 RETURNING images",
    )
    .bind(id)
    .bind(author_id)
    .fetch_optional(pool)
    .await
}
