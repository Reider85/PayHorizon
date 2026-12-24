use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

use ph_design::{theme_fixtures_manifest, workspace_root, THEME_FIXTURES_PATH};

fn usage() -> String {
    "PH-S4B-U02 — кодген манифеста скриншот-фикстур обеих тем\n\
         \n\
         Использование: cargo run -p ph_design --bin gen_theme_fixtures -- [ОПЦИИ]\n\
         \n\
         Опции:\n\
           --check      сверить манифест с генератором (exit 2 при расхождении)\n\
           --root PATH  корень репозитория (по умолчанию — от CARGO_MANIFEST_DIR)\n\
           -h, --help   показать эту справку\n"
        .to_string()
}

fn fail(message: &str) -> ExitCode {
    eprintln!("{message}");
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
    let manifest = match theme_fixtures_manifest(&tokens) {
        Ok(manifest) => manifest,
        Err(errors) => {
            for error in errors {
                eprintln!("  - {error}");
            }
            return ExitCode::from(2);
        }
    };
    let path = root.join(THEME_FIXTURES_PATH);
    if check_only {
        return match fs::read_to_string(&path) {
            Ok(existing) if existing == manifest => {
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
    match fs::write(&path, manifest) {
        Ok(()) => {
            println!("Сгенерировано: {}", path.display());
            ExitCode::SUCCESS
        }
        Err(error) => fail(&format!("Не удалось записать {}: {error}", path.display())),
    }
}
