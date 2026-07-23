use crate::cli::Level;

// 判断每一行是否需要过滤
pub fn matches_filter(line: &str, level: Option<&Level>, contains: Option<&str>) -> bool {
    if let Some(keyword) = contains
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

pub(crate) fn parse_level(line: &str) -> Option<&Level> {
    if line.contains(" ERROR ") {
        Some(&Level::Error)
    } else if line.contains(" WARN ") {
        Some(&Level::Warn)
    } else if line.contains(" INFO ") {
        Some(&Level::Info)
    } else if line.contains(" DEBUG ") {
        Some(&Level::Debug)
    } else if line.contains(" TRACE ") {
        Some(&Level::Trace)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn matches_without_filters() {
        let line = "[2026-07-20T09:30:00Z INFO rlog::app] started";

        assert!(matches_filter(line, None, None))
    }

    #[test]
    fn filters_by_keyword() {
        let line = "[2026-07-20T09:32:45Z ERROR rlog::network] connection failed";

        assert!(matches_filter(line, None, Some("connection")));
        assert!(!matches_filter(line, None, Some("storage")));
    }

    #[test]
    fn filters_by_level() {
        let line = "[2026-07-20T09:32:45Z ERROR rlog::network] connection failed";

        assert!(matches_filter(line, Some(&Level::Error), None));
        assert!(!matches_filter(line, Some(&Level::Warn), None));
    }
}
