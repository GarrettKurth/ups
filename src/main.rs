use clap::{Parser, Subcommand};
use std::{
    fs::File,
    io::{BufReader, Read},
    path::PathBuf,
};

macro_rules! file_to_vec {
    ($path:expr) => {{
        let file = File::open($path)?;
        let mut reader = BufReader::new(file);
        let mut buffer = Vec::new();
        reader.read_to_end(&mut buffer)?;
        buffer
    }};
}

#[derive(Parser, Debug)]
#[clap(version)]
struct Args {
    #[command(subcommand)]
    cmd: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Apply UPS patch to rom
    ///
    /// Takes target rom, ups patch, output
    Apply {
        #[clap(short, long)]
        target: Option<PathBuf>,

        #[clap(short, long)]
        patch: Option<PathBuf>,

        #[clap(short, long)]
        output: Option<PathBuf>,
    },
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();

    match args.cmd {
        Commands::Apply {
            target,
            patch,
            output,
        } => {
            let target = file_to_vec!(target.unwrap_or(PathBuf::from(".")));
            let patch = file_to_vec!(patch.unwrap_or(PathBuf::from(".")));
            let output = output.unwrap_or(PathBuf::from("."));
            // for v in &buffer[..4] {
            //     println!("Byte: {}", v);
            // }
        }
    }
    Ok(())
}
