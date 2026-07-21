use crate::cli::Level;

pub fn matches_filters(line: &str, level: Option<&Level>, contain: Option<&str>) -> bool {
    if let Some(keyword) = contain
        && !line.contains(keyword)
    {
        return false;
    }

    if let Some(expected_level) = level
        && parse_level(line) != Some(expected_level)
    {
        return false;
    }

    true
}

/// 从当前行日志解析出日志级别
fn parse_level(line: &str) -> Option<&Level> {
    if line.contains(" INFO ") {
        Some(&Level::Info)
    } else if line.contains(" WARN ") {
        Some(&Level::Warn)
    } else if line.contains(" ERROR ") {
        Some(&Level::Error)
    } else {
        None
    }
}
