use std::process::Command;

// ---------------------------------------------------------------------------
// Library-level integration tests
// ---------------------------------------------------------------------------

#[test]
fn validate_good_file() {
    let source = std::fs::read_to_string("tests/fixtures/hello.pikchr").unwrap();
    let result = pikru::parse::parse(&source);
    assert!(
        result.is_ok(),
        "valid pikchr should parse: {:?}",
        result.err()
    );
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
    let opts = pikru::RenderOptions {
        css_variables: false,
    };
    let svg = pikru::pikchr_with_options(&source, &opts).expect("render should succeed");
    assert!(svg.contains("<svg"), "output should be SVG");
    assert!(svg.contains("Hello"), "output should contain text");
}

#[test]
fn render_dark_mode_uses_css_variables() {
    let source = std::fs::read_to_string("tests/fixtures/hello.pikchr").unwrap();
    let opts = pikru::RenderOptions {
        css_variables: true,
    };
    let svg = pikru::pikchr_with_options(&source, &opts).expect("render should succeed");
    assert!(svg.contains("<svg"), "output should be SVG");
    assert!(
        svg.contains("light-dark("),
        "css_variables should emit light-dark() CSS functions"
    );
}

#[test]
fn error_report_is_nonempty_diagnostic() {
    let source = std::fs::read_to_string("tests/fixtures/bad.pikchr").unwrap();
    let err = pikru::parse::parse(&source).unwrap_err();
    let report = err.to_report("bad.pikchr", &source);
    assert!(!report.is_empty(), "error report should not be empty");
    assert!(
        report.contains("Parse error") || report.contains("Error"),
        "report should contain error indicator, got:\n{report}"
    );
}

// ---------------------------------------------------------------------------
// Binary exit-code tests
// ---------------------------------------------------------------------------

fn pikru_bin() -> Command {
    Command::new(env!("CARGO_BIN_EXE_pikru-cli"))
}

#[test]
fn exit_1_on_no_files() {
    // figue catches missing positional args before our code, exits 1
    let output = pikru_bin().output().unwrap();
    assert_eq!(output.status.code(), Some(1));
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
    assert!(
        output.stdout.is_empty(),
        "validate should produce no stdout"
    );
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
fn render_produces_svg_binary() {
    let output = pikru_bin()
        .args(["tests/fixtures/hello.pikchr"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(0));
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("<svg"), "should produce SVG output");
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
    assert!(
        stdout.contains("<svg"),
        "good file should still produce SVG"
    );
}
