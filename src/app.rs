use crate::cli::Commands;
use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::path::Path;

pub fn run(command: Commands) -> io::Result<()> {
    match command {
        Commands::View {
            file,
            level: _,
            contains: _,
        } => {
            print_lines(&file)?;
        }

        Commands::Stats {
            file,
            level: _,
            contains: _,
        } => {
            print_lines(&file)?;
        }
    }

    Ok(())
}

fn print_lines(path: &Path) -> io::Result<()> {
    let file = File::open(path)?;

    let reader = BufReader::new(file);

    for line in reader.lines() {
        let line = line?;
        println!("{}", line);
    }

    Ok(())
}
