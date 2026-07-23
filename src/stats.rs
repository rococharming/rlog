use crate::cli::Level;
use crate::filter::{matches_filter, parse_level};

#[derive(Debug, Default, PartialEq)]
pub struct LogStats {
    pub trace: usize,
    pub debug: usize,
    pub info: usize,
    pub warn: usize,
    pub error: usize,
}

impl LogStats {
    pub fn add(&mut self, level: &Level) {
        match level {
            Level::Trace => self.trace += 1,
            Level::Debug => self.debug += 1,
            Level::Info => self.info += 1,
            Level::Warn => self.warn += 1,
            Level::Error => self.error += 1,
        }
    }
}

pub fn calculate_stats<'a>(
    lines: impl IntoIterator<Item = &'a str>,
    level: Option<&Level>,
    contain: Option<&str>,
) -> LogStats {
    let mut stats = LogStats::default();

    for line in lines {
        if !matches_filter(line, level, contain) {
            continue;
        }

        if let Some(parsed_level) = parse_level(line) {
            stats.add(parsed_level);
        }
    }

    stats
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_all_levels() {
        let lines = [
            "[2026-07-20T09:29:00Z TRACE rlog::app] entering startup sequence",
            "[2026-07-20T09:29:30Z DEBUG rlog::config] resolved config path",
            "[2026-07-20T09:30:00Z INFO rlog::app] started",
            "[2026-07-20T09:31:00Z WARN rlog::network] slow",
            "[2026-07-20T09:32:00Z ERROR rlog::network] failed",
            "[2026-07-20T09:33:00Z INFO rlog::app] done",
        ];

        let stats = calculate_stats(lines, None, None);

        assert_eq!(
            stats,
            LogStats {
                trace: 1,
                debug: 1,
                info: 2,
                warn: 1,
                error: 1,
            }
        )
    }

    #[test]
    fn counts_after_keyword_filter() {
        let lines = [
            "[2026-07-20T09:29:00Z TRACE rlog::network] connection poll started",
            "[2026-07-20T09:29:30Z DEBUG rlog::network] connection timeout set",
            "[2026-07-20T09:30:00Z INFO rlog::app] started",
            "[2026-07-20T09:31:00Z WARN rlog::network] connection slow",
            "[2026-07-20T09:32:00Z ERROR rlog::network] connection failed",
        ];

        let stat = calculate_stats(lines, None, Some("network"));

        assert_eq!(
            stat,
            LogStats {
                trace: 1,
                debug: 1,
                info: 0,
                warn: 1,
                error: 1,
            }
        )
    }
}
