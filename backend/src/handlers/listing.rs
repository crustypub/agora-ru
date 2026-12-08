use actix_multipart::Multipart;
use actix_web::{delete, get, patch, post, web, HttpResponse, Responder};
use uuid::Uuid;
use validator::Validate;

use crate::{
    db::listing::{
        create_listing as db_create_listing, delete_listing as db_delete_listing,
        get_listings_paginated, update_listing as db_update_listing,
    },
    helpers::{api::AuthenticatedUser, images},
    models::{
        app::AppState,
        listing::{ListingRequest, ListingListParams},
    },
};

fn listing_bucket() -> String {
    std::env::var("MINIO_BUCKET_LISTING_MEDIA").expect("MINIO_BUCKET_LISTING_MEDIA must be set")
}

#[get("/listings")]
pub async fn get_listings(
    params: web::Query<ListingListParams>,
    state: web::Data<AppState>,
) -> impl Responder {
    let limit = params.limit.clamp(1, 50);
    let page = params.page.max(1);

    match get_listings_paginated(&state.pool, limit, (page - 1) * limit).await {
        Ok((listings, total_count)) => {
            let total_pages = (total_count as f64 / limit as f64).ceil() as i64;

            HttpResponse::Ok().json(serde_json::json!({
                "status": "success",
                "data": listings,
                "meta": {
                    "current_page": page,
                    "per_page": limit,
                    "total_count": total_count,
                    "total_pages": total_pages,
                    "has_next": page < total_pages,
                    "has_previous": page > 1
                }
            }))
        }
        Err(e) => {
            eprintln!("Database error fetching listings: {}", e);
            HttpResponse::InternalServerError()
                .json(serde_json::json!({ "error": "Failed to fetch listings" }))
        }
    }
}

#[post("/listings")]
pub async fn create_listing(
    user: AuthenticatedUser,
    body: web::Json<ListingRequest>,
    state: web::Data<AppState>,
) -> impl Responder {
    if let Err(errors) = body.validate() {
        return HttpResponse::BadRequest().json(
            serde_json::json!({ "error": "Validation failed", "details": errors.to_string() }),
        );
    }

    let prefix = match images::public_url_prefix(&listing_bucket()) {
        Ok(p) => p,
        Err(e) => {
            return HttpResponse::InternalServerError().json(serde_json::json!({ "error": e }));
        }
    };
    let own_prefix = format!("{}{}_", prefix, user.id);
    if !body.images.iter().all(|url| url.starts_with(&own_prefix)) {
        return HttpResponse::BadRequest()
            .json(serde_json::json!({ "error": "Invalid image URL" }));
    }

    match db_create_listing(&state.pool, user.id, &body.title, &body.description, body.price, &body.images).await {
        Ok(id) => HttpResponse::Ok().json(serde_json::json!({
            "status": "success",
            "data": { "id": id }
        })),
        Err(e) => {
            eprintln!("Database error creating listing: {}", e);
            HttpResponse::InternalServerError()
                .json(serde_json::json!({ "error": "Failed to create listing" }))
        }
    }
}

#[patch("/listings/{id}")]
pub async fn update_listing(
    user: AuthenticatedUser,
    path: web::Path<Uuid>,
    body: web::Json<ListingRequest>,
    state: web::Data<AppState>,
) -> impl Responder {
    if let Err(errors) = body.validate() {
        return HttpResponse::BadRequest().json(
            serde_json::json!({ "error": "Validation failed", "details": errors.to_string() }),
        );
    }

    let prefix = match images::public_url_prefix(&listing_bucket()) {
        Ok(p) => p,
        Err(e) => {
            return HttpResponse::InternalServerError().json(serde_json::json!({ "error": e }));
        }
    };
    let own_prefix = format!("{}{}_", prefix, user.id);
    if !body.images.iter().all(|url| url.starts_with(&own_prefix)) {
        return HttpResponse::BadRequest()
            .json(serde_json::json!({ "error": "Invalid image URL" }));
    }

    match db_update_listing(
        &state.pool,
        path.into_inner(),
        user.id,
        &body.title,
        &body.description,
        body.price,
        &body.images,
    )
    .await
    {
        Ok(Some(old_photos)) => {
            for url in old_photos.iter().filter(|url| !body.images.contains(url)) {
                if let Some(key) = url.strip_prefix(&prefix) {
                    let _ = state
                        .s3_client
                        .delete_object()
                        .bucket(listing_bucket())
                        .key(key)
                        .send()
                        .await;
                }
            }
            HttpResponse::Ok().json(serde_json::json!({ "status": "success" }))
        }
        Ok(None) => HttpResponse::NotFound()
            .json(serde_json::json!({ "error": "Listing not found" })),
        Err(e) => {
            eprintln!("Database error updating listing: {}", e);
            HttpResponse::InternalServerError()
                .json(serde_json::json!({ "error": "Failed to update listing" }))
        }
    }
}

#[delete("/listings/{id}")]
pub async fn delete_listing(
    user: AuthenticatedUser,
    path: web::Path<Uuid>,
    state: web::Data<AppState>,
) -> impl Responder {
    let bucket = listing_bucket();
    let prefix = match images::public_url_prefix(&bucket) {
        Ok(p) => p,
        Err(e) => {
            return HttpResponse::InternalServerError().json(serde_json::json!({ "error": e }));
        }
    };

    match db_delete_listing(&state.pool, path.into_inner(), user.id).await {
        Ok(Some(photos)) => {
            for url in photos {
                if let Some(key) = url.strip_prefix(&prefix) {
                    // shortcut: S3 delete errors are ignored, photos may stay in the bucket; upgrade with a retry or a cleanup job
                    let _ = state
                        .s3_client
                        .delete_object()
                        .bucket(&bucket)
                        .key(key)
                        .send()
                        .await;
                }
            }
            HttpResponse::Ok().json(serde_json::json!({ "status": "success" }))
        }
        Ok(None) => HttpResponse::NotFound()
            .json(serde_json::json!({ "error": "Listing not found" })),
        Err(e) => {
            eprintln!("Database error deleting listing: {}", e);
            HttpResponse::InternalServerError()
                .json(serde_json::json!({ "error": "Failed to delete listing" }))
        }
    }
}

#[post("/listings/image")]
pub async fn upload_listing_image(
    user: AuthenticatedUser,
    payload: Multipart,
    state: web::Data<AppState>,
) -> impl Responder {
    let bytes = match images::read_first_file(payload, 10 * 1024 * 1024).await {
        Ok(b) => b,
        Err(e) => {
            return HttpResponse::BadRequest().json(serde_json::json!({ "error": e }));
        }
    };

    let webp_bytes = match images::resize_and_encode_webp(&bytes, 800, 800) {
        Ok(b) => b,
        Err(e) => {
            return HttpResponse::BadRequest().json(serde_json::json!({ "error": e }));
        }
    };

    let key = format!("{}_{}.webp", user.id, Uuid::new_v4());

    match images::upload_webp(&state.s3_client, &listing_bucket(), &key, webp_bytes).await {
        Ok(url) => HttpResponse::Ok().json(serde_json::json!({
            "status": "success",
            "url": url
        })),
        Err(e) => HttpResponse::InternalServerError().json(serde_json::json!({ "error": e })),
    }
}
