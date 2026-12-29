# AGENTS.md

## Project
`raalog` — a minimalist, synchronous implementation of the `log` facade in Rust (2021 edition) with multi-line output, optional line IDs, and multiple output sinks (`silent`, `Buffer`, `Stderr`, `Stdout`, `File`, `File + Stderr`).

- `src/lib.rs` — public API (`init`), re-exports (`RaaLogger`, `InitError`, `debug`, `error`, `info`, `trace`, `warn`, `LevelFilter`), and crate-level docs with a doc-test
- `src/logger.rs` — `RaaLogger` state, output modes, thread synchronization, and `log::Log` implementation
- `src/logger/converter.rs` — multi-line message formatting and visual prefixes (`*`, `│`, `└`)
- `tests/` — integration tests
- `examples/` — usage examples
- `README.md` — installation and usage examples

## Tools
- `tools.mcp_explore.*` — read-only exploration; each takes `{ args?: string[] }`:
  `tree [dir=.] [depth=2]`, `find <pattern> [dir=.]`, `grep <pattern> [dir=.]`,
  `read <file> [start_line=1] [max_lines=120]`, `tail <file> [lines=80]`, `git-status [dir=.]`
- `tools.mcp_cargo.*` — non-destructive checks/builds; each takes `{ args?: string[] }`:
  `check`, `fmt-check` (read-only), `clippy`, `test`, `verify`, `build`, `release`
- Prefer to use these instead of built-in shell/read/grep/glob if possible; `verify` runs `fmt-check` → `clippy` → `test`.
- If a needed operation is not exposed, ask the user via `question`.

## Conventions
- Keep dependencies minimal: only the `log` crate is allowed in `[dependencies]`; use synchronous `std` only (no async runtimes).
- Write all code, doc-comments, and comments in English.
- Never panic on runtime I/O errors during logging (best-effort reporting to `stderr` instead); recover poisoned locks via `.unwrap_or_else(|e| e.into_inner())`.
- Keep `init()` idempotent and return `Result<&'static RaaLogger, InitError>` for fluent method chaining; re-init of this logger succeeds, a foreign logger yields `InitError`.
- Public setters are chainable (`-> &Self`); fallible ones return `std::io::Result<&Self>` (e.g. `set_file_mode`, `set_file_and_stderr_mode`). No `anyhow`/`eyre` — use `std::io::Error` or crate-local error types.
- Available sinks: `set_silent_mode`, `set_buffer_mode(&'static RwLock<Vec<String>>)`, `set_stderr_mode`, `set_stdout_mode`, `set_file_mode(path)`, `set_file_and_stderr_mode(path)`; optional per-line id via `set_id(...)` / `clear_id()`.
- Serialize tests that mutate global `RAA_LOGGER` state to avoid race conditions.

## Limitations
- No shell access: ask the user via `question` for git commits/pushes, adding dependencies, or running custom commands.
- Do not modify `Cargo.lock` or `target/` manually.

## Workflow
1. Explore and read relevant files before editing.
2. Make small, focused edits matching existing style.
3. Run `tools.mcp_cargo.check` while iterating and `tools.mcp_cargo.verify` (`fmt-check`, `clippy`, `test`) before finishing.
4. Update `README.md` and doc-tests in `src/lib.rs` whenever public API or usage examples change.

