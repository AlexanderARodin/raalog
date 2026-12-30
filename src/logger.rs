use log::{Metadata, Record};
use std::sync::RwLock;

mod converter;

//  //  //  //  //  //  //  //
static RAA_LOGGER: RaaLogger = RaaLogger {
    mode: RwLock::new(RaaLoggerMode::Stderr),
    id: RwLock::new(None),
};
//  //  //  //  //  //  //  //
enum RaaLoggerMode {
    Silent,
    Stderr,
    Stdout,
    Buffer(&'static RwLock<Vec<String>>),
    File(std::sync::Mutex<std::fs::File>),
    FileAndStderr(std::sync::Mutex<std::fs::File>),
}

//  //  //  //  //  //  //  //
/// Error returned by [`RaaLogger::init`] when a different logger is already installed.
#[derive(Debug)]
pub struct InitError(log::SetLoggerError);

impl std::fmt::Display for InitError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "another logger is already installed: {}", self.0)
    }
}
impl std::error::Error for InitError {}

//  //  //  //  //  //  //  //
pub struct RaaLogger {
    mode: RwLock<RaaLoggerMode>,
    id: RwLock<Option<String>>,
}

impl RaaLogger {
    /// Installs the global `raalog` logger and returns it for fluent chaining.
    ///
    /// Calling this again when `raalog` is already installed returns the same
    /// logger. The maximum level defaults to `Info` on first installation and is
    /// left unchanged on repeated calls; use [`RaaLogger::set_level`] to change it.
    ///
    /// Returns [`InitError`] if a different logger is already installed.
    pub fn init() -> std::result::Result<&'static Self, InitError> {
        if let Err(ee) = log::set_logger(&RAA_LOGGER) {
            // A logger is already installed; treat it as ours only if it really is.
            if !std::ptr::eq(log::logger(), &RAA_LOGGER) {
                return Err(InitError(ee));
            }
        } else {
            log::set_max_level(log::LevelFilter::Info);
        }
        Ok(&RAA_LOGGER)
    }

    /// Sets the maximum level that will be logged.
    pub fn set_level(&self, level: log::LevelFilter) -> &Self {
        log::set_max_level(level);
        self
    }

    /// Logs to the given file, creating or appending to it.
    pub fn set_file_mode<P: AsRef<std::path::Path>>(&self, file_name: P) -> std::io::Result<&Self> {
        let file = Self::open_append_file(file_name)?;
        self.set_mode(RaaLoggerMode::File(file));
        Ok(self)
    }
    /// Logs to both a file and stderr.
    pub fn set_file_and_stderr_mode<P: AsRef<std::path::Path>>(
        &self,
        file_name: P,
    ) -> std::io::Result<&Self> {
        let file = Self::open_append_file(file_name)?;
        self.set_mode(RaaLoggerMode::FileAndStderr(file));
        Ok(self)
    }

    /// Logs each formatted message to a caller-owned `'static` buffer.
    pub fn set_buffer_mode(&self, buf: &'static RwLock<Vec<String>>) -> &Self {
        self.set_mode(RaaLoggerMode::Buffer(buf))
    }
    /// Logs to stderr (the default mode).
    pub fn set_stderr_mode(&self) -> &Self {
        self.set_mode(RaaLoggerMode::Stderr)
    }
    /// Logs to stdout.
    pub fn set_stdout_mode(&self) -> &Self {
        self.set_mode(RaaLoggerMode::Stdout)
    }
    /// Disables logging output.
    pub fn set_silent_mode(&self) -> &Self {
        self.set_mode(RaaLoggerMode::Silent)
    }

    /// Sets an optional identifier printed on every log line:
    /// `[ERROR] (someId) : some info`. Use [`RaaLogger::clear_id`] to disable it.
    pub fn set_id<S: AsRef<str>>(&self, id: S) -> &Self {
        let mut slot = self.id.write().unwrap_or_else(|e| e.into_inner());
        *slot = Some(id.as_ref().to_string());
        self
    }

    /// Removes the identifier previously set by [`RaaLogger::set_id`].
    pub fn clear_id(&self) -> &Self {
        let mut slot = self.id.write().unwrap_or_else(|e| e.into_inner());
        *slot = None;
        self
    }
}

//  //  //  //  //  //  //  //
//        internal          //
//  //  //  //  //  //  //  //
impl RaaLogger {
    fn open_append_file<P: AsRef<std::path::Path>>(
        file_name: P,
    ) -> std::io::Result<std::sync::Mutex<std::fs::File>> {
        let file = std::fs::File::options()
            .append(true)
            .create(true)
            .open(file_name)?;
        Ok(std::sync::Mutex::new(file))
    }

    fn set_mode(&self, new_mode: RaaLoggerMode) -> &Self {
        let mode: &mut RaaLoggerMode = &mut self.mode.write().unwrap_or_else(|e| e.into_inner());
        *mode = new_mode;

        self
    }

    fn log_to_buffer(b: &RwLock<Vec<String>>, s: String) {
        let buf: &mut Vec<String> = &mut b.write().unwrap_or_else(|e| e.into_inner());
        buf.push(s);
    }

    fn log_to_file(mut file: &std::fs::File, bytes: &[u8]) -> std::io::Result<()> {
        use std::io::Write;
        file.write_all(bytes)
    }

    fn report_io_error(context: &str, err: std::io::Error) {
        use std::io::Write;
        let _ = writeln!(
            std::io::stderr().lock(),
            "raalog: {} failed: {}",
            context,
            err
        );
    }

    fn reformat(record: &Record, id: Option<&str>) -> String {
        let message = record.args().to_string();
        let parsed = converter::convert_to_lines(&message);
        let mut result = String::new();

        for line in parsed {
            if !result.is_empty() {
                result.push('\n');
            }
            let sign = match line.1 {
                converter::LinePosition::Single => ':',
                converter::LinePosition::First => '*',
                converter::LinePosition::Middle => '│',
                converter::LinePosition::Last => '└',
            };
            result.push_str(&match id {
                Some(id) => format!("[{:>5}] ({}) {} {}", record.level(), id, sign, line.0),
                None => format!("[{:>5}] {} {}", record.level(), sign, line.0),
            });
        }

        result
    }
}

//  //  //  //  //  //  //  //
//        log::Log          //
//  //  //  //  //  //  //  //
impl log::Log for RaaLogger {
    fn enabled(&self, metadata: &Metadata) -> bool {
        let mode: &RaaLoggerMode = &self.mode.read().unwrap_or_else(|e| e.into_inner());
        match mode {
            RaaLoggerMode::Silent => false,
            _ => metadata.level() <= log::max_level(),
        }
    }

    fn log(&self, record: &Record) {
        if !self.enabled(record.metadata()) {
            return;
        }

        // 1. Check the mode: if Silent, rerurn w\o any allocation
        let mode = &*self.mode.read().unwrap_or_else(|e| e.into_inner());
        if matches!(mode, RaaLoggerMode::Silent) {
            return;
        }

        let id = self.id.read().unwrap_or_else(|e| e.into_inner()).clone();
        let mut s = Self::reformat(record, id.as_deref());

        // 2. Buffer-mode keep unthouched (no '\n' at the end)
        if let RaaLoggerMode::Buffer(buf) = mode {
            RaaLogger::log_to_buffer(buf, s);
            return;
        }

        // 3. Allocate exactly 1 byte and append '\n'
        s.reserve(1);
        s.push('\n');
        let bytes = s.as_bytes();

        use std::io::Write;
        match mode {
            RaaLoggerMode::File(file) => {
                let file = file.lock().unwrap_or_else(|e| e.into_inner());
                if let Err(e) = RaaLogger::log_to_file(&file, bytes) {
                    Self::report_io_error("file write", e);
                }
            }
            RaaLoggerMode::FileAndStderr(file) => {
                let _ = std::io::stderr().lock().write_all(bytes);
                let file = file.lock().unwrap_or_else(|e| e.into_inner());
                if let Err(e) = RaaLogger::log_to_file(&file, bytes) {
                    Self::report_io_error("file write", e);
                }
            }
            RaaLoggerMode::Stderr => {
                let _ = std::io::stderr().lock().write_all(bytes);
            }
            RaaLoggerMode::Stdout => {
                let _ = std::io::stdout().lock().write_all(bytes);
            }
            RaaLoggerMode::Silent | RaaLoggerMode::Buffer(_) => unreachable!(),
        }
    }
    //    fn log(&self, record: &Record) {
    //        if !self.enabled(record.metadata()) {
    //            return;
    //        }
    //        let id: Option<String> = self.id.read().unwrap_or_else(|e| e.into_inner()).clone();
    //        let s = Self::reformat(record, id.as_deref());
    //        let mode: &RaaLoggerMode = &self.mode.read().unwrap_or_else(|e| e.into_inner());
    //        // Stdout/stderr writes are best-effort: their errors are intentionally ignored.
    //        match mode {
    //            RaaLoggerMode::Silent => {}
    //            RaaLoggerMode::File(file) | RaaLoggerMode::FileAndStderr(file) => {
    //                if matches!(mode, RaaLoggerMode::FileAndStderr(_)) {
    //                    use std::io::Write;
    //                    let _ = writeln!(std::io::stderr().lock(), "{}", s);
    //                }
    //                let file = file.lock().unwrap_or_else(|e| e.into_inner());
    //                if let Err(e) = RaaLogger::log_to_file(&file, &s) {
    //                    Self::report_io_error("file write", e);
    //                }
    //            }
    //            RaaLoggerMode::Buffer(buf) => {
    //                RaaLogger::log_to_buffer(buf, s);
    //            }
    //            RaaLoggerMode::Stderr => {
    //                use std::io::Write;
    //                let _ = writeln!(std::io::stderr().lock(), "{}", s);
    //            }
    //            RaaLoggerMode::Stdout => {
    //                use std::io::Write;
    //                let _ = writeln!(std::io::stdout().lock(), "{}", s);
    //            }
    //        }
    //    }

    fn flush(&self) {
        let mode = self.mode.read().unwrap_or_else(|e| e.into_inner());
        if let RaaLoggerMode::File(file) | RaaLoggerMode::FileAndStderr(file) = &*mode {
            use std::io::Write;
            let file = file.lock().unwrap_or_else(|e| e.into_inner());
            if let Err(e) = (&*file).flush() {
                Self::report_io_error("file flush", e);
            }
        }
    }
}

//  //  //  //  //  //  //  //
//        TESTS             //
//  //  //  //  //  //  //  //
#[cfg(test)]
mod basic_validation {
    use super::*;
    use crate as raalog;
    use std::sync::{Mutex, MutexGuard, OnceLock};

    type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

    /// Serializes tests that touch global logger state and gives each one a
    /// deterministic baseline (Info level, no id, silent mode).
    struct TestGuard {
        _lock: MutexGuard<'static, ()>,
    }

    impl TestGuard {
        fn new() -> Self {
            static LOCK: OnceLock<Mutex<()>> = OnceLock::new();
            let lock = LOCK
                .get_or_init(|| Mutex::new(()))
                .lock()
                .unwrap_or_else(|e| e.into_inner());
            log::set_max_level(log::LevelFilter::Info);
            RAA_LOGGER.clear_id();
            RAA_LOGGER.set_silent_mode();
            Self { _lock: lock }
        }
    }

    impl Drop for TestGuard {
        fn drop(&mut self) {
            RAA_LOGGER.clear_id();
            RAA_LOGGER.set_silent_mode();
        }
    }

    #[test]
    fn single_init() -> Result<()> {
        let _g = TestGuard::new();
        let _ = raalog::init();
        Ok(())
    }

    #[test]
    fn double_init() -> Result<()> {
        let _g = TestGuard::new();
        let _ = raalog::init()?;
        RaaLogger::init().expect("double init of RaaLogger");
        Ok(())
    }

    static BUF_E: RwLock<Vec<String>> = RwLock::new(Vec::new());
    #[test]
    fn buffer_err() -> Result<()> {
        let _g = TestGuard::new();
        let _ = raalog::init();
        RAA_LOGGER.set_buffer_mode(&BUF_E);

        a_few_loggings();
        log::set_max_level(log::LevelFilter::Warn);
        a_few_loggings();
        log::set_max_level(log::LevelFilter::Debug);
        a_few_loggings();
        log::set_max_level(log::LevelFilter::Trace);
        a_few_loggings();
        log::set_max_level(log::LevelFilter::Error);
        a_few_loggings();

        let buf_content = format!("{:#?}", BUF_E.read().unwrap());
        let comparator = format!(
            "{:#?}",
            vec![
                "[ INFO] : some info",
                "[ WARN] : some warn",
                "[ERROR] : some error",
                "[ WARN] : some warn",
                "[ERROR] : some error",
                "[DEBUG] : some debug",
                "[ INFO] : some info",
                "[ WARN] : some warn",
                "[ERROR] : some error",
                "[TRACE] : some trace",
                "[DEBUG] : some debug",
                "[ INFO] : some info",
                "[ WARN] : some warn",
                "[ERROR] : some error",
                "[ERROR] : some error",
            ]
        );

        assert!(buf_content == comparator);

        Ok(())
    }
    //  //  //  //  //  //  //  //
    fn a_few_loggings() {
        log::trace!("some trace");
        log::debug!("some debug");
        log::info!("some info");
        log::warn!("some warn");
        log::error!("some error");
    }
    //  //  //  //  //  //  //  //

    #[test]
    fn id_in_lines() -> Result<()> {
        static BUF_ID: RwLock<Vec<String>> = RwLock::new(Vec::new());
        let _g = TestGuard::new();
        let _ = crate::init();
        RAA_LOGGER.set_buffer_mode(&BUF_ID);
        log::set_max_level(log::LevelFilter::Debug);

        // default: no id
        log::error!("plain");
        // with id, including a multi-line message
        RAA_LOGGER.set_id("someId");
        log::error!("with id");
        log::info!("line one\nline two");
        // cleared again
        RAA_LOGGER.clear_id();
        log::warn!("cleared");

        let buf_content = BUF_ID.read().unwrap().clone();
        assert!(
            buf_content
                == vec![
                    "[ERROR] : plain",
                    "[ERROR] (someId) : with id",
                    "[ INFO] (someId) * line one\n[ INFO] (someId) └ line two",
                    "[ WARN] : cleared",
                ]
        );

        Ok(())
    }

    #[test]
    fn file_and_stderr_writes_file() -> Result<()> {
        let _g = TestGuard::new();
        let _ = raalog::init();

        let path = std::env::temp_dir().join("raalog_file_and_stderr_test.log");
        let _ = std::fs::remove_file(&path);

        RAA_LOGGER.set_file_and_stderr_mode(&path)?;
        log::error!("hybrid message");
        log::logger().flush();

        let contents = std::fs::read_to_string(&path)?;
        assert!(contents.contains("[ERROR] : hybrid message"));

        let _ = std::fs::remove_file(&path);
        Ok(())
    }

    #[test]
    fn flush_does_not_panic() -> Result<()> {
        let _g = TestGuard::new();
        let _ = crate::init();
        log::logger().flush();
        Ok(())
    }
}
