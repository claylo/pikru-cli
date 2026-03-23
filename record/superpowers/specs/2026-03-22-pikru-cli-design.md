# pikru-cli Design Spec

## Purpose

A CLI tool for rendering pikchr diagram markup to SVG, built on bearcove's ecosystem (`pikru` for rendering/parsing, `figue` for argument parsing). Mirrors the pikchr C CLI's interface with an added `--validate` flag for parse-only checking.

## CLI Interface

```
pikru [--validate] [--dark-mode] [--dont-stop] FILE ...
pikru --help
pikru --version
```

- `FILE ...` — one or more pikchr source files. `-` means stdin.
- `--validate` — parse-only mode. Silent on success (exit 0), ariadne diagnostics on failure (exit 1). Mutually exclusive with `--dark-mode`; if combined, print error and exit 2.
- `--dark-mode` — render SVG with CSS `light-dark()` variables for dark mode support.
- `--dont-stop` — continue processing remaining files after an error (default: stop on first error).
- `--help`, `--version` — provided by `figue::FigueBuiltins`. (`--completions <shell>` also available via builtins.)

All SVG output goes to stdout. All diagnostics go to stderr.

## Architecture

Single-binary, synchronous CLI. Three layers:

```
main() → figue arg parsing → file processing loop → pikru library calls
```

### Args Struct

```rust
use facet::Facet;
use figue as args;

#[derive(Facet)]
struct Args {
    /// Parse-only validation, no SVG output
    #[facet(args::named)]
    validate: bool,

    /// Generate dark-mode SVG (CSS variables)
    #[facet(args::named)]
    dark_mode: bool,

    /// Continue processing after errors
    #[facet(args::named)]
    dont_stop: bool,

    /// Input files ("-" for stdin)
    #[facet(args::positional)]
    files: Vec<String>,

    #[facet(flatten)]
    builtins: figue::FigueBuiltins,
}
```

### Processing Flow

1. Parse args via `figue::from_std_args().unwrap()` (auto-exits on `--help`/`--version`)
2. Validate flag combinations:
   - `--validate` + `--dark-mode` → error to stderr, exit 2
   - No files provided → error to stderr, exit 2
3. Build `RenderOptions` from flags: `css_variables = dark_mode`
4. For each file (or `-` for stdin):
   - Read source text (filename for diagnostics, `<stdin>` for `-`)
   - **If `--validate`:** call `pikru::parse::parse(&source)`
     - `Ok(_)` → silent, continue
     - `Err(e)` → print `e.to_report(filename, &source)` to stderr, mark failure
   - **Else (render):** parse first with `pikru::parse::parse(&source)` to catch errors with correct filenames, then `pikru::pikchr_with_options(&source, &opts)`
     - Parse `Err(e)` → print `e.to_report(filename, &source)` to stderr, mark failure
     - Render `Ok(svg)` → print svg to stdout
     - Render `Err(report)` → print report to stderr, mark failure (note: render/macro errors will show `<input>` as source name — this is a pikru library limitation)
5. If any file failed and `--dont-stop` is not set → exit 1 on first failure
6. If any file failed and `--dont-stop` is set → exit 1 after processing all files
7. Exit 0 if all files succeeded

### Error Reporting

pikru's `PikruError::to_report(source_name, source)` produces ariadne-formatted diagnostics with:
- Colorized output
- Source span highlighting
- Contextual suggestions (e.g., "did you mean X?")

The filename is passed as `source_name` so errors point to the right file.

### Exit Codes

| Code | Meaning |
|------|---------|
| 0    | All files processed successfully |
| 1    | One or more files had errors |
| 2    | Usage error (bad flag combination, no files) |

## Dependencies

| Crate | Purpose |
|-------|---------|
| `pikru` | Pikchr parsing and SVG rendering |
| `figue` + `facet` | CLI argument parsing |
| `anyhow` | Top-level error handling |

Rust edition 2024, minimum Rust version 1.90.0 (required by figue/facet).

## Project Structure

```
pikru-cli/
  Cargo.toml
  src/
    main.rs       # Entry point, arg parsing, file loop
  justfile        # build/check/test commands
```

Single file (`main.rs`) — the entire tool is ~100 lines. No modules needed.

## What This Does Not Do

- No HTML wrapper output (pikchr's `--svg-only` is our default and only mode)
- No config files or env vars (no `figue::builder()` layering needed)
- No async
- No subcommands
