use anyhow::{Result, ensure, bail};
use chrono::Local;
use clap::{Args, Parser};

use std::path::PathBuf;
use std::process;

use scavenger::files::{self, clear_dir};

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
    fn from_cli(args: &InputArgs) -> Result<Self> {
        if let Some(ref dir) = args.input_dir {
            ensure!(dir.exists(), "Directory {} is not exists", dir.display());
            ensure!(dir.exists(), "Path {} is not directory", dir.display());
            return Ok(Target::Dir(dir.to_path_buf()))
        }


        if let Some(ref file) = args.input_file {
            ensure!(file.exists(), "File {} is not exists", file.display());
            ensure!(file.exists(), "Path {} is not file", file.display());
            return Ok(Target::File(file.to_path_buf()))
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
    let target = Target::from_cli(&cli.input)?;

    match target {
        Target::Dir(dir) => {
            println!("Функция для обработки каталога: {:?}", dir);
            let (input_dir, output_dir, 
                recursive, recursive_copy, 
                delete, secure_name
            ) = (
                cli.input.input_dir, cli.output.output_dir,
                cli.output.recursive, cli.output.recursive_copy,
                cli.output.delete, cli.output.secure_name
            );
            clear_dir::process_dir(input_dir.unwrap().as_path(), output_dir.as_path(), recursive, recursive_copy, delete, secure_name)?
        },
        Target::File(file) => println!("Функция для обработки файла: {:?}", file),
    }

    Ok(())
}
