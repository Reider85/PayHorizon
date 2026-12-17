# PayHorizon — матрица критериев выбора rendering-стека v0 (PH-S0-U04)

> **Решение отложено до ADR-PH-0008 amendment; этот документ — вход, не решение.**
> **Версия:** v0. **Статус:** Stage 0 — зафиксированы критерии и кандидаты; стек НЕ выбран.
> **Сгенерировано:** `cargo run -p ph_ui_stack` из [`crates/ph_ui_stack`](../../crates/ph_ui_stack). Не редактировать вручную.
> **Основание:** [ADR-PH-0008](../../docs/ADR/ADR-PH-0008-ui-stack-deferred.md), [ADR-PH-0007](../../docs/ADR/ADR-PH-0007-ui-design-system.md), [ARCHITECT.md](../../analytics/ARCHITECT.md) §14/§15, [ROADMAP.md](../../analytics/ROADMAP.md) §6.1, [промпт PH-S0-U04](../../analytics/prompt-stage0.md).
> **Триггер решения:** закрытие Stage 4A + готовность tokens.toml v1 → ADR-PH-0008 amendment (PH-S4B-U11).
> **Honesty:** веса — proposal (финальные — предмет ADR); `[fact]` — подтверждено официальной документацией со ссылкой, `proposal` — оценка, `unknown` — факт не подтверждён. Документы nextjs.org/docs, react.dev и v2.tauri.app были недоступны при сборе фактов, поэтому их ячейки — `unknown`.

## 1. Критерии и веса (proposal)

| ID | Критерий | Вес (proposal) | Источник требования |
|---|---|---:|---|
| `live-updates` | Live-обновления SSE/WebSocket | 5 | ADR-PH-0008 §Решение.3; ARCHITECT §14; PH-S0-U02 (subscribe_events) |
| `delegation-dag` | Интерактивный DAG делегирования и готовность граф-визуализации | 5 | ADR-PH-0008 §Решение.4; ARCHITECT §14 (Agent console); ROADMAP §3 Stage 4A |
| `keyboard-first` | Keyboard-first и командная палитра | 4 | ARCHITECT §14; PH-S0-U02 (⌘K) |
| `a11y-tooling` | A11y-инструментарий: axe-core, WCAG AA | 5 | ARCHITECT §14, §15 (AI-8); ROADMAP §6.1; ADR-PH-0007.3 |
| `lighthouse` | Lighthouse ≥ 90 (perf/a11y) на эталонном CI-раннере | 4 | ROADMAP §6.1; ARCHITECT §14 (QA-гейты); PH-S0-U05 |
| `ssr-seo` | SSR/SEO для explorer | 4 | ADR-PH-0008 §Решение.6; ARCHITECT §14 (Explorer) |
| `i18n` | Зрелость i18n en/ru/zh | 4 | ADR-PH-0008 §Решение.5; ADR-PH-0007.6; PH-S0-U03 |
| `churn-risk` | Churn-риск и стабильность мажорных версий | 5 | ADR-PH-0008 §Контекст; ROADMAP §5 (Churn UI-фреймворка) |
| `bundle-size` | Размер бандла для explorer-страниц | 3 | PH-S0-U04 §2 (промпт); ARCHITECT §7 (SLO) |

Сумма весов proposal — 39; веса не являются решением и могут быть пересмотрены в ADR-PH-0008 amendment.

## 2. Матрица критерий × кандидат

| Критерий | SolidJS 2 + Vite | React + Next.js | SvelteKit | Tauri + Web (desktop) |
|---|---|---|---|---|
| `live-updates` Live-обновления SSE/WebSocket | [fact] Vite: HMR API поверх нативного ESM и first-party HMR-интеграции; production SSE/WS официальной документацией не регламентируется ([документация](https://vite.dev/guide/features)) | unknown — официальные документы nextjs.org/docs и react.dev были недоступны при сборе фактов; подтвердить в ADR-PH-0008 amendment | [fact] SvelteKit: streamed load-данные через promises и HMR через Vite с Svelte-плагином; SSE/WS-подписки продакшена не описаны ([документация](https://svelte.dev/docs/kit/performance)) | unknown — v2.tauri.app был недоступен при сборе фактов; подтвердить в ADR-PH-0008 amendment |
| `delegation-dag` Интерактивный DAG делегирования и готовность граф-визуализации | unknown — DAG-визуализация не является частью SolidJS или Vite; библиотека графов не выбрана | unknown — официальные документы nextjs.org/docs и react.dev были недоступны при сборе фактов; подтвердить в ADR-PH-0008 amendment | unknown — поддержка интерактивного DAG не зафиксирована в официальной документации SvelteKit | unknown — v2.tauri.app был недоступен при сборе фактов; подтвердить в ADR-PH-0008 amendment |
| `keyboard-first` Keyboard-first и командная палитра | unknown — документы SolidJS/Vite не фиксируют командную палитру и keyboard-first навигацию | unknown — официальные документы nextjs.org/docs и react.dev были недоступны при сборе фактов; подтвердить в ADR-PH-0008 amendment | [fact] SvelteKit: focus management после навигации через afterNavigate и live region для announcements; командная палитра не описана ([документация](https://svelte.dev/docs/kit/accessibility)) | unknown — v2.tauri.app был недоступен при сборе фактов; подтвердить в ADR-PH-0008 amendment |
| `a11y-tooling` A11y-инструментарий: axe-core, WCAG AA | unknown — axe-core в документах SolidJS/Vite не упомянут; совместимость с WCAG AA требует проверки в Stage 4B | unknown — официальные документы nextjs.org/docs и react.dev были недоступны при сборе фактов; подтвердить в ADR-PH-0008 amendment | [fact] Svelte: compile-time accessibility checks; SvelteKit: live region, focus management, lang-атрибут; axe-core не упомянут ([документация](https://svelte.dev/docs/kit/accessibility)) | unknown — v2.tauri.app был недоступен при сборе фактов; подтвердить в ADR-PH-0008 amendment |
| `lighthouse` Lighthouse ≥ 90 (perf/a11y) на эталонном CI-раннере | unknown — порог ≥ 90 является KPI PayHorizon, а не свойством стека; нужен замер на эталонном раннере | unknown — официальные документы nextjs.org/docs и react.dev были недоступны при сборе фактов; подтвердить в ADR-PH-0008 amendment | unknown — Lighthouse и PageSpeed Insights названы инструментами, но порог ≥ 90 — KPI PayHorizon, не свойство стека | unknown — метрика веб-раннера неприменима к desktop-обвязке; способ замера уточнить в ADR-PH-0008 amendment |
| `ssr-seo` SSR/SEO для explorer | [fact] Solid: один источник компонента для DOM и SSR, renderToString, renderToStream, hydrate; Vite документирует SSR в том числе для Solid ([документация](https://docs.solidjs.com/concepts/rendering-and-ssr)) | unknown — официальные документы nextjs.org/docs и react.dev были недоступны при сборе фактов; подтвердить в ADR-PH-0008 amendment | [fact] SvelteKit: SSR по умолчанию, нормализация URL, `title` и `meta`-описания, sitemap через endpoint ([документация](https://svelte.dev/docs/kit/seo)) | unknown — SSR/SEO неприменимы к desktop-обвязке; уточнить при ADR-PH-0008 amendment |
| `i18n` Зрелость i18n en/ru/zh | unknown — en/ru/zh и паритет строк зафиксированы ADR-PH-0007 и ph_i18n, не зависят от стека | unknown — официальные документы nextjs.org/docs и react.dev были недоступны при сборе фактов; подтвердить в ADR-PH-0008 amendment | unknown — документация описывает lang-атрибут, но не инфраструктуру en/ru/zh и паритет строк | unknown — v2.tauri.app был недоступен при сборе фактов; подтвердить в ADR-PH-0008 amendment |
| `churn-risk` Churn-риск и стабильность мажорных версий | proposal — Solid 2.0 заявлен скоординированным релизом платформы (core, DOM renderer, router, head, Vite plugin); метрики churn-риска нет | unknown — официальные документы nextjs.org/docs и react.dev были недоступны при сборе фактов; подтвердить в ADR-PH-0008 amendment | unknown — официальные документы не содержат метрики стабильности мажорных версий | unknown — v2.tauri.app был недоступен при сборе фактов; подтвердить в ADR-PH-0008 amendment |
| `bundle-size` Размер бандла для explorer-страниц | unknown — Vite документирует code splitting и modulepreload, но число kB для explorer-страниц не приведено | unknown — официальные документы nextjs.org/docs и react.dev были недоступны при сборе фактов; подтвердить в ADR-PH-0008 amendment | [fact] SvelteKit: code splitting, asset preloading, file hashing, request coalescing; Svelte 5 меньше и быстрее Svelte 4; kB не приведены ([документация](https://svelte.dev/docs/kit/performance)) | unknown — размер desktop-бандла не подтверждён официальной документацией |

Ни одна ячейка не фиксирует выбор: `unknown` означает отсутствие подтверждённого факта, а не отрицание возможности.

## 3. Что уже закрывает существующий стек репозитория

| Критерий | Покрытие | Артефакт | Комментарий |
|---|---|---|---|
| `live-updates` | partial | [`crates/ph_ui_screens`](../../crates/ph_ui_screens) | Подписки finalized/anchor/witness_round описаны в карте экранов; транспорт выбирается в Stage 4B |
| `delegation-dag` | partial | [`crates/ph_ui_screens`](../../crates/ph_ui_screens) | Блок delegation-graph с фильтрами и drill-down до escrow txid описан; визуализация не реализована |
| `keyboard-first` | partial | [`crates/ph_ui_screens`](../../crates/ph_ui_screens) | 12 команд ⌘K с резолвимыми целями; реализация в Stage 4B |
| `a11y-tooling` | partial | [`crates/ph_design`](../../crates/ph_design) | check_contrast: WCAG AA ≥ 4.5:1 в обеих темах; axe-core — PH-S0-U05 |
| `lighthouse` | unknown | [`docs/SPEC/ci.md`](../../docs/SPEC/ci.md) | Конфигурация эталонного CI-раннера — PH-S0-U05; замеры не проводились |
| `ssr-seo` | unknown | [`docs/ADR/ADR-PH-0008-ui-stack-deferred.md`](../../docs/ADR/ADR-PH-0008-ui-stack-deferred.md) | Требование SSR/SEO зафиксировано; реализация зависит от выбранного стека |
| `i18n` | partial | [`crates/ph_i18n`](../../crates/ph_i18n) | Источник en/ru/zh и parity-гейт готовы (PH-S0-U03); отображение — Stage 4B |
| `churn-risk` | partial | [`tools/design/tokens.toml`](../../tools/design/tokens.toml) | Токены и codegen стек-независимы (ADR-PH-0007); оценка кандидатов — предмет ADR |
| `bundle-size` | unknown | [`crates/ph_ui_screens`](../../crates/ph_ui_screens) | Размер бандла зависит от стека; числовой SLO не зафиксирован |

`closed` — закрыто артефактом Stage 0, `partial` — заготовка/спека без реализации, `unknown` — данные отсутствуют.

## 4. Кандидаты и происхождение фактов

| ID | Кандидат | Тип | Официальная документация |
|---|---|---|---|
| `solidjs-vite` | SolidJS 2 + Vite | web | https://docs.solidjs.com/ |
| `react-next` | React + Next.js | web | https://nextjs.org/docs |
| `sveltekit` | SvelteKit | web | https://svelte.dev/docs/kit/introduction |
| `tauri-web` | Tauri + Web (desktop) | desktop | https://v2.tauri.app/ |

## 5. Триггер решения и связи

- закрытие Stage 4A + готовность tokens.toml v1 → ADR-PH-0008 amendment (PH-S4B-U11).
- Решение оформляется коротким amendment к [ADR-PH-0008](../../docs/ADR/ADR-PH-0008-ui-stack-deferred.md), не правкой по факту.
- PH-S0-U01/U02/U03 — стек-независимые токены, карта экранов и i18n; PH-S0-U05 — QA/a11y-базлайн и конфигурация эталонного раннера; PH-S4B-U11 — amendment со выбором стека.

## 6. Definition of Done

- [x] 9 критериев с весами proposal и источниками требований.
- [x] 4 кандидата, по 9 ячеек на каждого; неизвестное — `unknown`.
- [x] Документ генерируется из модели и проверяется `--check`.
- [ ] Факты по react.dev, nextjs.org и v2.tauri.app — при доступности официальных документов.
- [ ] Выбор стека — только ADR-PH-0008 amendment (PH-S4B-U11), после Stage 4A и tokens v1.
