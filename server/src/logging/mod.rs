mod areas;
mod readable_lines;

use tracing::Subscriber;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::registry::LookupSpan;
use tracing_subscriber::util::SubscriberInitExt;
use tracing_subscriber::{EnvFilter, Layer};

use readable_lines::{ReadableLines, ACCENT, BOLD, DIM, RESET};

const DEFAULT_FILTER: &str = "server=debug,tower_http=debug";
const LOGO: &str = include_str!("logo.txt");
const LOGO_WIDTH: usize = 25;
const TITLE_LINE: usize = 5;

fn wants_full_lines() -> bool {
    std::env::var("LOG_FORMAT").is_ok_and(|format| format.trim().eq_ignore_ascii_case("full"))
}

fn wants_colors() -> bool {
    !std::env::var("NO_COLOR").is_ok_and(|value| !value.is_empty())
}

fn lines<S>() -> Box<dyn Layer<S> + Send + Sync>
where
    S: Subscriber + for<'span> LookupSpan<'span>,
{
    let layer = tracing_subscriber::fmt::layer().with_ansi(wants_colors());
    if wants_full_lines() { layer.boxed() } else { layer.event_format(ReadableLines).boxed() }
}

pub fn start() {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| DEFAULT_FILTER.into());
    tracing_subscriber::registry().with(filter).with(lines()).init();
    if wants_full_lines() {
        tracing::info!("Starting Typserif {}", env!("CARGO_PKG_VERSION"));
    } else if tracing::enabled!(tracing::Level::INFO) {
        println!("{}", banner(wants_colors()));
    }
}

fn banner(colored: bool) -> String {
    let paint = |style: &str, text: &str| if colored { format!("{style}{text}{RESET}") } else { text.to_string() };
    let mut banner = String::from("\n");
    for (number, line) in LOGO.lines().enumerate() {
        let beside = match number.checked_sub(TITLE_LINE) {
            Some(0) => paint(BOLD, "Typserif"),
            Some(1) => paint(DIM, concat!("Version ", env!("CARGO_PKG_VERSION"))),
            _ => String::new(),
        };
        let row = format!("  {}{beside}", paint(ACCENT, &format!("{line:<LOGO_WIDTH$}")));
        banner.push_str(row.trim_end());
        banner.push('\n');
    }
    banner
}

#[cfg(test)]
mod tests {
    use super::{banner, LOGO, LOGO_WIDTH};

    #[test]
    fn the_banner_shows_the_version_without_colors() {
        let plain = banner(false);
        assert!(plain.contains(env!("CARGO_PKG_VERSION")) && !plain.contains('\x1b'));
        assert!(LOGO.lines().all(|line| line.chars().count() < LOGO_WIDTH));
    }
}
