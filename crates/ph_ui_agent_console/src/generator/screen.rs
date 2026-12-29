//! Экран Agent console: CSS, ванильный JS, HTML экрана и витрина состояний.

use std::fmt::Write as _;

use ph_i18n::Catalog;
use ph_ui_states::render_block;

use crate::fixtures::{agent_console_blocks, disconnected_state, fixture_state};
use crate::generator::{embedded_catalog, embedded_fixtures, html_head};
use crate::{GENERATED_NOTICE, LOCALES, SCREEN_ID, STATE_IDS};

/// CSS экрана: только `var(--ph-*)` из tokens.toml v1 и states.css.
pub fn agent_console_css() -> String {
    "/* ".to_owned()
        + GENERATED_NOTICE
        + r##" — PH-S4B-U05; только токены из tools/design/tokens.css */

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
.ph-ac-row:focus-visible, .ph-ac-link:focus-visible, .ph-ac-phase:focus-visible {
  outline: var(--ph-component-chart-edge-width) solid var(--ph-color-component-button-focus-ring);
  outline-offset: var(--ph-space-1);
}

.ph-main { padding: var(--ph-space-5); }
.ph-ac-heading {
  margin: 0 0 var(--ph-space-2);
  font-size: var(--ph-font-size_xl);
  color: var(--ph-color-text);
}
.ph-ac-subtitle {
  margin: 0 0 var(--ph-space-5);
  font-family: var(--ph-font-mono);
  font-size: var(--ph-font-size_xs);
  color: var(--ph-color-text-muted);
}
.ph-ac-grid {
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
.ph-ac-list, .ph-ac-values {
  margin: var(--ph-space-3) 0 0;
  padding: 0;
  list-style: none;
  display: grid;
  gap: var(--ph-space-2);
}
.ph-ac-row {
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
.ph-ac-row[data-drilldown] { cursor: pointer; }
.ph-ac-row[data-drilldown]:hover { background: var(--ph-color-component-table-row-hover); }
.ph-ac-row[data-reject="true"] {
  border-color: var(--ph-color-component-badge-error-text);
  background: var(--ph-color-component-badge-error-bg);
}
.ph-ac-row[data-event-kind="timeout_return"] {
  border-color: var(--ph-color-warning);
}
.ph-ac-field {
  display: flex;
  flex-wrap: wrap;
  gap: var(--ph-space-2);
  align-items: baseline;
  padding: var(--ph-space-1) 0;
  font-family: var(--ph-font-mono);
  font-size: var(--ph-font-size_xs);
  color: var(--ph-color-text);
}
.ph-ac-field .ph-value-source { color: var(--ph-color-component-table-header-text); }
.ph-ac-lifecycle {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: var(--ph-space-2);
  margin: var(--ph-space-3) 0;
}
.ph-ac-phase {
  padding: var(--ph-space-1) var(--ph-space-2);
  border: var(--ph-component-table-border-width) solid var(--ph-color-component-table-border);
  border-radius: var(--ph-radius-sm);
  background: var(--ph-color-component-table-bg-alt);
  color: var(--ph-color-component-table-text);
  font-family: var(--ph-font-mono);
  font-size: var(--ph-font-size_xs);
}
.ph-ac-phase[data-active="true"] {
  border-color: var(--ph-color-component-chart-dag-edge-active);
  color: var(--ph-color-accent);
}
.ph-ac-phase[data-terminal="true"] {
  border-color: var(--ph-color-component-chart-dag-node);
}
.ph-ac-note {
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

/// Ванильный JS экрана Agent console: DataState, проверка provenance и подписи node_id,
/// ACP inspector, переиспользуемый DAG, escrow timeline, MCP playground, keyboard-first.
pub fn agent_console_js() -> String {
    "/* ".to_owned()
        + GENERATED_NOTICE
        + r##" — PH-S4B-U05; ванильный JS без выбора rendering-стека.
 * Honesty (AI-8): без подключённого window.__PH_AGENT_CONSOLE_ADAPTER__ ни один блок
 * не показывает значение; источник обязателен для каждого отображаемого поля.
 */"## + r##"
(function () {
  'use strict';

  var BLOCKS = ["acp-inspector", "delegation-graph", "escrow-timeline", "mcp-playground"];
  var STATES = ["loading", "empty", "partial", "error", "offline", "unavailable", "ready"];
  var LOCALES = ["en", "ru", "zh"];
  var PHASES = ["NEGOTIATED", "TASKED", "SETTLED", "REVOKED", "TIMEOUT"];
  var TERMINAL = ["SETTLED", "REVOKED", "TIMEOUT"];
  var MCP_TOOLS = [
    "get_balance", "get_nonce", "get_tx", "get_witness_proof",
    "get_anchor_status", "estimate_fee", "call_dna"
  ];
  var ROUTE_TARGETS = {
    "agent-console": [],
    session: ["acp-inspector"],
    graph: ["delegation-graph"],
    escrow: ["escrow-timeline", "delegation-graph"],
    round: ["escrow-timeline"],
    mcp: ["mcp-playground"]
  };

  var catalog = window.PH_AGENT_CONSOLE_CATALOG || {};
  var params = new URLSearchParams(location.search);
  var lang = LOCALES.indexOf(params.get('lang')) >= 0 ? params.get('lang') : 'en';
  var adapter = window.__PH_AGENT_CONSOLE_ADAPTER__ || null;
  var subscription = null;
  var focusBeforeRoute = null;
  var mcpSelection = { tool: MCP_TOOLS[0], args: '' };
  var timelineView = { zoom: 1 };
  var dagController = null;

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
    var extras = slot.querySelectorAll('[data-ac-extra]');
    for (var i = 0; i < extras.length; i++) { extras[i].remove(); }
    if (dagController && typeof dagController.destroy === 'function') {
      dagController.destroy();
      dagController = null;
    }
  }

  function appendValueList(slot, values) {
    if (!Array.isArray(values) || values.length === 0) { return; }
    var list = document.createElement('div');
    list.setAttribute('data-ac-extra', 'values');
    list.className = 'ph-ac-values';
    for (var i = 0; i < values.length; i++) {
      if (!provenanceValid(values[i])) { return; }
      list.appendChild(valueRow(values[i]));
    }
    slot.appendChild(list);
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
    if (section) { section.setAttribute('data-state', state); }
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
    p.setAttribute('data-ac-extra', 'note');
    p.className = 'ph-ac-note';
    p.textContent = message;
    slot.appendChild(p);
  }

  function tools(slot) {
    var bar = document.createElement('div');
    bar.setAttribute('data-ac-extra', 'tools');
    bar.className = 'ph-block-tools';
    slot.appendChild(bar);
    return bar;
  }

  function button(bar, label, onClick) {
    var btn = document.createElement('button');
    btn.type = 'button';
    btn.className = 'ph-btn';
    btn.textContent = label;
    btn.addEventListener('click', onClick);
    bar.appendChild(btn);
    return btn;
  }

  function filterSelect(bar, options, onChange, selected) {
    var label = document.createElement('label');
    label.className = 'ph-field';
    label.textContent = 'filter';
    var select = document.createElement('select');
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
    var previous = slot.querySelectorAll('[data-ac-extra="rows"]');
    for (var k = 0; k < previous.length; k++) { previous[k].remove(); }
    var list = document.createElement('ol');
    list.setAttribute('data-ac-extra', 'rows');
    list.className = 'ph-ac-list';
    for (var i = 0; i < rows.length; i++) {
      var row = rows[i];
      var li = document.createElement('li');
      li.className = 'ph-ac-row';
      li.setAttribute('tabindex', '0');
      if (row.kind) { li.setAttribute('data-event-kind', String(row.kind)); }
      if (row.reject) {
        li.setAttribute('data-reject', 'true');
        li.setAttribute('data-reject-code', String(row.reject.code || ''));
        li.setAttribute('data-reject-invariant', String(row.reject.invariant || ''));
      }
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

  function renderLifecycle(slot, phaseValue) {
    var wrap = document.createElement('div');
    wrap.setAttribute('data-ac-extra', 'lifecycle');
    wrap.className = 'ph-ac-lifecycle';
    var active = phaseValue && provenanceValid(phaseValue) ? String(phaseValue.value) : '';
    for (var i = 0; i < PHASES.length; i++) {
      var phase = document.createElement('span');
      phase.className = 'ph-ac-phase';
      phase.setAttribute('data-phase', PHASES[i]);
      phase.setAttribute('data-active', PHASES[i] === active ? 'true' : 'false');
      phase.setAttribute('data-terminal', TERMINAL.indexOf(PHASES[i]) >= 0 ? 'true' : 'false');
      phase.textContent = PHASES[i];
      wrap.appendChild(phase);
    }
    slot.appendChild(wrap);
    if (phaseValue && provenanceValid(phaseValue)) {
      var line = document.createElement('div');
      line.setAttribute('data-ac-extra', 'phase-provenance');
      line.className = 'ph-ac-field';
      line.appendChild(valueRow(phaseValue));
      slot.appendChild(line);
    }
  }

  function renderAcpInspector(slot, payload) {
    if (payload.phase) { renderLifecycle(slot, payload.phase); }
    var events = Array.isArray(payload.events) ? payload.events : [];
    var bar = tools(slot);
    filterSelect(bar, ['all', 'NEGOTIATED', 'TASKED', 'SETTLED', 'REVOKED', 'TIMEOUT', 'REJECT'],
      function (value) {
        var filtered = value === 'all'
          ? events
          : events.filter(function (event) {
            if (value === 'REJECT') { return !!event.reject || event.kind === 'REJECT'; }
            return event.to === value || event.from === value;
          });
        renderAcpRows(slot, filtered);
      });
    renderAcpRows(slot, events);
    if (Array.isArray(payload.unavailable_fields) && payload.unavailable_fields.length > 0) {
      note(slot, labels().__partial + ': ' + payload.unavailable_fields.join('; '));
    }
  }

  function renderAcpRows(slot, events) {
    var rows = [];
    for (var i = 0; i < events.length; i++) {
      var event = events[i];
      if (!provenanceValid(event.txid)) { continue; }
      var fields = [
        { value: event.kind || 'REJECT', source: event.txid },
        { value: event.txid.value, source: event.txid }
      ];
      if (event.from && event.to) {
        fields.push({ value: event.from + ' -> ' + event.to, source: event.txid });
      }
      if (event.round && provenanceValid(event.round)) {
        fields.push({ value: 'round ' + event.round.value, source: event.round });
      }
      // Typed reject — событие протокола (AI-5), НЕ ошибка интерфейса.
      if (event.reject) {
        fields.push({
          value: 'REJECT ' + event.reject.code + ' / ' + event.reject.invariant,
          source: provenanceValid(event.reject.txid) ? event.reject.txid : event.txid
        });
      }
      rows.push({ kind: event.reject ? 'reject' : event.kind, reject: event.reject, fields: fields });
    }
    renderRows(slot, rows, '');
  }

  function renderDelegationGraph(slot, payload) {
    if (!window.PHDelegationDag || !Array.isArray(payload.nodes) || !Array.isArray(payload.edges)) {
      note(slot, labels().__unavailable || 'unavailable');
      return;
    }
    var container = document.createElement('div');
    container.setAttribute('data-ac-extra', 'dag');
    slot.appendChild(container);
    dagController = window.PHDelegationDag.create(container, {
      text: labels(),
      onDrilldown: function (edge, agentId) {
        var txid = String(edge.escrow_txid.value);
        location.hash = '#/agent-console/escrow/' + encodeURIComponent(txid);
        note(slot, 'escrow_txid: ' + txid + ' | ' + edge.escrow_txid.source.ref + ' | ' + agentId);
      }
    });
    dagController.render(payload);
  }

  function renderEscrowTimeline(slot, payload) {
    var events = Array.isArray(payload.events) ? payload.events : [];
    var bar = tools(slot);
    var agents = ['all'];
    for (var i = 0; i < events.length; i++) {
      if (!provenanceValid(events[i].agent)) { continue; }
      var agent = String(events[i].agent.value);
      if (agents.indexOf(agent) < 0) { agents.push(agent); }
    }
    filterSelect(bar, agents, function (value) {
      var filtered = value === 'all'
        ? events
        : events.filter(function (event) { return String(event.agent.value) === value; });
      renderEscrowRows(slot, filtered);
    });
    button(bar, '-', function () { timelineView.zoom = Math.max(0.5, timelineView.zoom / 1.2); renderEscrowRows(slot, events); });
    button(bar, '+', function () { timelineView.zoom = Math.min(2, timelineView.zoom * 1.2); renderEscrowRows(slot, events); });
    button(bar, '0', function () { timelineView.zoom = 1; renderEscrowRows(slot, events); });
    renderEscrowRows(slot, events);
    if (Array.isArray(payload.unavailable_hops) && payload.unavailable_hops.length > 0) {
      note(slot, labels().__partial + ': ' + payload.unavailable_hops.join('; '));
    }
  }

  function renderEscrowRows(slot, events) {
    var rows = [];
    for (var i = 0; i < events.length; i++) {
      var event = events[i];
      if (!provenanceValid(event.txid)) { continue; }
      var fields = [
        { value: event.kind, source: event.txid },
        { value: event.txid.value, source: event.txid }
      ];
      if (provenanceValid(event.agent)) { fields.push(event.agent); }
      if (provenanceValid(event.committee_n)) { fields.push(event.committee_n); }
      if (event.round && provenanceValid(event.round)) {
        fields.push({ value: 'beacon round ' + event.round.value, source: event.round });
      }
      if (event.witness_round && provenanceValid(event.witness_round)) {
        fields.push(event.witness_round);
      }
      rows.push({ kind: event.kind, fields: fields });
    }
    renderRows(slot, rows, '');
  }

  function mcpVerified(payload) {
    if (!payload || !payload.signature || payload.signature.verified !== true) { return false; }
    if (!provenanceValid(payload.signature.node_id) || !provenanceValid(payload.node_id)) { return false; }
    if (String(payload.signature.node_id.value) !== String(payload.node_id.value)) { return false; }
    return Array.isArray(payload.values) && payload.values.length > 0 && payload.values.every(provenanceValid);
  }

  function renderMcpPlayground(slot, payload) {
    if (!mcpVerified(payload)) {
      applyState('mcp-playground', 'unavailable', null);
      return;
    }
    var bar = tools(slot);
    filterSelect(bar, MCP_TOOLS, function (value) { mcpSelection.tool = value; }, mcpSelection.tool);
    var argsLabel = document.createElement('label');
    argsLabel.className = 'ph-field';
    argsLabel.textContent = 'args';
    var input = document.createElement('input');
    input.type = 'text';
    input.value = mcpSelection.args;
    input.setAttribute('aria-label', 'MCP tool arguments');
    input.addEventListener('input', function () { mcpSelection.args = input.value; });
    argsLabel.appendChild(input);
    bar.appendChild(argsLabel);
    button(bar, 'call', function () {
      if (!adapter || typeof adapter.mcp_call !== 'function') {
        applyState('mcp-playground', 'unavailable', null);
        return;
      }
      applyState('mcp-playground', 'loading', null);
      try {
        var response = adapter.mcp_call(mcpSelection.tool, mcpSelection.args);
        applyState('mcp-playground',
          response && response.state ? response.state : 'unavailable', response);
      } catch (error) {
        applyState('mcp-playground', 'error', null);
      }
    });
    var signature = document.createElement('div');
    signature.setAttribute('data-ac-extra', 'mcp-signature');
    signature.className = 'ph-ac-field';
    signature.setAttribute('data-signature-verified', 'true');
    signature.appendChild(valueRow(payload.signature.node_id));
    slot.appendChild(signature);
    if (Array.isArray(payload.unavailable_fields) && payload.unavailable_fields.length > 0) {
      note(slot, labels().__partial + ': ' + payload.unavailable_fields.join('; '));
    }
  }

  function renderDomainView(blockId, slot, payload) {
    if (blockId === 'acp-inspector') { renderAcpInspector(slot, payload); return; }
    if (blockId === 'delegation-graph') { renderDelegationGraph(slot, payload); return; }
    if (blockId === 'escrow-timeline') { renderEscrowTimeline(slot, payload); return; }
    if (blockId === 'mcp-playground') { renderMcpPlayground(slot, payload); }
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
        var fixtures = window.PH_AGENT_CONSOLE_FIXTURES || {};
        applyState(blockId, overrides[blockId], fixtures[blockId + ':' + overrides[blockId]] || null);
        continue;
      }
      if (!adapter || typeof adapter[blockId] !== 'function') {
        applyState(blockId, 'unavailable', null);
        continue;
      }
      var payload = null;
      try {
        if (blockId === 'acp-inspector') {
          payload = adapter.acp_inspector(query.route === 'session' ? query.value : '');
        } else if (blockId === 'delegation-graph') {
          payload = adapter.delegation_graph(query.route === 'graph' ? query.value : '');
        } else if (blockId === 'escrow-timeline') {
          payload = adapter.escrow_timeline(
            (query.route === 'escrow' || query.route === 'round') ? query.value : '');
        } else if (blockId === 'mcp-playground') {
          payload = adapter.mcp_playground(query.route === 'mcp' ? query.value : mcpSelection.tool, mcpSelection.args);
          if (!mcpVerified(payload)) { payload = null; }
        }
      } catch (error) {
        applyState(blockId, 'error', null);
        continue;
      }
      applyState(blockId, payload && payload.state ? payload.state : 'unavailable', payload);
    }
  }

  function parseRoute() {
    var hash = location.hash || '#/agent-console';
    var parts = hash.replace(/^#\/?agent-console\/?/, '').split('/');
    var route = parts[0] && ROUTE_TARGETS[parts[0]] ? parts[0] : 'agent-console';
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
    } else {
      var selectedNode = document.querySelector('.ph-dag-node[data-selected="true"]');
      if (selectedNode && typeof selectedNode.focus === 'function') { selectedNode.focus(); }
    }
  }

  function bindSubscriptions() {
    if (!adapter || typeof adapter.subscribe !== 'function') { return; }
    try {
      subscription = adapter.subscribe(['finalized', 'witness_round'], function (event) {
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
  window.PHAgentConsole = {
    refresh: refresh,
    applyState: applyState,
    route: parseRoute,
    setAdapter: function (next) { adapter = next; bindSubscriptions(); refresh(); }
  };
})();
"##
}

/// Экран Agent console: доступная разметка, все 4 блока в `unavailable`,
/// шаблоны 3 локалей × 7 состояний из единого i18n-контура.
pub fn screen_html(catalog: &Catalog) -> Result<String, Vec<String>> {
    let mut out = String::new();
    let theme_script = "(function () { var params = new URLSearchParams(location.search); \
        var theme = params.get('theme'); if (theme === 'dark' || theme === 'light') { \
        document.documentElement.setAttribute('data-theme', theme); \
        document.documentElement.style.colorScheme = theme; } })();";
    out.push_str(&html_head(
        "PayHorizon — Agent console (PH-S4B-U05)",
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
        "<body data-screen=\"agent-console\" data-route=\"agent-console\" data-adapter=\"disconnected\">\n\
         <a class=\"ph-skip-link\" href=\"#agent-console-main\">{}</a>\n\
         <header class=\"ph-header\">\n\
         \x20 <nav class=\"ph-nav\" aria-label=\"{}\">\n\
         \x20   <span class=\"ph-nav-brand\">PayHorizon</span>\n\
         \x20   <span class=\"ph-nav-screen\" data-screen-unavailable=\"explorer\">{}</span>\n\
         \x20   <a href=\"#/agent-console\" data-route-link=\"agent-console\" aria-current=\"page\">{}</a>\n\
         \x20   <span class=\"ph-nav-screen\" data-screen-unavailable=\"wallet\">{}</span>\n\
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
         <main id=\"agent-console-main\" class=\"ph-main\">\n\
         \x20 <h1 class=\"ph-ac-heading\">{}</h1>\n\
         \x20 <p class=\"ph-ac-subtitle\">PH-S4B-U05 · DataState · ValueWithSource · \
         ACP lifecycle · A2A DAG · escrow timeline · MCP playground · {}</p>\n\
         \x20 <div class=\"ph-ac-grid\" data-agent-console-grid>\n",
        screen_label("agent-console"),
        ph_i18n::ui_text("en", "adapter.disconnected").unwrap_or("adapter: disconnected"),
    );
    for block in agent_console_blocks() {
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
         <footer class=\"ph-footer\">PH-S4B-U05 · stack-independent · U11/U12 pending · \
         PNG baselines: Planned (PH-S4B-S10)</footer>\n",
    );
    // Шаблоны всех состояний на всех локалях — единственный источник строк (ph_i18n).
    for locale in LOCALES {
        for state in STATE_IDS {
            for block in agent_console_blocks() {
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
        "<script>window.PH_AGENT_CONSOLE_CATALOG = {};</script>",
        embedded_catalog(catalog)
    );
    let _ = writeln!(
        out,
        "<script>window.PH_AGENT_CONSOLE_FIXTURES = {};</script>",
        embedded_fixtures()?
    );
    out.push_str(
        "<script src=\"dag.js\"></script>\n\
         <script src=\"agent-console.js\"></script>\n\
         </body>\n\
         </html>\n",
    );
    Ok(out)
}

/// Витрина состояний экрана Agent console: 4 блока × 7 состояний в обеих темах.
pub fn overview_html(catalog: &Catalog) -> Result<String, Vec<String>> {
    let mut out = String::new();
    let theme_script = "(function () { var params = new URLSearchParams(location.search); \
        var forced = params.get('theme'); if (forced === 'dark' || forced === 'light') { \
        document.documentElement.setAttribute('data-theme', forced); \
        document.documentElement.style.colorScheme = forced; } })();";
    out.push_str(&html_head(
        "PayHorizon — Agent console states (PH-S4B-U05)",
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
         <h1>PayHorizon — Agent console states</h1>\n\
         <p class=\"subtitle\">PH-S4B-U05 · 4 блока × 7 состояний · манифест: \
         <code>docs/SPEC/ui-agent-console-fixtures.json</code> · PNG-базлайны: Planned (PH-S4B-S10)</p>\n\
         <div class=\"toolbar\">\n\
         \x20 <button class=\"ph-btn\" type=\"button\" data-set-theme=\"dark\">dark</button>\n\
         \x20 <button class=\"ph-btn\" type=\"button\" data-set-theme=\"light\">light</button>\n\
         \x20 <a class=\"ph-btn\" href=\"agent-console.html\">agent-console.html</a>\n\
         </div>\n",
    );
    for state in STATE_IDS {
        let _ = writeln!(out, "<h2 data-catalog-state=\"{state}\">{state}</h2>");
        out.push_str("<div class=\"catalog-grid\" data-state-group=\"");
        out.push_str(state);
        out.push_str("\">\n");
        for block in agent_console_blocks() {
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
         \x20       PHTheme.setTheme(this.getAttribute('data-set-theme'));\n\
         \x20     });\n\
         \x20   }\n\
         \x20 })();\n\
         </script>\n\
         </body>\n\
         </html>\n",
    );
    Ok(out)
}
