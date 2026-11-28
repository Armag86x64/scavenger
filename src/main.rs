use anyhow::{Result, ensure, bail};
use chrono::Local;
use clap::{Args, Parser};

use std::path::PathBuf;
use std::process;

#[derive(Parser)]
#[command(version, about="Simple utility for clear metadata")]
struct Cli {
    #[command(flatten)]
    input: InputArgs,

    #[command(flatten)]
    output: OutputArgs,
}

#[derive(Args)]
#[group(required=true, multiple=false)]
struct InputArgs {
    /// Input directory
    #[arg(long="input-dir", value_name="DIR")]
    input_dir: Option<PathBuf>,

    /// Input directory
    #[arg(long="input-file", value_name="FILE")]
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

    /// Preserve the structure of recursive directories (only --input-dir and --r)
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
    fn from_cli(args: InputArgs) -> Result<Self> {
        if let Some(dir) = args.input_dir {
            ensure!(dir.exists(), "Directory {:?} is not exists", dir);
            ensure!(dir.exists(), "Path {:?} is not directory", dir);
            return Ok(Target::Dir(dir))
        }


        if let Some(file) = args.input_file {
            ensure!(file.exists(), "File {:?} is not exists", file);
            ensure!(file.exists(), "Path {:?} is not file", file);
            return Ok(Target::File(file))
        }

        bail!("Nothing is specified")
    }
}

fn main() {
    if let Err(err) = run() {
        let now = Local::now().format("%Y-%m-%d %H:%M:%S");

        eprintln!("[{}] Error: {:#?}", now, err);

        process::exit(1);
    }
}

fn run() -> Result<()> {
    let cli = Cli::parse();
    let target = Target::from_cli(cli.input)?;

    match target {
        Target::Dir(dir) => println!("Функция для обработки каталога: {:?}", dir),
        Target::File(file) => println!("Функция для обработки файла: {:?}", file),
    }

    Ok(())
}
