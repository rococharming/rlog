mod app;
mod cli;
mod filter;
mod stats;

use crate::app::run;
use crate::cli::Cli;
use clap::Parser;
use std::process;

fn main() {
    let cli = Cli::parse();

    if let Err(e) = run(cli.command) {
        eprintln!("rlog error: {}", e);
        process::exit(1);
    }
}
