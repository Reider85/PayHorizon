//! Фикстурные состояния экрана Network health и валидация контракта (AI-8, V-UI-02).

use ph_i18n::Catalog;
use ph_ui_screens::{DataBlock, Screen};
use ph_ui_states::{
    message_key, skeleton_geometry, title_key, DataState, Provenance, SourceKind, UiError,
    UnavailableSource, ValueWithSource, READY_STATE,
};

use crate::{BLOCK_IDS, LOCALES, SCREEN_ID, STATE_IDS};

/// Экран Network health из единой карты экранов (`ph_ui_screens`).
pub fn network_health_screen() -> &'static Screen {
    ph_ui_screens::screens()
        .iter()
        .find(|screen| screen.id == SCREEN_ID)
        .expect("экран network-health обязан быть в ph_ui_screens")
}

/// Четыре блока экрана в порядке из карты экранов.
pub fn network_health_blocks() -> Vec<&'static DataBlock> {
    let blocks = network_health_screen().blocks;
    for id in BLOCK_IDS {
        assert!(
            blocks.iter().any(|block| block.id == id),
            "блок {id} отсутствует в карте экранов"
        );
    }
    blocks.iter().collect()
}

/// Источники, которые не ответили: по одному на каждый `Source` блока.
/// Для экрана это proposal-метрики Prometheus; источник обязателен в тултипе.
pub fn block_unavailable_sources(block: &DataBlock) -> Result<Vec<UnavailableSource>, Vec<String>> {
    let key = message_key(SCREEN_ID, block.id, "unavailable");
    let mut out = Vec::new();
    let mut errors = Vec::new();
    for source in block.sources {
        match SourceKind::parse(source.kind) {
            Ok(kind) => match UnavailableSource::new(
                source.pattern,
                kind,
                if source.kind == "prometheus_metric" {
                    Some(source.pattern.to_owned())
                } else {
                    None
                },
                key.clone(),
            ) {
                Ok(item) => out.push(item),
                Err(mut item_errors) => errors.append(&mut item_errors),
            },
            Err(error) => errors.push(error),
        }
    }
    if out.is_empty() && errors.is_empty() {
        errors.push(format!("блок {} не имеет источников", block.id));
    }
    if errors.is_empty() {
        Ok(out)
    } else {
        Err(errors)
    }
}

/// Основной источник блока (для `ValueWithSource` в фикстурах).
fn primary_provenance(block: &DataBlock) -> Result<Provenance, Vec<String>> {
    let source = block
        .sources
        .first()
        .ok_or_else(|| vec![format!("блок {} не имеет источников", block.id)])?;
    Provenance::new(
        SourceKind::parse(source.kind).map_err(|error| vec![error])?,
        source.pattern.to_owned(),
        source.proposal,
    )
}

/// Фикстурное состояние: плейсхолдер источника, НИ одного числового значения (AI-8).
pub fn fixture_state(block: &DataBlock, state: &str) -> Result<DataState<String>, Vec<String>> {
    let sources = block_unavailable_sources(block)?;
    let first = sources
        .first()
        .cloned()
        .ok_or_else(|| vec![format!("блок {} не имеет источников", block.id)])?;
    let provenance = primary_provenance(block)?;
    let result = match state {
        "loading" => DataState::Loading {
            geometry: skeleton_geometry(block),
        },
        "empty" => DataState::Empty {
            explanation_key: message_key(SCREEN_ID, block.id, "empty"),
            action_key: None,
        },
        "partial" => DataState::Partial {
            values: vec![ValueWithSource::new(
                "<available source value>".to_owned(),
                provenance.clone(),
            )],
            unavailable: sources,
        },
        "error" => DataState::Error {
            error: UiError::new(
                "DATA_SOURCE",
                None,
                true,
                message_key(SCREEN_ID, block.id, "error"),
            )?,
        },
        "offline" => DataState::Offline {
            last: Some(ValueWithSource::new(
                "<last known value>".to_owned(),
                provenance.clone(),
            )),
            source: first,
        },
        "unavailable" => DataState::Unavailable { source: first },
        READY_STATE => DataState::Ready(ValueWithSource::new(
            "<source value>".to_owned(),
            provenance,
        )),
        other => return Err(vec![format!("неизвестное состояние: {other}")]),
    };
    ph_ui_states::validate_state(&result)?;
    // Honesty: ни одного числового значения в отображаемых плейсхолдерах.
    for value in result.values() {
        if value.value().chars().any(|ch| ch.is_ascii_digit()) {
            return Err(vec![format!(
                "фикстура блока {} ({state}) содержит цифру в значении",
                block.id
            )]);
        }
    }
    Ok(result)
}

/// Автономное состояние блока: мониторинг Prometheus не подключён → `Unavailable`
/// со всеми источниками блока в тултипе.
pub fn disconnected_state(block: &DataBlock) -> Result<DataState<String>, Vec<String>> {
    let sources = block_unavailable_sources(block)?;
    let combined = sources
        .iter()
        .map(|item| item.tooltip_text())
        .collect::<Vec<_>>()
        .join("; ");
    let primary = &sources[0];
    let source = UnavailableSource::new(
        combined,
        primary.kind(),
        primary.metric().map(str::to_owned),
        message_key(SCREEN_ID, block.id, "unavailable"),
    )?;
    Ok(DataState::Unavailable { source })
}

/// Проверка полноты модели, состояний и i18n-контура для всех трёх локалей.
pub fn validate_model(catalog: &Catalog) -> Result<(), Vec<String>> {
    let mut errors = Vec::new();
    ph_i18n::validate(catalog)?;
    let blocks = network_health_blocks();
    for block in &blocks {
        for state in ph_ui_screens::STATE_IDS {
            if !block.states.contains(&state) {
                errors.push(format!(
                    "блок {} не объявляет состояние {state} в ph_ui_screens",
                    block.id
                ));
            }
        }
        for source in block.sources {
            if source.kind != "prometheus_metric" {
                errors.push(format!(
                    "блок {} обязан использовать источник prometheus_metric, получено {}",
                    block.id, source.kind
                ));
            }
        }
        for state in STATE_IDS {
            if let Err(mut item_errors) = fixture_state(block, state) {
                errors.append(&mut item_errors);
            }
        }
        if let Err(mut item_errors) = disconnected_state(block) {
            errors.append(&mut item_errors);
        }
        for locale in LOCALES {
            for key in [
                title_key(SCREEN_ID, block.id),
                message_key(SCREEN_ID, block.id, "unavailable"),
            ] {
                let exists = catalog
                    .files
                    .iter()
                    .any(|file| file.locale == locale && file.entries.contains_key(&key));
                if !exists {
                    errors.push(format!("нет i18n-ключа '{key}' для локали '{locale}'"));
                }
            }
        }
    }
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}
