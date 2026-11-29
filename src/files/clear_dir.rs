use anyhow::{Context, Result, bail};
use chrono::Local;

use std::fs;
use std::path::{Path, PathBuf};

use crate::files::clear_file;

pub fn process_dir(
    input_dir: &Path, output_dir: &Path,
    recursive: bool, recursive_copy: bool,
    delete: bool, secure_name: bool
    ) -> Result<()> {
    fs::create_dir_all(output_dir)
        .with_context(|| format!("Can't create output catalog {:?}", output_dir))?;

    for entry in fs::read_dir(input_dir)? {
        let entry = entry?;
        let input_path = entry.path();

        if input_path.is_dir() {
            if !recursive {
                continue;
            };

            let next_output_dir = if recursive_copy {
                let dir = output_dir.join(entry.file_name());
                fs::create_dir_all(&dir)
                    .with_context(|| format!("Can't create subdirectory {:?}", dir))?;
                dir
            } else {
                output_dir.to_path_buf()
            };

            process_dir(
                &input_path,
                &next_output_dir,
                recursive,
                recursive_copy,
                delete,
                secure_name,
            )?;
        } else {
            let now = Local::now()
                .format("%Y-%m-%d %H:%M:%S");

            if let Err(err) = clear_file::process_file(
                input_path.as_path(), output_dir, delete, secure_name
            ) {
                eprintln!("[{}] Error: {:#?}", now, err);
                continue;
            }

            println!("[{}] Successful processing: {:#?}", now, input_path);
        }
    }

    Ok(())
}
