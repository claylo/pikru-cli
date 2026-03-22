use std::io::Read;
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
                if args.dont_stop {
                    continue;
                } else {
                    return ExitCode::from(1);
                }
            }
        };

        if args.validate {
            // Parse-only validation
            if let Err(e) = pikru::parse::parse(&source) {
                eprint!("{}", e.to_report(&name, &source));
                had_error = true;
                if args.dont_stop {
                    continue;
                } else {
                    return ExitCode::from(1);
                }
            }
        } else {
            // Parse first for correct filename in diagnostics
            if let Err(e) = pikru::parse::parse(&source) {
                eprint!("{}", e.to_report(&name, &source));
                had_error = true;
                if args.dont_stop {
                    continue;
                } else {
                    return ExitCode::from(1);
                }
            }
            // Render
            match pikru::pikchr_with_options(&source, &opts) {
                Ok(svg) => print!("{}", svg),
                Err(report) => {
                    eprint!("{}", report);
                    had_error = true;
                    if !args.dont_stop {
                        return ExitCode::from(1);
                    }
                }
            }
        }
    }

    if had_error {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    }
}
