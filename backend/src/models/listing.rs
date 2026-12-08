use crate::models::app::{default_limit, default_page, Author};
use serde::{Deserialize, Serialize};
use sqlx::{types::Json, FromRow};
use uuid::Uuid;
use validator::Validate;

#[derive(Debug, FromRow, Serialize)]
pub struct ListingListItem {
    pub id: Uuid,
    pub title: String,
    pub description: String,
    pub price: i32,
    pub images: Vec<String>,
    pub created_by: Json<Author>,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Debug, Deserialize, Validate)]
pub struct CreateListingRequest {
    #[validate(length(min = 1, max = 100))]
    pub title: String,

    #[validate(length(min = 1, max = 2000))]
    pub description: String,

    #[validate(range(min = 0, max = 1000000000))]
    pub price: i32,

    #[validate(length(min = 1, max = 3))]
    pub images: Vec<String>,
}

#[derive(Deserialize)]
pub struct ListingListParams {
    #[serde(default = "default_page")]
    pub page: i64,

    #[serde(default = "default_limit")]
    pub limit: i64,
}
