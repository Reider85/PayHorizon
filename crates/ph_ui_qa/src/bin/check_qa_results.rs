use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

use ph_ui_qa::qa_config::{validate, validate_pages};
use ph_ui_qa::qa_report::{validate_results, QaResults};
use ph_ui_qa::workspace_root;

fn usage() -> &'static str {
    "PH-S4B-S10 — блокирующий гейт фактических результатов QA\n\
     \n\
     Использование: cargo run -p ph_ui_qa --bin check_qa_results -- [ПУТЬ] [ОПЦИИ]\n\
     \n\
     По умолчанию читает docs/SPEC/qa-results/latest.json.\n\
     Опции:\n\
       --root PATH  корень репозитория\n\
       -h, --help   показать эту справку\n"
}

fn fail(message: &str) -> ExitCode {
    eprintln!("{}", message);
    ExitCode::from(2)
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.iter().any(|arg| arg == "-h" || arg == "--help") {
        print!("{}", usage());
        return ExitCode::SUCCESS;
    }

    let mut root = workspace_root();
    let mut path: Option<PathBuf> = None;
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
            other if other.starts_with("--") => {
                return fail(&format!("Неизвестный аргумент: {other}"));
            }
            other => {
                if path.is_some() {
                    return fail("путь к результатам указан дважды");
                }
                path = Some(PathBuf::from(other));
            }
        }
        index += 1;
    }
    let results_path = path.unwrap_or_else(|| root.join("docs/SPEC/qa-results/latest.json"));

    if let Err(errors) = validate().and_then(|()| validate_pages(&root)) {
        eprintln!("Ошибки модели конфигурации QA:");
        for error in errors {
            eprintln!("  - {error}");
        }
        return ExitCode::from(2);
    }

    let text = match fs::read_to_string(&results_path) {
        Ok(text) => text,
        Err(error) => {
            return fail(&format!(
                "Нет результатов QA {}: {error} — прогон на эталонном раннере не выполнен",
                results_path.display()
            ))
        }
    };
    let results: QaResults = match serde_json::from_str(&text) {
        Ok(results) => results,
        Err(error) => {
            return fail(&format!(
                "Некорректный JSON {}: {error}",
                results_path.display()
            ))
        }
    };
    if let Err(errors) = validate_results(&results, &root) {
        eprintln!(
            "QA-гейты PH-S4B-S10 НЕ ПРОЙДЕНЫ ({}):",
            results_path.display()
        );
        for error in errors {
            eprintln!("  - {error}");
        }
        return ExitCode::from(2);
    }

    println!(
        "OK: axe {} целей, Lighthouse {} целей, screenshot-diff {} целей, honesty {} целей — все гейты PH-S4B-S10 пройдены",
        results.axe.len(),
        results.lighthouse.len(),
        results.screenshots.len(),
        results.honesty.len()
    );
    ExitCode::SUCCESS
}
