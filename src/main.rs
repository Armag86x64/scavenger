use std::path::PathBuf;
use clap::{Args, Parser};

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
    fn from_cli(args: InputArgs) -> Result<Self, String> {
        if let Some(dir) = args.input_dir {
            if !dir.exists() {
                let message = format!("Directory {:?} is not exist", dir);
                return Err(message);
            }
            if !dir.is_dir() {
                let message = format!("File {:?} is not directory", dir);
                return Err(message);
            }
            return Ok(Target::Dir(dir))
        }


        if let Some(file) = args.input_file {
            if !file.exists() {
                let message = format!("File {:?} is not exist", file);
                return Err(message);
            }
            if !file.is_file() {
                let message = format!("Path {:?} is not file", file);
                return Err(message);
            }
            return Ok(Target::File(file))
        }

        return Err(String::from("Ничего не указано"))
    }
}

fn main() {
   if let Err(err) = run() {
       eprintln!("Ошибка: {}", err);
   } 
}

fn run() -> Result<(), String> {
    let cli = Cli::parse();
    let target = Target::from_cli(cli.input)?;

    match target {
        Target::Dir(dir) => println!("Функция для обработки каталога: {:?}", dir),
        Target::File(file) => println!("Функция для обработки файла: {:?}", file),
    }

    Ok(())
}
