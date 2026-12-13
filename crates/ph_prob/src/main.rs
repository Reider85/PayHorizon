use std::env;
use std::path::PathBuf;
use std::process::ExitCode;

use ph_prob::plot::write_plot;
use ph_prob::{
    controls, evaluate, format_report, Config, DEFAULT_COMMITTEES, DEFAULT_HOSTILE_FRACTION,
    DEFAULT_NODES, DEFAULT_PLOT, DEFAULT_ROUNDS,
};

fn usage() -> String {
    format!(
        "PH-S0-S06 — воспроизведение вероятностных оценок ARCHITECT.md §1\n\
         \n\
         Использование: cargo run -p ph_prob -- [ОПЦИИ]\n\
         \n\
         Опции:\n\
           --nodes N             активные узлы (по умолчанию {})\n\
           --hostile-fraction F  доля враждебных узлов (по умолчанию {})\n\
           --committee N[,N...]  размеры комитета (по умолчанию {})\n\
           --rounds R[,R...]     раунды пере-выборки (по умолчанию {})\n\
           --plot PATH           путь к PNG-графику (по умолчанию {})\n\
           -h, --help            показать эту справку\n",
        DEFAULT_NODES,
        DEFAULT_HOSTILE_FRACTION,
        DEFAULT_COMMITTEES
            .iter()
            .map(u32::to_string)
            .collect::<Vec<_>>()
            .join(","),
        DEFAULT_ROUNDS
            .iter()
            .map(u32::to_string)
            .collect::<Vec<_>>()
            .join(","),
        DEFAULT_PLOT
    )
}

fn parse_list(raw: &str) -> Result<Vec<u32>, String> {
    raw.split(',')
        .map(|part| {
            part.trim()
                .parse::<u32>()
                .map_err(|_| format!("ожидалось целое число, получено: {part:?}"))
        })
        .collect()
}

fn parse_args() -> Result<Option<Config>, String> {
    let mut config = Config::default();
    let mut args = env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-h" | "--help" => return Ok(None),
            "--nodes" => {
                let value = args.next().ok_or("--nodes требует значение")?;
                config.nodes = value
                    .parse::<u64>()
                    .map_err(|_| format!("неверное --nodes: {value}"))?;
            }
            "--hostile-fraction" => {
                let value = args.next().ok_or("--hostile-fraction требует значение")?;
                config.hostile_fraction = value
                    .parse::<f64>()
                    .map_err(|_| format!("неверное --hostile-fraction: {value}"))?;
            }
            "--committee" => {
                let value = args.next().ok_or("--committee требует значение")?;
                config.committees = parse_list(&value)?;
            }
            "--rounds" => {
                let value = args.next().ok_or("--rounds требует значение")?;
                config.rounds = parse_list(&value)?;
            }
            "--plot" => {
                let value = args.next().ok_or("--plot требует значение")?;
                config.plot = PathBuf::from(value);
            }
            other => return Err(format!("неизвестная опция: {other}")),
        }
    }
    if !(0.0..=1.0).contains(&config.hostile_fraction) {
        return Err("--hostile-fraction должен быть в интервале [0, 1]".to_string());
    }
    if config.nodes == 0 {
        return Err("--nodes должен быть > 0".to_string());
    }
    if config
        .committees
        .iter()
        .any(|&n| n == 0 || u64::from(n) > config.nodes)
    {
        return Err("--committee: размер комитета должен быть в [1, nodes]".to_string());
    }
    Ok(Some(config))
}

fn main() -> ExitCode {
    let config = match parse_args() {
        Ok(Some(config)) => config,
        Ok(None) => {
            print!("{}", usage());
            return ExitCode::SUCCESS;
        }
        Err(error) => {
            eprintln!("Ошибка: {error}\n\n{}", usage());
            return ExitCode::from(2);
        }
    };

    let risks = evaluate(&config);
    let checks = controls(&risks);
    print!("{}", format_report(&config, &risks, &checks));

    if let Some(parent) = config.plot.parent() {
        if !parent.as_os_str().is_empty() {
            if let Err(error) = std::fs::create_dir_all(parent) {
                eprintln!("Не удалось создать директорию для графика: {error}");
                return ExitCode::FAILURE;
            }
        }
    }
    if let Err(error) = write_plot(&config.plot, config.nodes, config.hostile_fraction) {
        eprintln!("Не удалось записать график: {error}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
