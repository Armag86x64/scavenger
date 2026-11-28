use anyhow::{Context, Result, bail};
use rand::{distributions::Alphanumeric, Rng};

use std::fs::{self, File};
use std::ffi::OsStr;
use std::path::{Path, PathBuf};

pub fn process_file(
    input_path: &Path, output_dir: &Path, delete: bool, secure_name: bool
) -> Result<()> {
    let input_file = File::open(input_path)
        .with_context(|| format!("Can't open file {:?}", input_path))?; 

    let extension = input_path.extension()
        .with_context(|| format!("Can't get extension for file {:?}", input_path))?;
    
    check_ext(extension)?; // Здесь нужно добавить обработку для создания нового файла

    if delete {
        fs::remove_file(input_path)
            .with_context(|| format!("Can't remove file {:?}", input_path))?;
    };

    Ok(())
}

fn check_ext(ext: &OsStr) -> Result<()> {
    /*
    let newfile_name = gen_filename(
        16, secure_name, input_path
    );
    */
    match ext.to_ascii_lowercase().to_str() {
        Some(".png") => println!("Тут должна быть обработка картинок"),
        Some(".pdf") => println!("Тут должен быть код обработки pdf"),
        Some(uns_ext) => bail!("Unsupported extension: {}", uns_ext),
        None => {
            bail!("Invalid UTF-8") 
        }
    }

    Ok(())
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
        format!("{}{}", stem, random_hash)
    };

    if let Some(ext) = current_path.extension().and_then(|e| e.to_str()) {
        new_name.push('.');
        new_name.push_str(ext);
    }

    PathBuf::from(new_name)
}
