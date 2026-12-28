//! Генератор CSS/JS палитры, горячих клавиш и хост-страниц слоя интерактивности.

use std::fmt::Write as _;

use ph_i18n::Catalog;
use ph_ui_adapter::{all_block_specs, unavailable_source};
use ph_ui_states::{render_block, DataState};

use crate::generator::{embedded_catalog, json_string};
use crate::{FOCUS_RING_TOKEN, GENERATED_NOTICE, LOCALES, STATE_IDS, THEMES};

/// CSS: только `var(--ph-*)` из `tokens.toml` v1 + видимый focus-ring.
pub fn palette_css() -> String {
    format!(
        "/* {GENERATED_NOTICE} — PH-S4B-U08: командная палитра (⌘K), легенда клавиш, live-статус.\n\
         * Цвета, размеры и motion ТОЛЬКО через токены v1 (`tools/design/tokens.css`). */\n\
        .ph-skip-link {{\n\
        \x20 position: fixed; top: var(--ph-space-2); left: var(--ph-space-2);\n\
        \x20 transform: translateY(calc(-1 * var(--ph-space-8)));\n\
        \x20 z-index: var(--ph-z-overlay); padding: var(--ph-space-2) var(--ph-space-4);\n\
        \x20 background: var(--ph-color-component-command-palette-bg);\n\
        \x20 color: var(--ph-color-component-command-palette-text);\n\
        \x20 border: var(--ph-component-button-border-width) solid var(--ph-color-border);\n\
        \x20 border-radius: var(--ph-component-button-radius);\n\
        }}\n\
        .ph-skip-link:focus {{ transform: translateY(0); }}\n\
        .ph-interactivity-header {{\n\
        \x20 display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between;\n\
        \x20 gap: var(--ph-space-3); padding: var(--ph-space-3) var(--ph-space-5);\n\
        \x20 background: var(--ph-color-surface); border-bottom: var(--ph-component-button-border-width) solid var(--ph-color-border);\n\
        }}\n\
        .ph-interactivity-nav {{ display: flex; flex-wrap: wrap; gap: var(--ph-space-2); align-items: center; }}\n\
        .ph-interactivity-nav a,\n\
        .ph-interactivity-nav span {{\n\
        \x20 padding: var(--ph-space-1) var(--ph-space-3); border-radius: var(--ph-component-button-radius);\n\
        \x20 color: var(--ph-color-text); text-decoration: none;\n\
        \x20 border: var(--ph-component-button-border-width) solid var(--ph-color-border);\n\
        }}\n\
        .ph-interactivity-nav a[aria-current=\"page\"] {{ background: var(--ph-color-component-command-palette-selected-bg); }}\n\
        .ph-interactivity-toolbar {{ display: flex; flex-wrap: wrap; gap: var(--ph-space-2); align-items: center; }}\n\
        .ph-btn {{\n\
        \x20 min-height: var(--ph-component-button-height); padding: var(--ph-space-1) var(--ph-component-button-padding-x);\n\
        \x20 border-radius: var(--ph-component-button-radius); cursor: pointer;\n\
        \x20 background: var(--ph-color-component-button-bg); color: var(--ph-color-component-button-text);\n\
        \x20 border: var(--ph-component-button-border-width) solid var(--ph-color-component-button-border);\n\
        }}\n\
        .ph-field {{ display: inline-flex; align-items: center; gap: var(--ph-space-2); color: var(--ph-color-text); }}\n\
        .ph-field select,\n\
        .ph-palette-input {{\n\
        \x20 min-height: var(--ph-component-input-height); padding: var(--ph-space-1) var(--ph-component-input-padding-x);\n\
        \x20 border-radius: var(--ph-component-input-radius);\n\
        \x20 background: var(--ph-color-component-input-bg); color: var(--ph-color-component-input-text);\n\
        \x20 border: var(--ph-component-input-border-width) solid var(--ph-color-component-input-border);\n\
        }}\n\
        .ph-palette-input {{ width: 100%; font: inherit; }}\n\
        .ph-palette-input::placeholder {{ color: var(--ph-color-component-input-placeholder); }}\n\
        .ph-interactivity-main {{ max-width: var(--ph-breakpoint-lg); margin: 0 auto; padding: var(--ph-space-5); }}\n\
        .ph-live-status {{\n\
        \x20 display: flex; flex-wrap: wrap; gap: var(--ph-space-3); align-items: center;\n\
        \x20 padding: var(--ph-space-3) var(--ph-space-4); margin-bottom: var(--ph-space-5);\n\
        \x20 background: var(--ph-color-surface); border: var(--ph-component-button-border-width) solid var(--ph-color-border);\n\
        \x20 border-radius: var(--ph-radius-md); color: var(--ph-color-text);\n\
        }}\n\
        .ph-live-status[data-live-state=\"offline\"] {{ border-color: var(--ph-color-state-border-offline); }}\n\
        .ph-live-status[data-live-state=\"unavailable\"] {{ border-color: var(--ph-color-state-border-unavailable); }}\n\
        .ph-live-status[data-live-state=\"partial\"] {{ border-color: var(--ph-color-state-partial); }}\n\
        .ph-live-stamp {{ color: var(--ph-color-text-muted); font-size: var(--ph-font-size_sm); }}\n\
        .ph-live-offline {{ display: none; }}\n\
        .ph-live-status[data-live-state=\"offline\"] .ph-live-offline {{ display: block; }}\n\
        .ph-screen-section {{ margin-bottom: var(--ph-space-6); }}\n\
        .ph-screen-grid {{ display: grid; grid-template-columns: repeat(auto-fit, minmax(var(--ph-breakpoint-sm), 1fr)); gap: var(--ph-space-3); }}\n\
        .ph-palette-overlay,\n\
        .ph-hotkeys-overlay {{\n\
        \x20 position: fixed; inset: 0; z-index: var(--ph-z-modal);\n\
        \x20 display: flex; align-items: flex-start; justify-content: center;\n\
        \x20 padding: var(--ph-space-7) var(--ph-space-4);\n\
        \x20 background: var(--ph-color-bg);\n\
        }}\n\
        .ph-palette-overlay[hidden],\n\
        .ph-hotkeys-overlay[hidden] {{ display: none; }}\n\
        .ph-palette,\n\
        .ph-hotkeys {{\n\
        \x20 width: 100%; max-width: var(--ph-component-command-palette-width);\n\
        \x20 max-height: var(--ph-component-command-palette-max-height);\n\
        \x20 overflow-y: auto; padding: var(--ph-component-command-palette-padding);\n\
        \x20 background: var(--ph-color-component-command-palette-bg);\n\
        \x20 color: var(--ph-color-component-command-palette-text);\n\
        \x20 border: var(--ph-component-button-border-width) solid var(--ph-color-component-command-palette-border);\n\
        \x20 border-radius: var(--ph-component-command-palette-radius);\n\
        \x20 transition: transform var(--ph-duration-palette) var(--ph-easing-palette);\n\
        }}\n\
        .ph-palette-title,\n\
        .ph-hotkeys-title {{ margin: 0 0 var(--ph-space-2); font-size: var(--ph-font-size_md); }}\n\
        .ph-palette-hint,\n\
        .ph-palette-state {{ color: var(--ph-color-component-command-palette-muted-text); font-size: var(--ph-font-size_xs); }}\n\
        .ph-palette-list {{ list-style: none; margin: var(--ph-space-3) 0 0; padding: 0; }}\n\
        .ph-palette-group {{ margin: var(--ph-space-2) 0 var(--ph-space-1); font-size: var(--ph-font-size_xs); color: var(--ph-color-component-command-palette-muted-text); text-transform: uppercase; }}\n\
        .ph-palette-item {{\n\
        \x20 display: flex; justify-content: space-between; align-items: center; gap: var(--ph-space-3);\n\
        \x20 min-height: var(--ph-component-command-palette-item-height);\n\
        \x20 padding: var(--ph-space-1) var(--ph-space-3); cursor: pointer;\n\
        \x20 border-radius: var(--ph-radius-sm);\n\
        \x20 color: var(--ph-color-component-command-palette-text);\n\
        }}\n\
        .ph-palette-item[aria-selected=\"true\"] {{\n\
        \x20 background: var(--ph-color-component-command-palette-selected-bg);\n\
        \x20 color: var(--ph-color-component-command-palette-selected-text);\n\
        }}\n\
        .ph-palette-shortcut {{ font-family: var(--ph-font-mono); font-size: var(--ph-font-size_xs); color: var(--ph-color-component-command-palette-muted-text); }}\n\
        .ph-palette-result {{ padding: var(--ph-space-2) var(--ph-space-3); border-top: var(--ph-component-button-border-width) solid var(--ph-color-component-command-palette-border); }}\n\
        .ph-hotkeys-table {{ width: 100%; border-collapse: collapse; font-size: var(--ph-font-size_sm); }}\n\
        .ph-hotkeys-table th,\n\
        .ph-hotkeys-table td {{ padding: var(--ph-space-1) var(--ph-space-2); text-align: left; border-bottom: var(--ph-component-button-border-width) solid var(--ph-color-border); }}\n\
        .ph-hotkeys-table kbd {{ font-family: var(--ph-font-mono); }}\n\
        .ph-sr-only {{ position: absolute; width: 1px; height: 1px; overflow: hidden; clip: rect(0, 0, 0, 0); white-space: nowrap; }}\n\
        .ph-palette-input:focus-visible,\n\
        .ph-palette-item:focus-visible,\n\
        .ph-btn:focus-visible,\n\
        .ph-field select:focus-visible,\n\
        .ph-skip-link:focus-visible,\n\
        .ph-interactivity-nav a:focus-visible {{\n\
        \x20 outline: var(--ph-component-chart-edge-width) solid var({FOCUS_RING_TOKEN});\n\
        \x20 outline-offset: var(--ph-space-1);\n\
        }}\n\
        @media (prefers-reduced-motion: reduce) {{\n\
        \x20 .ph-palette, .ph-hotkeys {{ transition: var(--ph-duration-instant); }}\n\
        }}\n"
    )
}

const PALETTE_JS_TEMPLATE: &str = r#"/* __GENERATED_NOTICE__ — PH-S4B-U08: стек-независимый слой командной палитры (⌘K).
 * Honesty (AI-8): поиск только через адаптер, каждое значение с provenance; без адаптера —
 * unavailable с источником, ни одного фиктивного значения. Нет хардкода цветов и строк.
 */
(function (global) {
  'use strict';

  var CATALOG = __EMBEDDED_CATALOG__;
  var META = CATALOG.__meta;
  var params = new URLSearchParams(global.location.search);
  var initialLocale = ['en', 'ru', 'zh'].indexOf(params.get('lang')) >= 0 ? params.get('lang') : 'en';

  var state = {
    locale: initialLocale,
    adapter: null,
    query: '',
    active: 0,
    lastAction: null,
    focusBefore: null,
    helpFocusBefore: null,
    paletteOpen: false,
    helpOpen: false
  };

  function byId(id) { return global.document.getElementById(id); }
  function t(locale, key) {
    var loc = CATALOG[locale] || CATALOG.en;
    return loc[key] || key;
  }
  function tr(key) { return t(state.locale, key); }
  function labels() { return CATALOG[state.locale] || CATALOG.en; }
  function options() {
    return Array.prototype.slice.call(byId('ph-palette-list').querySelectorAll('[role="option"]'));
  }
  function announce(message) {
    var live = byId('ph-palette-live');
    if (live) { live.textContent = message; }
  }
  function provenanceValid(item) {
    return !!item && !!item.source && typeof item.source.kind === 'string'
      && item.source.kind.length > 0 && typeof item.source.ref === 'string'
      && item.source.ref.trim().length > 0 && item.value !== undefined && item.value !== null;
  }
  function clear(node) {
    while (node.firstChild) { node.removeChild(node.firstChild); }
  }
  function el(tag, className, textContent) {
    var node = global.document.createElement(tag);
    if (className) { node.className = className; }
    if (textContent !== undefined) { node.textContent = textContent; }
    return node;
  }

  function applyLocale(locale) {
    state.locale = ['en', 'ru', 'zh'].indexOf(locale) >= 0 ? locale : 'en';
    global.document.documentElement.setAttribute('lang', state.locale);
    global.document.body.setAttribute('data-locale', state.locale);
    var title = byId('ph-palette-title');
    if (title) { title.textContent = tr('palette.title'); }
    var input = byId('ph-palette-input');
    if (input) { input.setAttribute('placeholder', tr('palette.placeholder')); }
    var hint = byId('ph-palette-hint');
    if (hint) { hint.textContent = tr('palette.hint'); }
    var openBtn = byId('ph-palette-trigger');
    if (openBtn) { openBtn.textContent = tr('palette.open') + ' (' + META.palette_shortcut + ')'; }
    var helpBtn = byId('ph-hotkeys-trigger');
    if (helpBtn) { helpBtn.textContent = tr('hotkey.legend.title') + ' (' + META.help_shortcut + ')'; }
    var hotkeysTitle = byId('ph-hotkeys-title');
    if (hotkeysTitle) { hotkeysTitle.textContent = tr('hotkey.legend.title'); }
    var closeBtn = byId('ph-hotkeys-close');
    if (closeBtn) { closeBtn.textContent = tr('hotkey.legend.close'); }
    renderLegend();
    renderResults();
  }

  function renderLegend() {
    var body = byId('ph-hotkeys-body');
    if (!body) { return; }
    clear(body);
    for (var i = 0; i < META.hotkeys.length; i++) {
      var row = el('tr');
      var key = el('td');
      var kbd = el('kbd', '', META.hotkeys[i].combo);
      key.appendChild(kbd);
      row.appendChild(key);
      row.appendChild(el('td', '', tr(META.hotkeys[i].key)));
      body.appendChild(row);
    }
  }

  function setActive(index) {
    var list = options();
    if (list.length === 0) { return; }
    state.active = (index + list.length) % list.length;
    for (var i = 0; i < list.length; i++) {
      list[i].setAttribute('aria-selected', i === state.active ? 'true' : 'false');
    }
    var active = list[state.active];
    byId('ph-palette-input').setAttribute('aria-activedescendant', active.id);
    announce(active.textContent);
  }

  function renderState(payload, target) {
    var loc = labels();
    var holder = byId('ph-palette-state');
    if (!holder) { return; }
    // Payload адаптера обязан быть типизированным DataState: state + источник у каждого значения.
    var stateId = payload && typeof payload.state === 'string' ? payload.state : 'unavailable';
    var allowed = ['loading', 'empty', 'partial', 'error', 'offline', 'unavailable', 'ready'];
    if (allowed.indexOf(stateId) < 0) { stateId = 'unavailable'; }
    holder.setAttribute('data-state', stateId);
    holder.setAttribute('data-target', target || '');
    clear(holder);

    if (stateId === 'unavailable' || stateId === 'empty' || stateId === 'error') {
      var badgeClass = stateId === 'unavailable' ? 'ph-badge-unavailable' : 'ph-badge';
      var badge = el('span', 'ph-badge ' + badgeClass,
        stateId === 'unavailable' ? loc.__unavailable : tr('state.' + stateId));
      badge.setAttribute('data-component', stateId === 'unavailable' ? 'UnavailableBadge' : 'StateBadge');
      badge.setAttribute('tabindex', '0');
      var source = META.search[target] ? META.search[target].pattern : 'network.connection';
      holder.appendChild(badge);
      holder.appendChild(el('span', 'ph-palette-state',
        stateId === 'unavailable' ? tr('palette.unavailable') : tr('palette.empty')));
      holder.setAttribute('data-source-ref', source);
      return;
    }
    if (stateId === 'loading') {
      holder.appendChild(el('span', 'ph-skeleton', tr('state.loading')));
      return;
    }
    if (stateId === 'offline' || stateId === 'partial') {
      holder.appendChild(el('span', 'ph-badge ph-badge-offline',
        stateId === 'offline' ? loc.__offline : loc.__partial));
    }
    var values = payload && Array.isArray(payload.values) ? payload.values : [];
    for (var i = 0; i < values.length; i++) {
      if (!provenanceValid(values[i])) {
        holder.appendChild(el('span', 'ph-badge ph-badge-unavailable', loc.__unavailable));
        holder.setAttribute('data-state', 'unavailable');
        return;
      }
      var row = el('div', 'ph-value');
      row.setAttribute('data-component', 'ValueWithSource');
      row.setAttribute('data-source-kind', values[i].source.kind);
      row.setAttribute('data-source-ref', values[i].source.ref);
      row.appendChild(el('span', 'ph-value-text', String(values[i].value)));
      row.appendChild(el('span', 'ph-value-source', loc.__source + ': ' + values[i].source.ref));
      holder.appendChild(row);
    }
  }

  function searchState(query) {
    var prefix = query.trim().split(':')[0].toLowerCase();
    var target = META.search[prefix] ? prefix : null;
    if (!target) { return; }
    var args = query.trim().slice(prefix.length + 1).trim();
    if (!state.adapter || typeof state.adapter.fetch !== 'function'
      && typeof state.adapter.search !== 'function') {
      renderState({ state: 'unavailable', values: [], unavailable: [] }, target);
      return;
    }
    var payload = typeof state.adapter.search === 'function'
      ? state.adapter.search(target, args)
      : state.adapter.fetch(META.search[target].block, args);
    if (!payload || typeof payload.state !== 'string') {
      renderState({ state: 'unavailable', values: [], unavailable: [] }, target);
      return;
    }
    renderState(payload, target);
  }

  function filteredEntries() {
    var query = state.query.trim().toLowerCase();
    var prefix = query.split(':')[0];
    var prefixKind = META.search[prefix] ? prefix : null;
    var result = [];
    for (var i = 0; i < META.entries.length; i++) {
      var entry = META.entries[i];
      if (query.length === 0) { result.push(entry); continue; }
      if (prefixKind && entry.action === 'search:' + prefixKind) { result.push(entry); continue; }
      var title = tr(entry.title_key).toLowerCase();
      var group = tr(entry.group).toLowerCase();
      if (title.indexOf(query) >= 0 || entry.id.toLowerCase().indexOf(query) >= 0
        || entry.target.toLowerCase().indexOf(query) >= 0
        || entry.shortcut.toLowerCase().indexOf(query) >= 0
        || group.indexOf(query) >= 0) {
        result.push(entry);
      }
    }
    return result;
  }

  function renderResults() {
    var list = byId('ph-palette-list');
    if (!list) { return; }
    clear(list);
    var entries = filteredEntries();
    var lastGroup = '';
    var index = 0;
    for (var i = 0; i < entries.length; i++) {
      var entry = entries[i];
      if (entry.group !== lastGroup) {
        lastGroup = entry.group;
        var group = el('li', 'ph-palette-group', tr(entry.group));
        group.setAttribute('role', 'presentation');
        list.appendChild(group);
      }
      var item = el('li', 'ph-palette-item');
      item.setAttribute('role', 'option');
      item.setAttribute('id', 'ph-palette-option-' + index);
      item.setAttribute('aria-selected', index === state.active ? 'true' : 'false');
      item.setAttribute('data-action', entry.action);
      item.setAttribute('data-target', entry.target);
      item.setAttribute('tabindex', '-1');
      item.appendChild(el('span', 'ph-palette-label', tr(entry.title_key)));
      item.appendChild(el('span', 'ph-palette-shortcut', entry.shortcut));
      (function (selected) {
        item.addEventListener('click', function () { execute(selected); });
      })(entry);
      list.appendChild(item);
      index++;
    }
    var count = byId('ph-palette-count');
    if (count) { count.textContent = String(index); }
    if (index === 0) {
      var empty = el('li', 'ph-palette-state', tr('palette.empty'));
      empty.setAttribute('role', 'presentation');
      list.appendChild(empty);
    }
    byId('ph-palette-input').setAttribute('aria-activedescendant',
      index > 0 ? 'ph-palette-option-' + Math.min(state.active, index - 1) : '');
    if (state.query.trim().length > 0) { searchState(state.query); }
    else { renderState({ state: 'unavailable', values: [] }, ''); }
  }

  function navigate(target) {
    var link = global.document.querySelector('[data-screen-nav="' + target + '"]');
    if (link && typeof link.click === 'function') { link.click(); return; }
    global.location.hash = '#/' + target;
  }

  function execute(entry) {
    if (!entry) { return; }
    var action = entry.action;
    if (action !== 'action:repeat' && action !== 'action:close') { state.lastAction = entry; }
    if (action.indexOf('navigate:') === 0) { navigate(action.slice('navigate:'.length)); }
    else if (action.indexOf('command:') === 0) {
      var commandTarget = entry.target.split('.')[0];
      navigate(commandTarget);
      if (global.PHLive && typeof global.PHLive.focusBlock === 'function') {
        global.PHLive.focusBlock(entry.target);
      }
    } else if (action.indexOf('search:') === 0) {
      byId('ph-palette-input').value = action.slice('search:'.length) + ':';
      state.query = byId('ph-palette-input').value;
      state.active = 0;
      renderResults();
      byId('ph-palette-input').focus();
      return;
    } else if (action === 'action:theme') {
      var current = global.document.documentElement.getAttribute('data-theme') === 'light' ? 'light' : 'dark';
      if (global.PHTheme) { global.PHTheme.setTheme(current === 'dark' ? 'light' : 'dark'); }
    } else if (action === 'action:locale') {
      var order = ['en', 'ru', 'zh'];
      applyLocale(order[(order.indexOf(state.locale) + 1) % order.length]);
    } else if (action === 'action:repeat') {
      if (state.lastAction) { execute(state.lastAction); }
      return;
    } else if (action === 'action:help') {
      closeOverlay();
      toggleHelp();
      return;
    }
    closeOverlay();
  }

  function focusable(node) {
    return Array.prototype.slice.call(node.querySelectorAll('button, input, select, a[href], [tabindex="0"]'))
      .filter(function (item) { return !item.disabled && item.getAttribute('aria-hidden') !== 'true'; });
  }

  function trapTab(event, root) {
    var items = focusable(root);
    if (items.length === 0) { event.preventDefault(); return; }
    var index = items.indexOf(global.document.activeElement);
    var next = event.shiftKey ? (index <= 0 ? items.length - 1 : index - 1)
      : (index < 0 || index === items.length - 1 ? 0 : index + 1);
    event.preventDefault();
    items[next].focus();
  }

  function openPalette() {
    if (state.helpOpen) { closeHelp(); }
    if (state.paletteOpen) { return; }
    state.focusBefore = global.document.activeElement;
    state.paletteOpen = true;
    state.query = '';
    state.active = 0;
    byId('ph-palette-input').value = '';
    byId('ph-palette-overlay').removeAttribute('hidden');
    global.document.body.setAttribute('data-palette', 'open');
    applyLocale(state.locale);
    byId('ph-palette-input').focus();
  }

  function closeOverlay() {
    if (state.paletteOpen) {
      state.paletteOpen = false;
      byId('ph-palette-overlay').setAttribute('hidden', 'hidden');
      global.document.body.removeAttribute('data-palette');
      if (state.focusBefore && typeof state.focusBefore.focus === 'function') {
        state.focusBefore.focus();
      }
      state.focusBefore = null;
      return true;
    }
    if (state.helpOpen) { closeHelp(); return true; }
    return false;
  }

  function toggleHelp() {
    if (state.helpOpen) { closeHelp(); return; }
    if (state.paletteOpen) { closeOverlay(); }
    state.helpFocusBefore = global.document.activeElement;
    state.helpOpen = true;
    byId('ph-hotkeys-overlay').removeAttribute('hidden');
    global.document.body.setAttribute('data-hotkeys', 'open');
    renderLegend();
    byId('ph-hotkeys-close').focus();
  }

  function closeHelp() {
    if (!state.helpOpen) { return; }
    state.helpOpen = false;
    byId('ph-hotkeys-overlay').setAttribute('hidden', 'hidden');
    global.document.body.removeAttribute('data-hotkeys');
    if (state.helpFocusBefore && typeof state.helpFocusBefore.focus === 'function') {
      state.helpFocusBefore.focus();
    }
    state.helpFocusBefore = null;
  }

  function onKeydown(event) {
    var mod = event.metaKey || event.ctrlKey;
    var key = event.key;
    if (mod && key.toLowerCase() === 'k') {
      event.preventDefault();
      if (state.paletteOpen) { closeOverlay(); } else { openPalette(); }
      return;
    }
    if (!state.paletteOpen && !state.helpOpen && key === '?') {
      event.preventDefault();
      toggleHelp();
      return;
    }
    if (mod && event.shiftKey && key.toLowerCase() === 't') {
      event.preventDefault();
      execute({ action: 'action:theme' });
      return;
    }
    if (mod && event.shiftKey && key.toLowerCase() === 'l') {
      event.preventDefault();
      execute({ action: 'action:locale' });
      return;
    }
    if (mod && event.shiftKey && key.toLowerCase() === 'r') {
      event.preventDefault();
      if (state.lastAction) { execute(state.lastAction); }
      return;
    }
    if (!state.paletteOpen && !state.helpOpen && event.altKey && key >= '1' && key <= '4') {
      event.preventDefault();
      var target = META.entries[Number(key) - 1];
      if (target) { navigate(target.target); }
      return;
    }
    if (key === 'Escape') {
      if (closeOverlay()) { event.preventDefault(); }
      return;
    }
    if (state.helpOpen && key === 'Tab') {
      trapTab(event, byId('ph-hotkeys-overlay'));
      return;
    }
    if (state.paletteOpen) {
      if (key === 'Tab') { trapTab(event, byId('ph-palette-overlay')); return; }
      if (key === 'ArrowDown') { event.preventDefault(); setActive(state.active + 1); return; }
      if (key === 'ArrowUp') { event.preventDefault(); setActive(state.active - 1); return; }
      if (key === 'Enter') {
        var list = filteredEntries();
        if (list.length > 0) { event.preventDefault(); execute(list[Math.min(state.active, list.length - 1)]); }
        return;
      }
    }
  }

  function init() {
    var input = byId('ph-palette-input');
    if (input) {
      input.addEventListener('input', function () {
        state.query = input.value;
        state.active = 0;
        renderResults();
      });
    }
    var openBtn = byId('ph-palette-trigger');
    if (openBtn) { openBtn.addEventListener('click', openPalette); }
    var helpBtn = byId('ph-hotkeys-trigger');
    if (helpBtn) { helpBtn.addEventListener('click', toggleHelp); }
    var closeBtn = byId('ph-hotkeys-close');
    if (closeBtn) { closeBtn.addEventListener('click', closeHelp); }
    var lang = byId('ph-lang');
    if (lang) {
      lang.value = state.locale;
      lang.addEventListener('change', function () { applyLocale(lang.value); });
    }
    var themeButtons = global.document.querySelectorAll('[data-set-theme]');
    for (var i = 0; i < themeButtons.length; i++) {
      themeButtons[i].addEventListener('click', function () {
        if (global.PHTheme) { global.PHTheme.setTheme(this.getAttribute('data-set-theme')); }
      });
    }
    global.document.addEventListener('keydown', onKeydown);
    applyLocale(state.locale);
  }

  global.PHInteractivity = {
    open: openPalette,
    close: closeOverlay,
    toggle: function () { if (state.paletteOpen) { closeOverlay(); } else { openPalette(); } },
    toggleHelp: toggleHelp,
    setLocale: applyLocale,
    getLocale: function () { return state.locale; },
    setAdapter: function (next) { state.adapter = next; renderResults(); },
    lastCommand: function () { return state.lastAction; },
    runCommand: function (action) {
      for (var i = 0; i < META.entries.length; i++) {
        if (META.entries[i].action === action) { execute(META.entries[i]); return; }
      }
    },
    hotkeys: META.hotkeys,
    entries: META.entries
  };

  if (global.document.readyState === 'loading') {
    global.document.addEventListener('DOMContentLoaded', init);
  } else { init(); }
})(window);
"#;

/// Ванильный JS командной палитры, hotkeys и focus-менеджмента.
pub fn palette_js() -> String {
    PALETTE_JS_TEMPLATE
        .replace("__GENERATED_NOTICE__", GENERATED_NOTICE)
        .replace("__EMBEDDED_CATALOG__", &embedded_catalog())
}

fn html_head(title: &str) -> String {
    format!(
        "<!doctype html>\n<!-- {GENERATED_NOTICE} — PH-S4B-U08: слой интерактивности.\n\
         * Цвета и motion ТОЛЬКО через токены из tools/design/tokens.css.\n\
         * Honesty (AI-8): без адаптера палитра и все блоки показывают unavailable; ни одного фиктивного значения. -->\n\
        <html lang=\"en\" data-theme=\"dark\">\n\
        <head>\n\
        \x20 <meta charset=\"utf-8\" />\n\
        \x20 <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\" />\n\
        \x20 <title>{title}</title>\n\
        \x20 <script src=\"../theme/bootstrap.js\"></script>\n\
        \x20 <script>\n\
        \x20   (function () {{ var p = new URLSearchParams(location.search); var t = p.get('theme'); if (t === 'dark' || t === 'light') {{ document.documentElement.setAttribute('data-theme', t); document.documentElement.style.colorScheme = t; }} }})();\n\
        \x20 </script>\n\
        \x20 <link rel=\"stylesheet\" href=\"../tokens.css\" />\n\
        \x20 <link rel=\"stylesheet\" href=\"../states/states.css\" />\n\
        \x20 <link rel=\"stylesheet\" href=\"palette.css\" />\n\
        </head>\n"
    )
}

fn palette_markup() -> String {
    fn t(key: &str) -> String {
        crate::i18n::text("en", key).unwrap_or(key).to_owned()
    }
    let mut out = String::new();
    let _ = writeln!(
        out,
        "<div class=\"ph-palette-overlay\" id=\"ph-palette-overlay\" hidden>"
    );
    let _ = writeln!(
        out,
        "  <section class=\"ph-palette\" role=\"dialog\" aria-modal=\"true\" aria-labelledby=\"ph-palette-title\" data-component=\"CommandPalette\">"
    );
    let _ = writeln!(
        out,
        "    <h2 class=\"ph-palette-title\" id=\"ph-palette-title\">{}</h2>",
        t("palette.title")
    );
    let _ = writeln!(
        out,
        "    <input class=\"ph-palette-input\" id=\"ph-palette-input\" type=\"text\" role=\"combobox\" aria-expanded=\"true\" aria-controls=\"ph-palette-list\" aria-autocomplete=\"list\" aria-activedescendant=\"\" aria-label=\"{}\" placeholder=\"{}\" />",
        t("palette.title"),
        t("palette.placeholder")
    );
    let _ = writeln!(
        out,
        "    <p class=\"ph-palette-hint\" id=\"ph-palette-hint\">{}</p>",
        t("palette.hint")
    );
    let _ = writeln!(
        out,
        "    <ul class=\"ph-palette-list\" id=\"ph-palette-list\" role=\"listbox\" aria-label=\"{}\"></ul>",
        t("palette.results")
    );
    let _ = writeln!(
        out,
        "    <div class=\"ph-palette-result\" id=\"ph-palette-state\" data-state=\"unavailable\" role=\"status\"></div>"
    );
    let _ = writeln!(
        out,
        "    <div class=\"ph-sr-only\" id=\"ph-palette-live\" aria-live=\"polite\" role=\"status\"></div>"
    );
    let _ = writeln!(
        out,
        "    <span class=\"ph-sr-only\">{}: <span id=\"ph-palette-count\">0</span></span>",
        t("palette.results")
    );
    let _ = writeln!(out, "  </section>");
    let _ = writeln!(out, "</div>");
    let _ = writeln!(
        out,
        "<div class=\"ph-hotkeys-overlay\" id=\"ph-hotkeys-overlay\" hidden>"
    );
    let _ = writeln!(
        out,
        "  <section class=\"ph-hotkeys\" role=\"dialog\" aria-modal=\"true\" aria-labelledby=\"ph-hotkeys-title\" data-component=\"HotkeysLegend\">"
    );
    let _ = writeln!(
        out,
        "    <h2 class=\"ph-hotkeys-title\" id=\"ph-hotkeys-title\">{}</h2>",
        t("hotkey.legend.title")
    );
    let _ = writeln!(
        out,
        "    <table class=\"ph-hotkeys-table\"><thead><tr><th scope=\"col\">{}</th><th scope=\"col\">{}</th></tr></thead><tbody id=\"ph-hotkeys-body\"></tbody></table>",
        t("hotkey.legend.title"),
        t("palette.results")
    );
    let _ = writeln!(
        out,
        "    <button class=\"ph-btn\" id=\"ph-hotkeys-close\" type=\"button\">{}</button>",
        t("hotkey.legend.close")
    );
    let _ = writeln!(out, "  </section>");
    let _ = writeln!(out, "</div>");
    out
}

/// Хост-страница слоя интерактивности: 4 экрана, 16 блоков, палитра, легенда и live-статус.
pub fn interactivity_html(catalog: &Catalog) -> Result<String, Vec<String>> {
    crate::generator::validate_model(catalog)?;
    let mut out = String::new();
    out.push_str(&html_head("PayHorizon — Interactivity (PH-S4B-U08)"));
    let _ = writeln!(
        out,
        "<body data-screen=\"interactivity\" data-route=\"interactivity\" data-adapter=\"disconnected\" data-locale=\"en\">"
    );
    let _ = writeln!(
        out,
        "<a class=\"ph-skip-link\" href=\"#interactivity-main\">{}</a>",
        crate::i18n::text("en", "a11y.skip").unwrap_or("skip")
    );
    let _ = writeln!(out, "<header class=\"ph-interactivity-header\">");
    let _ = writeln!(
        out,
        "  <nav class=\"ph-interactivity-nav\" aria-label=\"{}\">",
        crate::i18n::text("en", "a11y.nav").unwrap_or("navigation")
    );
    let _ = writeln!(out, "    <span class=\"ph-nav-brand\">PayHorizon</span>");
    for screen in ph_ui_screens::SCREENS {
        let label =
            crate::i18n::text("en", crate::palette::screen_title_key(&screen)).unwrap_or(screen.id);
        let _ = writeln!(
            out,
            "    <a href=\"../{}/{}.html\" data-screen-nav=\"{}\">{}</a>",
            screen.id, screen.id, screen.id, label
        );
    }
    let _ = writeln!(out, "  </nav>");
    let _ = writeln!(out, "  <div class=\"ph-interactivity-toolbar\">");
    let _ = writeln!(
        out,
        "    <button class=\"ph-btn\" id=\"ph-palette-trigger\" type=\"button\">{} ({})</button>",
        crate::i18n::text("en", "palette.open").unwrap_or("Open palette"),
        crate::PALETTE_SHORTCUT
    );
    let _ = writeln!(
        out,
        "    <button class=\"ph-btn\" id=\"ph-hotkeys-trigger\" type=\"button\">{} (?)</button>",
        crate::i18n::text("en", "hotkey.legend.title").unwrap_or("Keyboard shortcuts")
    );
    for theme in THEMES {
        let _ = writeln!(
            out,
            "    <button class=\"ph-btn\" type=\"button\" data-set-theme=\"{}\">{}</button>",
            theme, theme
        );
    }
    let _ = writeln!(
        out,
        "    <label class=\"ph-field\"><span>lang</span><select id=\"ph-lang\" aria-label=\"lang\"><option value=\"en\">en</option><option value=\"ru\">ru</option><option value=\"zh\">zh</option></select></label>"
    );
    let _ = writeln!(out, "  </div>");
    let _ = writeln!(out, "</header>");
    let _ = writeln!(
        out,
        "<main id=\"interactivity-main\" class=\"ph-interactivity-main\">"
    );
    let _ = writeln!(
        out,
        "  <div class=\"ph-live-status\" id=\"ph-live-status\" data-live-state=\"unavailable\" role=\"status\" aria-label=\"{}\">",
        crate::i18n::text("en", "a11y.status").unwrap_or("Connection status")
    );
    let _ = writeln!(
        out,
        "    <span class=\"ph-badge ph-badge-unavailable\" data-component=\"UnavailableBadge\" tabindex=\"0\">{}</span>",
        ph_i18n::UNAVAILABLE_MARKERS[0].1
    );
    let _ = writeln!(
        out,
        "    <span id=\"ph-live-label\">{}</span>",
        crate::i18n::text("en", "live.unavailable").unwrap_or("unavailable")
    );
    let _ = writeln!(
        out,
        "    <span class=\"ph-live-stamp\" id=\"ph-live-stamp\" data-live-stamp=\"unavailable\" title=\"network.connection\">{}: {}</span>",
        crate::i18n::text("en", "live.last_update").unwrap_or("Last update"),
        ph_i18n::UNAVAILABLE_MARKERS[0].1
    );
    let _ = writeln!(
        out,
        "    <span class=\"ph-live-offline ph-offline\" data-component=\"OfflineBanner\" role=\"status\">{}</span>",
        crate::i18n::text("en", "live.offline_banner").unwrap_or("offline")
    );
    let _ = writeln!(out, "  </div>");

    let specs = all_block_specs();
    for screen in ph_ui_screens::SCREENS {
        let _ = writeln!(
            out,
            "  <section class=\"ph-screen-section\" data-screen-section=\"{}\">",
            screen.id
        );
        let _ = writeln!(
            out,
            "    <h2>{}</h2>",
            crate::i18n::text("en", crate::palette::screen_title_key(&screen)).unwrap_or(screen.id)
        );
        let _ = writeln!(out, "    <div class=\"ph-screen-grid\">");
        for block in screen.blocks {
            let id = format!("{}.{}", screen.id, block.id);
            let data_source = specs
                .iter()
                .find(|spec| spec.id.as_str() == id)
                .map(|spec| spec.id)
                .unwrap_or(ph_ui_adapter::HEADER_STATUS_ID);
            let source = unavailable_source(data_source);
            let state: DataState<String> = DataState::Unavailable { source };
            let html = render_block(screen.id, block, &state, "en", catalog)?;
            let subscribed = !block.live.events.is_empty();
            let _ = writeln!(
                out,
                "      <div data-block-slot=\"{}\" data-live-subscribed=\"{}\">{}</div>",
                id,
                if subscribed { "true" } else { "false" },
                html
            );
        }
        let _ = writeln!(out, "    </div>");
        let _ = writeln!(out, "  </section>");
    }
    let _ = writeln!(out, "</main>");
    let _ = writeln!(
        out,
        "<footer class=\"ph-footer\">PH-S4B-U08 · stack-independent · U11 pending · axe-core/Lighthouse/PNG baselines: Planned (PH-S4B-S10)</footer>"
    );
    out.push_str(&palette_markup());
    let _ = writeln!(out, "<script src=\"../theme/theme-provider.js\"></script>");
    let _ = writeln!(out, "<script src=\"palette.js\"></script>");
    let _ = writeln!(out, "<script src=\"live.js\"></script>");
    let _ = writeln!(out, "</body>\n</html>\n");
    Ok(out)
}

/// Витрина состояний палитры и live-статуса в обеих темах, без единого фиктивного значения.
pub fn interactivity_states_html(catalog: &Catalog) -> Result<String, Vec<String>> {
    crate::generator::validate_model(catalog)?;
    let mut out = String::new();
    out.push_str(&html_head("PayHorizon — Interactivity states (PH-S4B-U08)"));
    let _ = writeln!(out, "<body data-adapter=\"disconnected\">");
    let _ = writeln!(
        out,
        "<main id=\"interactivity-main\" class=\"ph-interactivity-main\">"
    );
    let _ = writeln!(out, "<h1>Interactivity states — PH-S4B-U08</h1>");
    let _ = writeln!(
        out,
        "<p>Palette DataState × {} themes × {} locales; live status: connected / offline / unavailable / degraded. Без адаптера — только unavailable.</p>",
        THEMES.len(),
        LOCALES.len()
    );
    for theme in THEMES {
        let _ = writeln!(out, "<section data-theme=\"{}\">", theme);
        let _ = writeln!(out, "<h2>theme: {theme}</h2>");
        let _ = writeln!(out, "<div class=\"ph-palette\" data-component=\"CommandPalette\" data-theme-page=\"{theme}\">");
        let _ = writeln!(
            out,
            "  <h3 class=\"ph-palette-title\">{}</h3>",
            crate::i18n::text("en", "palette.title").unwrap_or("Command palette")
        );
        let _ = writeln!(
            out,
            "  <input class=\"ph-palette-input\" type=\"text\" role=\"combobox\" aria-expanded=\"true\" aria-controls=\"ph-palette-list-{theme}\" aria-label=\"{}\" placeholder=\"{}\" />",
            crate::i18n::text("en", "palette.title").unwrap_or("Command palette"),
            crate::i18n::text("en", "palette.placeholder").unwrap_or("Search")
        );
        let _ = writeln!(
            out,
            "  <ul class=\"ph-palette-list\" id=\"ph-palette-list-{theme}\" role=\"listbox\" aria-label=\"{}\">",
            crate::i18n::text("en", "palette.results").unwrap_or("Results")
        );
        for (index, entry) in crate::palette::all_entries().iter().take(6).enumerate() {
            let _ = writeln!(
                out,
                "    <li class=\"ph-palette-item\" role=\"option\" aria-selected=\"{}\"><span>{}</span><span class=\"ph-palette-shortcut\">{}</span></li>",
                if index == 0 { "true" } else { "false" },
                crate::i18n::text("en", entry.title_key).unwrap_or(entry.id),
                json_string(entry.shortcut)
            );
        }
        let _ = writeln!(out, "  </ul>");
        for state in STATE_IDS {
            let _ = writeln!(
                out,
                "  <div class=\"ph-palette-result\" data-state=\"{}\" data-component=\"PaletteDataState\">{}</div>",
                state,
                crate::i18n::text("en", &format!("state.{state}")).unwrap_or(state)
            );
        }
        let _ = writeln!(out, "</div>");
        for live_state in ["connected", "offline", "unavailable", "degraded"] {
            let _ = writeln!(
                out,
                "<div class=\"ph-live-status\" data-live-state=\"{}\" role=\"status\">{}: {}</div>",
                live_state,
                crate::i18n::text("en", "live.last_update").unwrap_or("Last update"),
                match live_state {
                    "connected" => crate::i18n::text("en", "live.connected").unwrap_or("connected"),
                    "offline" => crate::i18n::text("en", "live.offline").unwrap_or("offline"),
                    "degraded" => crate::i18n::text("en", "live.degraded").unwrap_or("partial"),
                    _ => crate::i18n::text("en", "live.unavailable").unwrap_or("unavailable"),
                }
            );
        }
        let _ = writeln!(out, "</section>");
    }
    let _ = writeln!(out, "</main>");
    let _ = writeln!(out, "</body>\n</html>\n");
    Ok(out)
}
