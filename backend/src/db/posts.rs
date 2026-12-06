use sqlx::PgPool;
use uuid::Uuid;
use crate::models::post::{CreatePost, Post};

pub async fn get_posts_paginated(
    pool: &PgPool,
    limit: i64,
    offset: i64,
    user_id: Option<Uuid>,
) -> Result<(Vec<Post>, i64), sqlx::Error> {
    // shortcut: COUNT/EXISTS на каждый пост; при росте ленты — likes_count с триггером.
    let posts = sqlx::query_as::<_, Post>(
        r#"
        SELECT
            p.id, p.title, p.content,
            (SELECT COUNT(*) FROM post_likes pl WHERE pl.post_id = p.id) AS likes_count,
            EXISTS (
                SELECT 1 FROM post_likes pl
                WHERE pl.post_id = p.id AND pl.user_id = $3
            ) AS is_liked,
            p.comments_count,
            p.created_at, p.updated_at,
            json_build_object(
                'id', u.id,
                'username', u.username,
                'first_name', u.first_name,
                'last_name', u.last_name,
                'avatar_url', u.avatar_url
            ) as author
        FROM posts p
        JOIN users u ON p.author = u.id
        ORDER BY p.created_at DESC
        LIMIT $1 OFFSET $2
        "#,
    )
    .bind(limit)
    .bind(offset)
    .bind(user_id)
    .fetch_all(pool)
    .await?;

    let count = sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM posts")
        .fetch_one(pool)
        .await?;

    Ok((posts, count))
}

pub async fn create_post(
    pool: &PgPool,
    author_id: Uuid,
    title: &str,
    content: &str,
) -> Result<CreatePost, sqlx::Error> {
    sqlx::query_as::<_, CreatePost>(
        r#"
        INSERT INTO posts (author, title, content)
        VALUES ($1, $2, $3)
        RETURNING
            id,
            author,
            title,
            content,
            comments_count,
            created_at,
            updated_at
        "#,
    )
    .bind(author_id)
    .bind(title)
    .bind(content)
    .fetch_one(pool)
    .await
}

pub async fn add_post_like(
    pool: &PgPool,
    post_id: Uuid,
    user_id: Uuid,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO post_likes (post_id, user_id) VALUES ($1, $2) ON CONFLICT DO NOTHING",
    )
    .bind(post_id)
    .bind(user_id)
    .execute(pool)
    .await?;

    Ok(())
}

pub async fn remove_post_like(
    pool: &PgPool,
    post_id: Uuid,
    user_id: Uuid,
) -> Result<(), sqlx::Error> {
    sqlx::query("DELETE FROM post_likes WHERE post_id = $1 AND user_id = $2")
        .bind(post_id)
        .bind(user_id)
        .execute(pool)
        .await?;

    Ok(())
}
