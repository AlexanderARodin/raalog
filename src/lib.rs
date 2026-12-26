mod logger;

pub use logger::{InitError, RaaLogger};

#[allow(unused_imports)]
pub use log::{debug, error, info, trace, warn};

pub use log::LevelFilter;

//  //  //  //  //  //  //  //

pub fn init() -> std::result::Result<&'static RaaLogger, InitError> {
    RaaLogger::init()
}

