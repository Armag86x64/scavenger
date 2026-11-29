use anyhow::{Context, Result, bail};
use rand::{distributions::Alphanumeric, Rng};

use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};

use crate::clear::clear_images;

pub fn process_file(
    input_path: &Path,
    output_dir: &Path,
    delete: bool,
    secure_name: bool,
) -> Result<()> {
    fs::create_dir_all(output_dir)
        .with_context(|| format!("Can't create output directory {:?}", output_dir))?;

    let extension = input_path
        .extension()
        .with_context(|| format!("No file extension for {:?}", input_path))?;

    let file_name = input_path
        .file_name()
        .with_context(|| format!("Can't get filename for {:?}", input_path))?;

    let output_path = resolve_output_path(input_path, output_dir, secure_name);

    dispatch_cleaner(input_path, &output_path, file_name, extension)?;

    if delete {
        fs::remove_file(input_path)
            .with_context(|| format!("Can't remove original file {:?}", input_path))?;
    }

    Ok(())
}

fn dispatch_cleaner(
    input_path: &Path,
    output_path: &Path,
    filename: &OsStr,
    ext: &OsStr,
) -> Result<()> {
    match ext.to_ascii_lowercase().to_str() {
        Some("jpg" | "jpeg" | "png" | "webp" | "tiff" | "tif" | "bmp" | "gif" | "avif") => {
            clear_images::clean_image(input_path, output_path)?;
        }
        Some(uns_ext) => bail!(
            "Unsupported extension '.{}' for {:?}",
            uns_ext,
            filename
        ),
        None => bail!("Invalid UTF-8 in extension for {:?}", filename),
    }

    Ok(())
}

fn resolve_output_path(input_path: &Path, output_dir: &Path, secure_name: bool) -> PathBuf {
    if secure_name {
        loop {
            let candidate = output_dir.join(gen_filename(16, true, input_path));
            if !candidate.exists() {
                return candidate;
            }
        }
    }

    let original_name = input_path
        .file_name()
        .map(PathBuf::from)
        .unwrap_or_else(|| gen_filename(12, true, input_path));

    let direct_path = output_dir.join(&original_name);
    if !direct_path.exists() {
        return direct_path;
    }

    // Защита от перезаписи при совпадении имён
    loop {
        let candidate = output_dir.join(gen_filename(6, false, input_path));
        if !candidate.exists() {
            return candidate;
        }
    }
}

fn gen_filename(length: u8, hash: bool, current_path: &Path) -> PathBuf {
    let random_hash: String = rand::thread_rng()
        .sample_iter(&Alphanumeric)
        .take(length as usize)
        .map(char::from)
        .collect();

    let mut new_name = if hash {
        random_hash
    } else {
        let stem = current_path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("");
        format!("{}_{}", stem, random_hash)
    };

    if let Some(ext) = current_path.extension().and_then(|e| e.to_str()) {
        new_name.push('.');
        new_name.push_str(&ext.to_ascii_lowercase());
    }

    PathBuf::from(new_name)
}
