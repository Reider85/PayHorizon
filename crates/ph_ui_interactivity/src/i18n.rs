//! Единый источник строк слоя интерактивности для en/ru/zh (ADR-PH-0007 §6).
//!
//! Промпт PH-S4B-U09 перенесёт эти ключи в общий контур `tools/design/i18n`;
//! до этого паритет и честность (`unavailable` с маркером, без цифр) проверяет
//! `validate()` этого модуля. Технические идентификаторы (`⌘K`, `txid`, `SSE`)
//! не переводятся.

use std::collections::BTreeMap;

use crate::LOCALES;

/// Ключ → три локализации в порядке `LOCALES` (`en`, `ru`, `zh`).
pub const ENTRIES: [(&str, [&str; 3]); 68] = [
    // 4 экрана из ph_ui_screens::SCREENS
    ("screen.explorer", ["Explorer", "Explorer", "资源管理器"]),
    (
        "screen.agent-console",
        ["Agent console", "Консоль агентов", "智能体控制台"],
    ),
    ("screen.wallet", ["Wallet", "Кошелёк", "钱包"]),
    (
        "screen.network-health",
        ["Network health", "Состояние сети", "网络健康"],
    ),
    // 12 команд из ph_ui_screens::SCREENS §4
    (
        "command.explorer.open-tx",
        ["Open txid", "Открыть txid", "打开 txid"],
    ),
    (
        "command.explorer.open-agent",
        ["Open agent", "Открыть агента", "打开智能体"],
    ),
    (
        "command.explorer.anchors",
        ["Show anchors", "Показать якоря", "显示锚点"],
    ),
    (
        "command.agent.inspector",
        ["Open ACP session", "Открыть ACP-сессию", "打开 ACP 会话"],
    ),
    (
        "command.agent.graph",
        [
            "Show delegation graph",
            "Показать delegation graph",
            "显示委托图",
        ],
    ),
    (
        "command.agent.escrow",
        [
            "Go to escrow txid",
            "Перейти к escrow txid",
            "跳转到托管 txid",
        ],
    ),
    ("command.wallet.balances", ["Balances", "Балансы", "余额"]),
    (
        "command.wallet.fee",
        [
            "Witness-fee report",
            "Witness-fee отчёт",
            "见证人手续费报告",
        ],
    ),
    (
        "command.wallet.rotate-key",
        ["Rotate agent key", "Ротация agent-ключа", "轮换智能体密钥"],
    ),
    (
        "command.health.vrf",
        ["VRF histograms", "Гистограммы VRF", "VRF 直方图"],
    ),
    (
        "command.health.threshold",
        [
            "First-attempt threshold",
            "Порог с 1-й попытки",
            "首次尝试阈值",
        ],
    ),
    (
        "command.health.anchor-lag",
        ["Anchor lag", "Лаг якорей", "锚点延迟"],
    ),
    // Поиск по адаптеру
    ("search.tx", ["Search txid", "Поиск txid", "搜索 txid"]),
    (
        "search.agent",
        ["Search agent", "Поиск агента", "搜索智能体"],
    ),
    (
        "search.anchor",
        ["Search anchor", "Поиск якоря", "搜索锚点"],
    ),
    // Действия палитры
    (
        "action.toggle-theme",
        [
            "Toggle theme (dark/light)",
            "Сменить тему (dark/light)",
            "切换主题（深色/浅色）",
        ],
    ),
    (
        "action.switch-locale",
        [
            "Switch locale (en/ru/zh)",
            "Сменить локаль (en/ru/zh)",
            "切换语言（en/ru/zh）",
        ],
    ),
    (
        "action.repeat",
        [
            "Repeat last command",
            "Повторить последнюю команду",
            "重复上一条命令",
        ],
    ),
    (
        "action.help",
        [
            "Keyboard shortcuts (?)",
            "Горячие клавиши (?)",
            "键盘快捷键（?）",
        ],
    ),
    // Палитра
    (
        "palette.title",
        ["Command palette", "Командная палитра", "命令面板"],
    ),
    (
        "palette.placeholder",
        [
            "Search screens, commands, tx: / agent: / anchor:",
            "Поиск экранов, команд, tx: / agent: / anchor:",
            "搜索屏幕、命令、tx: / agent: / anchor:",
        ],
    ),
    ("palette.group.screens", ["Screens", "Экраны", "屏幕"]),
    ("palette.group.commands", ["Commands", "Команды", "命令"]),
    (
        "palette.group.search",
        [
            "Search via adapter",
            "Поиск через адаптер",
            "通过适配器搜索",
        ],
    ),
    (
        "palette.group.actions",
        ["Settings and history", "Настройки и история", "设置与历史"],
    ),
    (
        "palette.empty",
        [
            "No matching commands or sources",
            "Нет подходящих команд или источников",
            "没有匹配的命令或数据源",
        ],
    ),
    (
        "palette.unavailable",
        [
            "unavailable — search source is not connected",
            "недоступно — источник поиска не подключён",
            "不可用 — 搜索数据源未连接",
        ],
    ),
    (
        "palette.hint",
        [
            "Use ↑/↓ to select, Enter to run, Esc to close",
            "↑/↓ — выбор, Enter — выполнить, Esc — закрыть",
            "↑/↓ 选择，Enter 执行，Esc 关闭",
        ],
    ),
    (
        "palette.open",
        ["Open palette", "Открыть палитру", "打开命令面板"],
    ),
    (
        "palette.close",
        ["Close palette", "Закрыть палитру", "关闭命令面板"],
    ),
    (
        "palette.results",
        [
            "Command palette results",
            "Результаты командной палитры",
            "命令面板结果",
        ],
    ),
    // Легенда горячих клавиш
    (
        "hotkey.legend.title",
        ["Keyboard shortcuts", "Горячие клавиши", "键盘快捷键"],
    ),
    (
        "hotkey.legend.close",
        ["Close shortcuts", "Закрыть легенду", "关闭快捷键说明"],
    ),
    (
        "hotkey.open-palette",
        ["Command palette", "Командная палитра", "命令面板"],
    ),
    (
        "hotkey.toggle-help",
        ["Shortcuts legend", "Легенда клавиш", "快捷键说明"],
    ),
    (
        "hotkey.close",
        ["Close overlay", "Закрыть оверлей", "关闭浮层"],
    ),
    ("hotkey.up", ["Previous item", "Предыдущий пункт", "上一项"]),
    ("hotkey.down", ["Next item", "Следующий пункт", "下一项"]),
    (
        "hotkey.execute",
        ["Run command", "Выполнить команду", "执行命令"],
    ),
    (
        "hotkey.screens",
        ["Switch screen", "Перейти на экран", "切换屏幕"],
    ),
    (
        "hotkey.toggle-theme",
        ["Toggle theme", "Сменить тему", "切换主题"],
    ),
    (
        "hotkey.switch-locale",
        ["Switch locale", "Сменить локаль", "切换语言"],
    ),
    (
        "hotkey.repeat",
        ["Repeat last command", "Повторить команду", "重复上一条命令"],
    ),
    (
        "hotkey.tab",
        [
            "Move focus / trap in overlay",
            "Переход фокуса / ловушка в оверлее",
            "移动焦点 / 浮层内循环",
        ],
    ),
    // Live-подписки
    (
        "live.connected",
        [
            "Live updates connected",
            "Live-подписки подключены",
            "实时更新已连接",
        ],
    ),
    (
        "live.offline",
        [
            "offline — live updates interrupted",
            "офлайн — live-подписки прерваны",
            "离线 — 实时更新已中断",
        ],
    ),
    (
        "live.unavailable",
        [
            "unavailable — no live transport connected",
            "недоступно — live-транспорт не подключён",
            "不可用 — 未连接实时传输",
        ],
    ),
    (
        "live.reconnect",
        ["Reconnecting", "Переподключение", "正在重连"],
    ),
    (
        "live.degraded",
        [
            "partial — update frequency degraded, some blocks deferred",
            "частично — частота обновлений снижена, часть блоков отложена",
            "部分 — 已降低更新频率，部分区块延后",
        ],
    ),
    (
        "live.last_update",
        ["Last update", "Последнее обновление", "最近更新"],
    ),
    (
        "live.offline_banner",
        [
            "offline — displaying last known state with source",
            "офлайн — показано последнее известное состояние с источником",
            "离线 — 显示带来源的最后已知状态",
        ],
    ),
    // Доступность и состояния
    (
        "a11y.skip",
        ["Skip to content", "К основному содержимому", "跳至主要内容"],
    ),
    (
        "a11y.nav",
        ["Screen navigation", "Навигация по экранам", "屏幕导航"],
    ),
    (
        "a11y.status",
        ["Connection status", "Статус соединения", "连接状态"],
    ),
    ("state.loading", ["Loading", "Загрузка", "加载中"]),
    ("state.empty", ["Empty", "Пусто", "空"]),
    ("state.partial", ["partial", "частично", "部分"]),
    ("state.error", ["Error", "Ошибка", "错误"]),
    ("state.offline", ["offline", "офлайн", "离线"]),
    ("state.unavailable", ["unavailable", "недоступно", "不可用"]),
    ("state.ready", ["Ready", "Готово", "就绪"]),
    ("common.source", ["Source", "Источник", "来源"]),
    ("common.retry", ["Retry", "Повторить", "重试"]),
    ("common.refresh", ["Refresh", "Обновить", "刷新"]),
];

/// Ключи, которые обязаны нести локализованный маркер `unavailable` и не содержать цифр.
pub const UNAVAILABLE_KEYS: [&str; 3] = [
    "palette.unavailable",
    "live.unavailable",
    "state.unavailable",
];

pub fn text(locale: &str, key: &str) -> Option<&'static str> {
    let index = LOCALES.iter().position(|item| *item == locale)?;
    ENTRIES
        .iter()
        .find(|(entry_key, _)| *entry_key == key)
        .map(|(_, values)| values[index])
}

pub fn catalog_for(locale: &str) -> BTreeMap<&'static str, &'static str> {
    let index = LOCALES
        .iter()
        .position(|item| *item == locale)
        .expect("локаль из ADR-PH-0007");
    ENTRIES
        .iter()
        .map(|(key, values)| (*key, values[index]))
        .collect()
}

/// Паритет всех ключей в трёх локалях и инварианты честности (AI-8).
pub fn validate() -> Result<(), Vec<String>> {
    let mut errors = Vec::new();
    let mut seen = std::collections::BTreeSet::new();
    for (key, values) in ENTRIES {
        if !seen.insert(key) {
            errors.push(format!("дублирующийся ключ {key}"));
        }
        for (index, value) in values.iter().enumerate() {
            if value.trim().is_empty() {
                errors.push(format!("{key}: пустая строка для {}", LOCALES[index]));
            }
            if UNAVAILABLE_KEYS.contains(&key) {
                let marker = ph_i18n::UNAVAILABLE_MARKERS[index].1;
                if !value.to_lowercase().contains(marker) {
                    errors.push(format!("{key}: нет маркера \"{marker}\" (AI-8)"));
                }
                if value.chars().any(|ch| ch.is_ascii_digit()) {
                    errors.push(format!("{key}: цифра в сообщении unavailable (AI-8)"));
                }
            }
        }
    }
    for locale in LOCALES {
        if catalog_for(locale).len() != ENTRIES.len() {
            errors.push(format!("паритет ключей нарушен для {locale}"));
        }
    }
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}
