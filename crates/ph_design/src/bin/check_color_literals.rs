use std::env;
use std::path::PathBuf;
use std::process::ExitCode;

use ph_design::{scan_color_literals, workspace_root};

fn usage() -> String {
    "PH-S4B-U02 — линт запрета хардкода цветов вне токенов (только var(--ph-*))\n\
         \n\
         Использование: cargo run -p ph_design --bin check_color_literals -- [ОПЦИИ]\n\
         \n\
         Опции:\n\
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

    let mut root = workspace_root();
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
            other => return fail(&format!("Неизвестный аргумент: {other}")),
        }
        index += 1;
    }

    let violations = match scan_color_literals(&root) {
        Ok(violations) => violations,
        Err(error) => return fail(&error),
    };
    for violation in &violations {
        eprintln!(
            "[COLOR-LITERAL] {}:{}: '{}' — используйте var(--ph-*) из tools/design/tokens.toml",
            violation.path, violation.line, violation.literal
        );
    }
    if violations.is_empty() {
        println!("Линт цветов: литеральных цветов вне токенов не найдено");
        ExitCode::SUCCESS
    } else {
        fail(&format!(
            "Найдено {} литеральных цветов вне токенов (PH-S4B-U02)",
            violations.len()
        ))
    }
}
