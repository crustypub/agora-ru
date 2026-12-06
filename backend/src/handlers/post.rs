use actix_web::{get, post, web, HttpResponse, Responder};
use validator::Validate;

use crate::{
    db::posts::{add_post_like, create_post as db_create_post, get_posts_paginated, remove_post_like},
    helpers::api::{AuthenticatedUser, MaybeAuthenticatedUser},
    models::{
        app::AppState,
        post::{
            CreatePostRequest, CreatePostResponse, PostParams, PostRatingOperationType,
            PostRatingRequest,
        },
    },
};

#[get("/post")]
pub async fn get_posts(
    user: MaybeAuthenticatedUser,
    params: web::Query<PostParams>,
    state: web::Data<AppState>,
) -> impl Responder {
    let limit = params.limit;
    let offset = params.offset();

    let result = get_posts_paginated(&state.pool, limit, offset, user.id).await;

    match result {
        Ok((posts, total_count)) => {
            let total_pages = (total_count as f64 / limit as f64).ceil() as i64;

            HttpResponse::Ok().json(serde_json::json!({
                "status": "success",
                "data": posts,
                "meta": {
                    "current_page": params.page,
                    "per_page": limit,
                    "total_count": total_count,
                    "total_pages": total_pages,
                    "has_next": params.page < total_pages,
                    "has_previous": params.page > 1
                }
            }))
        }
        Err(e) => {
            eprintln!("Database error fetching posts: {}", e);
            HttpResponse::InternalServerError()
                .json(serde_json::json!({ "error": "Failed to fetch posts" }))
        }
    }
}

#[post("/post")]
pub async fn create_post(
    user: AuthenticatedUser,
    params: web::Json<CreatePostRequest>,
    state: web::Data<AppState>,
) -> impl Responder {
    let author_id = user.id;

    if let Err(errors) = params.validate() {
        return HttpResponse::BadRequest()
            .json(serde_json::json!({ "error": "Validation failed", "details": errors.to_string() }));
    }

    let result = db_create_post(&state.pool, author_id, &params.title, &params.content).await;

    match result {
        Ok(post) => {
            let response = CreatePostResponse {
                id: post.id,
                author: post.author,
                title: post.title,
                content: post.content,
                created_at: post.created_at,
                updated_at: post.updated_at,
            };
            HttpResponse::Ok().json(serde_json::json!({
                "status": "success",
                "data": response,
            }))
        }
        Err(e) => {
            eprintln!("Database error: {}", e);
            HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Failed to create post"
            }))
        }
    }
}

#[post("/post_rating")]
pub async fn post_rating_update(
    user: AuthenticatedUser,
    params: web::Json<PostRatingRequest>,
    state: web::Data<AppState>,
) -> impl Responder {
    let author_id = user.id;

    let db_res = match params.operation_type {
        PostRatingOperationType::Add => {
            add_post_like(&state.pool, params.post_id, author_id).await
        }
        PostRatingOperationType::Remove => {
            remove_post_like(&state.pool, params.post_id, author_id).await
        }
    };

    match db_res {
        Ok(()) => HttpResponse::Ok().json(serde_json::json!({
            "status": "success",
        })),
        Err(e) => {
            eprintln!("Database error updating post rating: {}", e);
            HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Failed to update post rating"
            }))
        }
    }
}
