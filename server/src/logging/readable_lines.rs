use std::fmt::{self, Write};

use tracing::{Event, Level, Subscriber};
use tracing_log::NormalizeEvent;
use tracing_subscriber::fmt::format::Writer;
use tracing_subscriber::fmt::{FmtContext, FormatEvent, FormatFields, FormattedFields};
use tracing_subscriber::registry::LookupSpan;

use super::areas::area;

pub const RESET: &str = "\x1b[0m";
pub const BOLD: &str = "\x1b[1m";
pub const DIM: &str = "\x1b[2m";
pub const ACCENT: &str = "\x1b[38;5;105m";
const RED: &str = "\x1b[31m";
const GREEN: &str = "\x1b[32m";
const YELLOW: &str = "\x1b[33m";
const BLUE: &str = "\x1b[34m";

const TIME_FORMAT: &str = "%Y-%m-%d %H:%M:%S";
const LEVEL_WIDTH: usize = 5;
const AREA_WIDTH: usize = 9;

pub struct ReadableLines;

fn level_color(level: &Level) -> &'static str {
    match *level {
        Level::ERROR => RED,
        Level::WARN => YELLOW,
        Level::INFO => GREEN,
        _ => BLUE,
    }
}

fn paint(writer: &mut Writer<'_>, style: &str, text: &str) -> fmt::Result {
    if writer.has_ansi_escapes() { write!(writer, "{style}{text}{RESET}") } else { writer.write_str(text) }
}

impl<S, N> FormatEvent<S, N> for ReadableLines
where
    S: Subscriber + for<'span> LookupSpan<'span>,
    N: for<'writer> FormatFields<'writer> + 'static,
{
    fn format_event(&self, context: &FmtContext<'_, S, N>, mut writer: Writer<'_>, event: &Event<'_>) -> fmt::Result {
        let normalized = event.normalized_metadata();
        let metadata = normalized.as_ref().unwrap_or_else(|| event.metadata());

        paint(&mut writer, DIM, &chrono::Utc::now().format(TIME_FORMAT).to_string())?;
        writer.write_str("  ")?;
        paint(&mut writer, level_color(metadata.level()), &format!("{:<LEVEL_WIDTH$}", metadata.level().as_str()))?;
        writer.write_str("  ")?;
        paint(&mut writer, ACCENT, &format!("{:<AREA_WIDTH$}", area(metadata.target())))?;
        writer.write_str("  ")?;
        context.format_fields(writer.by_ref(), event)?;

        for span in context.event_scope().into_iter().flat_map(|scope| scope.from_root()) {
            let extensions = span.extensions();
            if let Some(fields) = extensions.get::<FormattedFields<N>>().filter(|fields| !fields.is_empty()) {
                writer.write_str("  ")?;
                paint(&mut writer, DIM, &format!("[{}]", fields.fields))?;
            }
        }
        writeln!(writer)
    }
}
