# pikru-cli Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build a CLI tool that renders pikchr diagram markup to SVG using bearcove's `pikru` and `figue` crates.

**Architecture:** Single-binary sync CLI. `figue` parses args into a flat struct, then a file processing loop calls `pikru` for validation or rendering. All SVG to stdout, all diagnostics to stderr.

**Tech Stack:** Rust (edition 2024), pikru 1.2.0, figue 2.0.0, facet 0.44.0, anyhow

**Spec:** `record/superpowers/specs/2026-03-22-pikru-cli-design.md`

**Note:** This machine is slow — do NOT run test suites without asking the user first. Ask before running `cargo test`.

---

## File Structure

| File | Responsibility |
|------|---------------|
| `Cargo.toml` | Package metadata, dependencies (pikru, figue, facet, anyhow) |
| `.gitignore` | Ignore `/target` |
| `src/main.rs` | Args struct, flag validation, file processing loop, main entry |
| `tests/cli.rs` | Integration tests — pikru library calls + binary exit code checks |
| `justfile` | Build, check, test, run commands |
| `tests/fixtures/hello.pikchr` | Valid test fixture: `box "Hello" arrow box "World"` |
| `tests/fixtures/bad.pikchr` | Invalid test fixture: intentional syntax error |

---

### Task 1: Project Scaffold

**Files:**
- Create: `Cargo.toml`
- Create: `.gitignore`
- Create: `src/main.rs`
- Create: `justfile`

- [ ] **Step 1: Create Cargo.toml and .gitignore**

`.gitignore`:
```
/target
```

```toml
[package]
name = "pikru-cli"
version = "0.1.0"
edition = "2024"
rust-version = "1.90.0"
description = "CLI tool for rendering pikchr diagrams to SVG"
license = "MIT"

[dependencies]
anyhow = "1"
facet = "0.44"
figue = "2"
pikru = "1.2"
```

- [ ] **Step 2: Create src/main.rs with Args struct and minimal main**

```rust
use std::process::ExitCode;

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

fn main() -> ExitCode {
    let args: Args = figue::from_std_args().unwrap();

    // Validate flag combinations
    if args.validate && args.dark_mode {
        eprintln!("error: --validate and --dark-mode are mutually exclusive");
        return ExitCode::from(2);
    }
    if args.files.is_empty() {
        eprintln!("error: no input files");
        return ExitCode::from(2);
    }

    eprintln!("TODO: process {} files", args.files.len());
    ExitCode::SUCCESS
}
```

- [ ] **Step 3: Create justfile**

```just
check:
    cargo check

build:
    cargo build

release:
    cargo build --release

test:
    cargo test

run *ARGS:
    cargo run -- {{ARGS}}
```

- [ ] **Step 4: Verify it compiles**

Run: `cargo check`
Expected: compiles with no errors. If figue/facet have compatibility issues, resolve them before proceeding.

- [ ] **Step 5: Verify arg parsing works**

Run: `cargo run -- --help`
Expected: help output showing `--validate`, `--dark-mode`, `--dont-stop`, and positional files.

Run: `cargo run -- test.pikchr`
Expected: "TODO: process 1 files"

- [ ] **Step 6: Commit**

```bash
git add .gitignore Cargo.toml Cargo.lock src/main.rs justfile
git commit -m "feat: scaffold pikru-cli with figue arg parsing"
```

---

### Task 2: File Reading and Processing Loop

**Files:**
- Modify: `src/main.rs`

- [ ] **Step 1: Add file reading and the validate path**

Replace the `TODO` in main with the full processing loop. Add these helper functions and the core logic:

```rust
use std::io::Read;

fn read_source(path: &str) -> anyhow::Result<(String, String)> {
    if path == "-" {
        let mut buf = String::new();
        std::io::stdin().read_to_string(&mut buf)?;
        Ok(("<stdin>".to_string(), buf))
    } else {
        let source = std::fs::read_to_string(path)?;
        Ok((path.to_string(), source))
    }
}
```

Then the main processing loop:

```rust
let opts = pikru::RenderOptions {
    css_variables: args.dark_mode,
};
let mut had_error = false;

for path in &args.files {
    // Read source
    let (name, source) = match read_source(path) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("error: {}: {}", path, e);
            had_error = true;
            if args.dont_stop { continue; } else { return ExitCode::from(1); }
        }
    };

    if args.validate {
        // Parse-only validation
        if let Err(e) = pikru::parse::parse(&source) {
            eprint!("{}", e.to_report(&name, &source));
            had_error = true;
            if args.dont_stop { continue; } else { return ExitCode::from(1); }
        }
    } else {
        // Parse first for correct filename in diagnostics
        if let Err(e) = pikru::parse::parse(&source) {
            eprint!("{}", e.to_report(&name, &source));
            had_error = true;
            if args.dont_stop { continue; } else { return ExitCode::from(1); }
        }
        // Render
        match pikru::pikchr_with_options(&source, &opts) {
            Ok(svg) => print!("{}", svg),
            Err(report) => {
                eprint!("{}", report);
                had_error = true;
                if !args.dont_stop { return ExitCode::from(1); }
            }
        }
    }
}

if had_error { ExitCode::from(1) } else { ExitCode::SUCCESS }
```

- [ ] **Step 2: Verify it compiles**

Run: `cargo check`
Expected: no errors

- [ ] **Step 3: Smoke test render mode**

Create a temp test file and run:

```bash
echo 'box "Hello" arrow box "World"' > /tmp/test.pikchr
cargo run -- /tmp/test.pikchr
```

Expected: SVG output to stdout containing `<svg`, `Hello`, `World`

- [ ] **Step 4: Smoke test validate mode**

```bash
cargo run -- --validate /tmp/test.pikchr
echo $?
```

Expected: no output, exit code 0

```bash
echo 'this is not valid pikchr %%%' > /tmp/bad.pikchr
cargo run -- --validate /tmp/bad.pikchr
echo $?
```

Expected: ariadne diagnostic to stderr, exit code 1

- [ ] **Step 5: Smoke test flag validation**

```bash
cargo run -- --validate --dark-mode /tmp/test.pikchr 2>&1
echo $?
```

Expected: "error: --validate and --dark-mode are mutually exclusive", exit code 2

```bash
cargo run -- 2>&1
echo $?
```

Expected: "error: no input files", exit code 2

- [ ] **Step 6: Commit**

```bash
git add src/main.rs
git commit -m "feat: implement file processing, validate, and render modes"
```

---

### Task 3: Integration Tests

**Files:**
- Create: `tests/cli.rs`
- Create: `tests/fixtures/hello.pikchr`
- Create: `tests/fixtures/bad.pikchr`

- [ ] **Step 1: Create test fixtures**

`tests/fixtures/hello.pikchr`:
```
box "Hello" arrow box "World"
```

`tests/fixtures/bad.pikchr`:
```
this is not valid pikchr %%%
```

- [ ] **Step 2: Write integration tests**

These test the pikru library directly (same calls main.rs makes) rather than spawning the binary, keeping tests fast and deterministic.

`tests/cli.rs`:
```rust
use std::path::Path;

#[test]
fn validate_good_file() {
    let source = std::fs::read_to_string("tests/fixtures/hello.pikchr").unwrap();
    let result = pikru::parse::parse(&source);
    assert!(result.is_ok(), "valid pikchr should parse: {:?}", result.err());
}

#[test]
fn validate_bad_file() {
    let source = std::fs::read_to_string("tests/fixtures/bad.pikchr").unwrap();
    let result = pikru::parse::parse(&source);
    assert!(result.is_err(), "invalid pikchr should fail to parse");
}

#[test]
fn render_produces_svg() {
    let source = std::fs::read_to_string("tests/fixtures/hello.pikchr").unwrap();
    let opts = pikru::RenderOptions { css_variables: false };
    let svg = pikru::pikchr_with_options(&source, &opts).expect("render should succeed");
    assert!(svg.contains("<svg"), "output should be SVG");
    assert!(svg.contains("Hello"), "output should contain text");
}

#[test]
fn render_dark_mode_uses_css_variables() {
    let source = std::fs::read_to_string("tests/fixtures/hello.pikchr").unwrap();
    let opts = pikru::RenderOptions { css_variables: true };
    let svg = pikru::pikchr_with_options(&source, &opts).expect("render should succeed");
    assert!(svg.contains("<svg"), "output should be SVG");
}

#[test]
fn error_report_contains_filename() {
    let source = std::fs::read_to_string("tests/fixtures/bad.pikchr").unwrap();
    let err = pikru::parse::parse(&source).unwrap_err();
    let report = err.to_report("bad.pikchr", &source);
    assert!(report.contains("bad.pikchr"), "report should reference filename");
}

#[test]
fn fixture_files_exist() {
    assert!(Path::new("tests/fixtures/hello.pikchr").exists());
    assert!(Path::new("tests/fixtures/bad.pikchr").exists());
}
```

- [ ] **Step 3: Add binary exit-code tests**

These use `std::process::Command` to test the actual CLI behavior that library-level tests can't cover.

Add to `tests/cli.rs`:
```rust
use std::process::Command;

fn pikru_bin() -> Command {
    Command::new(env!("CARGO_BIN_EXE_pikru-cli"))
}

#[test]
fn exit_2_on_no_files() {
    let output = pikru_bin().output().unwrap();
    assert_eq!(output.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("no input files"));
}

#[test]
fn exit_2_on_validate_with_dark_mode() {
    let output = pikru_bin()
        .args(["--validate", "--dark-mode", "tests/fixtures/hello.pikchr"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("mutually exclusive"));
}

#[test]
fn exit_0_on_valid_validate() {
    let output = pikru_bin()
        .args(["--validate", "tests/fixtures/hello.pikchr"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(0));
    assert!(output.stdout.is_empty(), "validate should produce no stdout");
}

#[test]
fn exit_1_on_invalid_validate() {
    let output = pikru_bin()
        .args(["--validate", "tests/fixtures/bad.pikchr"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
}

#[test]
fn dont_stop_processes_all_files() {
    let output = pikru_bin()
        .args([
            "--dont-stop",
            "tests/fixtures/bad.pikchr",
            "tests/fixtures/hello.pikchr",
        ])
        .output()
        .unwrap();
    // Should exit 1 (had errors) but still render the good file
    assert_eq!(output.status.code(), Some(1));
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("<svg"), "good file should still produce SVG");
}
```

- [ ] **Step 4: Ask user before running tests**

Ask the user: "Ready to run `cargo test`?"

Run: `cargo test`
Expected: all 11 tests pass

- [ ] **Step 5: Commit**

```bash
git add tests/
git commit -m "test: add integration tests for validate and render"
```

---

### Task 4: Polish and Final Verification

**Files:**
- Possibly modify: `src/main.rs` (if any issues found)
- Possibly modify: `justfile`

- [ ] **Step 1: Run clippy**

Run: `cargo clippy -- -D warnings`
Expected: no warnings. Fix any that appear.

- [ ] **Step 2: Run fmt check**

Run: `cargo fmt -- --check`
Expected: no formatting issues.

- [ ] **Step 3: End-to-end verification**

Run the full smoke test sequence:

```bash
# Render
echo 'box "Hello" arrow box "World"' | cargo run -- -

# Render with dark mode
echo 'box "Hello"' | cargo run -- --dark-mode -

# Validate success
echo 'box "Hello"' | cargo run -- --validate -

# Validate failure
echo '%%% bad' | cargo run -- --validate -

# Multiple files with --dont-stop
cargo run -- --dont-stop tests/fixtures/hello.pikchr tests/fixtures/bad.pikchr tests/fixtures/hello.pikchr

# Flag conflict
cargo run -- --validate --dark-mode tests/fixtures/hello.pikchr

# No files
cargo run --
```

- [ ] **Step 4: Commit any fixes**

```bash
git add src/ justfile
git commit -m "chore: clippy fixes and final polish"
```

(Skip if no changes needed.)
