//! Minimal synchronous logger implementation for the [`log`] facade.
//!
//! Supports silent, buffer, stderr, stdout, file, and file + stderr modes,
//! multi-line messages, and an optional per-line id.
//!
//! ```
//! use raalog::{info, LevelFilter};
//!
//! let logger = raalog::init().unwrap();
//! logger.set_level(LevelFilter::Info);
//! info!("hello from raalog");
//! ```

mod logger;

pub use logger::{InitError, RaaLogger};

pub use log::{debug, error, info, trace, warn};

pub use log::LevelFilter;

//  //  //  //  //  //  //  //

pub fn init() -> std::result::Result<&'static RaaLogger, InitError> {
    RaaLogger::init()
}
