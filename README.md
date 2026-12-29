# primitive implementation of [log](https://github.com/rust-lang/log) for [Rust](https://github.com/rust-lang)

## installation
Not published on crates.io yet; add it as a git dependency in your `Cargo.toml`:
```toml
[dependencies]
raalog = { git = "https://github.com/AlexanderARodin/raalog.git", branch = "main" }
```

## usage
```rust
use std::result::Result;
use raalog::{error, trace};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    log_init()?;

    trace!("############\n<-----\n.\n ");
    Ok(())
}

//  //  //  //  //  //  //  //
fn log_init() -> Result<(), Box<dyn std::error::Error>> {
    raalog::init()?
        .set_file_mode("/tmp/rust_debug.log")?
        .set_level(raalog::LevelFilter::Trace);

    trace!("\n.\n----->\n############");
    set_panic_hook();
    Ok(())
}

//  //  //  //  //  //  //  //
fn set_panic_hook() {
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        error!("############\nFATAL!\n{}\n<-----\n.\n ", info);
        hook(info);
    }));
}
```

## per-line id
```rust
use raalog::info;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let logger = raalog::init()?;
    logger.set_id("worker-1");
    info!("request handled");
    logger.clear_id();
    Ok(())
}
```

## buffered logging
`set_buffer_mode()` writes formatted lines into a caller-owned `'static` buffer, so declare it as a `static`:

```rust
use raalog::info;
use std::sync::RwLock;

static LOG_BUFFER: RwLock<Vec<String>> = RwLock::new(Vec::new());

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let logger = raalog::init()?;
    logger.set_buffer_mode(&LOG_BUFFER);

    info!("captured message");

    let lines = LOG_BUFFER.read().unwrap();
    assert_eq!(lines.as_slice(), ["[ INFO] : captured message"]);
    Ok(())
}
```

## logging modes
- [x] silent — `set_silent_mode()`
- [x] to buffer — `set_buffer_mode()`
- [x] to stderr — `set_stderr_mode()`
- [x] to stdout — `set_stdout_mode()`
- [x] to file — `set_file_mode()`
- [x] to file + stderr — `set_file_and_stderr_mode()`

## others
- [x] multi-line
- [x] optional per-line id — `set_id()` / `clear_id()`, off by default
- [x] idempotent `init()` — repeated calls return the same logger instead of failing
- [x] I/O errors from file writes/flushes are reported to stderr (best-effort, never panics)

## TODO (post-freeze)
- [ ] ratatui integration: buffer sink rendered into a log pane; add bounded buffer (ring, drop-oldest) against unbounded memory growth, plus `clear()`/`drain()` and a sequence counter for incremental reads
- [ ] combined sinks (e.g. file + buffer) for TUI apps that also want persistent logs
