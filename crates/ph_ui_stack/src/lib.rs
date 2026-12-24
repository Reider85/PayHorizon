#![forbid(unsafe_code)]

//! # PH-S0-U04 — матрица критериев выбора rendering-стека
//!
//! **README / метаданные артефакта.**
//!
//! Промпт (`analytics/prompt-stage0.md`, PH-S0-U04) требует baseline для
//! отложенного решения ADR-PH-0008: критерии и кандидаты фиксируются, сам
//! выбор НЕ принимается (триггер — закрытие Stage 4A + tokens v1, PH-S4B-U11).
//! Здесь спета не пишется вручную: она является детерминированной проекцией
//! типизированной модели `CRITERIA` × `CANDIDATES` в этом крейте, как и в
//! PH-S0-U01/U02/U03.
//!
//! Запуск: `cargo run -p ph_ui_stack` (генерация),
//! `cargo run -p ph_ui_stack -- --check` (сверка документа),
//! `cargo run -p ph_ui_stack -- --root PATH` (альтернативный корень репозитория).
//!
//! Источники: `docs/ADR/ADR-PH-0008-ui-stack-deferred.md`, ADR-PH-0007,
//! `analytics/ARCHITECT.md` §14/§15, `analytics/ROADMAP.md` §6.1, промпт
//! PH-S0-U04. Факты ячеек — только из официальной документации кандидатов;
//! неподтверждённое помечено `unknown`, оценки — `proposal`. Детерминизм:
//! без RNG, wall-clock, float и сортировки по хеш-таблицам.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

/// Генерируемый документ.
pub const OUTPUT_PATH: &str = "docs/SPEC/ui-stack-criteria-matrix.md";
/// Версия документа.
pub const DOC_VERSION: &str = "v0.1";
/// Явная пометка об отложенном решении (обязательна в шапке).
pub const DECISION_DEFERRED: &str =
    "Решение отложено до ADR-PH-0008 amendment; этот документ — вход, не решение";
/// Триггер решения из ADR-PH-0008 и BACKLOG (PH-S4B-U11).
pub const DECISION_TRIGGER: &str =
    "закрытие Stage 4A + готовность tokens.toml v1 → ADR-PH-0008 amendment (PH-S4B-U11)";
/// Факт проверки триггера в PH-S4B-U11 (обновление матрицы без принятия решения).
pub const TRIGGER_STATUS_NOTE: &str = "Проверка 2026-12-24 (PH-S4B-U11): триггер НЕ выполнен — Stage 4A (PH-S4-A01..A10, PH-S4-I11, PH-S4-S12) и tokens.toml v1 (PH-S4B-U01) в статусе Planned; решение отложено, ADR-PH-0008 amendment не принимался";
/// Honesty-пометка об источниках после обновления фактов.
pub const HONESTY_NOTE: &str = "Honesty: веса — proposal (финальные — предмет ADR); `[fact]` — подтверждено официальной документацией со ссылкой, `proposal` — оценка, `unknown` — факт не подтверждён. Факты обновлены 2026-12-24 (PH-S4B-U11): nextjs.org/docs, react.dev/learn и v2.tauri.app доступны; неподтверждённые ячейки остались `unknown`";

/// Статус факта в ячейке матрицы.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FactStatus {
    /// Подтверждено официальной документацией, есть URL-источник.
    Verified,
    /// Официальная документация не подтвердила факт (или была недоступна).
    Unknown,
    /// Оценка/вес, не факт; предмет будущего ADR.
    Proposal,
}

impl FactStatus {
    pub fn id(self) -> &'static str {
        match self {
            Self::Verified => "fact",
            Self::Unknown => "unknown",
            Self::Proposal => "proposal",
        }
    }
}

/// Одна ячейка матрицы: критерий × кандидат.
#[derive(Clone, Copy, Debug)]
pub struct Fact {
    pub status: FactStatus,
    pub value: &'static str,
    pub source_url: &'static str,
}

/// Связка «критерий → факт» внутри кандидата.
#[derive(Clone, Copy, Debug)]
pub struct CandidateFact {
    pub criterion: &'static str,
    pub fact: Fact,
}

/// Кандидат на rendering-стек.
#[derive(Clone, Copy, Debug)]
pub struct Candidate<'a> {
    pub id: &'static str,
    pub name: &'static str,
    pub kind: &'static str,
    pub docs_url: &'static str,
    pub facts: &'a [CandidateFact],
}

/// Критерий выбора с весом-предложением (финальные веса — предмет ADR).
#[derive(Clone, Copy, Debug)]
pub struct Criterion {
    pub id: &'static str,
    pub title: &'static str,
    pub weight: u8,
    pub source: &'static str,
}

/// Что уже закрывает существующий Rust-стек репозитория.
#[derive(Clone, Copy, Debug)]
pub struct ExistingCoverage {
    pub criterion: &'static str,
    pub coverage: &'static str,
    pub artifact: &'static str,
    pub note: &'static str,
}

pub const REQUIRED_CRITERIA_IDS: [&str; 9] = [
    "live-updates",
    "delegation-dag",
    "keyboard-first",
    "a11y-tooling",
    "lighthouse",
    "ssr-seo",
    "i18n",
    "churn-risk",
    "bundle-size",
];

pub const REQUIRED_CANDIDATE_IDS: [&str; 4] =
    ["solidjs-vite", "react-next", "sveltekit", "tauri-web"];

pub const CRITERIA: [Criterion; 9] = [
    Criterion {
        id: "live-updates",
        title: "Live-обновления SSE/WebSocket",
        weight: 5,
        source: "ADR-PH-0008 §Решение.3; ARCHITECT §14; PH-S0-U02 (subscribe_events)",
    },
    Criterion {
        id: "delegation-dag",
        title: "Интерактивный DAG делегирования и готовность граф-визуализации",
        weight: 5,
        source: "ADR-PH-0008 §Решение.4; ARCHITECT §14 (Agent console); ROADMAP §3 Stage 4A",
    },
    Criterion {
        id: "keyboard-first",
        title: "Keyboard-first и командная палитра",
        weight: 4,
        source: "ARCHITECT §14; PH-S0-U02 (⌘K)",
    },
    Criterion {
        id: "a11y-tooling",
        title: "A11y-инструментарий: axe-core, WCAG AA",
        weight: 5,
        source: "ARCHITECT §14, §15 (AI-8); ROADMAP §6.1; ADR-PH-0007.3",
    },
    Criterion {
        id: "lighthouse",
        title: "Lighthouse ≥ 90 (perf/a11y) на эталонном CI-раннере",
        weight: 4,
        source: "ROADMAP §6.1; ARCHITECT §14 (QA-гейты); PH-S0-U05",
    },
    Criterion {
        id: "ssr-seo",
        title: "SSR/SEO для explorer",
        weight: 4,
        source: "ADR-PH-0008 §Решение.6; ARCHITECT §14 (Explorer)",
    },
    Criterion {
        id: "i18n",
        title: "Зрелость i18n en/ru/zh",
        weight: 4,
        source: "ADR-PH-0008 §Решение.5; ADR-PH-0007.6; PH-S0-U03",
    },
    Criterion {
        id: "churn-risk",
        title: "Churn-риск и стабильность мажорных версий",
        weight: 5,
        source: "ADR-PH-0008 §Контекст; ROADMAP §5 (Churn UI-фреймворка)",
    },
    Criterion {
        id: "bundle-size",
        title: "Размер бандла для explorer-страниц",
        weight: 3,
        source: "PH-S0-U04 §2 (промпт); ARCHITECT §7 (SLO)",
    },
];

const UNVERIFIED_NEXT: &str = "unknown — официальные документы nextjs.org/docs и react.dev не зафиксировали поддержку интерактивного DAG; библиотека графов не выбрана, подтвердить в ADR-PH-0008 amendment";
const UNVERIFIED_TAURI: &str =
    "unknown — v2.tauri.app не регламентирует SSE/WebSocket-транспорт; подтвердить в ADR-PH-0008 amendment";

pub const CANDIDATES: [Candidate<'static>; 4] = [
    Candidate {
        id: "solidjs-vite",
        name: "SolidJS 2 + Vite",
        kind: "web",
        docs_url: "https://docs.solidjs.com/",
        facts: &[
            CandidateFact {
                criterion: "live-updates",
                fact: Fact {
                    status: FactStatus::Verified,
                    value: "Vite: HMR API поверх нативного ESM и first-party HMR-интеграции; production SSE/WS официальной документацией не регламентируется",
                    source_url: "https://vite.dev/guide/features",
                },
            },
            CandidateFact {
                criterion: "delegation-dag",
                fact: Fact {
                    status: FactStatus::Unknown,
                    value: "unknown — DAG-визуализация не является частью SolidJS или Vite; библиотека графов не выбрана",
                    source_url: "",
                },
            },
            CandidateFact {
                criterion: "keyboard-first",
                fact: Fact {
                    status: FactStatus::Unknown,
                    value: "unknown — документы SolidJS/Vite не фиксируют командную палитру и keyboard-first навигацию",
                    source_url: "",
                },
            },
            CandidateFact {
                criterion: "a11y-tooling",
                fact: Fact {
                    status: FactStatus::Unknown,
                    value: "unknown — axe-core в документах SolidJS/Vite не упомянут; совместимость с WCAG AA требует проверки в Stage 4B",
                    source_url: "",
                },
            },
            CandidateFact {
                criterion: "lighthouse",
                fact: Fact {
                    status: FactStatus::Unknown,
                    value: "unknown — порог ≥ 90 является KPI PayHorizon, а не свойством стека; нужен замер на эталонном раннере",
                    source_url: "",
                },
            },
            CandidateFact {
                criterion: "ssr-seo",
                fact: Fact {
                    status: FactStatus::Verified,
                    value: "Solid: один источник компонента для DOM и SSR, renderToString, renderToStream, hydrate; Vite документирует SSR в том числе для Solid",
                    source_url: "https://docs.solidjs.com/concepts/rendering-and-ssr",
                },
            },
            CandidateFact {
                criterion: "i18n",
                fact: Fact {
                    status: FactStatus::Unknown,
                    value: "unknown — en/ru/zh и паритет строк зафиксированы ADR-PH-0007 и ph_i18n, не зависят от стека",
                    source_url: "",
                },
            },
            CandidateFact {
                criterion: "churn-risk",
                fact: Fact {
                    status: FactStatus::Proposal,
                    value: "proposal — Solid 2.0 заявлен скоординированным релизом платформы (core, DOM renderer, router, head, Vite plugin); метрики churn-риска нет",
                    source_url: "https://docs.solidjs.com/",
                },
            },
            CandidateFact {
                criterion: "bundle-size",
                fact: Fact {
                    status: FactStatus::Unknown,
                    value: "unknown — Vite документирует code splitting и modulepreload, но число kB для explorer-страниц не приведено",
                    source_url: "",
                },
            },
        ],
    },
    Candidate {
        id: "react-next",
        name: "React + Next.js",
        kind: "web",
        docs_url: "https://nextjs.org/docs",
        facts: &[
            CandidateFact {
                criterion: "live-updates",
                fact: Fact {
                    status: FactStatus::Verified,
                    value: "Next.js: Route Handlers поддерживают потоковый ответ через Web Streams API (включая SSE); клиентские компоненты — через fetch/SWR/React Query; WebSocket-транспорт документацией не регламентируется",
                    source_url: "https://nextjs.org/docs/app/guides/streaming",
                },
            },
            CandidateFact {
                criterion: "delegation-dag",
                fact: Fact {
                    status: FactStatus::Unknown,
                    value: UNVERIFIED_NEXT,
                    source_url: "",
                },
            },
            CandidateFact {
                criterion: "keyboard-first",
                fact: Fact {
                    status: FactStatus::Unknown,
                    value: "unknown — Next.js/React документируют Ctrl+K/Cmd+K только для поиска по документации; командная палитра приложения и keyboard-first навигация не зафиксированы",
                    source_url: "",
                },
            },
            CandidateFact {
                criterion: "a11y-tooling",
                fact: Fact {
                    status: FactStatus::Unknown,
                    value: "unknown — axe-core и WCAG AA в официальной документации Next.js/React не зафиксированы; аудит и инструментарий проверяются в Stage 4B",
                    source_url: "",
                },
            },
            CandidateFact {
                criterion: "lighthouse",
                fact: Fact {
                    status: FactStatus::Unknown,
                    value: "unknown — порог ≥ 90 является KPI PayHorizon, а не свойством стека; нужен замер на эталонном раннере",
                    source_url: "",
                },
            },
            CandidateFact {
                criterion: "ssr-seo",
                fact: Fact {
                    status: FactStatus::Verified,
                    value: "Next.js: App Router (Server Components, streaming, generateMetadata для HTML-limited ботов) и Pages Router; SSR/SEO из коробки",
                    source_url: "https://nextjs.org/docs",
                },
            },
            CandidateFact {
                criterion: "i18n",
                fact: Fact {
                    status: FactStatus::Verified,
                    value: "Next.js: internationalized routing через app/[lang], Accept-Language, generateStaticParams и серверную загрузку словарей без влияния на client bundle; en/ru/zh и паритет строк — ADR-PH-0007/ph_i18n",
                    source_url: "https://nextjs.org/docs/app/guides/internationalization",
                },
            },
            CandidateFact {
                criterion: "churn-risk",
                fact: Fact {
                    status: FactStatus::Verified,
                    value: "Next.js: App Router использует встроенные React canary (включают стабильные изменения React 19), Pages Router — версию React из package.json; количественной метрики churn-риска документация не приводит",
                    source_url: "https://nextjs.org/docs",
                },
            },
            CandidateFact {
                criterion: "bundle-size",
                fact: Fact {
                    status: FactStatus::Unknown,
                    value: "unknown — Next.js документирует code splitting и server-only словари, но числовые kB для explorer-страниц не приводит; нужен замер",
                    source_url: "",
                },
            },
        ],
    },
    Candidate {
        id: "sveltekit",
        name: "SvelteKit",
        kind: "web",
        docs_url: "https://svelte.dev/docs/kit/introduction",
        facts: &[
            CandidateFact {
                criterion: "live-updates",
                fact: Fact {
                    status: FactStatus::Verified,
                    value: "SvelteKit: streamed load-данные через promises и HMR через Vite с Svelte-плагином; SSE/WS-подписки продакшена не описаны",
                    source_url: "https://svelte.dev/docs/kit/performance",
                },
            },
            CandidateFact {
                criterion: "delegation-dag",
                fact: Fact {
                    status: FactStatus::Unknown,
                    value: "unknown — поддержка интерактивного DAG не зафиксирована в официальной документации SvelteKit",
                    source_url: "",
                },
            },
            CandidateFact {
                criterion: "keyboard-first",
                fact: Fact {
                    status: FactStatus::Verified,
                    value: "SvelteKit: focus management после навигации через afterNavigate и live region для announcements; командная палитра не описана",
                    source_url: "https://svelte.dev/docs/kit/accessibility",
                },
            },
            CandidateFact {
                criterion: "a11y-tooling",
                fact: Fact {
                    status: FactStatus::Verified,
                    value: "Svelte: compile-time accessibility checks; SvelteKit: live region, focus management, lang-атрибут; axe-core не упомянут",
                    source_url: "https://svelte.dev/docs/kit/accessibility",
                },
            },
            CandidateFact {
                criterion: "lighthouse",
                fact: Fact {
                    status: FactStatus::Unknown,
                    value: "unknown — Lighthouse и PageSpeed Insights названы инструментами, но порог ≥ 90 — KPI PayHorizon, не свойство стека",
                    source_url: "",
                },
            },
            CandidateFact {
                criterion: "ssr-seo",
                fact: Fact {
                    status: FactStatus::Verified,
                    value: "SvelteKit: SSR по умолчанию, нормализация URL, `title` и `meta`-описания, sitemap через endpoint",
                    source_url: "https://svelte.dev/docs/kit/seo",
                },
            },
            CandidateFact {
                criterion: "i18n",
                fact: Fact {
                    status: FactStatus::Unknown,
                    value: "unknown — документация описывает lang-атрибут, но не инфраструктуру en/ru/zh и паритет строк",
                    source_url: "",
                },
            },
            CandidateFact {
                criterion: "churn-risk",
                fact: Fact {
                    status: FactStatus::Unknown,
                    value: "unknown — официальные документы не содержат метрики стабильности мажорных версий",
                    source_url: "",
                },
            },
            CandidateFact {
                criterion: "bundle-size",
                fact: Fact {
                    status: FactStatus::Verified,
                    value: "SvelteKit: code splitting, asset preloading, file hashing, request coalescing; Svelte 5 меньше и быстрее Svelte 4; kB не приведены",
                    source_url: "https://svelte.dev/docs/kit/performance",
                },
            },
        ],
    },
    Candidate {
        id: "tauri-web",
        name: "Tauri + Web (desktop)",
        kind: "desktop",
        docs_url: "https://v2.tauri.app/",
        facts: &[
            CandidateFact {
                criterion: "live-updates",
                fact: Fact {
                    status: FactStatus::Unknown,
                    value: UNVERIFIED_TAURI,
                    source_url: "",
                },
            },
            CandidateFact {
                criterion: "delegation-dag",
                fact: Fact {
                    status: FactStatus::Unknown,
                    value: "unknown — поддержка интерактивного DAG в официальной документации Tauri не зафиксирована; библиотека графов не выбрана",
                    source_url: "",
                },
            },
            CandidateFact {
                criterion: "keyboard-first",
                fact: Fact {
                    status: FactStatus::Unknown,
                    value: "unknown — документация Tauri не фиксирует командную палитру и keyboard-first навигацию",
                    source_url: "",
                },
            },
            CandidateFact {
                criterion: "a11y-tooling",
                fact: Fact {
                    status: FactStatus::Unknown,
                    value: "unknown — axe-core и WCAG AA в официальной документации Tauri не зафиксированы; аудит — PH-S4B-S10",
                    source_url: "",
                },
            },
            CandidateFact {
                criterion: "lighthouse",
                fact: Fact {
                    status: FactStatus::Unknown,
                    value: "unknown — метрика веб-раннера неприменима к desktop-обвязке; способ замера уточнить в ADR-PH-0008 amendment",
                    source_url: "",
                },
            },
            CandidateFact {
                criterion: "ssr-seo",
                fact: Fact {
                    status: FactStatus::Verified,
                    value: "Tauri: статический веб-хост для SSG/SPA/MPA; серверные альтернативы (SSR) нативно не поддерживаются",
                    source_url: "https://v2.tauri.app/start/frontend/",
                },
            },
            CandidateFact {
                criterion: "i18n",
                fact: Fact {
                    status: FactStatus::Unknown,
                    value: "unknown — документация Tauri не описывает инфраструктуру en/ru/zh и паритет строк (закрывается ADR-PH-0007/ph_i18n)",
                    source_url: "",
                },
            },
            CandidateFact {
                criterion: "churn-risk",
                fact: Fact {
                    status: FactStatus::Verified,
                    value: "Tauri 2.0 — актуальная мажорная ветка; документация v1 размещена отдельно (v1.tauri.app); количественной метрики churn-риска нет",
                    source_url: "https://v2.tauri.app/",
                },
            },
            CandidateFact {
                criterion: "bundle-size",
                fact: Fact {
                    status: FactStatus::Verified,
                    value: "Tauri 2.0: размер приложения может составлять всего ~600 КБ за счёт использования нативного веб-рендерера ОС",
                    source_url: "https://v2.tauri.app/",
                },
            },
        ],
    },
];

pub const EXISTING_STACK: [ExistingCoverage; 9] = [
    ExistingCoverage {
        criterion: "live-updates",
        coverage: "partial",
        artifact: "crates/ph_ui_screens",
        note: "Подписки finalized/anchor/witness_round описаны в карте экранов; транспорт выбирается в Stage 4B",
    },
    ExistingCoverage {
        criterion: "delegation-dag",
        coverage: "partial",
        artifact: "crates/ph_ui_screens",
        note: "Блок delegation-graph с фильтрами и drill-down до escrow txid описан; визуализация не реализована",
    },
    ExistingCoverage {
        criterion: "keyboard-first",
        coverage: "partial",
        artifact: "crates/ph_ui_screens",
        note: "12 команд ⌘K с резолвимыми целями; реализация в Stage 4B",
    },
    ExistingCoverage {
        criterion: "a11y-tooling",
        coverage: "partial",
        artifact: "crates/ph_design",
        note: "check_contrast: WCAG AA ≥ 4.5:1 в обеих темах; axe-core — PH-S0-U05",
    },
    ExistingCoverage {
        criterion: "lighthouse",
        coverage: "unknown",
        artifact: "docs/SPEC/ci.md",
        note: "Конфигурация эталонного CI-раннера — PH-S0-U05; замеры не проводились",
    },
    ExistingCoverage {
        criterion: "ssr-seo",
        coverage: "unknown",
        artifact: "docs/ADR/ADR-PH-0008-ui-stack-deferred.md",
        note: "Требование SSR/SEO зафиксировано; реализация зависит от выбранного стека",
    },
    ExistingCoverage {
        criterion: "i18n",
        coverage: "partial",
        artifact: "crates/ph_i18n",
        note: "Источник en/ru/zh и parity-гейт готовы (PH-S0-U03); отображение — Stage 4B",
    },
    ExistingCoverage {
        criterion: "churn-risk",
        coverage: "partial",
        artifact: "tools/design/tokens.toml",
        note: "Токены и codegen стек-независимы (ADR-PH-0007); оценка кандидатов — предмет ADR",
    },
    ExistingCoverage {
        criterion: "bundle-size",
        coverage: "unknown",
        artifact: "crates/ph_ui_screens",
        note: "Размер бандла зависит от стека; числовой SLO не зафиксирован",
    },
];

pub fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

pub fn criterion(id: &str) -> Option<&'static Criterion> {
    CRITERIA.iter().find(|criterion| criterion.id == id)
}

pub fn candidate(id: &str) -> Option<&'static Candidate<'static>> {
    CANDIDATES.iter().find(|candidate| candidate.id == id)
}

pub fn fact_for<'a>(candidate: &'a Candidate<'_>, criterion_id: &str) -> Option<&'a Fact> {
    candidate
        .facts
        .iter()
        .find(|entry| entry.criterion == criterion_id)
        .map(|entry| &entry.fact)
}

pub fn validate() -> Result<(), Vec<String>> {
    validate_model(&CRITERIA, &CANDIDATES, &EXISTING_STACK)
}

pub fn validate_model(
    criteria: &[Criterion],
    candidates: &[Candidate<'_>],
    existing: &[ExistingCoverage],
) -> Result<(), Vec<String>> {
    let mut errors = Vec::new();
    let required: BTreeSet<&str> = REQUIRED_CRITERIA_IDS.into_iter().collect();

    let mut seen = BTreeSet::new();
    for criterion in criteria {
        if !required.contains(criterion.id) {
            errors.push(format!(
                "критерий {} не входит в обязательный набор",
                criterion.id
            ));
        }
        if !seen.insert(criterion.id) {
            errors.push(format!("дублирующийся критерий {}", criterion.id));
        }
        if criterion.title.is_empty() || criterion.source.is_empty() {
            errors.push(format!("{}: пустое название или источник", criterion.id));
        }
        if !(1..=5).contains(&criterion.weight) {
            errors.push(format!(
                "{}: вес {} вне диапазона 1..=5",
                criterion.id, criterion.weight
            ));
        }
    }
    for id in &required {
        if !seen.contains(id) {
            errors.push(format!("отсутствует критерий {id}"));
        }
    }

    let required_candidates: BTreeSet<&str> = REQUIRED_CANDIDATE_IDS.into_iter().collect();
    let mut seen_candidates = BTreeSet::new();
    for candidate in candidates {
        if !required_candidates.contains(candidate.id) {
            errors.push(format!(
                "кандидат {} не входит в обязательный список",
                candidate.id
            ));
        }
        if !seen_candidates.insert(candidate.id) {
            errors.push(format!("дублирующийся кандидат {}", candidate.id));
        }
        if candidate.name.is_empty() || candidate.docs_url.is_empty() {
            errors.push(format!("{}: пустое имя или URL документации", candidate.id));
        }
        if !["web", "desktop"].contains(&candidate.kind) {
            errors.push(format!(
                "{}: неизвестный тип {}",
                candidate.id, candidate.kind
            ));
        }

        let mut fact_ids = BTreeSet::new();
        for entry in candidate.facts {
            if !required.contains(entry.criterion) {
                errors.push(format!(
                    "{}: факт по неизвестному критерию {}",
                    candidate.id, entry.criterion
                ));
            }
            if !fact_ids.insert(entry.criterion) {
                errors.push(format!(
                    "{}: дублирующийся факт по критерию {}",
                    candidate.id, entry.criterion
                ));
            }
            let fact = &entry.fact;
            if fact.value.is_empty() {
                errors.push(format!(
                    "{} / {}: пустое значение",
                    candidate.id, entry.criterion
                ));
            }
            match fact.status {
                FactStatus::Verified => {
                    if !fact.source_url.starts_with("https://") {
                        errors.push(format!(
                            "{} / {}: fact без HTTPS-источника",
                            candidate.id, entry.criterion
                        ));
                    }
                    let lower = fact.value.to_lowercase();
                    if lower.starts_with("unknown") || lower.starts_with("proposal") {
                        errors.push(format!(
                            "{} / {}: fact с пометкой unknown/proposal",
                            candidate.id, entry.criterion
                        ));
                    }
                }
                FactStatus::Unknown => {
                    if !fact.value.to_lowercase().starts_with("unknown") {
                        errors.push(format!(
                            "{} / {}: unknown без префикса unknown",
                            candidate.id, entry.criterion
                        ));
                    }
                }
                FactStatus::Proposal => {
                    if !fact.value.to_lowercase().starts_with("proposal") {
                        errors.push(format!(
                            "{} / {}: proposal без префикса proposal",
                            candidate.id, entry.criterion
                        ));
                    }
                }
            }
        }
        for id in &required {
            if !fact_ids.contains(id) {
                errors.push(format!("{}: нет факта по критерию {}", candidate.id, id));
            }
        }
    }

    let mut covered = BTreeSet::new();
    for entry in existing {
        if !required.contains(entry.criterion) {
            errors.push(format!(
                "покрытие по неизвестному критерию {}",
                entry.criterion
            ));
        }
        if !covered.insert(entry.criterion) {
            errors.push(format!(
                "дублирующееся покрытие по критерию {}",
                entry.criterion
            ));
        }
        if !["closed", "partial", "unknown"].contains(&entry.coverage) {
            errors.push(format!(
                "{}: неизвестный статус покрытия {}",
                entry.criterion, entry.coverage
            ));
        }
        if entry.artifact.is_empty() || entry.note.is_empty() {
            errors.push(format!(
                "{}: пустой артефакт или комментарий",
                entry.criterion
            ));
        }
    }
    for id in &required {
        if !covered.contains(id) {
            errors.push(format!("нет покрытия по критерию {id}"));
        }
    }

    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

fn render_fact(fact: Fact) -> String {
    match fact.status {
        FactStatus::Verified => format!(
            "[fact] {} ([документация]({}))",
            fact.value, fact.source_url
        ),
        FactStatus::Unknown => fact.value.to_owned(),
        FactStatus::Proposal => fact.value.to_owned(),
    }
}

/// Детерминированная проекция модели в `docs/SPEC/ui-stack-criteria-matrix.md`.
pub fn format_ui_stack_criteria_matrix() -> String {
    let mut out = String::new();

    let _ = writeln!(
        out,
        "# PayHorizon — матрица критериев выбора rendering-стека {DOC_VERSION} (PH-S0-U04)"
    );
    let _ = writeln!(out);
    let _ = writeln!(out, "> **{DECISION_DEFERRED}.**");
    let _ = writeln!(
        out,
        "> **Версия:** {DOC_VERSION}. **Статус:** Stage 0 — зафиксированы критерии и кандидаты; стек НЕ выбран."
    );
    let _ = writeln!(
        out,
        "> **Сгенерировано:** `cargo run -p ph_ui_stack` из [`crates/ph_ui_stack`](../../crates/ph_ui_stack). Не редактировать вручную."
    );
    let _ = writeln!(
        out,
        "> **Основание:** [ADR-PH-0008](../../docs/ADR/ADR-PH-0008-ui-stack-deferred.md), [ADR-PH-0007](../../docs/ADR/ADR-PH-0007-ui-design-system.md), [ARCHITECT.md](../../analytics/ARCHITECT.md) §14/§15, [ROADMAP.md](../../analytics/ROADMAP.md) §6.1, [промпт PH-S0-U04](../../analytics/prompt-stage0.md)."
    );
    let _ = writeln!(out, "> **Триггер решения:** {DECISION_TRIGGER}.");
    let _ = writeln!(out, "> **{HONESTY_NOTE}.**");
    let _ = writeln!(out);

    let _ = writeln!(out, "## 1. Критерии и веса (proposal)");
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "| ID | Критерий | Вес (proposal) | Источник требования |"
    );
    let _ = writeln!(out, "|---|---|---:|---|");
    for criterion in CRITERIA {
        let _ = writeln!(
            out,
            "| `{}` | {} | {} | {} |",
            criterion.id, criterion.title, criterion.weight, criterion.source
        );
    }
    let total: u8 = CRITERIA.iter().map(|criterion| criterion.weight).sum();
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "Сумма весов proposal — {total}; веса не являются решением и могут быть пересмотрены в ADR-PH-0008 amendment."
    );
    let _ = writeln!(out);

    let _ = writeln!(out, "## 2. Матрица критерий × кандидат");
    let _ = writeln!(out);
    let names = CANDIDATES
        .iter()
        .map(|candidate| candidate.name)
        .collect::<Vec<_>>()
        .join(" | ");
    let _ = writeln!(out, "| Критерий | {names} |");
    let _ = writeln!(out, "|{}", "---|".repeat(CANDIDATES.len() + 1));
    for criterion in CRITERIA {
        let mut row = format!("| `{}` {} ", criterion.id, criterion.title);
        for candidate in CANDIDATES {
            let fact = fact_for(&candidate, criterion.id).expect("модель валидирована");
            let _ = write!(row, "| {} ", render_fact(*fact));
        }
        row.push('|');
        let _ = writeln!(out, "{row}");
    }
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "Ни одна ячейка не фиксирует выбор: `unknown` означает отсутствие подтверждённого факта, а не отрицание возможности."
    );
    let _ = writeln!(out);

    let _ = writeln!(out, "## 3. Что уже закрывает существующий стек репозитория");
    let _ = writeln!(out);
    let _ = writeln!(out, "| Критерий | Покрытие | Артефакт | Комментарий |");
    let _ = writeln!(out, "|---|---|---|---|");
    for entry in EXISTING_STACK {
        let _ = writeln!(
            out,
            "| `{}` | {} | [`{}`](../../{}) | {} |",
            entry.criterion, entry.coverage, entry.artifact, entry.artifact, entry.note
        );
    }
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "`closed` — закрыто артефактом Stage 0, `partial` — заготовка/спека без реализации, `unknown` — данные отсутствуют."
    );
    let _ = writeln!(out);

    let _ = writeln!(out, "## 4. Кандидаты и происхождение фактов");
    let _ = writeln!(out);
    let _ = writeln!(out, "| ID | Кандидат | Тип | Официальная документация |");
    let _ = writeln!(out, "|---|---|---|---|");
    for candidate in CANDIDATES {
        let _ = writeln!(
            out,
            "| `{}` | {} | {} | {} |",
            candidate.id, candidate.name, candidate.kind, candidate.docs_url
        );
    }
    let _ = writeln!(out);

    let _ = writeln!(out, "## 5. Триггер решения и связи");
    let _ = writeln!(out);
    let _ = writeln!(out, "- {DECISION_TRIGGER}.");
    let _ = writeln!(out, "- {TRIGGER_STATUS_NOTE}.");
    let _ = writeln!(
        out,
        "- Решение оформляется коротким amendment к [ADR-PH-0008](../../docs/ADR/ADR-PH-0008-ui-stack-deferred.md), не правкой по факту."
    );
    let _ = writeln!(
        out,
        "- PH-S0-U01/U02/U03 — стек-независимые токены, карта экранов и i18n; PH-S0-U05 — QA/a11y-базлайн и конфигурация эталонного раннера; PH-S4B-U11 — amendment со выбором стека."
    );
    let _ = writeln!(out);

    let _ = writeln!(out, "## 6. Definition of Done");
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "- [x] 9 критериев с весами proposal и источниками требований."
    );
    let _ = writeln!(
        out,
        "- [x] 4 кандидата, по 9 ячеек на каждого; неизвестное — `unknown`."
    );
    let _ = writeln!(
        out,
        "- [x] Документ генерируется из модели и проверяется `--check`."
    );
    let _ = writeln!(out, "- [x] Факты по nextjs.org/docs и v2.tauri.app обновлены (PH-S4B-U11, 2026-12-24); react.dev/learn доступен, корень react.dev — 404; неподтверждённые ячейки — `unknown`.");
    let _ = writeln!(out, "- [ ] Выбор стека — только ADR-PH-0008 amendment (PH-S4B-U11), после Stage 4A и tokens v1.");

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
    fn nine_criteria_and_four_candidates_are_covered() {
        assert_eq!(CRITERIA.len(), REQUIRED_CRITERIA_IDS.len());
        assert_eq!(CANDIDATES.len(), REQUIRED_CANDIDATE_IDS.len());
        for candidate in CANDIDATES {
            assert_eq!(candidate.facts.len(), REQUIRED_CRITERIA_IDS.len());
            for id in REQUIRED_CRITERIA_IDS {
                assert!(
                    fact_for(&candidate, id).is_some(),
                    "{} без факта {}",
                    candidate.id,
                    id
                );
            }
        }
        assert_eq!(EXISTING_STACK.len(), REQUIRED_CRITERIA_IDS.len());
    }

    #[test]
    fn fact_cells_obey_honesty_prefixes_and_sources() {
        for candidate in CANDIDATES {
            for entry in candidate.facts {
                let fact = &entry.fact;
                match fact.status {
                    FactStatus::Verified => assert!(fact.source_url.starts_with("https://")),
                    FactStatus::Unknown => {
                        assert!(fact.value.to_lowercase().starts_with("unknown"))
                    }
                    FactStatus::Proposal => {
                        assert!(fact.value.to_lowercase().starts_with("proposal"))
                    }
                }
            }
        }
    }

    #[test]
    fn validator_rejects_incomplete_and_dishonest_cells() {
        let base = &CANDIDATES[0];
        let mut facts = base.facts.to_vec();
        facts.pop();
        let incomplete = Candidate {
            id: base.id,
            name: base.name,
            kind: base.kind,
            docs_url: base.docs_url,
            facts: &facts,
        };
        let errors =
            validate_model(&CRITERIA, &[incomplete], &EXISTING_STACK).expect_err("нет факта");
        assert!(errors.iter().any(|error| error.contains("нет факта")));

        let mut facts = base.facts.to_vec();
        facts[0].fact.source_url = "";
        let unsourced = Candidate {
            id: base.id,
            name: base.name,
            kind: base.kind,
            docs_url: base.docs_url,
            facts: &facts,
        };
        let errors = validate_model(&CRITERIA, &[unsourced], &EXISTING_STACK)
            .expect_err("fact без источника");
        assert!(errors.iter().any(|error| error.contains("HTTPS")));
    }

    #[test]
    fn generator_is_deterministic_and_declares_deferred_decision() {
        let first = format_ui_stack_criteria_matrix();
        assert_eq!(first, format_ui_stack_criteria_matrix());
        assert!(first.contains(DECISION_DEFERRED));
        assert!(first.contains("стек НЕ выбран"));
        for section in [
            "## 1. Критерии и веса (proposal)",
            "## 2. Матрица критерий × кандидат",
            "## 3. Что уже закрывает существующий стек репозитория",
            "## 4. Кандидаты и происхождение фактов",
            "## 5. Триггер решения и связи",
            "## 6. Definition of Done",
        ] {
            assert!(first.contains(section), "нет раздела {section}");
        }
        for candidate in CANDIDATES {
            assert!(first.contains(candidate.name));
        }
        for criterion in CRITERIA {
            assert!(first.contains(criterion.id));
        }
    }
}
