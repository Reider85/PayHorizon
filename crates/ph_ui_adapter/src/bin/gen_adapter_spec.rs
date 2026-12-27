use std::env;
use std::path::PathBuf;
use std::process::ExitCode;

use ph_ui_adapter::{spec, workspace_root};

fn usage() -> String {
    "PH-S4B-U12 — кодген спеки data-adapter и манифеста фикстур\n\
         \n\
         Использование: cargo run -p ph_ui_adapter --bin gen_adapter_spec -- [ОПЦИИ]\n\
         \n\
         Опции:\n\
           --check      сверить артефакты с генератором (exit 2 при расхождении)\n\
           --root PATH  корень репозитория (по умолчанию — от CARGO_MANIFEST_DIR)\n\
           -h, --help   показать эту справку\n"
        .to_string()
}

fn fail(errors: Vec<String>) -> ExitCode {
    for error in errors {
        eprintln!("{error}");
    }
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
                    return fail(vec!["--root требует путь".to_owned()]);
                }
                root = PathBuf::from(&args[index]);
            }
            other => return fail(vec![format!("Неизвестный аргумент: {other}")]),
        }
        index += 1;
    }

    match spec::generate(&root, check_only) {
        Ok(()) => {
            println!(
                "{}: спека адаптера и манифест соответствуют генератору",
                if check_only {
                    "OK"
                } else {
                    "Сгенерировано"
                }
            );
            ExitCode::SUCCESS
        }
        Err(errors) => fail(errors),
    }
}
