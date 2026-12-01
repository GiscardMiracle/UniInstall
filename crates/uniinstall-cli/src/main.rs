use anyhow::Context;
use clap::{Parser, Subcommand};
use uniinstall_core::OsRelease;

/// Universal software installer for Linux.
#[derive(Debug, Parser)]
#[command(version, about)]
struct Cli {
    /// Show what would be done without executing anything.
    #[arg(long, global = true)]
    dry_run: bool,

    /// Increase output verbosity (-v, -vv).
    #[arg(short, long, global = true, action = clap::ArgAction::Count)]
    verbose: u8,

    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Install one or more packages.
    Install {
        #[arg(required = true)]
        packages: Vec<String>,
    },
    /// Search available sources for a package.
    Search { query: String },
    /// Show the detected distribution and available sources.
    Info,
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Command::Info => cmd_info(),
        Command::Install { packages } => {
            println!(
                "not implemented yet: install {packages:?} (dry_run={})",
                cli.dry_run
            );
            Ok(())
        }
        Command::Search { query } => {
            println!("not implemented yet: search {query:?}");
            Ok(())
        }
    }
}

fn cmd_info() -> anyhow::Result<()> {
    let os = OsRelease::detect().context("failed to detect the distribution")?;

    println!("Distribution : {}", os.pretty_name);
    println!("ID           : {}", os.id);
    if !os.id_like.is_empty() {
        println!("Based on     : {}", os.id_like.join(", "));
    }
    if let Some(version) = &os.version_id {
        println!("Version      : {version}");
    }
    println!("Family       : {:?}", os.family());
    Ok(())
}
