//! Фокус-менеджмент: порядок фокуса, ловушка оверлея, restore и skip-links.

use crate::FOCUS_RING_TOKEN;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum Overlay {
    Palette,
    Help,
}

impl Overlay {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Palette => "palette",
            Self::Help => "help",
        }
    }
}

/// Результат закрытия оверлея: куда вернуть фокус и какой элемент сделать первым при открытии.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FocusRestore {
    pub target_id: String,
    pub initial_focus: &'static str,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct FocusManager {
    overlays: Vec<Overlay>,
    saved: Vec<String>,
}

impl FocusManager {
    pub fn new() -> Self {
        Self::default()
    }

    /// Открытие оверлея запоминает элемент, с которого пришёл фокус.
    pub fn open(&mut self, overlay: Overlay, trigger_id: &str) -> FocusRestore {
        if !self.overlays.contains(&overlay) {
            self.overlays.push(overlay);
            self.saved.push(trigger_id.to_owned());
        }
        FocusRestore {
            target_id: trigger_id.to_owned(),
            initial_focus: match overlay {
                Overlay::Palette => "ph-palette-input",
                Overlay::Help => "ph-hotkeys-close",
            },
        }
    }

    /// Закрытие верхнего оверлея возвращает фокус на сохранённый элемент.
    pub fn close_top(&mut self) -> Option<FocusRestore> {
        let overlay = self.overlays.pop()?;
        let target_id = self.saved.pop().unwrap_or_default();
        Some(FocusRestore {
            target_id,
            initial_focus: match overlay {
                Overlay::Palette => "ph-palette-trigger",
                Overlay::Help => "ph-hotkeys-trigger",
            },
        })
    }

    pub fn active_overlay(&self) -> Option<Overlay> {
        self.overlays.last().copied()
    }

    pub fn is_open(&self, overlay: Overlay) -> bool {
        self.overlays.contains(&overlay)
    }

    /// Циклический переход по фокусируемым элементам внутри оверлея (Tab / Shift+Tab).
    pub fn trap_index(&self, current: usize, total: usize, backwards: bool) -> usize {
        if total == 0 {
            return 0;
        }
        if backwards {
            (current + total - 1) % total
        } else {
            (current + 1) % total
        }
    }

    /// Skip-link для каждого из 4 экранов из сгенерированных HTML-страниц.
    pub fn skip_link_for(screen: &str) -> Option<&'static str> {
        match screen {
            "explorer" => Some("#explorer-main"),
            "agent-console" => Some("#agent-console-main"),
            "wallet" => Some("#wallet-main"),
            "network-health" => Some("#network-health-main"),
            _ => None,
        }
    }

    /// Все 4 skip-link для валидации и генератора.
    pub fn all_skip_links() -> [(&'static str, &'static str); 4] {
        [
            ("explorer", "#explorer-main"),
            ("agent-console", "#agent-console-main"),
            ("wallet", "#wallet-main"),
            ("network-health", "#network-health-main"),
        ]
    }

    /// Токен видимого focus-ring (PH-S4B-U01, tokens v1).
    pub fn focus_ring_token() -> &'static str {
        FOCUS_RING_TOKEN
    }

    pub fn validate() -> Result<(), Vec<String>> {
        let mut errors = Vec::new();
        for screen in ph_ui_screens::SCREENS {
            if Self::skip_link_for(screen.id).is_none() {
                errors.push(format!("нет skip-link для экрана {}", screen.id));
            }
        }
        if Self::focus_ring_token() != FOCUS_RING_TOKEN {
            errors.push("focus-ring не привязан к токену v1".to_owned());
        }
        if errors.is_empty() {
            Ok(())
        } else {
            Err(errors)
        }
    }
}
