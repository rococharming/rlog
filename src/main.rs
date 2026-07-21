mod app;
mod cli;
mod filter;

use clap::Parser;
use cli::Cli;
use std::process;

fn main() {
    let cli = Cli::parse();

    if let Err(err) = app::run(cli.command) {
        eprintln!("rlog error: {}", err);
        process::exit(1);
    }
}
