//! Экран Wallet: CSS, ванильный JS, HTML экрана и витрина состояний.

use std::fmt::Write as _;

use ph_i18n::Catalog;
use ph_ui_states::render_block;

use crate::fixtures::{disconnected_state, fixture_state, wallet_blocks};
use crate::generator::{embedded_catalog, embedded_fixtures, html_head};
use crate::{GENERATED_NOTICE, LOCALES, SCREEN_ID, STATE_IDS};

/// CSS экрана: только `var(--ph-*)` из tokens.toml v1 и states.css.
pub fn wallet_css() -> String {
    "/* ".to_owned()
        + GENERATED_NOTICE
        + r##" — PH-S4B-U06; только токены из tools/design/tokens.css */

.ph-skip-link {
  position: absolute;
  left: var(--ph-space-2);
  top: var(--ph-space-2);
  z-index: var(--ph-z-modal);
  padding: var(--ph-space-2) var(--ph-space-4);
  border: var(--ph-component-button-border-width) solid var(--ph-color-component-button-focus-ring);
  border-radius: var(--ph-component-button-radius);
  background: var(--ph-color-component-button-bg);
  color: var(--ph-color-component-button-text);
  font-family: var(--ph-font-mono);
  transform: translateY(-200%);
}
.ph-skip-link:focus { transform: translateY(0); }

.ph-header {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: var(--ph-space-4);
  padding: var(--ph-space-3) var(--ph-space-5);
  border-bottom: var(--ph-component-table-border-width) solid var(--ph-color-border);
  background: var(--ph-color-surface);
}
.ph-nav { display: flex; flex-wrap: wrap; align-items: center; gap: var(--ph-space-4); }
.ph-nav-brand { font-family: var(--ph-font-mono); font-weight: var(--ph-font-weight_bold); color: var(--ph-color-text); }
.ph-nav a, .ph-nav-screen {
  font-family: var(--ph-font-mono);
  font-size: var(--ph-font-size_sm);
  color: var(--ph-color-text-muted);
  text-decoration: none;
}
.ph-nav a[aria-current="page"] { color: var(--ph-color-text); font-weight: var(--ph-font-weight_bold); }
.ph-nav-screen { opacity: 0.7; }
.ph-toolbar { display: flex; flex-wrap: wrap; align-items: center; gap: var(--ph-space-2); }
.ph-field {
  display: inline-flex;
  align-items: center;
  gap: var(--ph-space-2);
  font-family: var(--ph-font-mono);
  font-size: var(--ph-font-size_xs);
  color: var(--ph-color-text-muted);
}
.ph-field select, .ph-field input {
  height: var(--ph-component-input-height);
  padding: 0 var(--ph-component-input-padding-x);
  border: var(--ph-component-input-border-width) solid var(--ph-color-component-input-border);
  border-radius: var(--ph-component-input-radius);
  background: var(--ph-color-component-input-bg);
  color: var(--ph-color-component-input-text);
  font: inherit;
}
.ph-field select:focus-visible, .ph-field input:focus-visible, .ph-btn:focus-visible,
.ph-w-row:focus-visible, .ph-w-scope:focus-visible {
  outline: var(--ph-component-chart-edge-width) solid var(--ph-color-component-button-focus-ring);
  outline-offset: var(--ph-space-1);
}

.ph-main { padding: var(--ph-space-5); }
.ph-w-heading {
  margin: 0 0 var(--ph-space-2);
  font-size: var(--ph-font-size_xl);
  color: var(--ph-color-text);
}
.ph-w-subtitle {
  margin: 0 0 var(--ph-space-5);
  font-family: var(--ph-font-mono);
  font-size: var(--ph-font-size_xs);
  color: var(--ph-color-text-muted);
}
.ph-w-grid {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(24rem, 1fr));
  gap: var(--ph-space-4);
}
.ph-block-slot[data-route-focus="true"] > .ph-block {
  border-color: var(--ph-color-component-button-focus-ring);
}
.ph-block-tools {
  display: flex;
  flex-wrap: wrap;
  gap: var(--ph-space-2);
  margin-bottom: var(--ph-space-3);
}
.ph-w-list, .ph-w-values {
  margin: var(--ph-space-3) 0 0;
  padding: 0;
  list-style: none;
  display: grid;
  gap: var(--ph-space-2);
}
.ph-w-row {
  display: grid;
  gap: var(--ph-space-1);
  padding: var(--ph-space-2) var(--ph-space-3);
  border: var(--ph-component-table-border-width) solid var(--ph-color-component-table-border);
  border-radius: var(--ph-radius-sm);
  background: var(--ph-color-component-table-bg-alt);
  color: var(--ph-color-component-table-text);
  font-family: var(--ph-font-mono);
  font-size: var(--ph-font-size_xs);
}
.ph-w-row[data-drilldown] { cursor: pointer; }
.ph-w-row[data-drilldown]:hover { background: var(--ph-color-component-table-row-hover); }
.ph-w-row[data-unwitnessed="true"], .ph-w-row[data-error="true"] {
  border-color: var(--ph-color-component-badge-error-text);
  background: var(--ph-color-component-badge-error-bg);
}
.ph-w-row[data-fee-returned="true"] {
  border-color: var(--ph-color-warning);
}
.ph-w-field {
  display: flex;
  flex-wrap: wrap;
  gap: var(--ph-space-2);
  align-items: baseline;
  padding: var(--ph-space-1) 0;
  font-family: var(--ph-font-mono);
  font-size: var(--ph-font-size_xs);
  color: var(--ph-color-text);
}
.ph-w-field .ph-value-source { color: var(--ph-color-component-table-header-text); }
.ph-w-finality {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: var(--ph-space-2);
  margin: var(--ph-space-3) 0;
}
.ph-w-phase {
  padding: var(--ph-space-1) var(--ph-space-2);
  border: var(--ph-component-table-border-width) solid var(--ph-color-component-table-border);
  border-radius: var(--ph-radius-sm);
  background: var(--ph-color-component-table-bg-alt);
  color: var(--ph-color-component-table-text);
  font-family: var(--ph-font-mono);
  font-size: var(--ph-font-size_xs);
}
.ph-w-phase[data-active="true"] {
  border-color: var(--ph-color-component-chart-dag-edge-active);
  color: var(--ph-color-accent);
}
.ph-w-split {
  display: flex;
  flex-wrap: wrap;
  gap: var(--ph-space-2);
  margin: var(--ph-space-3) 0 0;
  font-family: var(--ph-font-mono);
  font-size: var(--ph-font-size_xs);
  color: var(--ph-color-text-muted);
}
.ph-w-scopes {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(14rem, 1fr));
  gap: var(--ph-space-3);
  margin: var(--ph-space-3) 0;
}
.ph-w-scope {
  padding: var(--ph-space-3);
  border: var(--ph-component-table-border-width) solid var(--ph-color-component-table-border);
  border-radius: var(--ph-radius-sm);
  background: var(--ph-color-component-table-bg-alt);
  color: var(--ph-color-component-table-text);
  font-family: var(--ph-font-mono);
  font-size: var(--ph-font-size_xs);
}
.ph-w-scope[data-ui-signing="denied"] {
  border-color: var(--ph-color-component-badge-error-text);
}
.ph-w-scope[data-ui-signing="allowed"] {
  border-color: var(--ph-color-component-chart-dag-edge-active);
}
.ph-w-title { margin: 0 0 var(--ph-space-2); font-weight: var(--ph-font-weight_bold); }
.ph-w-confirm {
  display: grid;
  gap: var(--ph-space-2);
  margin: var(--ph-space-3) 0 0;
  padding: var(--ph-space-3);
  border: var(--ph-component-table-border-width) solid var(--ph-color-component-table-border);
  border-radius: var(--ph-radius-sm);
  background: var(--ph-color-component-table-bg);
  color: var(--ph-color-component-table-text);
  font-family: var(--ph-font-mono);
  font-size: var(--ph-font-size_xs);
}
.ph-w-note {
  margin: var(--ph-space-3) 0 0;
  font-family: var(--ph-font-mono);
  font-size: var(--ph-font-size_xs);
  color: var(--ph-color-text-muted);
}
.ph-footer {
  padding: var(--ph-space-4) var(--ph-space-5);
  border-top: var(--ph-component-table-border-width) solid var(--ph-color-border);
  font-family: var(--ph-font-mono);
  font-size: var(--ph-font-size_xs);
  color: var(--ph-color-text-muted);
}
"##
}

/// Ванильный JS экрана Wallet: DataState, provenance, изоляция keystore,
/// подтверждение + `estimate_fee` до подписи, типизированные ошибки `submit_tx`, SSE.
pub fn wallet_js() -> String {
    "/* ".to_owned()
        + GENERATED_NOTICE
        + r##" — PH-S4B-U06; ванильный JS без выбора rendering-стека.
 * Honesty (AI-8): без подключённого window.__PH_WALLET_ADAPTER__ ни один блок
 * не показывает значение; источник обязателен для каждого отображаемого поля.
 * ADR-PH-0009 (AI-3): приватные ключи не отображаются и не копируются;
 * OperatorKeystore недоступен для UI-подписи, вызовы только через keystore-API.
 */"## + r##"
(function () {
  'use strict';

  var BLOCKS = ["balances", "witness-fee-report", "agent-keys"];
  var STATES = ["loading", "empty", "partial", "error", "offline", "unavailable", "ready"];
  var LOCALES = ["en", "ru", "zh"];
  var COMMITTEES = ["n=16", "n=64"];
  var FINALITY = ["local", "probabilistic", "deterministic"];
  // Соотношение из ADR-PH-0001 §6 (дизайн), не живое значение.
  var FEE_SPLIT = { witness: 50, maintenance: 30, burn: 20 };
  var SCOPES = ["OperatorKeystore", "AgentKeystore"];
  var ROUTE_TARGETS = {
    wallet: [],
    balances: ["balances"],
    fee: ["witness-fee-report"],
    keys: ["agent-keys"],
    tx: ["balances"]
  };

  var catalog = window.PH_WALLET_CATALOG || {};
  var params = new URLSearchParams(location.search);
  var lang = LOCALES.indexOf(params.get('lang')) >= 0 ? params.get('lang') : 'en';
  var adapter = window.__PH_WALLET_ADAPTER__ || null;
  var subscription = null;
  var focusBeforeRoute = null;
  var view = { agent: '', period: '', status: 'all', committee: 'n=16', pendingAction: null, feeEstimate: null };

  function text(key) {
    var locale = catalog[lang] || {};
    return locale[key] || key;
  }
  function labels() {
    return catalog[lang] || {};
  }
  function provenanceValid(value) {
    return !!value && !!value.source && typeof value.source.kind === 'string'
      && value.source.kind.length > 0 && typeof value.source.ref === 'string'
      && value.source.ref.trim().length > 0 && value.value !== undefined && value.value !== null;
  }
  function applyQueryOverrides() {
    var theme = params.get('theme');
    if (theme === 'dark' || theme === 'light') {
      document.documentElement.setAttribute('data-theme', theme);
      document.documentElement.style.colorScheme = theme;
    }
    var select = document.getElementById('ph-lang');
    if (select) {
      select.value = lang;
      select.addEventListener('change', function () {
        var next = new URLSearchParams(location.search);
        next.set('lang', select.value);
        location.search = next.toString();
      });
    }
    document.documentElement.setAttribute('lang', lang);
    var buttons = document.querySelectorAll('[data-set-theme]');
    for (var i = 0; i < buttons.length; i++) {
      buttons[i].addEventListener('click', function () {
        if (window.PHTheme) { window.PHTheme.setTheme(this.getAttribute('data-set-theme')); }
      });
    }
  }

  function templateHtml(blockId, stateId) {
    var el = document.getElementById('ph-tpl-' + lang + '-' + blockId + '-' + stateId);
    return el ? el.innerHTML : '';
  }

  function clearExtras(slot) {
    var extras = slot.querySelectorAll('[data-w-extra]');
    for (var i = 0; i < extras.length; i++) { extras[i].remove(); }
  }

  function valueRow(value) {
    var row = document.createElement('div');
    row.className = 'ph-value';
    row.setAttribute('data-component', 'ValueWithSource');
    row.setAttribute('data-source-kind', value.source.kind);
    row.setAttribute('data-source-ref', value.source.ref);
    row.setAttribute('data-proposal', value.source.proposal ? 'true' : 'false');
    var textEl = document.createElement('span');
    textEl.className = 'ph-value-text';
    textEl.textContent = String(value.value);
    var source = document.createElement('span');
    source.className = 'ph-value-source';
    source.textContent = labels().__source + ': ' + value.source.ref;
    row.appendChild(textEl);
    row.appendChild(source);
    return row;
  }

  function appendValueList(slot, values) {
    if (!Array.isArray(values) || values.length === 0) { return; }
    var list = document.createElement('div');
    list.setAttribute('data-w-extra', 'values');
    list.className = 'ph-w-values';
    for (var i = 0; i < values.length; i++) {
      if (!provenanceValid(values[i])) { return; }
      list.appendChild(valueRow(values[i]));
    }
    slot.appendChild(list);
  }

  function applyState(blockId, stateId, payload) {
    var slot = document.querySelector('[data-block-slot="' + blockId + '"]');
    if (!slot) { return; }
    clearExtras(slot);
    var state = STATES.indexOf(stateId) >= 0 ? stateId : 'unavailable';
    var statePayload = payload || {};
    var html = templateHtml(blockId, state);
    if (!html) { html = templateHtml(blockId, 'unavailable'); state = 'unavailable'; }
    slot.innerHTML = html;
    var section = slot.querySelector('.ph-block');
    if (section) {
      section.setAttribute('data-state', state);
      if (state === 'offline') { section.setAttribute('data-stale', 'true'); }
    }
    if (state === 'ready' || state === 'partial' || state === 'offline') {
      var values = statePayload.values;
      if (!Array.isArray(values) || values.length === 0 || !values.every(provenanceValid)) {
        slot.innerHTML = templateHtml(blockId, 'unavailable');
        var fallback = slot.querySelector('.ph-block');
        if (fallback) { fallback.setAttribute('data-state', 'unavailable'); }
        return;
      }
      appendValueList(slot, values);
      if (state === 'ready') {
        renderDomainView(blockId, slot, statePayload);
      }
    }
  }

  function note(slot, message) {
    var p = document.createElement('p');
    p.setAttribute('data-w-extra', 'note');
    p.className = 'ph-w-note';
    p.textContent = message;
    slot.appendChild(p);
  }

  function tools(slot) {
    var bar = document.createElement('div');
    bar.setAttribute('data-w-extra', 'tools');
    bar.className = 'ph-block-tools';
    slot.appendChild(bar);
    return bar;
  }

  function button(bar, label, onClick, attrs) {
    var btn = document.createElement('button');
    btn.type = 'button';
    btn.className = 'ph-btn';
    btn.textContent = label;
    if (attrs) {
      for (var key in attrs) {
        if (Object.prototype.hasOwnProperty.call(attrs, key)) { btn.setAttribute(key, attrs[key]); }
      }
    }
    btn.addEventListener('click', onClick);
    bar.appendChild(btn);
    return btn;
  }

  function filterSelect(bar, options, onChange, selected, ariaLabel) {
    var label = document.createElement('label');
    label.className = 'ph-field';
    label.textContent = ariaLabel || 'filter';
    var select = document.createElement('select');
    select.setAttribute('aria-label', ariaLabel || 'filter');
    for (var i = 0; i < options.length; i++) {
      var option = document.createElement('option');
      option.value = options[i];
      option.textContent = options[i];
      if (options[i] === selected) { option.selected = true; }
      select.appendChild(option);
    }
    select.addEventListener('change', function () { onChange(select.value); });
    label.appendChild(select);
    bar.appendChild(label);
    return select;
  }

  function renderRows(slot, rows, drillPrefix) {
    var previous = slot.querySelectorAll('[data-w-extra="rows"]');
    for (var k = 0; k < previous.length; k++) { previous[k].remove(); }
    var list = document.createElement('ol');
    list.setAttribute('data-w-extra', 'rows');
    list.className = 'ph-w-list';
    for (var i = 0; i < rows.length; i++) {
      var row = rows[i];
      var li = document.createElement('li');
      li.className = 'ph-w-row';
      li.setAttribute('tabindex', '0');
      if (row.kind) { li.setAttribute('data-event-kind', String(row.kind)); }
      if (row.unwitnessed) { li.setAttribute('data-unwitnessed', 'true'); }
      if (row.feeReturned) { li.setAttribute('data-fee-returned', 'true'); }
      for (var j = 0; j < row.fields.length; j++) {
        var field = row.fields[j];
        if (!provenanceValid(field)) { return; }
        li.appendChild(valueRow(field));
      }
      if (drillPrefix && row.drillKey) {
        li.setAttribute('data-drilldown', drillPrefix + row.drillKey);
        var go = function () { location.hash = li.getAttribute('data-drilldown'); };
        li.addEventListener('click', go);
        li.addEventListener('keydown', function (event) {
          if (event.key === 'Enter' || event.key === ' ') { event.preventDefault(); go(); }
        });
      }
      list.appendChild(li);
    }
    slot.appendChild(list);
  }

  function renderFinality(slot, active) {
    var wrap = document.createElement('div');
    wrap.setAttribute('data-w-extra', 'finality');
    wrap.className = 'ph-w-finality';
    for (var i = 0; i < FINALITY.length; i++) {
      var el = document.createElement('span');
      el.className = 'ph-w-phase';
      el.setAttribute('data-finality', FINALITY[i]);
      el.setAttribute('data-active', FINALITY[i] === active ? 'true' : 'false');
      el.textContent = FINALITY[i];
      wrap.appendChild(el);
    }
    slot.appendChild(wrap);
  }

  function renderBalances(slot, payload) {
    var history = Array.isArray(payload.history) ? payload.history : [];
    var bar = tools(slot);
    filterSelect(bar, COMMITTEES, function (value) {
      view.committee = value;
      renderHistoryRows(slot, history, value);
    }, view.committee, 'committee');
    button(bar, labels().__refresh || 'refresh', function () {
      if (adapter && typeof adapter.balances === 'function') {
        try {
          var next = adapter.balances(view.agent);
          applyState('balances', next && next.state ? next.state : 'unavailable', next);
        } catch (error) { applyState('balances', 'error', null); }
      } else { applyState('balances', 'unavailable', null); }
    }, { 'data-action': 'refresh-balances' });
    renderHistoryRows(slot, history, view.committee);
    if (Array.isArray(payload.unavailable_entries) && payload.unavailable_entries.length > 0) {
      note(slot, labels().__partial + ': ' + payload.unavailable_entries.join('; '));
    }
  }

  function renderHistoryRows(slot, history, committee) {
    var rows = [];
    var activeFinality = '';
    for (var i = 0; i < history.length; i++) {
      var entry = history[i];
      if (!provenanceValid(entry.txid) || !provenanceValid(entry.committee)) { continue; }
      if (committee !== 'all' && String(entry.committee.value) !== committee) { continue; }
      var fields = [
        { value: String(entry.txid.value), source: entry.txid },
        entry.committee
      ];
      if (provenanceValid(entry.finality)) {
        fields.push(entry.finality);
        activeFinality = String(entry.finality.value);
      }
      if (entry.fee && provenanceValid(entry.fee)) { fields.push(entry.fee); }
      if (entry.witness_status && provenanceValid(entry.witness_status)) {
        fields.push(entry.witness_status);
      }
      rows.push({ kind: 'tx', fields: fields, drillKey: String(entry.txid.value) });
    }
    if (activeFinality) { renderFinality(slot, activeFinality); }
    renderRows(slot, rows, '#/wallet/tx/');
  }

  function renderFeeReport(slot, payload) {
    var bar = tools(slot);
    var periodLabel = document.createElement('label');
    periodLabel.className = 'ph-field';
    periodLabel.textContent = 'period';
    var periodInput = document.createElement('input');
    periodInput.type = 'text';
    periodInput.value = view.period;
    periodInput.setAttribute('aria-label', 'fee report period');
    periodInput.addEventListener('change', function () {
      view.period = periodInput.value;
      refresh();
    });
    periodLabel.appendChild(periodInput);
    bar.appendChild(periodLabel);
    filterSelect(bar, ['all', 'unwitnessed', 'fee_returned', 'witnessed'], function (value) {
      view.status = value;
      renderFeeRows(slot, payload.fee_entries || [], value);
    }, view.status, 'witness_status');
    button(bar, 'export_txid', function () {
      var entries = Array.isArray(payload.fee_entries) ? payload.fee_entries : [];
      var ids = [];
      for (var i = 0; i < entries.length; i++) {
        if (entries[i].txid && provenanceValid(entries[i].txid)) {
          ids.push(String(entries[i].txid.value));
        }
      }
      note(slot, 'txid: ' + ids.join(', '));
    }, { 'data-action': 'export-txid' });
    var split = document.createElement('div');
    split.setAttribute('data-w-extra', 'fee-split');
    split.className = 'ph-w-split';
    split.setAttribute('data-fee-split', '50/30/20');
    split.textContent = 'fee-split ' + FEE_SPLIT.witness + '/' + FEE_SPLIT.maintenance + '/' + FEE_SPLIT.burn
      + ' (witnesses / maintenance / burn)';
    slot.appendChild(split);
    renderFeeRows(slot, payload.fee_entries || [], view.status);
    if (Array.isArray(payload.unavailable_entries) && payload.unavailable_entries.length > 0) {
      note(slot, labels().__partial + ': ' + payload.unavailable_entries.join('; '));
    }
  }

  function renderFeeRows(slot, entries, statusFilter) {
    var rows = [];
    for (var i = 0; i < entries.length; i++) {
      var entry = entries[i];
      if (!provenanceValid(entry.txid)) { continue; }
      var status = entry.status && provenanceValid(entry.status) ? String(entry.status.value) : '';
      if (statusFilter !== 'all' && status !== statusFilter) { continue; }
      var fields = [{ value: String(entry.txid.value), source: entry.txid }];
      if (entry.round && provenanceValid(entry.round)) {
        fields.push({ value: 'round ' + entry.round.value, source: entry.round });
      }
      if (entry.fee && provenanceValid(entry.fee)) { fields.push(entry.fee); }
      if (entry.status && provenanceValid(entry.status)) { fields.push(entry.status); }
      rows.push({
        kind: status,
        fields: fields,
        unwitnessed: status === 'unwitnessed',
        feeReturned: status === 'fee_returned'
      });
    }
    renderRows(slot, rows, '');
  }

  function renderAgentKeys(slot, payload) {
    var wrap = document.createElement('div');
    wrap.setAttribute('data-w-extra', 'scopes');
    wrap.className = 'ph-w-scopes';
    for (var i = 0; i < SCOPES.length; i++) {
      var scope = SCOPES[i];
      var allowed = scope === 'AgentKeystore';
      var card = document.createElement('div');
      card.className = 'ph-w-scope';
      card.setAttribute('data-keystore-scope', scope);
      card.setAttribute('data-ui-signing', allowed ? 'allowed' : 'denied');
      card.setAttribute('data-private-key-exposed', 'false');
      var title = document.createElement('p');
      title.className = 'ph-w-title';
      title.textContent = scope;
      card.appendChild(title);
      if (allowed) {
        var bar = document.createElement('div');
        bar.className = 'ph-block-tools';
        button(bar, 'create', function () { startSigning('create_agent_key'); },
          { 'data-action': 'create-agent-key' });
        button(bar, 'rotate', function () { startSigning('rotate_agent_key'); },
          { 'data-action': 'rotate-agent-key' });
        card.appendChild(bar);
      } else {
        var denied = document.createElement('p');
        denied.className = 'ph-w-note';
        denied.textContent = 'UI signing denied (ADR-PH-0009 / AI-3)';
        card.appendChild(denied);
      }
      wrap.appendChild(card);
    }
    slot.appendChild(wrap);
    if (view.pendingAction) { renderConfirmation(slot, view.pendingAction, view.feeEstimate); }
    if (Array.isArray(payload.unavailable_keys) && payload.unavailable_keys.length > 0) {
      note(slot, labels().__partial + ': ' + payload.unavailable_keys.join('; '));
    }
  }

  function startSigning(action) {
    if (!adapter || typeof adapter.estimate_fee !== 'function'
      || typeof adapter.submit_tx !== 'function') {
      applyState('agent-keys', 'unavailable', null);
      return;
    }
    var estimate = null;
    try {
      estimate = adapter.estimate_fee('n=64');
    } catch (error) {
      applyState('agent-keys', 'error', null);
      return;
    }
    if (!estimate || estimate.state !== 'ready' || !provenanceValid(estimate.value)) {
      // Нет estimate_fee — подпись запрещена, никакой фиктивной комиссии.
      applyState('agent-keys', 'unavailable', null);
      return;
    }
    view.pendingAction = action;
    view.feeEstimate = estimate.value;
    refresh();
  }

  function renderConfirmation(slot, action, estimate) {
    if (!provenanceValid(estimate)) { return; }
    var panel = document.createElement('div');
    panel.className = 'ph-w-confirm';
    panel.setAttribute('data-w-extra', 'confirm');
    panel.setAttribute('data-private-key-exposed', 'false');
    panel.setAttribute('data-signing-scope', 'AgentKeystore');
    var actionLine = document.createElement('p');
    actionLine.setAttribute('data-action', action);
    actionLine.textContent = 'confirm: ' + action + ' / AgentKeystore';
    panel.appendChild(actionLine);
    panel.appendChild(valueRow(estimate));
    var bar = document.createElement('div');
    bar.className = 'ph-block-tools';
    button(bar, 'cancel', function () {
      view.pendingAction = null;
      view.feeEstimate = null;
      refresh();
    }, { 'data-action': 'cancel-signing' });
    button(bar, 'sign', function () {
      try {
        adapter.submit_tx({
          scope: 'AgentKeystore',
          action: action,
          confirmed: true,
          fee_estimate: estimate
        });
        view.pendingAction = null;
        view.feeEstimate = null;
        refresh();
      } catch (error) {
        var code = error && error.code ? String(error.code) : 'VALIDATION';
        var key = error && error.message_key ? String(error.message_key) : 'wallet.agent-keys.message.error';
        var alert = document.createElement('p');
        alert.setAttribute('role', 'alert');
        alert.setAttribute('data-w-extra', 'submit-error');
        alert.setAttribute('data-error-code', code);
        alert.textContent = text(key);
        slot.appendChild(alert);
      }
    }, { 'data-action': 'confirm-signing' });
    panel.appendChild(bar);
    slot.appendChild(panel);
  }

  function renderDomainView(blockId, slot, payload) {
    if (blockId === 'balances') { renderBalances(slot, payload); return; }
    if (blockId === 'witness-fee-report') { renderFeeReport(slot, payload); return; }
    if (blockId === 'agent-keys') { renderAgentKeys(slot, payload); }
  }

  function stateOverrides() {
    var overrides = {};
    var raw = params.get('state');
    if (!raw) { return overrides; }
    var parts = raw.split(',');
    for (var i = 0; i < parts.length; i++) {
      var pair = parts[i].split(':');
      if (BLOCKS.indexOf(pair[0]) >= 0 && STATES.indexOf(pair[1]) >= 0) {
        overrides[pair[0]] = pair[1];
      }
    }
    return overrides;
  }

  function refresh() {
    var overrides = stateOverrides();
    var query = parseRoute();
    for (var i = 0; i < BLOCKS.length; i++) {
      var blockId = BLOCKS[i];
      if (overrides[blockId]) {
        var fixtures = window.PH_WALLET_FIXTURES || {};
        applyState(blockId, overrides[blockId], fixtures[blockId + ':' + overrides[blockId]] || null);
        continue;
      }
      if (!adapter || typeof adapter[blockId] !== 'function') {
        applyState(blockId, 'unavailable', null);
        continue;
      }
      var payload = null;
      try {
        if (blockId === 'balances') {
          payload = adapter.balances(query.route === 'balances' ? query.value : view.agent);
        } else if (blockId === 'witness-fee-report') {
          payload = adapter.witness_fee_report(query.route === 'fee' ? query.value : view.period);
        } else if (blockId === 'agent-keys') {
          payload = adapter.agent_keys(query.route === 'keys' ? query.value : '');
        }
      } catch (error) {
        applyState(blockId, 'error', null);
        continue;
      }
      applyState(blockId, payload && payload.state ? payload.state : 'unavailable', payload);
    }
  }

  function parseRoute() {
    var hash = location.hash || '#/wallet';
    var parts = hash.replace(/^#\/?wallet\/?/, '').split('/');
    var route = parts[0] && ROUTE_TARGETS[parts[0]] ? parts[0] : 'wallet';
    return { route: route, value: parts.slice(1).map(decodeURIComponent).join('/') };
  }

  function applyRoute() {
    focusBeforeRoute = document.activeElement;
    var query = parseRoute();
    var targets = ROUTE_TARGETS[query.route] || [];
    document.body.setAttribute('data-route', query.route);
    document.body.setAttribute('data-query-ref', query.value || '');
    for (var i = 0; i < BLOCKS.length; i++) {
      var slot = document.querySelector('[data-block-slot="' + BLOCKS[i] + '"]');
      if (slot) { slot.setAttribute('data-route-focus', targets.indexOf(BLOCKS[i]) >= 0 ? 'true' : 'false'); }
    }
    var links = document.querySelectorAll('[data-route-link]');
    for (var j = 0; j < links.length; j++) {
      if (links[j].getAttribute('data-route-link') === query.route) {
        links[j].setAttribute('aria-current', 'page');
      } else { links[j].removeAttribute('aria-current'); }
    }
    refresh();
    if (focusBeforeRoute && document.body.contains(focusBeforeRoute)) {
      focusBeforeRoute.focus();
    }
  }

  function bindSubscriptions() {
    if (!adapter || typeof adapter.subscribe !== 'function') { return; }
    try {
      subscription = adapter.subscribe(['finalized'], function (event) {
        if (!event || event.type === 'offline') {
          for (var i = 0; i < BLOCKS.length; i++) { applyState(BLOCKS[i], 'offline', null); }
          return;
        }
        refresh();
      });
    } catch (error) {
      for (var i = 0; i < BLOCKS.length; i++) { applyState(BLOCKS[i], 'offline', null); }
    }
  }

  applyQueryOverrides();
  applyRoute();
  bindSubscriptions();
  window.addEventListener('hashchange', applyRoute);
  window.addEventListener('beforeunload', function () {
    if (subscription && typeof subscription.close === 'function') { subscription.close(); }
  });
  window.PHWallet = {
    refresh: refresh,
    applyState: applyState,
    route: parseRoute,
    setAdapter: function (next) { adapter = next; bindSubscriptions(); refresh(); }
  };
})();
"##
}

/// Экран Wallet: доступная разметка, все 3 блока в `unavailable`,
/// шаблоны 3 локалей × 7 состояний из единого i18n-контура.
pub fn screen_html(catalog: &Catalog) -> Result<String, Vec<String>> {
    let mut out = String::new();
    let theme_script = "(function () { var params = new URLSearchParams(location.search); \
        var theme = params.get('theme'); if (theme === 'dark' || theme === 'light') { \
        document.documentElement.setAttribute('data-theme', theme); \
        document.documentElement.style.colorScheme = theme; } })();";
    out.push_str(&html_head(
        "PayHorizon — Wallet (PH-S4B-U06)",
        theme_script,
        "",
    ));
    let screen_label = |id: &str| {
        ph_i18n::ui_text("en", &format!("screen.{id}"))
            .map(str::to_owned)
            .unwrap_or_else(|| id.to_owned())
    };
    let _ = write!(
        out,
        "<body data-screen=\"wallet\" data-route=\"wallet\" data-adapter=\"disconnected\">\n\
         <a class=\"ph-skip-link\" href=\"#wallet-main\">{}</a>\n\
         <header class=\"ph-header\">\n\
         \x20 <nav class=\"ph-nav\" aria-label=\"{}\">\n\
         \x20   <span class=\"ph-nav-brand\">PayHorizon</span>\n\
         \x20   <span class=\"ph-nav-screen\" data-screen-unavailable=\"explorer\">{}</span>\n\
         \x20   <span class=\"ph-nav-screen\" data-screen-unavailable=\"agent-console\">{}</span>\n\
         \x20   <a href=\"#/wallet\" data-route-link=\"wallet\" aria-current=\"page\">{}</a>\n\
         \x20   <span class=\"ph-nav-screen\" data-screen-unavailable=\"network-health\">{}</span>\n\
         \x20 </nav>\n\
         \x20 <div class=\"ph-toolbar\">\n\
         \x20   <button class=\"ph-btn\" type=\"button\" data-set-theme=\"dark\">{}</button>\n\
         \x20   <button class=\"ph-btn\" type=\"button\" data-set-theme=\"light\">{}</button>\n\
         \x20   <label class=\"ph-field\"><span>{}</span><select id=\"ph-lang\" aria-label=\"{}\">",
        ph_i18n::ui_text("en", "a11y.skip").unwrap_or("Skip to content"),
        ph_i18n::ui_text("en", "a11y.nav").unwrap_or("Screen navigation"),
        screen_label("explorer"),
        screen_label("agent-console"),
        screen_label("wallet"),
        screen_label("network-health"),
        ph_i18n::ui_text("en", "theme.dark").unwrap_or("dark"),
        ph_i18n::ui_text("en", "theme.light").unwrap_or("light"),
        ph_i18n::ui_text("en", "common.language").unwrap_or("Language"),
        ph_i18n::ui_text("en", "common.language").unwrap_or("Language"),
    );
    for locale in LOCALES {
        let _ = write!(out, "<option value=\"{locale}\">{locale}</option>");
    }
    let _ = write!(
        out,
        "</select></label>\n\
         \x20 </div>\n\
         </header>\n\
         <main id=\"wallet-main\" class=\"ph-main\">\n\
         \x20 <h1 class=\"ph-w-heading\">{}</h1>\n\
         \x20 <p class=\"ph-w-subtitle\">PH-S4B-U06 · DataState · ValueWithSource · \
         OperatorKeystore / AgentKeystore · fee-split 50/30/20 · {}</p>\n\
         \x20 <div class=\"ph-w-grid\" data-wallet-grid>\n",
        screen_label("wallet"),
        ph_i18n::ui_text("en", "adapter.disconnected").unwrap_or("adapter: disconnected"),
    );
    for block in wallet_blocks() {
        let state = disconnected_state(block)?;
        let html = render_block(SCREEN_ID, block, &state, "en", catalog)?;
        let _ = writeln!(
            out,
            "    <div class=\"ph-block-slot\" data-block-slot=\"{}\" data-route-focus=\"false\">{html}</div>",
            block.id
        );
    }
    out.push_str(
        "  </div>\n\
         </main>\n\
         <footer class=\"ph-footer\">PH-S4B-U06 · stack-independent · U11 pending · \
         private keys never rendered (ADR-PH-0009) · PNG baselines: Planned (PH-S4B-S10)</footer>\n",
    );
    // Шаблоны всех состояний на всех локалях — единственный источник строк (ph_i18n).
    for locale in LOCALES {
        for state in STATE_IDS {
            for block in wallet_blocks() {
                let fixture = fixture_state(block, state)?;
                let html = render_block(SCREEN_ID, block, &fixture, locale, catalog)?;
                let _ = writeln!(
                    out,
                    "<template id=\"ph-tpl-{locale}-{}-{state}\">{html}</template>",
                    block.id
                );
            }
        }
    }
    let _ = writeln!(
        out,
        "<script>window.PH_WALLET_CATALOG = {};</script>",
        embedded_catalog(catalog)
    );
    let _ = writeln!(
        out,
        "<script>window.PH_WALLET_FIXTURES = {};</script>",
        embedded_fixtures()?
    );
    out.push_str(
        "<script src=\"wallet.js\"></script>\n\
         </body>\n\
         </html>\n",
    );
    Ok(out)
}

/// Витрина состояний экрана Wallet: 3 блока × 7 состояний в обеих темах.
pub fn overview_html(catalog: &Catalog) -> Result<String, Vec<String>> {
    let mut out = String::new();
    let theme_script = "(function () { var params = new URLSearchParams(location.search); \
        var forced = params.get('theme'); if (forced === 'dark' || forced === 'light') { \
        document.documentElement.setAttribute('data-theme', forced); \
        document.documentElement.style.colorScheme = forced; } })();";
    out.push_str(&html_head(
        "PayHorizon — Wallet states (PH-S4B-U06)",
        theme_script,
        "\n  <style>\n\
         \x20   * { box-sizing: border-box; }\n\
         \x20   body { margin: 0; padding: var(--ph-space-6); background: var(--ph-color-bg); color: var(--ph-color-text); font-family: var(--ph-font-family); font-size: var(--ph-font-size_md); }\n\
         \x20   h1 { font-size: var(--ph-font-size_xl); margin: 0 0 var(--ph-space-2); }\n\
         \x20   h2 { font-size: var(--ph-font-size_lg); margin: var(--ph-space-6) 0 var(--ph-space-3); }\n\
         \x20   .subtitle { color: var(--ph-color-text-muted); margin: 0 0 var(--ph-space-5); font-family: var(--ph-font-mono); font-size: var(--ph-font-size_xs); }\n\
         \x20   .toolbar { display: flex; flex-wrap: wrap; gap: var(--ph-space-2); margin-bottom: var(--ph-space-5); }\n\
         \x20   .catalog-grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(22rem, 1fr)); gap: var(--ph-space-4); }\n\
         \x20 </style>\n",
    ));
    out.push_str(
        "<body>\n\
         <h1>PayHorizon — Wallet states</h1>\n\
         <p class=\"subtitle\">PH-S4B-U06 · 3 блока × 7 состояний · манифест: \
         <code>docs/SPEC/ui-wallet-fixtures.json</code> · PNG-базлайны: Planned (PH-S4B-S10)</p>\n\
         <div class=\"toolbar\">\n\
         \x20 <button class=\"ph-btn\" type=\"button\" data-set-theme=\"dark\">dark</button>\n\
         \x20 <button class=\"ph-btn\" type=\"button\" data-set-theme=\"light\">light</button>\n\
         \x20 <a class=\"ph-btn\" href=\"wallet.html\">wallet.html</a>\n\
         </div>\n",
    );
    for state in STATE_IDS {
        let _ = writeln!(out, "<h2 data-catalog-state=\"{state}\">{state}</h2>");
        out.push_str("<div class=\"catalog-grid\" data-state-group=\"");
        out.push_str(state);
        out.push_str("\">\n");
        for block in wallet_blocks() {
            let fixture = fixture_state(block, state)?;
            let html = render_block(SCREEN_ID, block, &fixture, "en", catalog)?;
            out.push_str(&html);
            out.push('\n');
        }
        out.push_str("</div>\n");
    }
    out.push_str(
        "<script src=\"../theme/theme-provider.js\"></script>\n\
         <script>\n\
         \x20 (function () {\n\
         \x20   var buttons = document.querySelectorAll('[data-set-theme]');\n\
         \x20   for (var i = 0; i < buttons.length; i++) {\n\
         \x20     buttons[i].addEventListener('click', function () {\n\
         \x20       if (window.PHTheme) { window.PHTheme.setTheme(this.getAttribute('data-set-theme')); }\n\
         \x20     });\n\
         \x20   }\n\
         \x20 })();\n\
         </script>\n\
         </body>\n\
         </html>\n",
    );
    Ok(out)
}
