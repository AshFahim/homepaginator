//! Image uploads: validated by magic bytes, decoded with limits, re-encoded (strips
//! metadata and polyglot payloads), resized variants, content-addressed storage keys.

use std::io::Cursor;

use bytes::Bytes;
use image::{DynamicImage, ImageFormat, ImageReader, Limits, imageops::FilterType};
use object_store::{ObjectStore, PutPayload, path::Path as StorePath};
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::{
    auth::AuthUser,
    errors::{AppError, AppResult},
    models::Asset,
    repositories::{assets, assets::NewAsset},
    state::AppState,
};

pub const MAX_UPLOAD_BYTES: usize = 10 * 1024 * 1024;
pub const MAX_DIMENSION: u32 = 2560;
pub const VARIANT_WIDTHS: &[u32] = &[640, 1280];
const MAX_DECODE_PIXELS: u32 = 8000;

pub struct Processed {
    pub format: ImageFormat,
    pub content_type: &'static str,
    pub ext: &'static str,
    pub original: Vec<u8>,
    pub width: u32,
    pub height: u32,
    pub variants: Vec<(u32, Vec<u8>)>,
}

fn output_format(input: ImageFormat, img: &DynamicImage) -> (ImageFormat, &'static str, &'static str) {
    match input {
        ImageFormat::Jpeg => (ImageFormat::Jpeg, "image/jpeg", "jpg"),
        ImageFormat::WebP if !img.color().has_alpha() => (ImageFormat::Jpeg, "image/jpeg", "jpg"),
        _ => (ImageFormat::Png, "image/png", "png"),
    }
}

fn encode(img: &DynamicImage, format: ImageFormat) -> anyhow::Result<Vec<u8>> {
    let mut out = Cursor::new(Vec::new());
    match format {
        ImageFormat::Jpeg => {
            let rgb = DynamicImage::ImageRgb8(img.to_rgb8());
            let encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 82);
            rgb.write_with_encoder(encoder)?;
        }
        _ => img.write_to(&mut out, ImageFormat::Png)?,
    }
    Ok(out.into_inner())
}

/// CPU-bound; call via `spawn_blocking`.
pub fn process_image(bytes: &[u8], allowed: &[ImageFormat], max_dimension: u32) -> Result<Processed, AppError> {
    let format = image::guess_format(bytes).map_err(|_| AppError::UnsupportedMediaType)?;
    if !allowed.contains(&format) {
        return Err(AppError::UnsupportedMediaType);
    }
    let mut reader = ImageReader::with_format(Cursor::new(bytes), format);
    let mut limits = Limits::default();
    limits.max_image_width = Some(MAX_DECODE_PIXELS);
    limits.max_image_height = Some(MAX_DECODE_PIXELS);
    limits.max_alloc = Some(256 * 1024 * 1024);
    reader.limits(limits);
    let img = reader
        .decode()
        .map_err(|_| AppError::validation("/file", "invalid_image", "The image could not be read."))?;
    let img = if img.width() > max_dimension || img.height() > max_dimension {
        img.resize(max_dimension, max_dimension, FilterType::Triangle)
    } else {
        img
    };
    let (out_format, content_type, ext) = output_format(format, &img);
    let original = encode(&img, out_format).map_err(AppError::Internal)?;
    let mut variants = Vec::new();
    for &w in VARIANT_WIDTHS {
        if img.width() > w {
            let resized = img.resize(w, u32::MAX, FilterType::Triangle);
            variants.push((w, encode(&resized, out_format).map_err(AppError::Internal)?));
        }
    }
    Ok(Processed { format: out_format, content_type, ext, width: img.width(), height: img.height(), original, variants })
}

pub fn variant_key(storage_key: &str, width: u32) -> String {
    match storage_key.rsplit_once('.') {
        Some((stem, ext)) => format!("{stem}-w{width}.{ext}"),
        None => format!("{storage_key}-w{width}"),
    }
}

fn sanitize_filename(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .filter(|c| !c.is_control() && !matches!(c, '/' | '\\' | '"' | '<' | '>'))
        .take(255)
        .collect();
    let cleaned = cleaned.trim().to_owned();
    if cleaned.is_empty() { "image".into() } else { cleaned }
}

pub async fn store_processed(
    state: &AppState,
    user_id: Uuid,
    kind: &str,
    filename: &str,
    processed: Processed,
) -> AppResult<Asset> {
    let sha = hex::encode(Sha256::digest(&processed.original));
    let key = format!("u/{user_id}/{sha}.{}", processed.ext);
    put(&*state.storage, &key, processed.original.clone()).await?;
    for (w, bytes) in processed.variants {
        put(&*state.storage, &variant_key(&key, w), bytes).await?;
    }
    let _ = processed.format;
    let asset = assets::insert(
        &state.db,
        NewAsset {
            id: Uuid::now_v7(),
            user_id,
            homepage_id: None,
            kind,
            storage_key: &key,
            original_filename: &sanitize_filename(filename),
            content_type: processed.content_type,
            file_size: processed.original.len() as i64,
            width: i32::try_from(processed.width).ok(),
            height: i32::try_from(processed.height).ok(),
            sha256: &sha,
        },
    )
    .await?;
    Ok(asset)
}

async fn put(store: &dyn ObjectStore, key: &str, bytes: Vec<u8>) -> AppResult<()> {
    store
        .put(&StorePath::from(key), PutPayload::from(bytes))
        .await
        .map_err(|e| AppError::Internal(anyhow::anyhow!("storage put failed: {e}")))?;
    Ok(())
}

pub async fn upload(state: &AppState, auth: AuthUser, filename: &str, bytes: Bytes) -> AppResult<Asset> {
    state.rate_limits.uploads.check(&auth.user_id.to_string())?;
    if bytes.len() > MAX_UPLOAD_BYTES {
        return Err(AppError::PayloadTooLarge);
    }
    if bytes.is_empty() {
        return Err(AppError::validation("/file", "required", "Choose an image to upload."));
    }
    let processed = tokio::task::spawn_blocking(move || {
        process_image(&bytes, &[ImageFormat::Png, ImageFormat::Jpeg, ImageFormat::WebP, ImageFormat::Gif], MAX_DIMENSION)
    })
    .await
    .map_err(|e| AppError::Internal(e.into()))??;
    let asset = store_processed(state, auth.user_id, "upload", filename, processed).await?;
    tracing::info!(target: "audit", event = "asset_uploaded", user_id = %auth.user_id, asset_id = %asset.id);
    Ok(asset)
}

pub async fn list(state: &AppState, auth: AuthUser, kind: Option<&str>) -> AppResult<Vec<Asset>> {
    let kind = match kind {
        None | Some("upload") => "upload",
        Some("favicon") => "favicon",
        Some(_) => return Err(AppError::validation("/kind", "invalid_kind", "Unknown asset kind.")),
    };
    Ok(assets::list_for_user(&state.db, auth.user_id, kind).await?)
}

pub async fn delete(state: &AppState, auth: AuthUser, id: Uuid) -> AppResult<()> {
    let mut tx = state.db.begin().await?;
    assets::find_owned(&mut *tx, id, auth.user_id).await?.ok_or(AppError::NotFound)?;
    assets::delete_and_queue(&mut tx, id).await?;
    tx.commit().await?;
    tracing::info!(target: "audit", event = "asset_deleted", user_id = %auth.user_id, asset_id = %id);
    Ok(())
}

/// Reads an asset (or a resized variant) for the asset origin.
pub async fn read(state: &AppState, id: Uuid, width: Option<u32>) -> AppResult<(String, Bytes)> {
    let asset = assets::find_by_id(&state.db, id).await?.ok_or(AppError::NotFound)?;
    let key = match width {
        Some(w) if VARIANT_WIDTHS.contains(&w) && asset.width.is_some_and(|aw| aw as u32 > w) => variant_key(&asset.storage_key, w),
        Some(w) if !VARIANT_WIDTHS.contains(&w) => return Err(AppError::NotFound),
        _ => asset.storage_key.clone(),
    };
    let object = state.storage.get(&StorePath::from(key)).await.map_err(|e| match e {
        object_store::Error::NotFound { .. } => AppError::NotFound,
        other => AppError::Internal(anyhow::anyhow!("storage get failed: {other}")),
    })?;
    let bytes = object.bytes().await.map_err(|e| AppError::Internal(anyhow::anyhow!("storage read failed: {e}")))?;
    Ok((asset.content_type, bytes))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn png(w: u32, h: u32) -> Vec<u8> {
        let img = DynamicImage::new_rgba8(w, h);
        let mut out = Cursor::new(Vec::new());
        img.write_to(&mut out, ImageFormat::Png).unwrap();
        out.into_inner()
    }

    const ALL: &[ImageFormat] = &[ImageFormat::Png, ImageFormat::Jpeg, ImageFormat::WebP, ImageFormat::Gif];

    #[test]
    fn accepts_and_reencodes_png() {
        let p = process_image(&png(3000, 1000), ALL, MAX_DIMENSION).unwrap();
        assert_eq!(p.content_type, "image/png");
        assert_eq!(p.width, 2560);
        assert_eq!(p.variants.iter().map(|v| v.0).collect::<Vec<_>>(), vec![640, 1280]);
    }

    #[test]
    fn rejects_non_images_and_svg() {
        assert!(matches!(process_image(b"<svg xmlns='http://www.w3.org/2000/svg'><script/></svg>", ALL, 100), Err(AppError::UnsupportedMediaType)));
        assert!(matches!(process_image(b"GIF89a-but-not-really", ALL, 100), Err(AppError::Validation(_))));
        assert!(matches!(process_image(b"\x7fELF\x02\x01", ALL, 100), Err(AppError::UnsupportedMediaType)));
    }

    #[test]
    fn polyglot_payload_is_stripped() {
        let mut bytes = png(10, 10);
        bytes.extend_from_slice(b"<script>alert(1)</script>");
        let p = process_image(&bytes, ALL, MAX_DIMENSION).unwrap();
        assert!(!p.original.windows(8).any(|w| w == b"<script>"));
    }

    #[test]
    fn variant_keys() {
        assert_eq!(variant_key("u/1/abc.png", 640), "u/1/abc-w640.png");
        assert_eq!(sanitize_filename("../../etc/passwd"), "....etcpasswd");
        assert_eq!(sanitize_filename("\u{0}"), "image");
    }
}
