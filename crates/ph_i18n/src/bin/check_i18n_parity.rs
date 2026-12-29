use std::env;
use std::path::PathBuf;
use std::process::ExitCode;

use ph_i18n::{expected_keys, load, validate, workspace_root, LOCALES};

fn usage() -> String {
    "PH-S0-U03 / PH-S4B-U09 — parity-гейт строк en/ru/zh и глоссария\n\
         \n\
         Использование: cargo run -p ph_i18n --bin check_i18n_parity -- [ОПЦИИ]\n\
         \n\
         Опции:\n\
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

    let catalog = match load(&root) {
        Ok(catalog) => catalog,
        Err(errors) => {
            eprintln!("Ошибки чтения i18n-локалей:");
            for error in errors {
                eprintln!("  - {}", error);
            }
            return ExitCode::from(2);
        }
    };
    if let Err(errors) = validate(&catalog) {
        eprintln!("Паритет en/ru/zh не соблюдён:");
        for error in errors {
            eprintln!("  - {}", error);
        }
        return ExitCode::from(2);
    }

    let expected = expected_keys().len();
    for locale in LOCALES {
        let count = catalog
            .files
            .iter()
            .filter(|file| file.locale == locale)
            .map(|file| file.entries.len())
            .sum::<usize>();
        println!("[{locale}] {count}/{expected} ключей");
    }
    println!(
        "Паритет: {} локалей × {expected} ключей — OK",
        LOCALES.len()
    );
    ExitCode::SUCCESS
}
