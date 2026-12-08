use actix_multipart::Multipart;
use futures_util::StreamExt;
use image::{metadata::Orientation, DynamicImage, ImageDecoder, ImageFormat, ImageReader};
use std::io::Cursor;

/// Reads the first file from a multipart payload, enforcing a maximum file size limit.
pub async fn read_first_file(mut payload: Multipart, max_size: usize) -> Result<Vec<u8>, &'static str> {
    while let Some(item) = payload.next().await {
        match item {
            Ok(mut field) => {
                let mut bytes = Vec::new();
                while let Some(chunk_result) = field.next().await {
                    match chunk_result {
                        Ok(chunk) => {
                            if bytes.len() + chunk.len() > max_size {
                                return Err("File size limit exceeded");
                            }
                            bytes.extend_from_slice(&chunk);
                        }
                        Err(_) => return Err("Error reading file chunk"),
                    }
                }
                if bytes.is_empty() {
                    return Err("Uploaded file is empty");
                }
                return Ok(bytes);
            }
            Err(_) => return Err("Failed to parse multipart request"),
        }
    }
    Err("No file uploaded")
}

// shortcut: lossless WebP, size is cut only by downscaling; upgrade with a lossy encoder (webp crate, quality ~80) if files stay too big
/// Decodes an image, shrinks it to fit the box keeping aspect ratio (never enlarges), and encodes it to WebP.
pub fn resize_and_encode_webp(bytes: &[u8], width: u32, height: u32) -> Result<Vec<u8>, &'static str> {
    let invalid = "Invalid image format. Supported formats: JPEG, PNG, WebP, GIF, BMP";
    let mut decoder = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .ok()
        .and_then(|reader| reader.into_decoder().ok())
        .ok_or(invalid)?;
    let orientation = decoder.orientation().unwrap_or(Orientation::NoTransforms);
    let mut img = DynamicImage::from_decoder(decoder).map_err(|_| invalid)?;
    img.apply_orientation(orientation);

    let resized = if img.width() <= width && img.height() <= height { img } else { img.thumbnail(width, height) };

    let mut webp_bytes = Vec::new();
    resized.write_to(&mut Cursor::new(&mut webp_bytes), ImageFormat::WebP)
        .map_err(|_| "Failed to encode image to WebP")?;

    Ok(webp_bytes)
}

pub fn public_url_prefix(bucket: &str) -> Result<String, &'static str> {
    let endpoint = std::env::var("S3_PUBLIC_URL").map_err(|_| "S3 configuration error")?;
    Ok(format!("{}/{}/", endpoint, bucket))
}

pub async fn upload_webp(
    s3_client: &aws_sdk_s3::Client,
    bucket: &str,
    key: &str,
    webp_bytes: Vec<u8>,
) -> Result<String, &'static str> {
    let prefix = public_url_prefix(bucket)?;

    s3_client
        .put_object()
        .bucket(bucket)
        .key(key)
        .body(webp_bytes.into())
        .content_type("image/webp")
        .send()
        .await
        .map_err(|e| {
            eprintln!("Failed to upload image to S3: {}", e);
            "Failed to upload image to storage"
        })?;

    Ok(format!("{}{}", prefix, key))
}

/// Extracts all S3 object keys for article media from a markdown content.
pub fn extract_article_image_keys(content: &str) -> Vec<String> {
    let mut keys = Vec::new();
    let bucket_name = std::env::var("MINIO_BUCKET_ARTICLE_MEDIA")
        .expect("MINIO_BUCKET_ARTICLE_MEDIA must be set");
    let pattern = format!("{}/", bucket_name);
    let mut search_idx = 0;
    while let Some(start_idx) = content[search_idx..].find(&pattern) {
        let actual_start = search_idx + start_idx + pattern.len();
        let end_idx = content[actual_start..].find(|c: char| {
            !c.is_alphanumeric() && c != '_' && c != '-' && c != '.'
        }).unwrap_or(content[actual_start..].len());
        
        let key = &content[actual_start..actual_start + end_idx];
        if !key.is_empty() {
            keys.push(key.to_string());
        }
        search_idx = actual_start + end_idx;
    }
    keys
}

/// Deletes images from S3 that were present in `old_content` but are missing in `new_content`.
pub async fn cleanup_unused_images(
    old_content: &str,
    new_content: &str,
    s3_client: &aws_sdk_s3::Client,
) {
    let old_keys = extract_article_image_keys(old_content);
    let new_keys = extract_article_image_keys(new_content);

    let bucket_name = std::env::var("MINIO_BUCKET_ARTICLE_MEDIA")
        .expect("MINIO_BUCKET_ARTICLE_MEDIA must be set");
    for key in old_keys {
        if !new_keys.contains(&key) {
            let _ = s3_client.delete_object()
                .bucket(&bucket_name)
                .key(&key)
                .send()
                .await;
        }
    }
}

/// Deletes all S3 images referenced in the markdown content.
pub async fn delete_all_images(
    content: &str,
    s3_client: &aws_sdk_s3::Client,
) {
    let keys = extract_article_image_keys(content);
    let bucket_name = std::env::var("MINIO_BUCKET_ARTICLE_MEDIA")
        .expect("MINIO_BUCKET_ARTICLE_MEDIA must be set");
    for key in keys {
        let _ = s3_client.delete_object()
            .bucket(&bucket_name)
            .key(&key)
            .send()
            .await;
    }
}

pub struct MultipartFile {
    pub bytes: Vec<u8>,
    pub filename: String,
    pub content_type: String,
}

/// Reads the first file from a multipart payload, extracting its bytes, original filename, and MIME type.
pub async fn read_multipart_file(
    mut payload: Multipart,
    max_size: usize,
) -> Result<MultipartFile, &'static str> {
    while let Some(item) = payload.next().await {
        match item {
            Ok(mut field) => {
                let content_disposition = field.content_disposition();
                let filename = content_disposition
                    .and_then(|cd| cd.get_filename())
                    .map(|s| s.to_string())
                    .unwrap_or_else(|| "file".to_string());
                
                let content_type = field
                    .content_type()
                    .map(|mime| mime.to_string())
                    .unwrap_or_else(|| "application/octet-stream".to_string());

                let mut bytes = Vec::new();
                while let Some(chunk_result) = field.next().await {
                    match chunk_result {
                        Ok(chunk) => {
                            if bytes.len() + chunk.len() > max_size {
                                return Err("File size limit exceeded");
                            }
                            bytes.extend_from_slice(&chunk);
                        }
                        Err(_) => return Err("Error reading file chunk"),
                    }
                }
                if bytes.is_empty() {
                    return Err("Uploaded file is empty");
                }
                return Ok(MultipartFile {
                    bytes,
                    filename,
                    content_type,
                });
            }
            Err(_) => return Err("Failed to parse multipart request"),
        }
    }
    Err("No file uploaded")
}

