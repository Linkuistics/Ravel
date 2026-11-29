use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};

/// Regenerate or check the decomposition catalogue's navigation views.
///
/// Examples:
///   catalogue generate
///   catalogue check --dir plugins/design/craft/decomposition-design/references/catalogue
#[derive(Parser)]
#[command(version, verbatim_doc_comment)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Rewrite every generated view from guide.md and entry-*.md.
    Generate {
        /// Catalogue directory (default: the skill's catalogue, from the design pack's folder).
        #[arg(long, default_value = decomposition_catalogue::DEFAULT_DIR)]
        dir: PathBuf,
    },
    /// Fail if any view, header or index disagrees with the guide and entries.
    Check {
        /// Catalogue directory (default: the skill's catalogue, from the design pack's folder).
        #[arg(long, default_value = decomposition_catalogue::DEFAULT_DIR)]
        dir: PathBuf,
    },
}

fn main() -> ExitCode {
    let (verb, result) = match Cli::parse().command {
        Command::Generate { dir } => ("generated", decomposition_catalogue::write(&dir)),
        Command::Check { dir } => ("checked", decomposition_catalogue::check(&dir)),
    };
    match result {
        Ok(n) => {
            println!("catalogue: {verb} {n} view(s)");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("{e}");
            eprintln!(
                "catalogue: fix the sources, then run `catalogue generate` and `catalogue check`"
            );
            ExitCode::FAILURE
        }
    }
}
