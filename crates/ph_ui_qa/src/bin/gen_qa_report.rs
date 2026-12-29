use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

use ph_ui_qa::qa_config::{validate, validate_pages};
use ph_ui_qa::qa_report::{format_qa_report, load_results, validate_results, REPORT_PATH};
use ph_ui_qa::workspace_root;

fn usage() -> &'static str {
    "PH-S4B-S10 — генератор docs/SPEC/ui-qa-report.md\n\
     \n\
     Использование: cargo run -p ph_ui_qa --bin gen_qa_report -- [ОПЦИИ]\n\
     \n\
     Опции:\n\
       --check      сверить файл с генератором (exit 2 при расхождении)\n\
       --out PATH   путь выходного файла\n\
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

    let mut check_only = false;
    let mut root = workspace_root();
    let mut output = root.join(REPORT_PATH);
    let mut out_explicit = false;
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--check" => check_only = true,
            "--out" => {
                index += 1;
                if index >= args.len() {
                    return fail("--out требует путь");
                }
                output = PathBuf::from(&args[index]);
                out_explicit = true;
            }
            "--root" => {
                index += 1;
                if index >= args.len() {
                    return fail("--root требует путь");
                }
                root = PathBuf::from(&args[index]);
                if !out_explicit {
                    output = root.join(REPORT_PATH);
                }
            }
            other => return fail(&format!("Неизвестный аргумент: {other}")),
        }
        index += 1;
    }

    if let Err(errors) = validate().and_then(|()| validate_pages(&root)) {
        eprintln!("Ошибки модели конфигурации QA:");
        for error in errors {
            eprintln!("  - {error}");
        }
        return ExitCode::from(2);
    }
    if let Some(results) = load_results(&root) {
        if let Err(errors) = validate_results(&results, &root) {
            eprintln!("Результаты QA не проходят гейты PH-S4B-S10:");
            for error in errors {
                eprintln!("  - {error}");
            }
            return ExitCode::from(2);
        }
    }

    let generated = format_qa_report(&root);
    if check_only {
        return match fs::read_to_string(&output) {
            Ok(existing) if existing == generated => {
                println!("OK: {} соответствует генератору", output.display());
                ExitCode::SUCCESS
            }
            Ok(_) => fail(&format!(
                "РАСХОЖДЕНИЕ: {} не соответствует генератору",
                output.display()
            )),
            Err(error) => fail(&format!(
                "Не удалось прочитать {}: {error}",
                output.display()
            )),
        };
    }

    if let Some(parent) = output.parent() {
        if let Err(error) = fs::create_dir_all(parent) {
            return fail(&format!("Не удалось создать {}: {error}", parent.display()));
        }
    }
    match fs::write(&output, generated) {
        Ok(()) => {
            println!("Сгенерировано: {}", output.display());
            ExitCode::SUCCESS
        }
        Err(error) => fail(&format!(
            "Не удалось записать {}: {error}",
            output.display()
        )),
    }
}
