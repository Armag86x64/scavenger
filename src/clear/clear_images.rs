use anyhow::{Context, Result};
use image::codecs::jpeg::JpegEncoder;
use image::{DynamicImage, ImageDecoder, ImageFormat, ImageReader, Limits};
use std::fs::{self, File};
use std::io::{BufReader, BufWriter};
use std::path::Path;

pub struct AnonymizeConfig {
    pub jpeg_quality: u8,
    pub max_dimension: u32,
    pub max_alloc_bytes: u64,
}

impl Default for AnonymizeConfig {
    fn default() -> Self {
        Self {
            jpeg_quality: 92,
            max_dimension: 16_384,
            max_alloc_bytes: 256 * 1024 * 1024, // 256 МБ
        }
    }
}

pub fn clean_image(input_path: &Path, output_path: &Path) -> Result<()> {
    let config = AnonymizeConfig::default();

    let file = File::open(input_path)
        .with_context(|| format!("Can't open image {:?}", input_path))?;

    // Определение формата по заголовку файла
    let mut reader = ImageReader::new(BufReader::new(file))
        .with_guessed_format()
        .with_context(|| format!("Can't guess image format for {:?}", input_path))?;

    let format = reader.format().unwrap_or(ImageFormat::Png);

    // Лимиты защиты от декомпрессионных бомб
    let mut limits = Limits::default();
    limits.max_image_width = Some(config.max_dimension);
    limits.max_image_height = Some(config.max_dimension);
    limits.max_alloc = Some(config.max_alloc_bytes);
    reader.limits(limits);

    // Считывание EXIF-ориентации до декодирования пикселей
    let mut decoder = reader
        .into_decoder()
        .with_context(|| format!("Failed to init decoder for {:?}", input_path))?;
    let orientation = decoder.orientation()?;

    // Распаковка пикселей(все метаданные отбрасываются)
    let mut img = DynamicImage::from_decoder(decoder)
        .with_context(|| format!("Failed to decode pixels for {:?}", input_path))?;

    // Применение поворота к пикселям
    img.apply_orientation(orientation);

    if let Some(parent) = output_path.parent() {
        fs::create_dir_all(parent)?;
    }

    let out_file = File::create(output_path)
        .with_context(|| format!("Can't create output image {:?}", output_path))?;
    let mut writer = BufWriter::new(out_file);

    match format {
        ImageFormat::Jpeg => {
            let rgb_img = img.to_rgb8();
            let mut encoder = JpegEncoder::new_with_quality(&mut writer, config.jpeg_quality);
            encoder
                .encode_image(&rgb_img)
                .with_context(|| format!("Failed to encode JPEG {:?}", output_path))?;
        }
        other_format => {
            img.write_to(&mut writer, other_format)
                .with_context(|| format!("Failed to write image {:?}", output_path))?;
        }
    }

    Ok(())
}
