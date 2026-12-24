#![forbid(unsafe_code)]

//! # PH-S0-U05 — QA-план и a11y/honesty baseline
//!
//! **README / метаданные артефакта.**
//!
//! Промпт (`analytics/prompt-stage0.md`, PH-S0-U05) требует зафиксировать QA-гейты UI
//! до появления кода экранов: a11y-аудит axe-core, контраст ≥ 4.5:1 в обеих темах,
//! keyboard-first, Lighthouse ≥ 90/90 на эталонном CI-раннере, screenshot-diff и
//! honesty-чек-лист (AI-8). Сама реализация гейтов относится к Stage 4B
//! (PH-S4B-S10); в Stage 0 фиксируются требования, источники и конфигурация раннера.
//!
//! Спека не пишется вручную: `docs/SPEC/ui-qa-baseline.md` — детерминированная
//! проекция типизированной модели этого крейта, как в PH-S0-U02/U03/U04.
//! Экраны и состояния берутся из `ph_ui_screens`, порог контраста — из `ph_design`.
//!
//! Запуск: `cargo run -p ph_ui_qa` (генерация),
//! `cargo run -p ph_ui_qa -- --check` (сверка документа),
//! `cargo run -p ph_ui_qa -- --root PATH` (альтернативный корень репозитория).
//!
//! Детерминизм: без RNG, wall-clock, float и сортировки по хеш-таблицам.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

/// Генерируемый документ.
pub const OUTPUT_PATH: &str = "docs/SPEC/ui-qa-baseline.md";
/// Версия документа.
pub const DOC_VERSION: &str = "v0";
/// Work-item, где гейты внедряются в код экранов.
pub const IMPLEMENTATION_ITEM: &str = "PH-S4B-S10";
/// Work-item с эталонным прогоном и выбором стека.
pub const LIGHTHOUSE_ITEM: &str = "PH-S4B-U11";

/// Статус гейта: что уже действует в Stage 0, что только зафиксировано.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GateStatus {
    /// Действующий CI-гейт Stage 0.
    Implemented,
    /// Требование зафиксировано, проверка появится с кодом экранов.
    Specified,
    /// Требует работающего UI; внедрение — Stage 4B.
    Planned,
}

impl GateStatus {
    pub fn id(self) -> &'static str {
        match self {
            Self::Implemented => "Implemented (CI Stage 0)",
            Self::Specified => "Specified (Stage 0)",
            Self::Planned => "Planned (Stage 4B)",
        }
    }
}

/// Один QA-гейт.
#[derive(Clone, Copy, Debug)]
pub struct Gate {
    pub id: &'static str,
    pub title: &'static str,
    pub requirement: &'static str,
    pub enforcement: &'static str,
    pub source: &'static str,
    pub status: GateStatus,
}

/// KPI Stage 4B из ROADMAP §6.1 как измеримый гейт.
#[derive(Clone, Copy, Debug)]
pub struct Kpi {
    pub id: &'static str,
    pub title: &'static str,
    pub stage4b: &'static str,
    pub source: &'static str,
}

/// Статус параметра эталонного раннера.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SettingStatus {
    /// Зафиксирован в репозитории.
    Fixed,
    /// Зависит от отложенных решений; честно помечено unknown.
    Unknown,
}

impl SettingStatus {
    pub fn id(self) -> &'static str {
        match self {
            Self::Fixed => "fixed",
            Self::Unknown => "unknown",
        }
    }
}

/// Параметр конфигурации эталонного CI-раннера.
#[derive(Clone, Copy, Debug)]
pub struct RunnerSetting {
    pub field: &'static str,
    pub value: &'static str,
    pub status: SettingStatus,
    pub source: &'static str,
}

/// Пункт honesty-чек-листа для код-ревью Stage 4B.
#[derive(Clone, Copy, Debug)]
pub struct ChecklistItem {
    pub text: &'static str,
    pub source: &'static str,
}

pub const REQUIRED_GATE_IDS: [&str; 7] = [
    "a11y-axe",
    "contrast",
    "no-hardcoded-colors",
    "keyboard-first",
    "lighthouse",
    "screenshot-diff",
    "honesty-ai8",
];

pub const GATES: [Gate; 7] = [
    Gate {
        id: "a11y-axe",
        title: "axe-core audit каждого экрана (WCAG AA)",
        requirement: "axe-core на каждом из 4 экранов; 100% экранов без critical-нарушений WCAG AA",
        enforcement: "CI-джоба axe-core на каждый экран с появлением кода; внедрение — PH-S4B-S10",
        source: "ARCHITECT §14, §15 (AI-8), §16 (V-UI-01); ROADMAP §6.1; PH-S0-U02",
        status: GateStatus::Planned,
    },
    Gate {
        id: "contrast",
        title: "Контраст ≥ 4.5:1 в dark и light",
        requirement: "все пары «фон/текст» обеих тем ≥ 4.5:1 (число пар — из tools/design/tokens.toml)",
        enforcement: "`cargo run -p ph_design --bin check_contrast` — блокирующий CI-гейт Stage 0",
        source: "ADR-PH-0007; ARCHITECT §15 (AI-8); PH-S0-U01; crates/ph_design",
        status: GateStatus::Implemented,
    },
    Gate {
        id: "no-hardcoded-colors",
        title: "Запрет литеральных цветов вне токенов",
        requirement: "все цвета компонентов только через var(--ph-*) / константы tokens.rs",
        enforcement: "`cargo run -p ph_design --bin check_color_literals` — блокирующий CI-гейт PH-S4B-U02",
        source: "ADR-PH-0007; ARCHITECT §14; PH-S4B-U02; crates/ph_design",
        status: GateStatus::Implemented,
    },
    Gate {
        id: "keyboard-first",
        title: "Keyboard-first и командная палитра (⌘K)",
        requirement: "навигация с клавиатуры и командная палитра — требование, а не улучшение",
        enforcement: "12 команд ⌘K с резолвимыми целями в crates/ph_ui_screens; проверка в ревью Stage 4B",
        source: "ARCHITECT §14; ROADMAP §3; PH-S0-U02",
        status: GateStatus::Specified,
    },
    Gate {
        id: "lighthouse",
        title: "Lighthouse ≥ 90 (performance / a11y)",
        requirement: "≥ 90 performance и ≥ 90 a11y на эталонном CI-раннере",
        enforcement: "CI-джоба Lighthouse на эталонном раннере; внедрение — PH-S4B-S10",
        source: "ROADMAP §6.1; ARCHITECT §14 (QA-гейты); PH-S0-U04; PH-S4B-U11",
        status: GateStatus::Planned,
    },
    Gate {
        id: "screenshot-diff",
        title: "Визуальная регрессия screenshot-diff",
        requirement: "снимки 4 экранов × 6 состояний (loading/empty/partial/error/offline/unavailable)",
        enforcement: "CI screenshot-diff по ключевым экранам и состояниям; внедрение — PH-S4B-S10",
        source: "PH-S0-U02 (SCREENS, STATE_IDS); ROADMAP §3; PH-S4B-S10",
        status: GateStatus::Planned,
    },
    Gate {
        id: "honesty-ai8",
        title: "Honesty-чек-лист (AI-8) код-ревью Stage 4B",
        requirement: "источник у каждого значения, unavailable-бейдж вместо заглушки/«0», без фиктивных чисел",
        enforcement: "ревью-чек-лист Stage 4B (раздел 5); внедрение — PH-S4B-S10",
        source: "ARCHITECT §15 (AI-8), §16 (V-UI-02); PH-S0-U02, PH-S0-U03",
        status: GateStatus::Specified,
    },
];

pub const REQUIRED_KPI_IDS: [&str; 2] = ["axe-core-aa", "lighthouse-perf-a11y"];

pub const KPI: [Kpi; 2] = [
    Kpi {
        id: "axe-core-aa",
        title: "UI: axe-core WCAG AA (все экраны)",
        stage4b: "100%",
        source: "ROADMAP.md §6.1",
    },
    Kpi {
        id: "lighthouse-perf-a11y",
        title: "UI: Lighthouse performance / a11y",
        stage4b: "≥ 90 / ≥ 90",
        source: "ROADMAP.md §6.1",
    },
];

pub const REQUIRED_RUNNER_FIELDS: [&str; 8] = [
    "runner-os",
    "toolchain",
    "themes",
    "min-contrast",
    "base-locale",
    "viewport",
    "lighthouse-cli",
    "build-and-runs",
];

pub const RUNNER: [RunnerSetting; 8] = [
    RunnerSetting {
        field: "runner-os",
        value: "ubuntu-latest (generated-files-check)",
        status: SettingStatus::Fixed,
        source: ".github/workflows/ci.yml; PH-S0-O08",
    },
    RunnerSetting {
        field: "toolchain",
        value: "rust-toolchain.toml, channel 1.97.1",
        status: SettingStatus::Fixed,
        source: "rust-toolchain.toml; PH-S0-O08",
    },
    RunnerSetting {
        field: "themes",
        value: "dark + light (аудируются обе темы)",
        status: SettingStatus::Fixed,
        source: "ADR-PH-0007; tools/design/tokens.toml (PH-S0-U01)",
    },
    RunnerSetting {
        field: "min-contrast",
        value: "≥ 4.5:1 (ph_design::DEFAULT_MIN_CONTRAST_CENTI = 450)",
        status: SettingStatus::Fixed,
        source: "crates/ph_design; PH-S0-U01",
    },
    RunnerSetting {
        field: "base-locale",
        value: "unknown — en/ru/zh равноправны; базовую локаль зафиксировать в ADR-PH-0008 amendment",
        status: SettingStatus::Unknown,
        source: "ADR-PH-0007 §6; PH-S0-U03",
    },
    RunnerSetting {
        field: "viewport",
        value: "unknown — параметры зависят от выбранного rendering-стека",
        status: SettingStatus::Unknown,
        source: "ADR-PH-0008 (отложен); PH-S0-U04",
    },
    RunnerSetting {
        field: "lighthouse-cli",
        value: "unknown — версию CLI и throttling-пресет зафиксировать при внедрении гейта",
        status: SettingStatus::Unknown,
        source: "PH-S4B-S10; ROADMAP §6.1",
    },
    RunnerSetting {
        field: "build-and-runs",
        value: "unknown — команда сборки/сервиса и число прогонов с агрегацией зависят от ADR-PH-0008 amendment",
        status: SettingStatus::Unknown,
        source: "PH-S4B-U11; PH-S4B-S10",
    },
];

pub const HONESTY_CHECKLIST: [ChecklistItem; 6] = [
    ChecklistItem {
        text: "Каждое числовое значение на экране несёт источник: txid / round / anchor_id / метрика Prometheus / DHT-ключ.",
        source: "ARCHITECT §15 (AI-8); PH-S0-U02",
    },
    ChecklistItem {
        text: "Недоступные данные показаны явным unavailable-бейджем, никогда не заглушкой и не «0».",
        source: "ARCHITECT §15 (AI-8); PH-S0-U02",
    },
    ChecklistItem {
        text: "Фиктивные значения запрещены (V-UI-02): ни демо-чисел, ни правдоподобных заглушек.",
        source: "ARCHITECT §16 (V-UI-02); THREAT_MODEL.md",
    },
    ChecklistItem {
        text: "unavailable-бейдж локализован (en/ru/zh) и не содержит чисел.",
        source: "ADR-PH-0007 §6; PH-S0-U03",
    },
    ChecklistItem {
        text: "Состояния loading/partial не подменяют отсутствующие данные выдуманными значениями.",
        source: "PH-S0-U02; ARCHITECT §14",
    },
    ChecklistItem {
        text: "Пороги и KPI в UI сопровождаются ссылкой на документ-источник (ARCHITECT §7, ROADMAP §6.1).",
        source: "ROADMAP §6.1; ARCHITECT §7",
    },
];

/// Порог контраста из `ph_design` без float в рантайме.
pub fn min_contrast_text() -> String {
    let centi = ph_design::DEFAULT_MIN_CONTRAST_CENTI;
    let whole = centi / 100;
    let frac = centi % 100;
    if frac % 10 == 0 {
        format!("{whole}.{}", frac / 10)
    } else {
        format!("{whole}.{frac:02}")
    }
}

pub fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Фактическое число контрастных пар в едином источнике (PH-S0-U01/PH-S4B-U01).
pub fn contrast_pair_count() -> usize {
    ph_design::load(&workspace_root())
        .map(|tokens| tokens.pairs.len())
        .unwrap_or(0)
}

pub fn gate(id: &str) -> Option<&'static Gate> {
    GATES.iter().find(|gate| gate.id == id)
}

pub fn kpi(id: &str) -> Option<&'static Kpi> {
    KPI.iter().find(|kpi| kpi.id == id)
}

pub fn runner_setting(field: &str) -> Option<&'static RunnerSetting> {
    RUNNER.iter().find(|setting| setting.field == field)
}

pub fn validate() -> Result<(), Vec<String>> {
    let mut errors = Vec::new();
    if let Err(screen_errors) = ph_ui_screens::validate() {
        errors.extend(
            screen_errors
                .into_iter()
                .map(|error| format!("карта экранов: {error}")),
        );
    }
    if min_contrast_text() != "4.5" {
        errors.push(format!(
            "порог контраста ph_design = {}, ожидается 4.5:1",
            min_contrast_text()
        ));
    }
    if let Err(model_errors) = validate_model(&GATES, &KPI, &RUNNER, &HONESTY_CHECKLIST) {
        errors.extend(model_errors);
    }
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

pub fn validate_model(
    gates: &[Gate],
    kpis: &[Kpi],
    runner: &[RunnerSetting],
    checklist: &[ChecklistItem],
) -> Result<(), Vec<String>> {
    let mut errors = Vec::new();
    let required_gates: BTreeSet<&str> = REQUIRED_GATE_IDS.into_iter().collect();

    let mut seen_gates = BTreeSet::new();
    for gate in gates {
        if !required_gates.contains(gate.id) {
            errors.push(format!("гейт {} не входит в обязательный набор", gate.id));
        }
        if !seen_gates.insert(gate.id) {
            errors.push(format!("дублирующийся гейт {}", gate.id));
        }
        for (field, value) in [
            ("название", gate.title),
            ("требование", gate.requirement),
            ("enforcement", gate.enforcement),
            ("источник", gate.source),
        ] {
            if value.is_empty() {
                errors.push(format!("{}: пустое поле {field}", gate.id));
            }
        }
        let enforcement = gate.enforcement;
        if !(enforcement.contains('`')
            || enforcement.contains("CI")
            || enforcement.contains("PH-")
            || enforcement.contains("ph_"))
        {
            errors.push(format!(
                "{}: enforcement не ссылается на существующий механизм или work-item",
                gate.id
            ));
        }
        if gate.status == GateStatus::Planned && !enforcement.contains(IMPLEMENTATION_ITEM) {
            errors.push(format!(
                "{}: Planned-гейт не привязан к {IMPLEMENTATION_ITEM}",
                gate.id
            ));
        }
    }
    for id in &required_gates {
        if !seen_gates.contains(id) {
            errors.push(format!("отсутствует гейт {id}"));
        }
    }

    let required_kpis: BTreeSet<&str> = REQUIRED_KPI_IDS.into_iter().collect();
    let mut seen_kpis = BTreeSet::new();
    for kpi in kpis {
        if !required_kpis.contains(kpi.id) {
            errors.push(format!("KPI {} не входит в обязательный набор", kpi.id));
        }
        if !seen_kpis.insert(kpi.id) {
            errors.push(format!("дублирующийся KPI {}", kpi.id));
        }
        if kpi.title.is_empty() || kpi.source.is_empty() {
            errors.push(format!("KPI {}: пустое название или источник", kpi.id));
        }
        let expected = match kpi.id {
            "axe-core-aa" => "100%",
            "lighthouse-perf-a11y" => "≥ 90 / ≥ 90",
            _ => "",
        };
        if expected.is_empty() || kpi.stage4b != expected {
            errors.push(format!(
                "KPI {}: значение «{}» не соответствует ROADMAP §6.1",
                kpi.id, kpi.stage4b
            ));
        }
    }
    for id in &required_kpis {
        if !seen_kpis.contains(id) {
            errors.push(format!("отсутствует KPI {id}"));
        }
    }

    let required_fields: BTreeSet<&str> = REQUIRED_RUNNER_FIELDS.into_iter().collect();
    let mut seen_fields = BTreeSet::new();
    for setting in runner {
        if !required_fields.contains(setting.field) {
            errors.push(format!(
                "параметр раннера {} не входит в обязательный набор",
                setting.field
            ));
        }
        if !seen_fields.insert(setting.field) {
            errors.push(format!("дублирующийся параметр раннера {}", setting.field));
        }
        if setting.value.is_empty() || setting.source.is_empty() {
            errors.push(format!("{}: пустое значение или источник", setting.field));
        }
        match setting.status {
            SettingStatus::Fixed => {
                if setting.value.to_lowercase().starts_with("unknown") {
                    errors.push(format!("{}: fixed с пометкой unknown", setting.field));
                }
            }
            SettingStatus::Unknown => {
                if !setting.value.to_lowercase().starts_with("unknown") {
                    errors.push(format!("{}: unknown без префикса unknown", setting.field));
                }
            }
        }
    }
    for field in &required_fields {
        if !seen_fields.contains(field) {
            errors.push(format!("нет параметра раннера {field}"));
        }
    }

    if checklist.is_empty() {
        errors.push("пустой honesty-чек-лист".to_owned());
    }
    for item in checklist {
        if item.text.is_empty() || item.source.is_empty() {
            errors.push("пункт чек-листа без текста или источника".to_owned());
        }
    }
    if !checklist
        .iter()
        .any(|item| item.text.contains("unavailable"))
    {
        errors.push("в чек-листе нет требования к unavailable-бейджу".to_owned());
    }

    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

/// Детерминированная проекция модели в `docs/SPEC/ui-qa-baseline.md`.
pub fn format_ui_qa_baseline() -> String {
    let mut out = String::new();

    let _ = writeln!(
        out,
        "# PayHorizon — QA-план и a11y/honesty baseline {DOC_VERSION} (PH-S0-U05)"
    );
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "> **Версия:** {DOC_VERSION}. **Статус:** Stage 0 — гейты зафиксированы; внедрение в Stage 4B ({IMPLEMENTATION_ITEM})."
    );
    let _ = writeln!(
        out,
        "> **Сгенерировано:** `cargo run -p ph_ui_qa` из [`crates/ph_ui_qa`](../../crates/ph_ui_qa). Не редактировать вручную."
    );
    let _ = writeln!(
        out,
        "> **Основание:** [ARCHITECT.md](../../analytics/ARCHITECT.md) §14, §15 (AI-8), §16 (V-UI-01/02); [ROADMAP.md](../../analytics/ROADMAP.md) §3, §6.1; [ADR-PH-0007](../../docs/ADR/ADR-PH-0007-ui-design-system.md); [промпт PH-S0-U05](../../analytics/prompt-stage0.md); [карта экранов v0](ui-screens-v0.md) (PH-S0-U02); [design-system-v0.md](design-system-v0.md) (PH-S0-U01)."
    );
    let _ = writeln!(
        out,
        "> **Honesty:** гейты, требующие работающего UI (axe-core, Lighthouse, screenshot-diff), помечены `Planned` и внедряются в Stage 4B; единственный действующий CI-гейт Stage 0 — контраст ≥ 4.5:1 (`ph_design`). Параметры раннера, зависящие от отложенного решения ADR-PH-0008, помечены `unknown`, а не выдуманными числами."
    );
    let _ = writeln!(
        out,
        "> **AI-8:** каждое значение несёт источник (`txid` / `round` / `anchor_id` / метрика Prometheus / DHT-ключ); недоступные данные — `unavailable`-бейдж, не заглушка и не «0»."
    );
    let _ = writeln!(out);

    let _ = writeln!(out, "## 1. Реестр QA-гейтов");
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "| ID | Гейт | Требование | Enforcement | Статус | Источник |"
    );
    let _ = writeln!(out, "|---|---|---|---|---|---|");
    for gate in GATES {
        let _ = writeln!(
            out,
            "| `{}` | {} | {} | {} | {} | {} |",
            gate.id,
            gate.title,
            gate.requirement,
            gate.enforcement,
            gate.status.id(),
            gate.source
        );
    }
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "`Implemented` — блокирующий гейт уже действует в Stage 0; `Specified` — требование зафиксировано и проверяется в ревью; `Planned` — проверка появится вместе с кодом экранов ({IMPLEMENTATION_ITEM})."
    );
    let _ = writeln!(out);

    let _ = writeln!(out, "## 2. A11y-базлайн (WCAG AA)");
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "- `a11y-axe`: axe-core-аудит каждого из 4 экранов в CI, WCAG AA; KPI — 100% экранов без critical-нарушений. Угроза V-UI-01 (a11y-регрессия), инвариант AI-8. В Stage 0 объём экранов и состояний задан картой `ph_ui_screens`; сама проверка — Stage 4B ({IMPLEMENTATION_ITEM})."
    );
    let _ = writeln!(
        out,
        "- `contrast`: порог ≥ {}:1 в обеих темах (dark-first + light); единственный действующий гейт Stage 0 — `cargo run -p ph_design --bin check_contrast` из PH-S0-U01/PH-S4B-U01, {} пар «фон/текст» в `tools/design/tokens.toml`.",
        min_contrast_text(),
        contrast_pair_count()
    );
    let _ = writeln!(
        out,
        "- `keyboard-first`: keyboard-first-навигация и командная палитра ⌘K — требование, а не улучшение. 12 команд с резолвимыми целями описаны в PH-S0-U02; реализация и проверка фокуса/announcements — Stage 4B."
    );
    let _ = writeln!(out);

    let _ = writeln!(out, "## 3. Performance-гейт и эталонный CI-раннер");
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "Гейт `lighthouse`: Lighthouse ≥ 90 по performance и ≥ 90 по a11y. Цифры из KPI ROADMAP §6.1 сравнимы только при неизменной конфигурации раннера. Известные параметры зафиксированы ниже; неизвестные помечены `unknown` и должны быть зафиксированы до первого замера (иначе результаты несравнимы)."
    );
    let _ = writeln!(out);
    let _ = writeln!(out, "| Параметр | Значение | Статус | Источник |");
    let _ = writeln!(out, "|---|---|---|---|");
    for setting in RUNNER {
        let _ = writeln!(
            out,
            "| `{}` | {} | {} | {} |",
            setting.field,
            setting.value,
            setting.status.id(),
            setting.source
        );
    }
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "Неизвестные параметры закрываются до первого блокирующего прогона: базовая локаль и viewport — в ADR-PH-0008 amendment ({LIGHTHOUSE_ITEM}), версия Lighthouse CLI, throttling, команда сборки и число прогонов — в {IMPLEMENTATION_ITEM}. Пока они `unknown`, замер Lighthouse не является приёмкой."
    );
    let _ = writeln!(out);

    let _ = writeln!(out, "## 4. Визуальная регрессия: экран × состояние");
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "Гейт `screenshot-diff`: снимки ключевых экранов во всех шести состояниях. Набор из {} экранов и {} состояний взят из [`ph_ui_screens`](../../crates/ph_ui_screens) (PH-S0-U02), а не выдуман заново: {} комбинаций.",
        ph_ui_screens::SCREENS.len(),
        ph_ui_screens::STATE_IDS.len(),
        ph_ui_screens::SCREENS.len() * ph_ui_screens::STATE_IDS.len()
    );
    let _ = writeln!(out);
    let states = ph_ui_screens::STATE_IDS.join(" | ");
    let _ = writeln!(out, "| Экран | {states} |");
    let _ = writeln!(
        out,
        "|{}",
        "---|".repeat(ph_ui_screens::STATE_IDS.len() + 1)
    );
    for screen in ph_ui_screens::screens() {
        let _ = write!(out, "| `{}` ", screen.id);
        for _state in ph_ui_screens::STATE_IDS {
            let _ = write!(out, "| screenshot-diff ");
        }
        let _ = writeln!(out, "|");
    }
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "Состояния `unavailable` обязаны показывать бейдж из PH-S0-U03, а не заглушку; `partial` не показывает выдуманные значения (AI-8)."
    );
    let _ = writeln!(out);

    let _ = writeln!(out, "## 5. Honesty-чек-лист (AI-8) для код-ревью Stage 4B");
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "Каждый пункт — обязательная проверка ревью экранов; нарушение блока PR. Фиктивные значения — угроза V-UI-02."
    );
    let _ = writeln!(out);
    for (index, item) in HONESTY_CHECKLIST.iter().enumerate() {
        let _ = writeln!(
            out,
            "{}. [ ] {} _(источник: {})_",
            index + 1,
            item.text,
            item.source
        );
    }
    let _ = writeln!(out);

    let _ = writeln!(out, "## 6. KPI Stage 4B как измеримые гейты");
    let _ = writeln!(out);
    let _ = writeln!(out, "| KPI | Stage 4B | Источник |");
    let _ = writeln!(out, "|---|---|---|");
    for kpi in KPI {
        let _ = writeln!(out, "| {} | {} | {} |", kpi.title, kpi.stage4b, kpi.source);
    }
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "KPI перенесены из ROADMAP §6.1 без изменения значений; это гейты приёмки Stage 4B, а не метрики Stage 0."
    );
    let _ = writeln!(out);

    let _ = writeln!(out, "## 7. Definition of Done");
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "- [x] 6 гейтов с требованиями, enforcement-механизмами и источниками."
    );
    let _ = writeln!(
        out,
        "- [x] Конфигурация эталонного раннера зафиксирована; неизвестное помечено `unknown`."
    );
    let _ = writeln!(
        out,
        "- [x] Матрица 4 экрана × 6 состояний выведена из модели `ph_ui_screens`."
    );
    let _ = writeln!(
        out,
        "- [x] KPI ROADMAP §6.1 перенесены без изменения значений."
    );
    let _ = writeln!(
        out,
        "- [x] Документ генерируется из модели и проверяется `--check`."
    );
    let _ = writeln!(
        out,
        "- [ ] axe-core 100%, Lighthouse ≥ 90/90 и screenshot-diff внедрены в CI Stage 4B ({IMPLEMENTATION_ITEM})."
    );
    let _ = writeln!(
        out,
        "- [ ] Неизвестные параметры раннера зафиксированы до первого блокирующего замера."
    );

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn model_validates() {
        assert!(validate().is_ok(), "{:?}", validate().err());
    }

    #[test]
    fn model_is_complete() {
        assert_eq!(GATES.len(), REQUIRED_GATE_IDS.len());
        assert_eq!(KPI.len(), REQUIRED_KPI_IDS.len());
        assert_eq!(RUNNER.len(), REQUIRED_RUNNER_FIELDS.len());
        assert_eq!(HONESTY_CHECKLIST.len(), 6);
        assert_eq!(min_contrast_text(), "4.5");
        for id in REQUIRED_GATE_IDS {
            assert!(gate(id).is_some(), "нет гейта {id}");
        }
        for field in REQUIRED_RUNNER_FIELDS {
            assert!(runner_setting(field).is_some(), "нет параметра {field}");
        }
    }

    #[test]
    fn unknown_runner_fields_are_explicit() {
        for setting in RUNNER {
            if setting.status == SettingStatus::Unknown {
                assert!(
                    setting.value.to_lowercase().starts_with("unknown"),
                    "{} без префикса unknown",
                    setting.field
                );
            }
        }
    }

    #[test]
    fn validator_rejects_missing_gate_and_fake_kpi() {
        let mut gates = GATES.to_vec();
        gates.pop();
        let errors =
            validate_model(&gates, &KPI, &RUNNER, &HONESTY_CHECKLIST).expect_err("гейт удалён");
        assert!(errors
            .iter()
            .any(|error| error.contains("отсутствует гейт")));

        let mut kpis = KPI.to_vec();
        kpis[1].stage4b = "≥ 70 / ≥ 70";
        let errors =
            validate_model(&GATES, &kpis, &RUNNER, &HONESTY_CHECKLIST).expect_err("KPI подменён");
        assert!(errors.iter().any(|error| error.contains("ROADMAP §6.1")));

        let mut runner = RUNNER.to_vec();
        runner[4].value = "en";
        let errors = validate_model(&GATES, &KPI, &runner, &HONESTY_CHECKLIST)
            .expect_err("unknown без префикса");
        assert!(errors
            .iter()
            .any(|error| error.contains("префикса unknown")));
    }

    #[test]
    fn generator_is_deterministic_and_has_all_sections() {
        let first = format_ui_qa_baseline();
        assert_eq!(first, format_ui_qa_baseline());
        assert!(first.contains("Не редактировать вручную"));
        for section in [
            "## 1. Реестр QA-гейтов",
            "## 2. A11y-базлайн (WCAG AA)",
            "## 3. Performance-гейт и эталонный CI-раннер",
            "## 4. Визуальная регрессия: экран × состояние",
            "## 5. Honesty-чек-лист (AI-8) для код-ревью Stage 4B",
            "## 6. KPI Stage 4B как измеримые гейты",
            "## 7. Definition of Done",
        ] {
            assert!(first.contains(section), "нет раздела {section}");
        }
        for gate in GATES {
            assert!(first.contains(gate.id), "нет гейта {}", gate.id);
        }
        for screen in ph_ui_screens::screens() {
            assert!(first.contains(screen.id), "нет экрана {}", screen.id);
        }
        for state in ph_ui_screens::STATE_IDS {
            assert!(first.contains(state), "нет состояния {state}");
        }
        assert!(first.contains("100%"));
        assert!(first.contains("≥ 90 / ≥ 90"));
    }
}
