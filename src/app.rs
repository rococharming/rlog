use crate::cli::{Commands, Level};
use crate::filter::matches_filter;
use crate::stats::calculate_stats;
use std::fs::File;
use std::io::{BufRead, BufReader, Result};
use std::path::Path;

pub fn run(command: Commands) -> Result<()> {
    match command {
        Commands::View {
            file,
            level,
            contains,
        } => {
            print_matching_lines(&file, level.as_ref(), contains.as_deref())?;
        }
        Commands::Stats {
            file,
            level,
            contains,
        } => {
            print_stats(&file, level.as_ref(), contains.as_deref())?;
        }
    }

    Ok(())
}

/// 读取日志文件并并打印匹配的行
fn print_matching_lines(path: &Path, level: Option<&Level>, contain: Option<&str>) -> Result<()> {
    // 打开文件
    let file = File::open(path)?;

    // 包装成 BufReader，给文件读取增加缓冲，提高逐行读取效率
    let reader = BufReader::new(file);

    for line in reader.lines() {
        let line = line?;
        if matches_filter(&line, level, contain) {
            println!("{}", line);
        }
    }

    Ok(())
}

/// 根据传入级别和关键字统计日志级别
fn print_stats(path: &Path, level: Option<&Level>, contain: Option<&str>) -> Result<()> {
    // 打开文件
    let file = File::open(path)?;

    // 包装成 BufReader，给文件读取增加缓冲，提高逐行读取效率
    let reader = BufReader::new(file);

    let lines = reader.lines().collect::<Result<Vec<_>>>()?;

    let stats = calculate_stats(lines.iter().map(|line| line.as_str()), level, contain);

    println!("TRACE: {}", stats.trace);
    println!("DEBUG: {}", stats.debug);
    println!("INFO: {}", stats.info);
    println!("WARN: {}", stats.warn);
    println!("ERROR: {}", stats.error);
    Ok(())
}
