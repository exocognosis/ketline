use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process;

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
    if matches!(args[0].as_str(), "-V" | "--version" | "version") {
        if args.get(1).is_some_and(|value| value == "--json") {
            println!(
                "{}",
                serde_json::json!({
                    "schema": "ketline.version.v1",
                    "name": "ketline",
                    "version": env!("CARGO_PKG_VERSION"),
                    "kir": {"major": 1, "minor": 0},
                    "evidence_schema": "ketline.evidence-report.v7"
                })
            );
        } else {
            println!("ketline {}", env!("CARGO_PKG_VERSION"));
        }
        return Ok(());
    }
    if args[0] == "conformance" {
        return conformance(&args[1..]);
    }
    if args[0] == "run" {
        return Err(
            "runtime execution is provided by `tools/validate_backends.py`; the compiler does not embed provider runtimes"
                .to_string(),
        );
    }
    let command = args[0].as_str();
    let source_path = args
        .get(1)
        .ok_or_else(|| format!("{command} requires a source file"))?;
    let source = fs::read_to_string(source_path)
        .map_err(|error| format!("cannot read `{source_path}`: {error}"))?;

    match command {
        "check" => {
            if !matches!(args.get(2).map(String::as_str), None | Some("--json")) || args.len() > 3 {
                return Err("check accepts only the `--json` flag".to_string());
            }
            let (program, analysis) = ketline::check_source(&source).map_err(format_diagnostics)?;
            let effects = analysis
                .inferred_effects
                .iter()
                .map(|effect| effect.as_str())
                .collect::<Vec<_>>();
            if args.get(2).is_some_and(|value| value == "--json") {
                println!(
                    "{}",
                    serde_json::json!({
                        "schema": "ketline.check-result.v1",
                        "status": "passed",
                        "operation": program.name,
                        "effects": effects
                    })
                );
            } else {
                println!(
                    "check passed: {} effects=[{}]",
                    program.name,
                    effects.join(",")
                );
            }
        }
        "build" => {
            let output = option_value(&args[2..], "--output").map(PathBuf::from);
            let emit =
                option_value(&args[2..], "--emit").unwrap_or_else(|| "openqasm3".to_string());
            reject_unknown_options(&args[2..], &["--output", "--emit", "--profile"])?;
            if !matches!(emit.as_str(), "kir" | "openqasm3" | "qir") {
                return Err(format!("unknown emission format `{emit}`"));
            }
            let artifact = match emit.as_str() {
                "kir" => ketline::build_kir(&source).map_err(format_diagnostics)?,
                "openqasm3" | "qir" => {
                    let profile_path = required_profile(&args[2..])?;
                    let profile = load_profile(&profile_path)?;
                    let (program, _) =
                        ketline::check_source(&source).map_err(format_diagnostics)?;
                    let lowered =
                        ketline::kir::lower_qir(&program).map_err(|error| error.to_string())?;
                    profile
                        .validate(&lowered, &emit)
                        .map_err(|error| error.to_string())?;
                    match emit.as_str() {
                        "openqasm3" => ketline::build_openqasm3(&source),
                        "qir" => ketline::build_qir(&source),
                        _ => unreachable!(),
                    }
                    .map_err(format_diagnostics)?
                }
                _ => unreachable!(),
            };
            if let Some(path) = output {
                fs::write(&path, artifact)
                    .map_err(|error| format!("cannot write `{}`: {error}", path.display()))?;
                println!("wrote {}", path.display());
            } else {
                print!("{artifact}");
            }
        }
        "resources" => {
            reject_unknown_options(&args[2..], &[])?;
            let (program, analysis) = ketline::check_source(&source).map_err(format_diagnostics)?;
            print!("{}", ketline::report::json(&program, &analysis));
        }
        "enforce-estimate" => {
            let output = option_value(&args[2..], "--output").map(PathBuf::from);
            let policy_path = required_policy(&args[2..])?;
            reject_unknown_options(&args[2..], &["--policy", "--output"])?;
            let policy_contents = fs::read_to_string(&policy_path).map_err(|error| {
                format!(
                    "R010: cannot read `{}`: {error} at 1:1",
                    policy_path.display()
                )
            })?;
            let policy = ketline::resource_policy::LoadedResourcePolicy::from_json(
                evidence_path(&policy_path),
                &policy_contents,
            )
            .map_err(|diagnostic| diagnostic.to_string())?;
            let report = policy
                .evaluate(&evidence_path(Path::new(source_path)), &source)
                .map_err(|diagnostic| diagnostic.to_string())?;
            let encoded = serde_json::to_string_pretty(&report)
                .map_err(|error| format!("cannot encode resource-policy report: {error}"))?
                + "\n";
            if let Some(path) = output {
                fs::write(&path, encoded)
                    .map_err(|error| format!("cannot write `{}`: {error}", path.display()))?;
                println!("wrote {}", path.display());
            } else {
                print!("{encoded}");
            }
        }
        "validate-kir" => {
            reject_unknown_options(&args[2..], &[])?;
            let program = ketline::kir::parse(&source).map_err(|error| error.to_string())?;
            ketline::semantics::execute(&program).map_err(|error| error.to_string())?;
            println!(
                "KIR validation passed: {} version={}.{}",
                program.name, program.version.major, program.version.minor
            );
        }
        "verify-evidence" => {
            reject_unknown_options(&args[2..], &[])?;
            let base = env::current_dir()
                .map_err(|error| format!("cannot read current directory: {error}"))?;
            let verification =
                ketline::verifier::verify(&evidence_path(Path::new(source_path)), &source, &base)
                    .map_err(|diagnostic| diagnostic.to_string())?;
            println!(
                "{}",
                serde_json::to_string_pretty(&verification)
                    .map_err(|error| format!("cannot encode verification report: {error}"))?
            );
        }
        "evidence" => {
            let output = option_value(&args[2..], "--output").map(PathBuf::from);
            let model_path = option_value(&args[2..], "--model").map(PathBuf::from);
            let estimator_path = option_value(&args[2..], "--estimator-report").map(PathBuf::from);
            let policy_path = option_value(&args[2..], "--policy").map(PathBuf::from);
            let runtime_path = option_value(&args[2..], "--runtime-result").map(PathBuf::from);
            let profile_path = required_profile(&args[2..])?;
            reject_unknown_options(
                &args[2..],
                &[
                    "--output",
                    "--model",
                    "--estimator-report",
                    "--policy",
                    "--runtime-result",
                    "--profile",
                ],
            )?;
            let profile = load_profile(&profile_path)?;
            let (program, analysis) = ketline::check_source(&source).map_err(format_diagnostics)?;
            let model_contents = read_optional(&model_path)?;
            let estimator_contents = read_optional(&estimator_path)?;
            let policy_contents = read_optional(&policy_path)?;
            let runtime_contents = read_optional(&runtime_path)?;
            let model =
                model_path
                    .as_ref()
                    .zip(model_contents.as_deref())
                    .map(|(path, contents)| ketline::evidence::ExternalEvidence {
                        path: evidence_path(path),
                        contents: contents.to_string(),
                    });
            let estimator = estimator_path
                .as_ref()
                .zip(estimator_contents.as_deref())
                .map(|(path, contents)| ketline::evidence::ExternalEvidence {
                    path: evidence_path(path),
                    contents: contents.to_string(),
                });
            let policy =
                policy_path
                    .as_ref()
                    .zip(policy_contents.as_deref())
                    .map(|(path, contents)| ketline::evidence::ExternalEvidence {
                        path: evidence_path(path),
                        contents: contents.to_string(),
                    });
            let runtime =
                runtime_path
                    .as_ref()
                    .zip(runtime_contents.as_deref())
                    .map(|(path, contents)| ketline::evidence::ExternalEvidence {
                        path: evidence_path(path),
                        contents: contents.to_string(),
                    });
            let evidence = ketline::evidence::generate(
                &evidence_path(Path::new(source_path)),
                &source,
                &program,
                &analysis,
                &profile,
                ketline::evidence::ExternalInputs {
                    model,
                    estimator_report: estimator,
                    resource_policy: policy,
                    runtime_result: runtime,
                },
            )
            .map_err(|diagnostic| diagnostic.to_string())?;
            if let Some(path) = output {
                fs::write(&path, evidence)
                    .map_err(|error| format!("cannot write `{}`: {error}", path.display()))?;
                println!("wrote {}", path.display());
            } else {
                print!("{evidence}");
            }
        }
        _ => return Err(format!("unknown command `{command}`")),
    }
    Ok(())
}

fn conformance(args: &[String]) -> Result<(), String> {
    let suite = option_value(args, "--suite")
        .map(PathBuf::from)
        .ok_or_else(|| "conformance requires `--suite <directory>`".to_string())?;
    reject_unknown_options(args, &["--suite"])?;
    let mut paths = fs::read_dir(&suite)
        .map_err(|error| format!("cannot read `{}`: {error}", suite.display()))?
        .map(|entry| entry.map(|value| value.path()))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| format!("cannot read suite entry: {error}"))?;
    paths.retain(|path| path.extension().and_then(|value| value.to_str()) == Some("ket"));
    paths.sort();
    let mut cases = Vec::new();
    for path in paths {
        let source = fs::read_to_string(&path)
            .map_err(|error| format!("cannot read `{}`: {error}", path.display()))?;
        let first = source.lines().next().unwrap_or_default();
        let check_expected = first.strip_prefix("// expect: ").map(str::trim);
        let build_expected = first.strip_prefix("// expect-build: ").map(str::trim);
        let expected = check_expected.or(build_expected);
        let passed = match (check_expected, build_expected) {
            (Some(code), None) => ketline::check_source(&source)
                .as_ref()
                .is_err_and(|errors| errors.iter().any(|error| error.code == code)),
            (None, Some(code)) => ketline::build_openqasm3(&source)
                .as_ref()
                .is_err_and(|errors| errors.iter().any(|error| error.code == code)),
            (None, None) => ketline::check_source(&source).is_ok(),
            _ => false,
        };
        if !passed {
            return Err(format!("conformance failed: {}", path.display()));
        }
        cases.push(serde_json::json!({
            "source": path.file_name().and_then(|value| value.to_str()),
            "expected": expected.unwrap_or("passed"),
            "status": "passed"
        }));
    }
    println!(
        "{}",
        serde_json::to_string_pretty(&serde_json::json!({
            "schema": "ketline.conformance-result.v1",
            "status": "passed",
            "case_count": cases.len(),
            "cases": cases
        }))
        .map_err(|error| format!("cannot encode conformance report: {error}"))?
    );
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

fn read_optional(path: &Option<PathBuf>) -> Result<Option<String>, String> {
    path.as_ref()
        .map(|path| {
            fs::read_to_string(path)
                .map_err(|error| format!("cannot read `{}`: {error}", path.display()))
        })
        .transpose()
}

fn required_profile(args: &[String]) -> Result<PathBuf, String> {
    option_value(args, "--profile")
        .map(PathBuf::from)
        .ok_or_else(|| "B010: build requires `--profile <file>` at 1:1".to_string())
}

fn required_policy(args: &[String]) -> Result<PathBuf, String> {
    option_value(args, "--policy")
        .map(PathBuf::from)
        .ok_or_else(|| "R010: enforce-estimate requires `--policy <file>` at 1:1".to_string())
}

fn load_profile(path: &Path) -> Result<ketline::profile::LoadedProfile, String> {
    let mut profile =
        ketline::profile::LoadedProfile::load(path).map_err(|error| error.to_string())?;
    profile.path = evidence_path(path);
    Ok(profile)
}

fn evidence_path(path: &Path) -> String {
    let absolute = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
    if let Ok(current) = env::current_dir() {
        if let Ok(relative) = absolute.strip_prefix(current) {
            return relative.to_string_lossy().into_owned();
        }
    }
    path.file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.to_string_lossy().into_owned())
}

fn print_help() {
    println!(
        "Ketline research compiler\n\n\
Usage:\n  \
ketline check <file>\n  \
ketline build <file> [--emit kir] [--output <file>]\n  \
ketline build <file> --profile <file> --emit openqasm3|qir [--output <file>]\n  \
ketline validate-kir <file>\n  \
ketline resources <file>\n  \
ketline enforce-estimate <estimate-report> --policy <file> [--output <file>]\n  \
ketline evidence <file> --profile <file> [--model <file>] [--estimator-report <file>] [--policy <file>] [--runtime-result <file>] [--output <file>]\n  \
ketline verify-evidence <report>\n  \
ketline conformance --suite <directory>\n  \
ketline version --json\n"
    );
}
