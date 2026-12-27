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
#[allow(unused_imports)]
use raalog::{debug, error, info, trace, warn};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    log_init()?;

    trace!("############\n<-----\n.\n ");
    Ok(())
}

//  //  //  //  //  //  //  //
fn log_init() -> Result<(), Box<dyn std::error::Error>> {
    raalog::init()?
        .set_file_mode(&"/tmp/rust_debug.log")?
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

## logging modes
- [x] silent
- [x] to Buffer
- [x] to StdErr
- [x] to StdOut
- [x] to File
- [x] to File + StdErr

## others
- [x] multi-line
- [x] optional per-line id — `set_id()` / `clear_id()`, off by default:
- [x] idempotent `init()` — repeated calls return the same logger instead of failing
- [x] I/O errors from file writes/flushes are reported to stderr (best-effort, never panics)
