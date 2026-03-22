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
    #[facet(args::named, rename = "dark-mode")]
    dark_mode: bool,

    /// Continue processing after errors
    #[facet(args::named, rename = "dont-stop")]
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

const PIKRU_VERSION: &str = "1.2.0";

fn version_string() -> String {
    format!("{} (pikru {})", env!("CARGO_PKG_VERSION"), PIKRU_VERSION)
}

fn main() -> ExitCode {
    let config = figue::builder::<Args>()
        .expect("schema error")
        .help(|h| h.program_name("pikru").version(version_string()))
        .cli(|cli| {
            let a: Vec<String> = std::env::args().skip(1).collect();
            cli.args(a)
        })
        .build();
    let args: Args = figue::Driver::new(config).run().unwrap();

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

        // Pre-parse to get correct filename in ariadne diagnostics.
        // pikchr_with_options() parses again internally but hardcodes "<input>" as source name.
        if let Err(e) = pikru::parse::parse(&source) {
            eprint!("{}", e.to_report(&name, &source));
            had_error = true;
            if args.dont_stop {
                continue;
            } else {
                return ExitCode::from(1);
            }
        }

        if !args.validate {
            // Render (validate-only stops after the pre-parse above)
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
