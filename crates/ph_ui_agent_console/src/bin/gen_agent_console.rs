use std::env;
use std::path::PathBuf;
use std::process::ExitCode;

use ph_ui_agent_console::{generate, workspace_root};

fn usage() -> String {
    "PH-S4B-U05 — кодген экрана Agent console, DAG-компонента, витрины состояний, \
         спеки и манифеста фикстур\n\
         \n\
         Использование: cargo run -p ph_ui_agent_console --bin gen_agent_console -- [ОПЦИИ]\n\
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
    let args = env::args().skip(1).collect::<Vec<_>>();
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

    match generate(&root, check_only) {
        Ok(()) => {
            println!(
                "{}: экран Agent console, DAG-компонент, витрина состояний, спека и манифест фикстур соответствуют генератору",
                if check_only { "OK" } else { "Сгенерировано" }
            );
            ExitCode::SUCCESS
        }
        Err(errors) => fail(errors),
    }
}
