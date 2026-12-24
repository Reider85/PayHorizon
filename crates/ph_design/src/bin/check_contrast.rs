use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

use ph_design::{contrast_report, contrast_report_markdown, workspace_root, CONTRAST_REPORT_PATH};

fn usage() -> String {
    "PH-S4B-U02 — WCAG AA гейт контраста текста и отчёт по всем парам/состояниям (≥ 4.5:1)\n\
         \n\
         Использование: cargo run -p ph_design --bin check_contrast -- [ОПЦИИ]\n\
         \n\
         Опции:\n\
           --root PATH   корень репозитория (по умолчанию — от CARGO_MANIFEST_DIR)\n\
           --report PATH путь отчёта (по умолчанию — docs/SPEC/design-contrast-report.md)\n\
           -h, --help    показать эту справку\n"
        .to_string()
}

fn fail(message: &str) -> ExitCode {
    eprintln!("{message}");
    ExitCode::from(2)
}

fn ratio(centi: u32) -> String {
    format!("{}.{:02}", centi / 100, centi % 100)
}

fn minimum(centi: i64) -> String {
    format!("{}.{:02}", centi / 100, centi % 100)
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.iter().any(|arg| arg == "-h" || arg == "--help") {
        print!("{}", usage());
        return ExitCode::SUCCESS;
    }

    let mut root = workspace_root();
    let mut report = PathBuf::from(CONTRAST_REPORT_PATH);
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--root" => {
                index += 1;
                if index >= args.len() {
                    return fail("--root требует путь");
                }
                root = PathBuf::from(&args[index]);
            }
            "--report" => {
                index += 1;
                if index >= args.len() {
                    return fail("--report требует путь");
                }
                report = PathBuf::from(&args[index]);
            }
            other => return fail(&format!("Неизвестный аргумент: {other}")),
        }
        index += 1;
    }

    let tokens = match ph_design::load(&root) {
        Ok(tokens) => tokens,
        Err(errors) => {
            eprintln!("Ошибки токенов:");
            for error in errors {
                eprintln!("  - {error}");
            }
            return ExitCode::from(2);
        }
    };
    let results = match contrast_report(&tokens) {
        Ok(results) => results,
        Err(errors) => {
            for error in errors {
                eprintln!("  - {error}");
            }
            return ExitCode::from(2);
        }
    };

    let mut failures = 0;
    for result in &results {
        let status = if result.passed { "OK" } else { "FAIL" };
        println!(
            "[{status}] {}/{}: {}/{} = {}:1 (min {}:1)",
            result.theme,
            result.name,
            result.foreground,
            result.background,
            ratio(result.ratio_centi),
            minimum(result.min_centi)
        );
        if !result.passed {
            failures += 1;
        }
    }

    let markdown = match contrast_report_markdown(&tokens) {
        Ok(markdown) => markdown,
        Err(errors) => {
            for error in errors {
                eprintln!("  - {error}");
            }
            return ExitCode::from(2);
        }
    };
    let report_path = if report.is_absolute() {
        report
    } else {
        root.join(&report)
    };
    if let Err(error) = fs::write(&report_path, markdown) {
        return fail(&format!(
            "Не удалось записать отчёт {}: {error}",
            report_path.display()
        ));
    }
    println!("Отчёт: {}", report_path.display());

    if failures > 0 {
        fail(&format!(
            "Контраст ниже 4.5:1 в {failures} пар(ах) — см. tools/design/tokens.toml"
        ))
    } else {
        println!("Контраст: {} пар(ы) прошли WCAG AA", results.len());
        ExitCode::SUCCESS
    }
}
