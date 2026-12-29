use std::env;
use std::path::PathBuf;
use std::process::ExitCode;

use ph_i18n::lint::scan_hardcoded_strings;
use ph_i18n::workspace_root;

fn usage() -> String {
    "PH-S4B-U09 — линт запрета хардкода отображаемых строк UI\n\
         \n\
         Использование: cargo run -p ph_i18n --bin check_i18n_hardcode -- [ОПЦИИ]\n\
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

    let violations = match scan_hardcoded_strings(&root) {
        Ok(violations) => violations,
        Err(error) => return fail(&error),
    };
    for violation in &violations {
        eprintln!(
            "[I18N-HARDCODE] {}:{}: '{}' — используйте ключ из tools/design/i18n (ph_i18n::text)",
            violation.path, violation.line, violation.literal
        );
    }
    if violations.is_empty() {
        println!("Линт строк: хардкод отображаемых строк не найден");
        ExitCode::SUCCESS
    } else {
        fail(&format!(
            "Найдено {} hardcoded UI-строк вне i18n-контура (PH-S4B-U09)",
            violations.len()
        ))
    }
}
