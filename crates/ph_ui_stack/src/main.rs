use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

use ph_ui_stack::{format_ui_stack_criteria_matrix, validate, workspace_root, OUTPUT_PATH};

fn usage() -> String {
    "PH-S0-U04 — генератор docs/SPEC/ui-stack-criteria-matrix.md\n\
         \n\
         Использование: cargo run -p ph_ui_stack -- [ОПЦИИ]\n\
         \n\
         Опции:\n\
           --check      сверить файл с генератором (exit 2 при расхождении)\n\
           --out PATH   путь выходного файла\n\
           --root PATH  корень репозитория (по умолчанию — от CARGO_MANIFEST_DIR)\n\
           -h, --help   показать эту справку\n"
        .to_string()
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
    let mut output = root.join(OUTPUT_PATH);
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
                    output = root.join(OUTPUT_PATH);
                }
            }
            other => {
                eprintln!("Неизвестный аргумент: {}", other);
                eprint!("{}", usage());
                return ExitCode::from(2);
            }
        }
        index += 1;
    }

    if let Err(errors) = validate() {
        eprintln!("Ошибки модели матрицы стека:");
        for error in errors {
            eprintln!("  - {}", error);
        }
        return ExitCode::from(2);
    }

    let generated = format_ui_stack_criteria_matrix();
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
                "Не удалось прочитать {}: {}",
                output.display(),
                error
            )),
        };
    }

    if let Some(parent) = output.parent() {
        if let Err(error) = fs::create_dir_all(parent) {
            return fail(&format!(
                "Не удалось создать {}: {}",
                parent.display(),
                error
            ));
        }
    }
    match fs::write(&output, generated) {
        Ok(()) => {
            println!("Сгенерировано: {}", output.display());
            ExitCode::SUCCESS
        }
        Err(error) => fail(&format!(
            "Не удалось записать {}: {}",
            output.display(),
            error
        )),
    }
}
