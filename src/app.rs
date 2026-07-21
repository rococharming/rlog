use crate::cli::{Commands, Level};
use crate::filter::matches_filters;
use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::path::Path;

pub fn run(command: Commands) -> io::Result<()> {
    match command {
        Commands::View {
            file,
            level,
            contains,
        } => {
            print_matching_lines(&file, level.as_ref(), contains.as_deref())?;
        }

        Commands::Stats {
            file: _,
            level: _,
            contains: _,
        } => {}
    }

    Ok(())
}

fn print_matching_lines(
    path: &Path,
    level: Option<&Level>,
    contain: Option<&str>,
) -> io::Result<()> {
    // 打开日志文件
    let file = File::open(path)?;

    // 包装成行缓冲器
    let reader = BufReader::new(file);

    for line in reader.lines() {
        let line = line?;
        if matches_filters(&line, level, contain) {
            println!("{}", line);
        }
    }

    Ok(())
}
