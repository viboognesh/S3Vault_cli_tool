use clap::{Parser, Subcommand};

use crate::{download_functions::download_file, upload_functions::upload_file};
mod download_functions;
mod upload_functions;

#[derive(Parser, Debug)]
#[command(author, version, about = "This tool manages encrypted files on an S3 bucket, with subcommands to upload a file (encrypts and uploads it) and download a file (decrypts and downloads it).", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Encrypts the file and uploads it to s3 bucket
    Upload {
        /// The path to the file.
        #[arg(short, long)]
        file_path: String,
        /// The password for encryption.
        #[arg(short, long)]
        password: String,
    },
    /// Decrypts the data and downloads file
    Download {
        /// The UUID of the file.
        #[arg(short, long)]
        file_uuid: String,
        /// The password for decryption.
        #[arg(short, long)]
        password: String,
    },
}

fn main() {
    let args = Cli::parse();

    match args.command {
        Commands::Upload {
            file_path,
            password,
        } => {
            upload_file(file_path, password);
        }
        Commands::Download {
            file_uuid,
            password,
        } => {
            download_file(file_uuid, password);
        }
    }
}
