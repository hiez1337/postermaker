//! Загрузка изображений, превью и JPEG-кодирование.

use crate::error::{CoreError, Result};
use image::{imageops::FilterType, DynamicImage, ImageDecoder, RgbImage};
use std::path::Path;

fn img_err(e: impl std::fmt::Display) -> CoreError {
    CoreError::Image(e.to_string())
}

/// Расширения, которые умеет открывать программа.
pub const SUPPORTED_EXTENSIONS: &[&str] =
    &["jpg", "jpeg", "png", "bmp", "webp", "tif", "tiff", "gif"];

/// Загружает изображение: учитывает EXIF-ориентацию (фото с телефона) и
/// заливает прозрачность белым, чтобы на печати не было чёрных областей.
pub fn load_image(path: &Path) -> Result<RgbImage> {
    let mut reader = image::ImageReader::open(path)
        .map_err(|e| CoreError::Io(format!("{}: {e}", path.display())))?
        .with_guessed_format()
        .map_err(img_err)?;
    // Постеры делают из больших картинок: лимит по умолчанию (512 МиБ) тут мешает.
    reader.no_limits();
    let mut decoder = reader.into_decoder().map_err(img_err)?;
    let orientation = decoder.orientation().map_err(img_err)?;
    let mut img = DynamicImage::from_decoder(decoder).map_err(img_err)?;
    img.apply_orientation(orientation);
    Ok(flatten_on_white(img))
}

fn flatten_on_white(img: DynamicImage) -> RgbImage {
    if !img.color().has_alpha() {
        return img.into_rgb8();
    }
    let rgba = img.into_rgba8();
    let (w, h) = rgba.dimensions();
    let mut out = RgbImage::new(w, h);
    for (x, y, p) in rgba.enumerate_pixels() {
        let a = p[3] as u32;
        let mix = |c: u8| -> u8 { ((c as u32 * a + 255 * (255 - a) + 127) / 255) as u8 };
        out.put_pixel(x, y, image::Rgb([mix(p[0]), mix(p[1]), mix(p[2])]));
    }
    out
}

/// Уменьшенная копия для предпросмотра (самая длинная сторона не больше `max_side`).
pub fn make_preview(img: &RgbImage, max_side: u32) -> RgbImage {
    let (w, h) = img.dimensions();
    let longest = w.max(h);
    if longest <= max_side {
        return img.clone();
    }
    let k = max_side as f64 / longest as f64;
    let nw = ((w as f64 * k).round() as u32).max(1);
    let nh = ((h as f64 * k).round() as u32).max(1);
    image::imageops::resize(img, nw, nh, FilterType::Triangle)
}

pub fn encode_jpeg(img: &RgbImage, quality: u8) -> Result<Vec<u8>> {
    let mut buf = Vec::new();
    let mut enc =
        image::codecs::jpeg::JpegEncoder::new_with_quality(&mut buf, quality.clamp(1, 100));
    let (w, h) = img.dimensions();
    enc.encode(img.as_raw(), w, h, image::ExtendedColorType::Rgb8)
        .map_err(img_err)?;
    Ok(buf)
}

/// JPEG превью для UI.
pub fn preview_jpeg(img: &RgbImage, max_side: u32, quality: u8) -> Result<Vec<u8>> {
    encode_jpeg(&make_preview(img, max_side), quality)
}
