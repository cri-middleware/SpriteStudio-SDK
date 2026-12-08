//! `ssconverter-cli` — command-line front end for
//! [`ssconverter`](https://github.com/cri-middleware/SpriteStudio-SDK/tree/HEAD/libs/ssconverter).
//!
//! Converts SpriteStudio projects (`.sspj`) into the runtime binaries (`.ssab`,
//! `.ssqb`) in either single or batch mode, the latter walking directories for projects
//! and converting them in parallel. It is a thin shell around the library: argument
//! parsing, progress logging or the `--json` report, and exit codes only — the conversion itself, and therefore
//! the bytes produced, are identical to what the GUI and the in-engine converters emit.
//!
//! Run `ssconverter-cli --help` for the full option list, or see the
//! [usage guide](https://github.com/cri-middleware/SpriteStudio-SDK/blob/HEAD/cli/README.md).

use clap::{CommandFactory, Parser};
use std::ffi::OsString;
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::LazyLock;
use std::thread::JoinHandle;

static VERSION: LazyLock<String> = LazyLock::new(|| format!("{}+{} (ssab schema v{}, ssqb schema v{})", env!("CARGO_PKG_VERSION"), env!("VERGEN_GIT_SHA"), ssconverter::ssab_schema_version(), ssconverter::ssqb_schema_version()));

#[derive(Parser, Debug)]
#[command(
    name = "ssconverter-cli",
    version = VERSION.as_str(),
    about = "Converts SpriteStudio projects (.sspj) to optimized binary files (.ssab)",
    override_usage = "
  single mode: convert a single sspj project
  usage:
    $ ssconverter-cli [OPTIONS] <sspj_file>

  batch mode: convert multiple sspj projects
  usage:
    $ ssconverter-cli [OPTIONS] <sspj_file> <sspj_file> ...
    $ ssconverter-cli [OPTIONS] <directory> <directory> ...
"
)]
struct Cli {
    #[arg(
        required = true,
        value_name = "PATHS", 
        help = "Paths to .sspj files or directories containing projects",
        num_args = 1..
    )]
    files: Vec<PathBuf>,

    #[arg(short, long, help = "embed assets into a ssab file")]
    embedded: bool,

    #[arg(short, long, value_name = "directory", help = "output directory path (available for single mode only)")]
    out_dir: Option<OsString>,

    #[arg(long, help = "print one JSON object on stdout that says what each project wrote or why it failed, instead of the progress log")]
    json: bool,
}

fn main() -> ExitCode {
    let args = Cli::parse();
    let mut cmd = Cli::command();

    // The walk below skips a path that does not exist without a word.
    let missing: Vec<&PathBuf> = args.files.iter().filter(|path| !path.exists()).collect();
    if !args.json {
        for path in &missing {
            eprintln!("Error: {} does not exist.", path.display());
        }
    }

    let sspj_paths = ssconverter::utility::parse_args(&args.files);
    if sspj_paths.is_empty() {
        let none_found = missing.len() < args.files.len();
        if args.json {
            print_report(&[], &missing, none_found);
        } else if none_found {
            eprintln!("Error: {NONE_FOUND}");
            eprintln!("{}", cmd.render_usage());
        }
        return ExitCode::FAILURE;
    }

    if !args.json {
        println!("{} {}", cmd.get_name(), *VERSION);
    }

    let mut config = ssconverter::ConverterConfig::default();
    if sspj_paths.len() == 1 {
        config.convert_config = ssconverter::ConvertConfig { embedded: args.embedded, ..Default::default() };
        config.output = args.out_dir;
    } else {
        config.convert_config = ssconverter::ConvertConfig { embedded: args.embedded, ..Default::default() };
        config.output = None;
    }

    let log = !args.json;
    let mut handlers: Vec<JoinHandle<Result<ssconverter::ConvertedFiles, ssconverter::ConverterError>>> = vec![];
    sspj_paths.iter().for_each(|path_buf| {
        if log {
            println!("Converting {:?}...", path_buf.display());
        }
        handlers.push({
            let p = path_buf.clone();
            let c = config.clone();
            std::thread::spawn(move || {
                ssconverter::convert_sspj_to_ssab_files(p.as_path(), &c, &|msg| {
                    if log {
                        println!("{}", msg)
                    }
                })
            })
        })
    });
    // Every conversion is joined, so a failure neither cuts the others short nor
    // hides theirs.
    let results = sspj_paths
        .iter()
        .zip(handlers)
        .map(|(path, handler)| {
            let result = match handler.join() {
                Ok(Ok(files)) => Ok(files),
                Ok(Err(e)) => Err(e.to_string()),
                Err(_) => Err("the conversion panicked".to_string()),
            };
            (path, result)
        })
        .collect::<Vec<_>>();
    let failed = results.iter().filter(|(_, result)| result.is_err()).count();

    if args.json {
        print_report(&results, &missing, false);
    } else {
        for (path, result) in &results {
            if let Err(error) = result {
                eprintln!("Error: {}: {}", path.display(), error);
            }
        }
        if failed > 0 {
            eprintln!("{} of {} conversions failed.", failed, sspj_paths.len());
        }
    }
    if failed > 0 || !missing.is_empty() {
        return ExitCode::FAILURE;
    }
    if !args.json {
        println!("All conversions completed successfully.");
    }
    ExitCode::SUCCESS
}

const NONE_FOUND: &str = "No SpriteStudio project files found at the specified paths.";

/// `--json`'s report: one object on stdout, which a script or a coding assistant reads
/// instead of the progress log. Binaries and assets are joined onto `output_dir`, so
/// they open from where the run started, as `-o` does.
fn print_report(results: &[(&PathBuf, Result<ssconverter::ConvertedFiles, String>)], missing: &[&PathBuf], none_found: bool) {
    use serde_json::{Value, json};
    let path = |path: &std::path::Path| Value::String(path.display().to_string());
    let projects = results
        .iter()
        .map(|(project, result)| match result {
            Ok(files) => {
                let binaries = files
                    .binaries
                    .iter()
                    .map(|binary| {
                        let names = match binary.kind {
                            ssconverter::BinaryKind::Ssab => "animations",
                            ssconverter::BinaryKind::Ssqb => "sequences",
                            _ => "names",
                        };
                        json!({ "path": path(&files.output_dir.join(&binary.file_name)), names: binary.names })
                    })
                    .collect::<Vec<_>>();
                let assets = files.assets.iter().map(|asset| path(&files.output_dir.join(asset))).collect::<Vec<_>>();
                json!({ "path": path(project), "ok": true, "output_dir": path(&files.output_dir), "binaries": binaries, "assets": assets })
            }
            Err(message) => json!({ "path": path(project), "ok": false, "error": { "message": message } }),
        })
        .collect::<Vec<_>>();
    let ok = !none_found && missing.is_empty() && results.iter().all(|(_, result)| result.is_ok());
    let mut report = json!({
        "ok": ok,
        "converter": format!("{}+{}", env!("CARGO_PKG_VERSION"), env!("VERGEN_GIT_SHA")),
        "ssab_schema": ssconverter::ssab_schema_version(),
        "ssqb_schema": ssconverter::ssqb_schema_version(),
        "projects": projects,
        "missing": missing.iter().map(|missing| path(missing)).collect::<Vec<_>>(),
    });
    if none_found {
        report["error"] = json!({ "message": NONE_FOUND });
    }
    println!("{}", serde_json::to_string_pretty(&report).expect("a JSON value always serializes"));
}
