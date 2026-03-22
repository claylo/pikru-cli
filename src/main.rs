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
