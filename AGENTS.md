# AGENTS.md

## Project
`raalog` — a minimalist, synchronous implementation of the `log` facade in Rust (2021 edition) with multi-line output, optional line IDs, and multiple output sinks (`silent`, `Buffer`, `Stderr`, `Stdout`, `File`, `File + Stderr`).

- `src/lib.rs` — public API, re-exports (`debug`, `error`, `info`, `trace`, `warn`, `LevelFilter`), and crate-level docs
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
- Keep `init()` idempotent and return `&'static RaaLogger` for fluent method chaining.
- Serialize tests that mutate global `RAA_LOGGER` state to avoid race conditions.

## Limitations
- No shell access: ask the user via `question` for git commits/pushes, adding dependencies, or running custom commands.
- Do not modify `Cargo.lock` or `target/` manually.

## Workflow
1. Explore and read relevant files before editing.
2. Make small, focused edits matching existing style.
3. Run `tools.mcp_cargo.check` while iterating and `tools.mcp_cargo.verify` (`fmt-check`, `clippy`, `test`) before finishing.
4. Update `README.md` and doc-tests in `src/lib.rs` whenever public API or usage examples change.

