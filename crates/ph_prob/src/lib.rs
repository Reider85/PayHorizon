#![forbid(unsafe_code)]

//! # PH-S0-S06 — воспроизведение вероятностных оценок ARCHITECT.md §1
//!
//! **README / метаданные артефакта.**
//!
//! - Реализация на Rust по прямому указанию пользователя. Промпт
//!   [`analytics/prompt-stage0.md`](../../../analytics/prompt-stage0.md) предписывал
//!   `analytics/tools/prob_model.py` (Python 3 + scipy + matplotlib); здесь использован
//!   эквивалент: аналитическая гипергеометрия в лог-пространстве (`libm::lgamma`) вместо
//!   `scipy.stats.hypergeom.sf` и `plotters` вместо `matplotlib`. Отдельный ADR не создаётся:
//!   это выбор инструмента аналитики, а не решение слоёв L1–L6 (ADR до кода не требуется).
//! - Запуск одной командой: `cargo run -p ph_prob`. Опции см. `--help`.
//! - Вход: `N` — активные узлы (базово 10 000), `f` — доля враждебных (базово 20%),
//!   `n` — размер комитета (16 и 64), число раундов пере-выборки (1..3).
//! - Выход: таблица вероятностей и проверка контрольных чисел в stdout, график
//!   `analytics/tools/prob_model.png` (лог10(P) по n от 16 до 64).
//! - Контрольные числа: ARCHITECT.md §1 (`3e-16`, `5e-3`, `1.2e-7`). Значения для n=16
//!   (`3.2054e-5`, `8.1523e-2`) взяты из обзора ADR-PH-0001 и помечены как
//!   «производное, не факт документа».
//! - Порог расхождения 10% (prompt-stage0.md:171): при превышении печатается отдельный
//!   блок «Расхождение»; результаты не подгоняются.
//! - Детерминизм: только аналитика, без генератора случайных чисел и без чтения часов.

use std::fmt::Write as _;
use std::path::PathBuf;

pub mod plot;

pub const DEFAULT_NODES: u64 = 10_000;
pub const DEFAULT_HOSTILE_FRACTION: f64 = 0.20;
pub const DEFAULT_COMMITTEES: [u32; 2] = [16, 64];
pub const DEFAULT_ROUNDS: [u32; 3] = [1, 2, 3];
pub const DEFAULT_PLOT: &str = "analytics/tools/prob_model.png";
pub const DISCREPANCY_THRESHOLD: f64 = 0.10;

const CONTROL_SAFETY_64: f64 = 3.0e-16;
const CONTROL_LIVENESS_64: f64 = 5.0e-3;
const CONTROL_LIVENESS_3R: f64 = 1.2e-7;
const DERIVED_SAFETY_16: f64 = 3.2054e-5;
const DERIVED_LIVENESS_16: f64 = 8.1523e-2;

#[derive(Clone, Debug)]
pub struct Config {
    pub nodes: u64,
    pub hostile_fraction: f64,
    pub committees: Vec<u32>,
    pub rounds: Vec<u32>,
    pub plot: PathBuf,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            nodes: DEFAULT_NODES,
            hostile_fraction: DEFAULT_HOSTILE_FRACTION,
            committees: DEFAULT_COMMITTEES.to_vec(),
            rounds: DEFAULT_ROUNDS.to_vec(),
            plot: PathBuf::from(DEFAULT_PLOT),
        }
    }
}

#[derive(Clone, Debug)]
pub struct CommitteeRisk {
    pub n: u32,
    pub threshold: u32,
    pub liveness_slots: u32,
    pub safety: f64,
    pub liveness_per_round: f64,
    pub liveness_by_rounds: Vec<(u32, f64)>,
}

#[derive(Clone, Debug)]
pub struct ControlCheck {
    pub label: String,
    pub source: &'static str,
    pub expected: f64,
    pub computed: f64,
    pub document_fact: bool,
}

impl ControlCheck {
    pub fn deviation(&self) -> f64 {
        (self.computed - self.expected).abs() / self.expected
    }

    pub fn within_tolerance(&self) -> bool {
        self.deviation() <= DISCREPANCY_THRESHOLD
    }
}

pub fn threshold(n: u32) -> u32 {
    (2 * n) / 3 + 1
}

pub fn liveness_slots(n: u32) -> u32 {
    n - threshold(n) + 1
}

pub fn hostile_count(nodes: u64, fraction: f64) -> u64 {
    (nodes as f64 * fraction).round() as u64
}

fn ln_choose(n: u64, k: u64) -> f64 {
    if k > n {
        return f64::NEG_INFINITY;
    }
    libm::lgamma(n as f64 + 1.0) - libm::lgamma(k as f64 + 1.0) - libm::lgamma((n - k) as f64 + 1.0)
}

pub fn hypergeom_pmf(nodes: u64, hostile: u64, sample: u32, x: u32) -> f64 {
    let x = u64::from(x);
    let sample = u64::from(sample);
    if x > sample || x > hostile || sample - x > nodes - hostile {
        return 0.0;
    }
    let log_p =
        ln_choose(hostile, x) + ln_choose(nodes - hostile, sample - x) - ln_choose(nodes, sample);
    libm::exp(log_p)
}

pub fn hypergeom_sf(nodes: u64, hostile: u64, sample: u32, k: u32) -> f64 {
    let upper = u64::from(sample).min(hostile);
    if u64::from(k) > upper {
        return 0.0;
    }
    let mut total = 0.0;
    for x in u64::from(k)..=upper {
        total += hypergeom_pmf(nodes, hostile, sample, x as u32);
    }
    total.clamp(0.0, 1.0)
}

pub fn evaluate(config: &Config) -> Vec<CommitteeRisk> {
    let hostile = hostile_count(config.nodes, config.hostile_fraction);
    config
        .committees
        .iter()
        .map(|&n| {
            let t = threshold(n);
            let k_liveness = liveness_slots(n);
            let safety = hypergeom_sf(config.nodes, hostile, n, t);
            let liveness_per_round = hypergeom_sf(config.nodes, hostile, n, k_liveness);
            let liveness_by_rounds = config
                .rounds
                .iter()
                .map(|&r| (r, liveness_per_round.powi(r as i32)))
                .collect();
            CommitteeRisk {
                n,
                threshold: t,
                liveness_slots: k_liveness,
                safety,
                liveness_per_round,
                liveness_by_rounds,
            }
        })
        .collect()
}

pub fn controls(risks: &[CommitteeRisk]) -> Vec<ControlCheck> {
    let mut checks = Vec::new();
    if let Some(r) = risks.iter().find(|r| r.n == 64) {
        checks.push(ControlCheck {
            label: "Safety, n=64, k=43".to_string(),
            source: "ARCHITECT §1",
            expected: CONTROL_SAFETY_64,
            computed: r.safety,
            document_fact: true,
        });
        checks.push(ControlCheck {
            label: "Liveness за раунд, n=64, k=22".to_string(),
            source: "ARCHITECT §1",
            expected: CONTROL_LIVENESS_64,
            computed: r.liveness_per_round,
            document_fact: true,
        });
        if let Some(&(3, p)) = r.liveness_by_rounds.iter().find(|(round, _)| *round == 3) {
            checks.push(ControlCheck {
                label: "Liveness, 3 раунда (p^3)".to_string(),
                source: "ARCHITECT §1",
                expected: CONTROL_LIVENESS_3R,
                computed: p,
                document_fact: true,
            });
        }
    }
    if let Some(r) = risks.iter().find(|r| r.n == 16) {
        checks.push(ControlCheck {
            label: "Safety, n=16, k=11".to_string(),
            source: "обзор ADR-PH-0001 §3",
            expected: DERIVED_SAFETY_16,
            computed: r.safety,
            document_fact: false,
        });
        checks.push(ControlCheck {
            label: "Liveness/раунд, n=16, k=6".to_string(),
            source: "обзор ADR-PH-0001 §3",
            expected: DERIVED_LIVENESS_16,
            computed: r.liveness_per_round,
            document_fact: false,
        });
    }
    checks
}

pub fn format_report(config: &Config, risks: &[CommitteeRisk], checks: &[ControlCheck]) -> String {
    let hostile = hostile_count(config.nodes, config.hostile_fraction);
    let mut out = String::new();
    let _ = writeln!(
        out,
        "PH-S0-S06 — воспроизведение вероятностных оценок ARCHITECT.md §1"
    );
    let _ = writeln!(
        out,
        "Модель: гипергеометрия, N={}, K={} (f={}), выборка без возвращения",
        config.nodes, hostile, config.hostile_fraction
    );
    let _ = writeln!(
        out,
        "Порог расхождения: {:.0}% (prompt-stage0.md:171); RNG и wall-clock не используются",
        DISCREPANCY_THRESHOLD * 100.0
    );
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "| n | t | k_liveness | P_safety | P_liveness/раунд | P_liveness по раундам |"
    );
    let _ = writeln!(out, "|---|---|---:|---:|---:|---|");
    for r in risks {
        let rounds = r
            .liveness_by_rounds
            .iter()
            .map(|(round, p)| format!("{}: {:.4e}", round, p))
            .collect::<Vec<_>>()
            .join(", ");
        let _ = writeln!(
            out,
            "| {} | {} | {} | {:.4e} | {:.4e} | {} |",
            r.n, r.threshold, r.liveness_slots, r.safety, r.liveness_per_round, rounds
        );
    }
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "Контрольные числа (отклонение = |расчёт - документ| / документ):"
    );
    let _ = writeln!(
        out,
        "| Величина | Расчёт | Документ | Отклонение | Источник |"
    );
    let _ = writeln!(out, "|---|---:|---:|---:|---|");
    for c in checks {
        let _ = writeln!(
            out,
            "| {} ({}) | {:.4e} | {:.4e} | {:.2}% | {} |",
            c.label,
            if c.document_fact {
                "факт документа"
            } else {
                "производное, не факт документа"
            },
            c.computed,
            c.expected,
            c.deviation() * 100.0,
            c.source
        );
    }
    let failed: Vec<&ControlCheck> = checks.iter().filter(|c| !c.within_tolerance()).collect();
    let _ = writeln!(out);
    if failed.is_empty() {
        let _ = writeln!(out, "Статус: все контрольные числа сходятся в пределах {:.0}%. Подгонки нет; ARCHITECT.md не изменялся.", DISCREPANCY_THRESHOLD * 100.0);
    } else {
        let _ = writeln!(
            out,
            "БЛОК РАСХОЖДЕНИЯ (>10%): {}",
            failed
                .iter()
                .map(|c| c.label.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        );
        let _ = writeln!(out, "Гипотезы (не подгонка):");
        let _ = writeln!(out, "- контрольные константы ARCHITECT §1 заданы приблизительно (3e-16, 5e-3, 1.2e-7) и округлены;");
        let _ = writeln!(out, "- модель предполагает равномерную выборку свидетелей без возвращения из N узлов; VRF-выбор, шард-зона и лимит /16 могут нарушать допущение (ARCHITECT §3 L3, обзор ADR-PH-0001 m-03);");
        let _ = writeln!(
            out,
            "- численная погрешность lgamma при экстремально малых вероятностях;"
        );
        let _ = writeln!(out, "Результат не подогнан: числа ARCHITECT не изменены.");
    }
    let _ = writeln!(out, "График: {}", config.plot.display());
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thresholds_match_documented_committee_classes() {
        assert_eq!(threshold(16), 11);
        assert_eq!(threshold(64), 43);
        assert_eq!(liveness_slots(16), 6);
        assert_eq!(liveness_slots(64), 22);
    }

    #[test]
    fn hypergeom_sf_is_bounded_and_monotone() {
        let hostile = hostile_count(DEFAULT_NODES, DEFAULT_HOSTILE_FRACTION);
        assert!((hypergeom_sf(DEFAULT_NODES, hostile, 64, 0) - 1.0).abs() < 1e-9);
        assert!(
            hypergeom_sf(DEFAULT_NODES, hostile, 64, 43)
                < hypergeom_sf(DEFAULT_NODES, hostile, 64, 22)
        );
        assert_eq!(hypergeom_sf(DEFAULT_NODES, hostile, 64, 65), 0.0);
        assert_eq!(hypergeom_pmf(DEFAULT_NODES, hostile, 64, 65), 0.0);
    }

    #[test]
    fn control_numbers_within_ten_percent() {
        let config = Config::default();
        let risks = evaluate(&config);
        let checks = controls(&risks);
        assert_eq!(checks.len(), 5);
        for check in &checks {
            assert!(
                check.deviation() <= DISCREPANCY_THRESHOLD,
                "{}: deviation {:.4}",
                check.label,
                check.deviation()
            );
        }
    }

    #[test]
    fn recomputed_numbers_match_adr_review_controls() {
        let config = Config::default();
        let risks = evaluate(&config);
        let r16 = risks.iter().find(|r| r.n == 16).expect("n=16");
        let r64 = risks.iter().find(|r| r.n == 64).expect("n=64");
        let expected = [
            (r64.safety, 2.8543e-16),
            (r64.liveness_per_round, 4.9539e-3),
            (r16.safety, 3.2054e-5),
            (r16.liveness_per_round, 8.1523e-2),
        ];
        for (computed, reference) in expected {
            assert!(
                (computed / reference - 1.0).abs() <= DISCREPANCY_THRESHOLD,
                "{:.4e} vs {:.4e}",
                computed,
                reference
            );
        }
        let p3 = r64
            .liveness_by_rounds
            .iter()
            .find(|(round, _)| *round == 3)
            .map(|(_, p)| *p)
            .expect("round 3");
        assert!((p3 / 1.2157e-7 - 1.0).abs() <= DISCREPANCY_THRESHOLD);
    }

    #[test]
    fn report_marks_derived_numbers_and_status() {
        let config = Config::default();
        let risks = evaluate(&config);
        let report = format_report(&config, &risks, &controls(&risks));
        assert!(report.contains("производное, не факт документа"));
        assert!(report.contains("Подгонки нет"));
        assert!(!report.contains("БЛОК РАСХОЖДЕНИЯ"));
    }
}
