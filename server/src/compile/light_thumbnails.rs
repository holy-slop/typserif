use std::collections::HashMap;
use std::io::Cursor;
use std::sync::{LazyLock, Mutex};

use base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};
use image::codecs::jpeg::JpegEncoder;
use image::{DynamicImage, ImageDecoder, ImageFormat, ImageReader, Limits};

use crate::compile::compiler::ProjectInput;
use crate::compile::render::{self, PageImage};
use crate::db::sql;
use crate::AppState;

const MAX_THUMBNAIL_BYTES: usize = 512 * 1024;
const MAX_KEPT_IMAGE_BYTES: usize = 48 * 1024;
const MAX_IMAGE_SIDE: u32 = 600;
const MAX_DECODE_BYTES: u64 = 512 * 1024 * 1024;
const JPEG_QUALITY: u8 = 78;
const REMEMBERED_IMAGES: usize = 64;
const IMAGE_START: &str = "data:image/";
const DATA_START: &str = ";base64,";
const ONE_PIXEL_PER_POINT: f32 = 0.5;
const PAGE_FILE: &str = "page.svg";

static SMALL_IMAGES: LazyLock<Mutex<HashMap<u128, String>>> = LazyLock::new(|| Mutex::new(HashMap::new()));

pub fn is_light(svg: &str) -> bool {
    svg.len() <= MAX_KEPT_IMAGE_BYTES
}

fn decoded(data: &[u8]) -> Option<DynamicImage> {
    let mut reader = ImageReader::new(Cursor::new(data)).with_guessed_format().ok()?;
    let mut limits = Limits::default();
    limits.max_alloc = Some(MAX_DECODE_BYTES);
    reader.limits(limits);
    let mut decoder = reader.into_decoder().ok()?;
    let orientation = decoder.orientation().ok()?;
    let mut image = DynamicImage::from_decoder(decoder).ok()?;
    image.apply_orientation(orientation);
    Some(image)
}

fn jpeg_url(image: &DynamicImage) -> Option<String> {
    let mut output = Cursor::new(Vec::new());
    image.to_rgb8().write_with_encoder(JpegEncoder::new_with_quality(&mut output, JPEG_QUALITY)).ok()?;
    Some(format!("{IMAGE_START}jpeg{DATA_START}{}", BASE64.encode(output.into_inner())))
}

fn small_image(encoded: &str) -> Option<String> {
    let image = decoded(&BASE64.decode(encoded).ok()?)?.thumbnail(MAX_IMAGE_SIDE, MAX_IMAGE_SIDE);
    if !image.color().has_alpha() {
        return jpeg_url(&image);
    }
    let mut output = Cursor::new(Vec::new());
    image.to_rgba8().write_to(&mut output, ImageFormat::Png).ok()?;
    Some(format!("{IMAGE_START}png{DATA_START}{}", BASE64.encode(output.into_inner())))
}

fn remembered_small_image(encoded: &str) -> Option<String> {
    let key = typst::utils::hash128(encoded);
    if let Some(small) = SMALL_IMAGES.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).get(&key) {
        return Some(small.clone());
    }
    let small = small_image(encoded)?;
    let mut images = SMALL_IMAGES.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    if images.len() >= REMEMBERED_IMAGES {
        images.clear();
    }
    images.insert(key, small.clone());
    Some(small)
}

fn with_small_images(svg: &str) -> String {
    let mut output = String::new();
    let mut remaining = svg;
    while let Some(start) = remaining.find(IMAGE_START) {
        let (before, image) = remaining.split_at(start);
        let length = image.find(['"', '\'']).unwrap_or(image.len());
        let (url, rest) = image.split_at(length);
        let encoded = url.split_once(DATA_START).map(|(_, encoded)| encoded);
        let small = encoded.filter(|encoded| encoded.len() > MAX_KEPT_IMAGE_BYTES).and_then(remembered_small_image);
        output.push_str(before);
        output.push_str(small.as_deref().filter(|small| small.len() < url.len()).unwrap_or(url));
        remaining = rest;
    }
    output.push_str(remaining);
    output
}

fn picture_page(png: &[u8]) -> Option<String> {
    let image = decoded(png)?;
    let (width, height) = (image.width(), image.height());
    let picture = jpeg_url(&image)?;
    Some(format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{width}\" height=\"{height}\" viewBox=\"0 0 {width} {height}\"><image href=\"{picture}\" width=\"{width}\" height=\"{height}\"/></svg>"
    ))
}

async fn as_picture(svg: String) -> Option<String> {
    let source = format!("#set page(width: auto, height: auto, margin: 0pt, fill: white)\n#image(\"{PAGE_FILE}\", width: {MAX_IMAGE_SIDE}pt)");
    let files = HashMap::from([(PAGE_FILE.to_string(), svg.into_bytes())]);
    let png = render::png_page(ProjectInput::single(source, files), PageImage { page: 1, scale: ONE_PIXEL_PER_POINT }).await.ok()?;
    tokio::task::spawn_blocking(move || picture_page(&png)).await.ok()?
}

pub async fn lighten(svg: String) -> Option<String> {
    let light = tokio::task::spawn_blocking(move || with_small_images(&svg)).await.ok()?;
    if light.len() <= MAX_THUMBNAIL_BYTES { Some(light) } else { as_picture(light).await }
}

struct ThumbnailTable {
    heavy_items: &'static str,
    load: &'static str,
    save: &'static str,
}

const TABLES: [ThumbnailTable; 2] = [
    ThumbnailTable {
        heavy_items: "SELECT id FROM documents WHERE LENGTH(thumbnail_svg) > $1 AND (language IS NULL OR language <> 'drawing')",
        load: "SELECT thumbnail_svg FROM documents WHERE id = $1",
        save: "UPDATE documents SET thumbnail_svg = $1 WHERE id = $2",
    },
    ThumbnailTable {
        heavy_items: "SELECT id FROM projects WHERE LENGTH(thumbnail_svg) > $1",
        load: "SELECT thumbnail_svg FROM projects WHERE id = $1",
        save: "UPDATE projects SET thumbnail_svg = $1 WHERE id = $2",
    },
];

async fn lighten_item(state: &AppState, table: &ThumbnailTable, item_id: &str) -> Result<bool, sqlx::Error> {
    let (svg,) = sqlx::query_as::<_, (Option<String>,)>(sql(table.load)).bind(item_id).fetch_one(&state.db).await?;
    let Some(light) = lighten(svg.unwrap_or_default()).await.filter(|light| !light.is_empty()) else {
        tracing::warn!("A large thumbnail could not be made smaller, so it was kept");
        return Ok(false);
    };
    sqlx::query(sql(table.save)).bind(light).bind(item_id).execute(&state.db).await?;
    Ok(true)
}

async fn lighten_stored(state: &AppState) -> Result<usize, sqlx::Error> {
    let mut lightened = 0;
    for table in &TABLES {
        let items = sqlx::query_as::<_, (String,)>(sql(table.heavy_items)).bind(MAX_THUMBNAIL_BYTES as i64).fetch_all(&state.db).await?;
        for (item_id,) in items {
            if lighten_item(state, table, &item_id).await? {
                lightened += 1;
            }
        }
    }
    Ok(lightened)
}

pub fn spawn_cleanup(state: AppState) {
    tokio::spawn(async move {
        match lighten_stored(&state).await {
            Ok(0) => {}
            Ok(count) => tracing::info!("Made {count} large thumbnails smaller"),
            Err(error) => tracing::warn!("Large thumbnails could not be made smaller: {error}"),
        }
    });
}

#[cfg(test)]
mod tests {
    use axum_extra::extract::cookie::Key;
    use image::{Rgb, RgbImage, Rgba, RgbaImage};

    use super::*;

    fn noise(x: u32, y: u32) -> [u8; 3] {
        let mixed = x.wrapping_mul(2_654_435_761) ^ y.wrapping_mul(1_597_334_677).rotate_left(13);
        let [first, second, third, _] = mixed.wrapping_mul(mixed | 1).to_le_bytes();
        [first, second, third]
    }

    fn page_with(image: DynamicImage) -> String {
        let mut data = Cursor::new(Vec::new());
        image.write_to(&mut data, ImageFormat::Png).unwrap();
        format!("<svg><image xlink:href=\"data:image/png;base64,{}\" width=\"9\"/><path d=\"M0\"/></svg>", BASE64.encode(data.into_inner()))
    }

    fn large_page() -> String {
        page_with(DynamicImage::ImageRgb8(RgbImage::from_fn(900, 600, |x, y| Rgb(noise(x, y)))))
    }

    #[test]
    fn large_images_become_small_and_the_page_stays() {
        let page = large_page();
        let light = with_small_images(&page);
        assert!(page.len() > MAX_THUMBNAIL_BYTES && light.len() * 5 < page.len());
        assert!(light.starts_with("<svg><image xlink:href=\"data:image/jpeg;base64,"));
        assert!(light.ends_with("\" width=\"9\"/><path d=\"M0\"/></svg>"));
        let encoded = light.split_once(DATA_START).unwrap().1.split('"').next().unwrap();
        let image = decoded(&BASE64.decode(encoded).unwrap()).unwrap();
        assert_eq!((image.width(), image.height()), (600, 400));
    }

    #[test]
    fn transparent_images_stay_transparent() {
        let image = RgbaImage::from_fn(400, 400, |x, y| {
            let [red, green, blue] = noise(x, y);
            Rgba([red, green, blue, 0])
        });
        assert!(with_small_images(&page_with(DynamicImage::ImageRgba8(image))).contains("data:image/png"));
    }

    fn assert_is_a_small_picture(light: &str) {
        assert!(light.len() < MAX_THUMBNAIL_BYTES);
        let encoded = light.split_once(DATA_START).unwrap().1.split('"').next().unwrap();
        let picture = decoded(&BASE64.decode(encoded).unwrap()).unwrap().to_rgb8();
        assert_eq!((picture.width(), picture.height()), (600, 300));
        let Rgb([red, green, blue]) = *picture.get_pixel(150, 150);
        assert!(red > 200 && green < 60 && blue < 60, "{red} {green} {blue}");
        assert!(picture.get_pixel(450, 150).0.iter().all(|channel| *channel > 200));
    }

    fn vector_page() -> String {
        let shape = "<path fill=\"#ff0000\" d=\"M0 0H50V100H0Z\"/>";
        format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"200\" height=\"100\" viewBox=\"0 0 200 100\"><g transform=\"scale(2 1)\">{}</g></svg>", shape.repeat(15_000))
    }

    #[tokio::test]
    async fn small_pages_stay_the_same() {
        let small = "<svg><image href=\"data:image/png;base64,AAAA\"/></svg>";
        assert_eq!(lighten(small.to_string()).await.as_deref(), Some(small));
    }

    #[tokio::test]
    async fn heavy_drawings_become_a_picture() {
        assert_is_a_small_picture(&lighten(vector_page()).await.unwrap());
    }

    #[tokio::test]
    async fn pages_nested_in_a_page_become_a_picture() {
        let page = format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" xmlns:xlink=\"http://www.w3.org/1999/xlink\" width=\"200\" height=\"100\" viewBox=\"0 0 200 100\"><image xlink:href=\"data:image/svg+xml;base64,{}\" width=\"200\" height=\"100\"/></svg>",
            BASE64.encode(vector_page())
        );
        assert_is_a_small_picture(&lighten(page).await.unwrap());
    }

    #[tokio::test]
    async fn thumbnails_that_cannot_be_made_smaller_are_kept() {
        let folder = tempfile::tempdir().unwrap();
        let state = AppState::new(crate::db::test_pool(folder.path()).await, Key::generate());
        let broken = "x".repeat(MAX_THUMBNAIL_BYTES + 1);
        sqlx::query("INSERT INTO users (id, username, password_hash) VALUES ('user', 'alice', 'none')").execute(&state.db).await.unwrap();
        sqlx::query("INSERT INTO documents (id, owner_id, title, thumbnail_svg) VALUES ('text', 'user', 'Text', $1)").bind(&broken).execute(&state.db).await.unwrap();
        assert_eq!(lighten_stored(&state).await.unwrap(), 0);
        let (kept,) = sqlx::query_as::<_, (String,)>("SELECT thumbnail_svg FROM documents").fetch_one(&state.db).await.unwrap();
        assert_eq!(kept, broken);
    }

    #[tokio::test]
    async fn stored_thumbnails_are_made_smaller() {
        let folder = tempfile::tempdir().unwrap();
        let state = AppState::new(crate::db::test_pool(folder.path()).await, Key::generate());
        for statement in [
            "INSERT INTO users (id, username, password_hash) VALUES ('user', 'alice', 'none')",
            "INSERT INTO documents (id, owner_id, title) VALUES ('text', 'user', 'Text')",
            "INSERT INTO documents (id, owner_id, title, language) VALUES ('drawing', 'user', 'Drawing', 'drawing')",
            "INSERT INTO projects (id, owner_id, name, entrypoint) VALUES ('project', 'user', 'Project', 'main.typ')",
        ] {
            sqlx::query(statement).execute(&state.db).await.unwrap();
        }
        let page = large_page();
        sqlx::query("UPDATE documents SET thumbnail_svg = $1").bind(&page).execute(&state.db).await.unwrap();
        sqlx::query("UPDATE projects SET thumbnail_svg = $1").bind(&page).execute(&state.db).await.unwrap();

        assert_eq!(lighten_stored(&state).await.unwrap(), 2);
        assert_eq!(lighten_stored(&state).await.unwrap(), 0);
        let (drawing,) = sqlx::query_as::<_, (String,)>("SELECT thumbnail_svg FROM documents WHERE id = 'drawing'").fetch_one(&state.db).await.unwrap();
        assert_eq!(drawing, page);
    }
}
