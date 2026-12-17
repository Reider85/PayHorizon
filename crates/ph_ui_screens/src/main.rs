use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use ph_ui_screens::{format_ui_screens, validate, OUTPUT_PATH};

fn usage() -> String {
    "PH-S0-U02 — генератор docs/SPEC/ui-screens-v0.md\n\
         \n\
         Использование: cargo run -p ph_ui_screens -- [ОПЦИИ]\n\
         \n\
         Опции:\n\
           --check      сверить файл с генератором (exit 2 при расхождении)\n\
           --out PATH   путь выходного файла\n\
           -h, --help   показать эту справку\n"
        .to_string()
}

fn default_output() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(OUTPUT_PATH)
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

    if let Err(errors) = validate() {
        eprintln!("Ошибки типизированной модели экранов:");
        for error in errors {
            eprintln!("  - {}", error);
        }
        return ExitCode::from(2);
    }

    let mut check_only = false;
    let mut output = default_output();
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
            }
            other => {
                eprintln!("Неизвестный аргумент: {}", other);
                eprint!("{}", usage());
                return ExitCode::from(2);
            }
        }
        index += 1;
    }

    let generated = format_ui_screens();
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
