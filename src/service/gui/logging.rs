use colored::{ColoredString, Colorize};
use log::{Level, LevelFilter, Log, Metadata, Record};
use std::sync::OnceLock;
use tokio::sync::mpsc;

static LOG_SENDER: OnceLock<mpsc::UnboundedSender<String>> = OnceLock::new();

trait RecordDisplay {
    fn display(&self) -> ColoredString;
}

impl RecordDisplay for Level {
    fn display(&self) -> ColoredString {
        match self {
            Level::Error => "E".red().bold(),
            Level::Warn => "W".truecolor(219, 113, 13).bold(),
            Level::Info => "I".bold(),
            Level::Debug => "D".normal().purple(),
            Level::Trace => "T".normal().truecolor(105, 105, 105),
        }
    }
}

struct Logger;

impl Log for Logger {
    fn enabled(&self, metadata: &Metadata) -> bool {
        metadata.level() <= log::Level::Info
    }

    fn log(&self, record: &Record) {
        if self.enabled(record.metadata()) {
            let msg = format!(
                "[{}][{}:{}] {}",
                record.level().display(),
                record.file().unwrap_or("unknown").truecolor(105, 105, 105),
                record
                    .line()
                    .unwrap_or_default()
                    .to_string()
                    .truecolor(105, 105, 105),
                record.args()
            );

            println!("{}", msg);

            // TODO: pass on log to gui (this works, just disabled for performance)
            // if let Some(sender) = LOG_SENDER.get() {
            //     let _ = sender.send(msg);
            // }
        }
    }
    fn flush(&self) {}
}

static LOGGER: Logger = Logger;

pub fn init() -> mpsc::UnboundedReceiver<String> {
    let (tx, rx) = mpsc::unbounded_channel();

    let _ = LOG_SENDER.set(tx);

    log::set_logger(&LOGGER).expect("Failed to set logger");
    log::set_max_level(LevelFilter::Info);

    rx
}
