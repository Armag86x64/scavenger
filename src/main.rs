use anyhow::{Context, Result, bail, ensure};
use chrono::Local;
use clap::{Args, Parser};

use std::fs;
use std::path::PathBuf;
use std::process;

use scavenger::files::{clear_dir, clear_file};

#[derive(Parser)]
#[command(
    version,
    about = "CLI utility for stripping metadata from images (JPEG, PNG, WebP, TIFF, BMP, GIF, AVIF)"
)]
struct Cli {
    #[command(flatten)]
    input: InputArgs,

    #[command(flatten)]
    output: OutputArgs,
}

#[derive(Args)]
#[group(required = true, multiple = false)]
struct InputArgs {
    /// Input directory
    #[arg(long = "input-dir", value_name = "DIR")]
    input_dir: Option<PathBuf>,

    /// Input file
    #[arg(long = "input-file", value_name = "FILE")]
    input_file: Option<PathBuf>,
}

#[derive(Args, Debug)]
struct OutputArgs {
    /// Output directory
    #[arg(
        short = 'o',
        long = "output-dir",
        value_name = "DIR",
        default_value = "cleaned"
    )]
    output_dir: PathBuf,

    /// Recursive traversal of nested directories (only --input-dir)
    #[arg(short = 'r', long = "recursive", requires = "input_dir")]
    recursive: bool,

    /// Preserve the structure of recursive directories (only --input-dir and -r)
    #[arg(long = "rc", requires_all = ["input_dir", "recursive"])]
    recursive_copy: bool,

    /// Delete original file after processing
    #[arg(long = "del")]
    delete: bool,

    /// Generate hash names for processed files
    #[arg(long = "sn")]
    secure_name: bool,
}

enum Target {
    Dir(PathBuf),
    File(PathBuf),
}

impl Target {
    fn from_cli(args: &InputArgs) -> Result<Self> {
        if let Some(ref dir) = args.input_dir {
            ensure!(dir.exists(), "Directory {} does not exist", dir.display());
            ensure!(dir.is_dir(), "Path {} is not a directory", dir.display());
            return Ok(Target::Dir(dir.to_path_buf()));
        }

        if let Some(ref file) = args.input_file {
            ensure!(file.exists(), "File {} does not exist", file.display());
            ensure!(file.is_file(), "Path {} is not a file", file.display());
            return Ok(Target::File(file.to_path_buf()));
        }

        bail!("Nothing is specified")
    }
}

fn main() {
    if let Err(err) = run() {
        let now = Local::now().format("%Y-%m-%d %H:%M:%S");
        eprintln!("[{}] Error: {:#}", now, err);
        process::exit(1);
    }
}

fn run() -> Result<()> {
    let cli = Cli::parse();
    let target = Target::from_cli(&cli.input)?;

    match target {
        Target::Dir(dir) => {
            fs::create_dir_all(&cli.output.output_dir).with_context(|| {
                format!("Can't create output directory {:?}", cli.output.output_dir)
            })?;

            let canon_in = fs::canonicalize(&dir)?;
            let canon_out = fs::canonicalize(&cli.output.output_dir)?;
            ensure!(
                canon_in != canon_out,
                "Input and output directories must not be the same"
            );

            let stats = clear_dir::process_dir(
                dir.as_path(),
                cli.output.output_dir.as_path(),
                cli.output.recursive,
                cli.output.recursive_copy,
                cli.output.delete,
                cli.output.secure_name,
            )?;

            println!(
                "\nDone! Processed: {}, Skipped: {}, Errors: {}",
                stats.processed, stats.skipped, stats.errors
            );
        }
        Target::File(file) => {
            clear_file::process_file(
                file.as_path(),
                cli.output.output_dir.as_path(),
                cli.output.delete,
                cli.output.secure_name,
            )?;
            let now = Local::now().format("%Y-%m-%d %H:%M:%S");
            println!("[{}] Successful processing: {:?}", now, file);
        }
    }

    Ok(())
}
