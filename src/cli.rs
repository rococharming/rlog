use clap::{Parser, Subcommand, ValueEnum};
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(version, about = "A simple log filtering and analysis CLI")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Print log lines, optionally filtered bu level or keyword.
    View {
        /// Path to the log file
        file: PathBuf,

        /// Only show log lines with this level
        #[arg(long, value_enum)]
        level: Option<Level>,

        /// Only show log lines containing this text.
        #[arg(long)]
        contains: Option<String>,
    },

    /// Count log lines, optionally filtered by level or keyword.
    Stats {
        /// Path to the log file.
        file: PathBuf,

        /// Only count log lines with this level.
        #[arg(long, value_enum)]
        level: Option<Level>,

        /// Only show log lines containing this text.
        #[arg(long)]
        contains: Option<String>,
    },
}

#[derive(ValueEnum, Debug, Clone, PartialEq)]
pub enum Level {
    Trace,
    Debug,
    Info,
    Warn,
    Error,
}
