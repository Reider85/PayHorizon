use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use ph_design::{render_css, render_rs, workspace_root, CSS_PATH, RS_PATH};

fn usage() -> String {
    "PH-S4B-U01 — Rust codegen дизайн-токенов v1 (PH-S0-U01: v0)\n\
         \n\
         Использование: cargo run -p ph_design --bin gen_tokens -- [ОПЦИИ]\n\
         \n\
         Опции:\n\
           --check      сверить сгенерированные файлы (exit 2 при расхождении)\n\
           --root PATH  корень репозитория (по умолчанию — от CARGO_MANIFEST_DIR)\n\
           -h, --help   показать эту справку\n"
        .to_string()
}

fn fail(message: &str) -> ExitCode {
    eprintln!("{message}");
    ExitCode::from(2)
}

fn write_or_check(root: &Path, relative: &str, generated: &str, check_only: bool) -> ExitCode {
    let path = root.join(relative);
    if check_only {
        return match fs::read_to_string(&path) {
            Ok(existing) if existing == generated => {
                println!("OK: {} соответствует генератору", path.display());
                ExitCode::SUCCESS
            }
            Ok(_) => fail(&format!(
                "РАСХОЖДЕНИЕ: {} не соответствует генератору",
                path.display()
            )),
            Err(error) => fail(&format!("Не удалось прочитать {}: {error}", path.display())),
        };
    }

    if let Some(parent) = path.parent() {
        if let Err(error) = fs::create_dir_all(parent) {
            return fail(&format!("Не удалось создать {}: {error}", parent.display()));
        }
    }
    match fs::write(&path, generated) {
        Ok(()) => {
            println!("Сгенерировано: {}", path.display());
            ExitCode::SUCCESS
        }
        Err(error) => fail(&format!("Не удалось записать {}: {error}", path.display())),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.iter().any(|arg| arg == "-h" || arg == "--help") {
        print!("{}", usage());
        return ExitCode::SUCCESS;
    }

    let mut check_only = false;
    let mut root = workspace_root();
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--check" => check_only = true,
            "--root" => {
                index += 1;
                if index >= args.len() {
                    return fail("--root требует путь");
                }
                root = PathBuf::from(&args[index]);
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
    let css = match render_css(&tokens) {
        Ok(css) => css,
        Err(errors) => {
            for error in errors {
                eprintln!("  - {error}");
            }
            return ExitCode::from(2);
        }
    };
    let rs = match render_rs(&tokens) {
        Ok(rs) => rs,
        Err(errors) => {
            for error in errors {
                eprintln!("  - {error}");
            }
            return ExitCode::from(2);
        }
    };

    let status = write_or_check(&root, CSS_PATH, &css, check_only);
    if status != ExitCode::SUCCESS {
        return status;
    }
    write_or_check(&root, RS_PATH, &rs, check_only)
}
