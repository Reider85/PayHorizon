use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use ph_i18n::format::{format_js, format_vectors, JS_PATH, VECTORS_FORMAT};
use ph_i18n::{format_ui_i18n, load, validate, workspace_root, FORMAT_VECTORS_PATH, OUTPUT_PATH};

fn usage() -> String {
    "PH-S0-U03 / PH-S4B-U09 — генератор docs/SPEC/ui-i18n-v1.md, format.js и золотых векторов\n\
         \n\
         Использование: cargo run -p ph_i18n -- [ОПЦИИ]\n\
         \n\
         Опции:\n\
           --check      сверить файлы с генератором (exit 2 при расхождении)\n\
           --out PATH   путь выходного документа\n\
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
    let mut output = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(OUTPUT_PATH);
    let mut root = workspace_root();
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
            "--root" => {
                index += 1;
                if index >= args.len() {
                    return fail("--root требует путь");
                }
                root = PathBuf::from(&args[index]);
            }
            other => {
                eprintln!("Неизвестный аргумент: {}", other);
                eprint!("{}", usage());
                return ExitCode::from(2);
            }
        }
        index += 1;
    }

    let catalog = match load(&root) {
        Ok(catalog) => catalog,
        Err(errors) => {
            eprintln!("Ошибки i18n-локалей:");
            for error in errors {
                eprintln!("  - {}", error);
            }
            return ExitCode::from(2);
        }
    };
    if let Err(errors) = validate(&catalog) {
        eprintln!("Ошибки i18n-контура:");
        for error in errors {
            eprintln!("  - {}", error);
        }
        return ExitCode::from(2);
    }

    let generated = format_ui_i18n();
    let artifacts = [
        (output, generated),
        (root.join(JS_PATH), format_js()),
        (root.join(FORMAT_VECTORS_PATH), format_vectors()),
    ];
    for (path, expected) in &artifacts {
        if check_only {
            match fs::read_to_string(path) {
                Ok(existing) if &existing == expected => {}
                Ok(_) => {
                    return fail(&format!(
                        "РАСХОЖДЕНИЕ: {} не соответствует генератору",
                        path.display()
                    ))
                }
                Err(error) => {
                    return fail(&format!(
                        "Не удалось прочитать {}: {}",
                        path.display(),
                        error
                    ))
                }
            }
        } else if let Some(parent) = path.parent() {
            if let Err(error) = fs::create_dir_all(parent) {
                return fail(&format!(
                    "Не удалось создать {}: {}",
                    parent.display(),
                    error
                ));
            }
        }
    }
    if check_only {
        println!("OK: ui-i18n-v1.md, format.js и {VECTORS_FORMAT} соответствуют генератору");
        return ExitCode::SUCCESS;
    }
    for (path, expected) in &artifacts {
        if let Err(error) = fs::write(path, expected) {
            return fail(&format!(
                "Не удалось записать {}: {}",
                path.display(),
                error
            ));
        }
        println!("Сгенерировано: {}", path.display());
    }
    ExitCode::SUCCESS
}
