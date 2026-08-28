use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process;

use ketline::model::ResourceModel;

fn main() {
    if let Err(message) = run() {
        eprintln!("{message}");
        process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() || matches!(args[0].as_str(), "-h" | "--help" | "help") {
        print_help();
        return Ok(());
    }
    if matches!(args[0].as_str(), "-V" | "--version") {
        println!("ketline {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    let command = args[0].as_str();
    let source_path = args
        .get(1)
        .ok_or_else(|| format!("{command} requires a source file"))?;
    let source = fs::read_to_string(source_path)
        .map_err(|error| format!("cannot read `{source_path}`: {error}"))?;

    match command {
        "check" => {
            let (program, analysis) = ketline::check_source(&source).map_err(format_diagnostics)?;
            let effects = analysis
                .inferred_effects
                .iter()
                .map(|effect| effect.as_str())
                .collect::<Vec<_>>()
                .join(",");
            println!("check passed: {} effects=[{}]", program.name, effects);
        }
        "build" => {
            let output = option_value(&args[2..], "--output").map(PathBuf::from);
            reject_unknown_options(&args[2..], &["--output"])?;
            let qasm = ketline::build_openqasm3(&source).map_err(format_diagnostics)?;
            if let Some(path) = output {
                fs::write(&path, qasm)
                    .map_err(|error| format!("cannot write `{}`: {error}", path.display()))?;
                println!("wrote {}", path.display());
            } else {
                print!("{qasm}");
            }
        }
        "resources" => {
            let model_path = option_value(&args[2..], "--model").map(PathBuf::from);
            reject_unknown_options(&args[2..], &["--model"])?;
            let (program, analysis) = ketline::check_source(&source).map_err(format_diagnostics)?;
            let model_and_estimate = if let Some(path) = model_path.as_deref() {
                let model =
                    ResourceModel::load(path).map_err(|diagnostic| diagnostic.to_string())?;
                let target = program.logical_error_target.ok_or_else(|| {
                    "a resource model requires `target(logical_error <= value)`".to_string()
                })?;
                let estimate = model
                    .estimate(
                        analysis.resources.logical_allocations,
                        analysis.resources.logical_gate_count,
                        target,
                    )
                    .map_err(|diagnostic| diagnostic.to_string())?;
                Some((model, estimate))
            } else {
                None
            };
            let borrowed = model_and_estimate
                .as_ref()
                .map(|(model, estimate)| (model, estimate));
            print!("{}", ketline::report::json(&program, &analysis, borrowed));
        }
        _ => return Err(format!("unknown command `{command}`")),
    }
    Ok(())
}

fn option_value(args: &[String], name: &str) -> Option<String> {
    args.windows(2)
        .find(|pair| pair[0] == name)
        .map(|pair| pair[1].clone())
}

fn reject_unknown_options(args: &[String], allowed: &[&str]) -> Result<(), String> {
    let mut index = 0;
    while index < args.len() {
        let option = &args[index];
        if !allowed.contains(&option.as_str()) {
            return Err(format!("unknown option `{option}`"));
        }
        if index + 1 >= args.len() {
            return Err(format!("option `{option}` requires a value"));
        }
        index += 2;
    }
    Ok(())
}

fn format_diagnostics(diagnostics: Vec<ketline::diagnostic::Diagnostic>) -> String {
    diagnostics
        .into_iter()
        .map(|diagnostic| diagnostic.to_string())
        .collect::<Vec<_>>()
        .join("\n")
}

fn print_help() {
    println!(
        "Ketline research compiler\n\n\
Usage:\n  \
ketline check <file>\n  \
ketline build <file> [--output <file>]\n  \
ketline resources <file> [--model <file>]\n"
    );
}

#[allow(dead_code)]
fn _path(value: &str) -> &Path {
    Path::new(value)
}
