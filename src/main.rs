use std::{
    fs::{self, OpenOptions},
    io::Write,
    path::PathBuf,
};

use clap::{Args, Parser, Subcommand};

use crate::QnErrors::DocumentsNotFound;

/// Simple program to write quick notes
#[derive(Parser)]
#[command(version, about, long_about = None)]
#[command(propagate_version = true)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Args)]
struct NoteArgs {
    #[arg(short, long, default_value_t = false)]
    bold: bool,

    #[arg(short, long, default_value_t = false)]
    italics: bool,

    content: Vec<String>,
}

#[derive(Subcommand)]
enum Commands {
    Note(NoteArgs),
}

fn main() {
    let cli = Cli::parse();

    match &cli.command {
        Commands::Note(args) => run_create_note(args),
    }
}

#[derive(Debug)]
pub enum QnErrors {
    DocumentsNotFound,
}

fn resolve_path() -> Result<PathBuf, QnErrors> {
    dirs::document_dir()
        .map(|dir| dir.join("QuickNotes").join("notes.md"))
        .ok_or(DocumentsNotFound)
}

fn run_create_note(args: &NoteArgs) {
    let mut content = args.content.join(" ");

    let path = resolve_path().unwrap();
    if let Err(e) = path.parent().map_or(Ok(()), fs::create_dir_all) {
        eprintln!("Couldn't create parent dir for file: {}", e);
    }
    let mut file = OpenOptions::new()
        .write(true)
        .append(true)
        .create(true)
        .open(path)
        .unwrap();

    if args.bold {
        content = format!("**{}**", content);
    }
    if args.italics {
        content = format!("*{}*", content);
    }

    if let Err(e) = writeln!(file, "{}", content) {
        eprintln!("Couldn't write to file: {}", e);
    }
}
