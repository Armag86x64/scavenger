use anyhow::{Context, Result};
use chrono::Local;

use std::fs;
use std::path::{Path, PathBuf};

use crate::files::clear_file;

#[derive(Default)]
pub struct ProcessStats {
    pub processed: usize,
    pub skipped: usize,
    pub errors: usize,
}

const IGNORED_FILES: &[&str] = &[".DS_Store", "Thumbs.db", "desktop.ini"];

pub fn process_dir(
    input_dir: &Path,
    output_dir: &Path,
    recursive: bool,
    recursive_copy: bool,
    delete: bool,
    secure_name: bool,
) -> Result<ProcessStats> {
    fs::create_dir_all(output_dir)
        .with_context(|| format!("Can't create output directory {:?}", output_dir))?;

    // Канонизация пути выходной директории, чтобы исключить её из обхода.
    let canonical_output = fs::canonicalize(output_dir)
        .with_context(|| format!("Can't canonicalize output directory {:?}", output_dir))?;

    let mut stats = ProcessStats::default();
    walk_dir(
        input_dir,
        output_dir,
        &canonical_output,
        recursive,
        recursive_copy,
        delete,
        secure_name,
        &mut stats,
    )?;

    Ok(stats)
}

#[allow(clippy::too_many_arguments)]
fn walk_dir(
    input_dir: &Path,
    output_dir: &Path,
    canonical_output: &Path,
    recursive: bool,
    recursive_copy: bool,
    delete: bool,
    secure_name: bool,
    stats: &mut ProcessStats,
) -> Result<()> {
    for entry in fs::read_dir(input_dir)? {
        let entry = entry?;
        let input_path = entry.path();

        // Пропускаем выходную папку, если она оказалась внутри входной
        if let Ok(canonical_entry) = fs::canonicalize(&input_path) {
            if canonical_entry == canonical_output {
                continue;
            }
        }

        if input_path.is_dir() {
            if !recursive {
                continue;
            }

            let next_output_dir: PathBuf = if recursive_copy {
                let dir = output_dir.join(entry.file_name());
                fs::create_dir_all(&dir)
                    .with_context(|| format!("Can't create subdirectory {:?}", dir))?;
                dir
            } else {
                output_dir.to_path_buf()
            };

            walk_dir(
                &input_path,
                &next_output_dir,
                canonical_output,
                recursive,
                recursive_copy,
                delete,
                secure_name,
                stats,
            )?;
        } else {
            // Тихо пропускаем системный мусор ОС
            if let Some(name) = input_path.file_name().and_then(|n| n.to_str()) {
                if IGNORED_FILES.contains(&name) {
                    stats.skipped += 1;
                    continue;
                }
            }

            let now = Local::now().format("%Y-%m-%d %H:%M:%S");

            match clear_file::process_file(&input_path, output_dir, delete, secure_name) {
                Ok(()) => {
                    stats.processed += 1;
                    println!("[{}] Successful processing: {:?}", now, input_path);
                }
                Err(err) => {
                    stats.errors += 1;
                    eprintln!("[{}] Error ({:?}): {:#}", now, input_path, err);
                }
            }
        }
    }

    Ok(())
}
