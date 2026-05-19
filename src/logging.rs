use tracing_subscriber::fmt;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;
use tracing_subscriber::{EnvFilter, Registry};

pub fn init_logging(debug: bool) {
    let default_filter = if debug { "debug" } else { "info" };
    let filter =
        EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new(default_filter));

    if debug {
        Registry::default()
            .with(filter)
            .with(fmt::layer().with_ansi(true).with_target(false))
            .init();
    } else {
        Registry::default()
            .with(filter)
            .with(fmt::layer().json())
            .init();
    }
}
