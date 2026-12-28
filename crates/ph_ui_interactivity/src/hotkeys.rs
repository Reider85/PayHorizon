//! Горячие клавиши и легенда (`?`) — keyboard-first на всех 4 экранах.

use crate::i18n;
use crate::PALETTE_SHORTCUT;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HotkeyAction {
    OpenPalette,
    ToggleHelp,
    CloseOverlay,
    MoveUp,
    MoveDown,
    Execute,
    FocusScreen(usize),
    ToggleTheme,
    SwitchLocale,
    RepeatLast,
    FocusNext,
    FocusPrev,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Hotkey {
    pub combo: &'static str,
    pub action: HotkeyAction,
    pub i18n_key: &'static str,
}

/// Все комбинации слоя интерактивности; порядок фиксирует легенду по `?`.
pub const HOTKEYS: [Hotkey; 15] = [
    Hotkey {
        combo: "Mod+K",
        action: HotkeyAction::OpenPalette,
        i18n_key: "hotkey.open-palette",
    },
    Hotkey {
        combo: "?",
        action: HotkeyAction::ToggleHelp,
        i18n_key: "hotkey.toggle-help",
    },
    Hotkey {
        combo: "Escape",
        action: HotkeyAction::CloseOverlay,
        i18n_key: "hotkey.close",
    },
    Hotkey {
        combo: "ArrowUp",
        action: HotkeyAction::MoveUp,
        i18n_key: "hotkey.up",
    },
    Hotkey {
        combo: "ArrowDown",
        action: HotkeyAction::MoveDown,
        i18n_key: "hotkey.down",
    },
    Hotkey {
        combo: "Enter",
        action: HotkeyAction::Execute,
        i18n_key: "hotkey.execute",
    },
    Hotkey {
        combo: "Alt+1",
        action: HotkeyAction::FocusScreen(0),
        i18n_key: "hotkey.screens",
    },
    Hotkey {
        combo: "Alt+2",
        action: HotkeyAction::FocusScreen(1),
        i18n_key: "hotkey.screens",
    },
    Hotkey {
        combo: "Alt+3",
        action: HotkeyAction::FocusScreen(2),
        i18n_key: "hotkey.screens",
    },
    Hotkey {
        combo: "Alt+4",
        action: HotkeyAction::FocusScreen(3),
        i18n_key: "hotkey.screens",
    },
    Hotkey {
        combo: "Mod+Shift+T",
        action: HotkeyAction::ToggleTheme,
        i18n_key: "hotkey.toggle-theme",
    },
    Hotkey {
        combo: "Mod+Shift+L",
        action: HotkeyAction::SwitchLocale,
        i18n_key: "hotkey.switch-locale",
    },
    Hotkey {
        combo: "Mod+Shift+R",
        action: HotkeyAction::RepeatLast,
        i18n_key: "hotkey.repeat",
    },
    Hotkey {
        combo: "Tab",
        action: HotkeyAction::FocusNext,
        i18n_key: "hotkey.tab",
    },
    Hotkey {
        combo: "Shift+Tab",
        action: HotkeyAction::FocusPrev,
        i18n_key: "hotkey.tab",
    },
];

/// Разрешение комбинации по каноническому имени (без мыши, без DOM).
pub fn resolve_hotkey(combo: &str) -> Option<HotkeyAction> {
    HOTKEYS
        .iter()
        .find(|hotkey| hotkey.combo == combo)
        .map(|hotkey| hotkey.action)
}

/// Уникальность комбинаций, наличие всех i18n-ключей и главной палитры `Mod+K`.
pub fn validate() -> Result<(), Vec<String>> {
    let mut errors = Vec::new();
    let mut combos = std::collections::BTreeSet::new();
    for hotkey in HOTKEYS {
        if !combos.insert(hotkey.combo) {
            errors.push(format!("дублирующаяся комбинация {}", hotkey.combo));
        }
        if i18n::text("en", hotkey.i18n_key).is_none() {
            errors.push(format!("нет i18n-ключа {}", hotkey.i18n_key));
        }
    }
    if resolve_hotkey(PALETTE_SHORTCUT) != Some(HotkeyAction::OpenPalette) {
        errors.push(format!("{PALETTE_SHORTCUT} не открывает палитру"));
    }
    for index in 0..ph_ui_screens::SCREENS.len() {
        if resolve_hotkey(&format!("Alt+{}", index + 1)) != Some(HotkeyAction::FocusScreen(index)) {
            errors.push(format!("нет hotkey на экран #{index}"));
        }
    }
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}
