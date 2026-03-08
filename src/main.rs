use clap::Parser;
use std::io;
use std::process::ExitCode;

use rs_grok_pattern_checker::Builder;

#[derive(Parser)]
#[command(version, about, long_about = None)]
struct Args {
    /// Grok pattern to use for matching
    #[arg(short, long)]
    pattern: String,

    /// Whether to only include named captures (aliases)
    #[arg(short = 'a', long, action = clap::ArgAction::Set, default_value_t = true)]
    alias_only: bool,
}

fn sub() -> Result<(), io::Error> {
    let args = Args::parse();
    let bldr: Builder = Builder::default();
    bldr.stdin2texts2match2stdout_default(&args.pattern, args.alias_only)?;
    Ok(())
}

fn main() -> ExitCode {
    sub().map(|_| ExitCode::SUCCESS).unwrap_or_else(|e| {
        eprintln!("{e}");
        ExitCode::FAILURE
    })
}
