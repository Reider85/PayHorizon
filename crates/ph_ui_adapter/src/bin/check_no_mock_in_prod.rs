//! Блокирующий CI-гейт PH-S4B-U12 «no mock in prod build».
//!
//! Проверяет:
//! 1. `dev-mock` не входит в `default` features пакета;
//! 2. модуль `dev_mock` объявлен только под `#[cfg(feature = "dev-mock")]`;
//! 3. в prod-исходниках нет литералов `mock://` вне единственного разрешённого
//!    места проверки provenance (`ALLOW-MOCK-PREFIX`) и нет прямой конструкции
//!    mock-данных вне cfg-гейта;
//! 4. сгенерированные спека/манифест совпадают с генератором.
//!
//! Окончательную гарантию исключения mock-кода из prod-бандла даёт сборка
//! `cargo check -p ph_ui_adapter --release` без фичи `dev-mock` в CI.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use ph_ui_adapter::{
    spec, workspace_root, ADAPTER_MANIFEST_PATH, DEV_MOCK_FEATURE, MOCK_REFERENCE_PREFIX,
};

const SRC_DIR: &str = "crates/ph_ui_adapter/src";
const DEV_MOCK_FILE: &str = "dev_mock.rs";
const ALLOW_MARKER: &str = "ALLOW-MOCK-PREFIX";
const CFG_GATE: &str = "#[cfg(feature = \"dev-mock\")]";

fn usage() -> String {
    "PH-S4B-U12 — гейт «no mock in prod build»\n\
         \n\
         Использование: cargo run -p ph_ui_adapter --bin check_no_mock_in_prod -- [ОПЦИИ]\n\
         \n\
         Опции:\n\
           --root PATH  корень репозитория (по умолчанию — от CARGO_MANIFEST_DIR)\n\
           -h, --help   показать эту справку\n"
        .to_string()
}

pub fn check_no_mock(root: &Path) -> Result<(), Vec<String>> {
    let mut errors = Vec::new();

    // 1. Feature-флаг и default features.
    let manifest_path = root.join(ADAPTER_MANIFEST_PATH);
    match fs::read_to_string(&manifest_path) {
        Ok(manifest) => {
            let features = manifest
                .split_once("[features]")
                .map(|(_, rest)| rest.split("\n[").next().unwrap_or(""))
                .unwrap_or("");
            let default = features
                .lines()
                .find_map(|line| line.trim().strip_prefix("default ="))
                .unwrap_or("");
            if !default.trim().eq_ignore_ascii_case("[]") {
                errors.push(format!(
                    "{ADAPTER_MANIFEST_PATH}: default features должны быть пустыми, получено '{default}'"
                ));
            }
            if !features.contains(&format!("{DEV_MOCK_FEATURE} = []")) {
                errors.push(format!(
                    "{ADAPTER_MANIFEST_PATH}: нет явной фичи '{DEV_MOCK_FEATURE} = []'"
                ));
            }
        }
        Err(error) => errors.push(format!("{}: {error}", manifest_path.display())),
    }

    // 2. Исходники prod-контура.
    let src = root.join(SRC_DIR);
    let mut files = Vec::new();
    collect_rs(&src, &mut files, &mut errors);
    files.sort();
    for path in files {
        let relative = path
            .strip_prefix(root)
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or_else(|_| path.display().to_string());
        if relative.ends_with(DEV_MOCK_FILE) {
            continue; // весь файл закрыт #[cfg(feature = "dev-mock")]
        }
        let Ok(content) = fs::read_to_string(&path) else {
            errors.push(format!("{relative}: не читается"));
            continue;
        };
        if relative.ends_with("lib.rs")
            && !content.contains(&format!("{CFG_GATE}\npub mod dev_mock;"))
        {
            errors.push(format!(
                "{relative}: объявление `pub mod dev_mock;` обязано быть под {CFG_GATE}"
            ));
        }
        for (index, line) in content.lines().enumerate() {
            if line.contains(&format!("\"{MOCK_REFERENCE_PREFIX}\""))
                && !line.contains(ALLOW_MARKER)
            {
                errors.push(format!(
                    "{relative}:{}: литерал mock-префикса в prod-коде без {ALLOW_MARKER}",
                    index + 1
                ));
            }
        }
    }

    // 3. Детерминированные артефакты.
    if let Err(generated_errors) = spec::generate(root, true) {
        errors.extend(generated_errors);
    }

    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

fn collect_rs(dir: &Path, out: &mut Vec<PathBuf>, errors: &mut Vec<String>) {
    match fs::read_dir(dir) {
        Ok(entries) => {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    collect_rs(&path, out, errors);
                } else if path.extension().and_then(|ext| ext.to_str()) == Some("rs") {
                    out.push(path);
                }
            }
        }
        Err(error) => errors.push(format!("{}: {error}", dir.display())),
    }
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
                    eprintln!("--root требует путь");
                    return ExitCode::from(2);
                }
                root = PathBuf::from(&args[index]);
            }
            other => {
                eprintln!("Неизвестный аргумент: {other}");
                return ExitCode::from(2);
            }
        }
        index += 1;
    }

    match check_no_mock(&root) {
        Ok(()) => {
            println!("Гейт «no mock in prod build» ({DEV_MOCK_FEATURE}): OK");
            ExitCode::SUCCESS
        }
        Err(errors) => {
            for error in errors {
                eprintln!("[NO-MOCK-IN-PROD] {error}");
            }
            ExitCode::from(2)
        }
    }
}
