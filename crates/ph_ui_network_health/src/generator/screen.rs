//! Экран Network health: CSS, ванильный JS, HTML экрана и витрина состояний.

use std::fmt::Write as _;

use ph_i18n::Catalog;
use ph_ui_states::render_block;

use crate::fixtures::{disconnected_state, fixture_state, network_health_blocks};
use crate::generator::{embedded_catalog, embedded_fixtures, html_head};
use crate::{GENERATED_NOTICE, LOCALES, SCREEN_ID, STATE_IDS};

/// CSS экрана: только `var(--ph-*)` из tokens.toml v1 и states.css.
/// Цвета графиков и длительности/easing движения берутся из токенов v1.
pub fn network_health_css() -> String {
    "/* ".to_owned()
        + GENERATED_NOTICE
        + r##" — PH-S4B-U07; токены v1 из tools/design/tokens.css */"##
        + r##"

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
.ph-btn {
  height: var(--ph-component-button-height);
  padding: 0 var(--ph-component-button-padding-x);
  border: var(--ph-component-button-border-width) solid var(--ph-color-component-button-border);
  border-radius: var(--ph-component-button-radius);
  background: var(--ph-color-component-button-bg);
  color: var(--ph-color-component-button-text);
  font-family: var(--ph-font-mono);
  font-size: var(--ph-font-size_xs);
  cursor: pointer;
  transition: background-color var(--ph-duration-fast) var(--ph-easing-standard);
}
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
.ph-h-bar-row:focus-visible, .ph-h-table-row:focus-visible {
  outline: var(--ph-component-chart-edge-width) solid var(--ph-color-component-button-focus-ring);
  outline-offset: var(--ph-space-1);
}

.ph-main { padding: var(--ph-space-5); }
.ph-h-heading {
  margin: 0 0 var(--ph-space-2);
  font-size: var(--ph-font-size_xl);
  color: var(--ph-color-text);
}
.ph-h-subtitle {
  margin: 0 0 var(--ph-space-5);
  font-family: var(--ph-font-mono);
  font-size: var(--ph-font-size_xs);
  color: var(--ph-color-text-muted);
}
.ph-h-grid {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(26rem, 1fr));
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
.ph-h-values {
  margin: var(--ph-space-3) 0 0;
  padding: 0;
  display: grid;
  gap: var(--ph-space-2);
}
.ph-h-panel {
  display: grid;
  gap: var(--ph-space-3);
  margin-top: var(--ph-space-3);
}
.ph-h-chart {
  display: grid;
  gap: var(--ph-component-chart-bar-gap);
  padding: var(--ph-space-3);
  border: var(--ph-component-table-border-width) solid var(--ph-color-component-chart-grid);
  border-radius: var(--ph-radius-sm);
  background: var(--ph-color-component-table-bg);
  transition: opacity var(--ph-duration-normal) var(--ph-easing-dag);
}
.ph-h-panel[data-table-focus="true"] .ph-h-chart { display: none; }
.ph-h-bar-row {
  display: grid;
  grid-template-columns: minmax(4rem, 9rem) 1fr auto;
  align-items: center;
  gap: var(--ph-space-2);
  font-family: var(--ph-font-mono);
  font-size: var(--ph-font-size_xs);
  color: var(--ph-color-component-chart-axis-text);
}
.ph-h-bar-row[data-drilldown] { cursor: pointer; }
.ph-h-bar-row:hover .ph-h-bar { opacity: 0.85; }
.ph-h-bar-track {
  position: relative;
  min-height: var(--ph-space-4);
  border-bottom: var(--ph-component-table-border-width) solid var(--ph-color-component-chart-grid);
}
.ph-h-bar {
  height: var(--ph-space-3);
  background: var(--ph-color-component-chart-bar);
  transition: width var(--ph-duration-normal) var(--ph-easing-dag);
}
.ph-h-bar-row[data-alert="true"] .ph-h-bar {
  background: var(--ph-color-component-chart-bar-threshold);
}
.ph-h-bar-threshold {
  position: absolute;
  top: 0;
  bottom: 0;
  width: var(--ph-component-chart-line-width);
  border-left: var(--ph-component-chart-line-width) dashed var(--ph-color-component-chart-bar-threshold);
}
.ph-h-bar-value { color: var(--ph-color-text); white-space: nowrap; }
.ph-h-line {
  display: block;
  width: 100%;
  height: auto;
  border-bottom: var(--ph-component-table-border-width) solid var(--ph-color-component-chart-grid);
}
.ph-h-line-grid { stroke: var(--ph-color-component-chart-grid); stroke-width: var(--ph-component-chart-edge-width); }
.ph-h-line-series {
  fill: none;
  stroke: var(--ph-color-component-chart-line);
  stroke-width: var(--ph-component-chart-line-width);
  transition: opacity var(--ph-duration-slow) var(--ph-easing-dag);
}
.ph-h-line-alt {
  fill: none;
  stroke: var(--ph-color-component-chart-line-alt);
  stroke-width: var(--ph-component-chart-line-width);
}
.ph-h-line-target {
  stroke: var(--ph-color-component-chart-bar-threshold);
  stroke-width: var(--ph-component-chart-line-width);
  stroke-dasharray: 6 4;
}
.ph-h-threshold-note, .ph-h-note {
  margin: 0;
  font-family: var(--ph-font-mono);
  font-size: var(--ph-font-size_xs);
  color: var(--ph-color-text-muted);
}
.ph-h-table-wrap { overflow-x: auto; }
.ph-h-table {
  width: 100%;
  border-collapse: collapse;
  font-family: var(--ph-font-mono);
  font-size: var(--ph-font-size_xs);
  color: var(--ph-color-component-table-text);
}
.ph-h-table caption {
  text-align: left;
  padding: var(--ph-space-1) 0;
  font-weight: var(--ph-font-weight_bold);
  color: var(--ph-color-component-table-header-text);
}
.ph-h-table th, .ph-h-table td {
  padding: var(--ph-space-1) var(--ph-space-2);
  border: var(--ph-component-table-border-width) solid var(--ph-color-component-table-border);
  text-align: left;
}
.ph-h-table thead { background: var(--ph-color-component-table-bg-alt); color: var(--ph-color-component-table-header-text); }
.ph-h-table tbody tr:nth-child(even) { background: var(--ph-color-component-table-bg-alt); }
.ph-h-table tbody tr[data-alert="true"] { background: var(--ph-color-component-badge-error-bg); }
.ph-h-table-row[data-drilldown] { cursor: pointer; }
.ph-footer {
  padding: var(--ph-space-4) var(--ph-space-5);
  border-top: var(--ph-component-table-border-width) solid var(--ph-color-border);
  font-family: var(--ph-font-mono);
  font-size: var(--ph-font-size_xs);
  color: var(--ph-color-text-muted);
}
@media (prefers-reduced-motion: reduce) {
  .ph-h-bar, .ph-h-line-series, .ph-h-chart, .ph-btn { transition: none; }
}
"##
}

/// Ванильный JS экрана Network health: DataState, provenance Prometheus (`proposal`),
/// четыре диаграммы с пороговыми линиями и табличной альтернативой каждой диаграммы.
pub fn network_health_js() -> String {
    "/* ".to_owned()
        + GENERATED_NOTICE
        + r##" — PH-S4B-U07; ванильный JS без выбора rendering-стека.
 * Honesty (AI-8): без подключённого window.__PH_NETWORK_HEALTH_ADAPTER__ ни один блок
 * не показывает значение; каждое значение требует source.kind = prometheus_metric,
 * непустого source.ref и явного флага proposal. Недоступный мониторинг — UnavailableBadge,
 * не «0» / «100%» / «0 секунд». Пороги из ARCHITECT §6/§7/§10 — дизайн-границы, не данные.
 * Доступность: у каждой диаграммы табличная альтернатива с <caption> и <th scope="col">.
 */"## + r##"
(function () {
  'use strict';

  var BLOCKS = ["vrf-histograms", "first-attempt-threshold", "anchor-lag", "slot-concentration-16"];
  var STATES = ["loading", "empty", "partial", "error", "offline", "unavailable", "ready"];
  var LOCALES = ["en", "ru", "zh"];
  // Дизайн-пороги из ARCHITECT §6/§7/§10; не являются измеренными значениями.
  var THRESHOLDS = {
    hostile_percent: 25,
    first_attempt_target_percent: 99,
    anchor_lag_seconds: 600,
    anchor_skip_alert: 2
  };
  var ROUTE_TARGETS = {
    'network-health': [],
    vrf: ["vrf-histograms"],
    threshold: ["first-attempt-threshold"],
    'anchor-lag': ["anchor-lag"],
    '16': ["slot-concentration-16"]
  };

  var catalog = window.PH_NETWORK_HEALTH_CATALOG || {};
  var params = new URLSearchParams(location.search);
  var lang = LOCALES.indexOf(params.get('lang')) >= 0 ? params.get('lang') : 'en';
  var adapter = window.__PH_NETWORK_HEALTH_ADAPTER__ || null;
  var focusBeforeRoute = null;
  var view = { epoch: '', network: 'all', prefix16: '', sortDesc: true, tableFocus: false };

  function text(key) {
    var locale = catalog[lang] || {};
    return locale[key] || key;
  }
  function labels() {
    return catalog[lang] || {};
  }
  function provenanceValid(value) {
    return !!value && value.value !== undefined && value.value !== null
      && !!value.source && value.source.kind === 'prometheus_metric'
      && typeof value.source.ref === 'string' && value.source.ref.trim().length > 0
      && typeof value.source.proposal === 'boolean';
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
    var extras = slot.querySelectorAll('[data-h-extra]');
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
    source.textContent = labels().__source + ': ' + value.source.ref
      + (value.source.proposal ? ' (proposal)' : '');
    row.appendChild(textEl);
    row.appendChild(source);
    return row;
  }

  function appendValueList(slot, values) {
    if (!Array.isArray(values) || values.length === 0) { return; }
    var list = document.createElement('div');
    list.setAttribute('data-h-extra', 'values');
    list.className = 'ph-h-values';
    for (var i = 0; i < values.length; i++) {
      if (!provenanceValid(values[i])) { return false; }
      list.appendChild(valueRow(values[i]));
    }
    slot.appendChild(list);
    return true;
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
      if (state === 'ready') { renderDomainView(blockId, slot, statePayload); }
      if (Array.isArray(statePayload.unavailable_entries) && statePayload.unavailable_entries.length > 0) {
        note(slot, labels().__partial + ': ' + statePayload.unavailable_entries.join('; '));
      }
    }
  }

  function note(slot, message) {
    var p = document.createElement('p');
    p.setAttribute('data-h-extra', 'note');
    p.className = 'ph-h-note';
    p.textContent = message;
    slot.appendChild(p);
  }

  function tools(slot) {
    var bar = document.createElement('div');
    bar.setAttribute('data-h-extra', 'tools');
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

  function textInput(bar, value, onChange, ariaLabel) {
    var label = document.createElement('label');
    label.className = 'ph-field';
    label.textContent = ariaLabel || 'filter';
    var input = document.createElement('input');
    input.type = 'text';
    input.value = value;
    input.setAttribute('aria-label', ariaLabel || 'filter');
    input.addEventListener('change', function () { onChange(input.value); });
    label.appendChild(input);
    bar.appendChild(label);
    return input;
  }

  function addToggle(bar, panel) {
    var btn = button(bar, 'table_alternative', function () {
      view.tableFocus = !view.tableFocus;
      panel.setAttribute('data-table-focus', view.tableFocus ? 'true' : 'false');
      btn.setAttribute('aria-expanded', view.tableFocus ? 'true' : 'false');
    }, { 'data-action': 'toggle-table', 'aria-expanded': view.tableFocus ? 'true' : 'false' });
    return btn;
  }

  function panel(slot, blockId, tableId, caption, columns, thresholdText, thresholdAttr) {
    var wrap = document.createElement('div');
    wrap.setAttribute('data-h-extra', 'panel');
    wrap.setAttribute('data-table-focus', 'false');
    wrap.className = 'ph-h-panel';

    var chart = document.createElement('div');
    chart.className = 'ph-h-chart';
    chart.setAttribute('role', 'img');
    chart.setAttribute('aria-label', caption);
    chart.setAttribute('aria-describedby', tableId);
    chart.setAttribute('data-chart', blockId);
    if (thresholdAttr) {
      for (var key in thresholdAttr) {
        if (Object.prototype.hasOwnProperty.call(thresholdAttr, key)) {
          chart.setAttribute(key, String(thresholdAttr[key]));
        }
      }
    }
    wrap.appendChild(chart);

    if (thresholdText) {
      var threshold = document.createElement('p');
      threshold.className = 'ph-h-threshold-note';
      threshold.setAttribute('data-h-extra', 'threshold');
      threshold.textContent = thresholdText;
      wrap.appendChild(threshold);
    }

    var tableWrap = document.createElement('div');
    tableWrap.className = 'ph-h-table-wrap';
    tableWrap.setAttribute('data-h-extra', 'table-wrap');
    var table = document.createElement('table');
    table.className = 'ph-h-table';
    table.id = tableId;
    table.setAttribute('data-h-extra', 'table-alternative');
    var captionEl = document.createElement('caption');
    captionEl.textContent = caption;
    table.appendChild(captionEl);
    var thead = document.createElement('thead');
    var headRow = document.createElement('tr');
    for (var i = 0; i < columns.length; i++) {
      var th = document.createElement('th');
      th.setAttribute('scope', 'col');
      th.textContent = columns[i];
      headRow.appendChild(th);
    }
    thead.appendChild(headRow);
    table.appendChild(thead);
    var tbody = document.createElement('tbody');
    table.appendChild(tbody);
    tableWrap.appendChild(table);
    wrap.appendChild(tableWrap);
    slot.appendChild(wrap);
    return { chart: chart, tbody: tbody, panel: wrap };
  }

  function tableRow(tbody, cells, alert) {
    var tr = document.createElement('tr');
    if (alert) { tr.setAttribute('data-alert', 'true'); }
    for (var i = 0; i < cells.length; i++) {
      var td = document.createElement('td');
      td.textContent = String(cells[i]);
      tr.appendChild(td);
    }
    tbody.appendChild(tr);
    return tr;
  }

  function numeric(value) {
    var parsed = Number(value);
    return isFinite(parsed) ? parsed : 0;
  }
  function pctWidth(value, max) {
    var ratio = max > 0 ? numeric(value) / max : 0;
    if (ratio < 0) { ratio = 0; }
    if (ratio > 1) { ratio = 1; }
    return (ratio * 100).toFixed(2) + '%';
  }

  function barRow(chart, label, value, max, thresholdPercent, alert, sourceRef, drilldown) {
    var row = document.createElement('div');
    row.className = 'ph-h-bar-row';
    row.setAttribute('data-alert', alert ? 'true' : 'false');
    row.setAttribute('data-source-ref', sourceRef);
    row.setAttribute('tabindex', '0');
    if (drilldown) { row.setAttribute('data-drilldown', drilldown); }
    var name = document.createElement('span');
    name.className = 'ph-h-bar-label';
    name.textContent = label;
    var track = document.createElement('div');
    track.className = 'ph-h-bar-track';
    var bar = document.createElement('div');
    bar.className = 'ph-h-bar';
    bar.style.width = pctWidth(value, max);
    track.appendChild(bar);
    if (thresholdPercent !== null && thresholdPercent !== undefined) {
      var line = document.createElement('span');
      line.className = 'ph-h-bar-threshold';
      line.style.left = pctWidth(thresholdPercent, max);
      line.setAttribute('data-threshold', String(thresholdPercent));
      track.appendChild(line);
    }
    var val = document.createElement('span');
    val.className = 'ph-h-bar-value';
    val.textContent = String(value);
    row.appendChild(name);
    row.appendChild(track);
    row.appendChild(val);
    if (drilldown) {
      var go = function () { location.hash = drilldown; };
      row.addEventListener('click', go);
      row.addEventListener('keydown', function (event) {
        if (event.key === 'Enter' || event.key === ' ') { event.preventDefault(); go(); }
      });
    }
    chart.appendChild(row);
    return row;
  }

  function renderLine(points, targetPercent, sourceRef) {
    var svg = document.createElementNS('http://www.w3.org/2000/svg', 'svg');
    svg.setAttribute('class', 'ph-h-line');
    svg.setAttribute('viewBox', '0 0 600 160');
    svg.setAttribute('aria-hidden', 'true');
    svg.setAttribute('data-source-ref', sourceRef);
    var grid = document.createElementNS('http://www.w3.org/2000/svg', 'line');
    grid.setAttribute('class', 'ph-h-line-grid');
    grid.setAttribute('x1', '0'); grid.setAttribute('x2', '600');
    grid.setAttribute('y1', '156'); grid.setAttribute('y2', '156');
    svg.appendChild(grid);
    var target = document.createElementNS('http://www.w3.org/2000/svg', 'line');
    target.setAttribute('class', 'ph-h-line-target');
    target.setAttribute('data-target', String(targetPercent));
    var yTarget = 156 - (Math.min(targetPercent, 100) / 100) * 150;
    target.setAttribute('x1', '0'); target.setAttribute('x2', '600');
    target.setAttribute('y1', yTarget.toFixed(2)); target.setAttribute('y2', yTarget.toFixed(2));
    svg.appendChild(target);
    if (points.length > 0) {
      var coords = [];
      for (var i = 0; i < points.length; i++) {
        var x = points.length === 1 ? 300 : (i / (points.length - 1)) * 600;
        var p = Math.max(0, Math.min(100, numeric(points[i])));
        coords.push(x.toFixed(2) + ',' + (156 - (p / 100) * 150).toFixed(2));
      }
      var line = document.createElementNS('http://www.w3.org/2000/svg', 'polyline');
      line.setAttribute('class', points.length > 1 ? 'ph-h-line-series' : 'ph-h-line-alt');
      line.setAttribute('points', coords.join(' '));
      svg.appendChild(line);
    }
    return svg;
  }

  function renderVrf(slot, payload) {
    var bar = tools(slot);
    textInput(bar, view.epoch, function (value) { view.epoch = value; refresh(); }, 'epoch');
    button(bar, labels().__refresh || 'refresh', function () { refresh(); }, { 'data-action': 'refresh-vrf' });
    var bins = Array.isArray(payload.bins) ? payload.bins : [];
    var caption = text('network-health.vrf-histograms.title.default') + ' (alert > ' + THRESHOLDS.hostile_percent + '%)';
    var viewPanel = panel(slot, 'vrf-histograms', 'ph-table-vrf', caption,
      ['node', 'hostile %', 'alert', 'source (prometheus_metric, proposal)'],
      'alert boundary: > ' + THRESHOLDS.hostile_percent + '% hostile slots per epoch (ARCHITECT §7)',
      { 'data-alert-threshold': THRESHOLDS.hostile_percent });
    addToggle(bar, viewPanel.panel);
    for (var i = 0; i < bins.length; i++) {
      var bin = bins[i];
      if (!provenanceValid(bin.node) || !provenanceValid(bin.hostile_percent)) { continue; }
      var percent = numeric(bin.hostile_percent.value);
      var alert = percent > THRESHOLDS.hostile_percent;
      barRow(viewPanel.chart, String(bin.node.value), percent, 100,
        THRESHOLDS.hostile_percent, alert, bin.hostile_percent.source.ref, '');
      tableRow(viewPanel.tbody, [
        String(bin.node.value),
        String(percent),
        alert ? 'alert' : 'normal',
        bin.hostile_percent.source.ref + ' (proposal)'
      ], alert);
    }
  }

  function renderFirstAttempt(slot, payload) {
    var bar = tools(slot);
    textInput(bar, view.epoch, function (value) { view.epoch = value; refresh(); }, 'epoch');
    button(bar, labels().__refresh || 'refresh', function () { refresh(); }, { 'data-action': 'refresh-threshold' });
    var series = Array.isArray(payload.series) ? payload.series : [];
    var caption = text('network-health.first-attempt-threshold.title.default') + ' (target > ' + THRESHOLDS.first_attempt_target_percent + '%)';
    var viewPanel = panel(slot, 'first-attempt-threshold', 'ph-table-first-attempt', caption,
      ['epoch', 'ratio %', 'target', 'source (prometheus_metric, proposal)'],
      'target line: > ' + THRESHOLDS.first_attempt_target_percent + '% rounds on first attempt (ARCHITECT §10)',
      { 'data-target-percent': THRESHOLDS.first_attempt_target_percent });
    addToggle(bar, viewPanel.panel);
    var ratios = [];
    for (var i = 0; i < series.length; i++) {
      var sample = series[i];
      if (!provenanceValid(sample.epoch) || !provenanceValid(sample.ratio_percent)) { continue; }
      ratios.push(numeric(sample.ratio_percent.value));
      var alert = numeric(sample.ratio_percent.value) <= THRESHOLDS.first_attempt_target_percent;
      tableRow(viewPanel.tbody, [
        String(sample.epoch.value),
        String(sample.ratio_percent.value),
        '> ' + THRESHOLDS.first_attempt_target_percent + '%',
        sample.ratio_percent.source.ref + ' (proposal)'
      ], alert);
    }
    if (ratios.length > 0) {
      var sourceRef = series[0].ratio_percent.source.ref;
      var svg = renderLine(ratios, THRESHOLDS.first_attempt_target_percent, sourceRef);
      viewPanel.chart.appendChild(svg);
      for (var j = 0; j < ratios.length; j++) {
        var item = document.createElement('span');
        item.className = 'ph-h-bar-value';
        item.setAttribute('data-source-ref', sourceRef);
        item.textContent = String(ratios[j]);
        viewPanel.chart.appendChild(item);
      }
    }
  }

  function renderAnchorLag(slot, payload) {
    var bar = tools(slot);
    filterSelect(bar, ['all', 'BTC', 'ETH'], function (value) {
      view.network = value; refresh();
    }, view.network, 'network');
    button(bar, labels().__refresh || 'refresh', function () { refresh(); }, { 'data-action': 'refresh-anchor-lag' });
    var series = Array.isArray(payload.series) ? payload.series : [];
    var caption = text('network-health.anchor-lag.title.default')
      + ' (SLO <= ' + THRESHOLDS.anchor_lag_seconds + 's, alert >= ' + THRESHOLDS.anchor_skip_alert + ' skips)';
    var viewPanel = panel(slot, 'anchor-lag', 'ph-table-anchor-lag', caption,
      ['sample', 'lag (s)', 'consecutive skips', 'alert', 'source (prometheus_metric, proposal)'],
      'SLO <= ' + THRESHOLDS.anchor_lag_seconds + 's; alert at >= ' + THRESHOLDS.anchor_skip_alert
        + ' consecutive skipped anchors (ARCHITECT §7, §10)',
      {
        'data-lag-target-seconds': THRESHOLDS.anchor_lag_seconds,
        'data-skip-alert': THRESHOLDS.anchor_skip_alert
      });
    addToggle(bar, viewPanel.panel);
    var maxLag = THRESHOLDS.anchor_lag_seconds;
    for (var i = 0; i < series.length; i++) {
      var sample = series[i];
      if (!provenanceValid(sample.network) || !provenanceValid(sample.lag_seconds)
        || !provenanceValid(sample.consecutive_skips)) { continue; }
      if (view.network !== 'all' && String(sample.network.value) !== view.network) { continue; }
      if (numeric(sample.lag_seconds.value) > maxLag) { maxLag = numeric(sample.lag_seconds.value); }
    }
    for (var j = 0; j < series.length; j++) {
      var entry = series[j];
      if (!provenanceValid(entry.network) || !provenanceValid(entry.lag_seconds)
        || !provenanceValid(entry.consecutive_skips)) { continue; }
      if (view.network !== 'all' && String(entry.network.value) !== view.network) { continue; }
      var lag = numeric(entry.lag_seconds.value);
      var skips = numeric(entry.consecutive_skips.value);
      var alert = lag > THRESHOLDS.anchor_lag_seconds || skips >= THRESHOLDS.anchor_skip_alert;
      var row = barRow(viewPanel.chart, String(entry.network.value), lag, maxLag,
        THRESHOLDS.anchor_lag_seconds, alert, entry.lag_seconds.source.ref, '');
      row.setAttribute('data-skips', String(skips));
      tableRow(viewPanel.tbody, [
        String(entry.network.value),
        String(lag),
        String(skips),
        alert ? 'alert' : 'normal',
        entry.lag_seconds.source.ref + ' (proposal)'
      ], alert);
    }
  }

  function renderSlot16(slot, payload) {
    var bar = tools(slot);
    textInput(bar, view.prefix16, function (value) { view.prefix16 = value; refresh(); }, 'prefix16');
    button(bar, 'sort_by_share', function () {
      view.sortDesc = !view.sortDesc;
      refresh();
    }, { 'data-action': 'sort-16' });
    button(bar, labels().__refresh || 'refresh', function () { refresh(); }, { 'data-action': 'refresh-16' });
    var rows = Array.isArray(payload.rows) ? payload.rows : [];
    var sorted = rows.slice().sort(function (a, b) {
      if (!provenanceValid(a) || !provenanceValid(b)) { return 0; }
      var diff = numeric(b.share_percent.value) - numeric(a.share_percent.value);
      if (view.sortDesc) { return diff; }
      return -diff;
    });
    var caption = text('network-health.slot-concentration-16.title.default');
    var viewPanel = panel(slot, 'slot-concentration-16', 'ph-table-slot-16', caption,
      ['/16 prefix', 'share %', 'nodes', 'source (prometheus_metric, proposal)'],
      'proposal metric; drill-down to witness nodes by keyboard (Enter / Space)',
      { 'data-sort-desc': view.sortDesc ? 'true' : 'false' });
    addToggle(bar, viewPanel.panel);
    for (var i = 0; i < sorted.length; i++) {
      var row = sorted[i];
      if (!provenanceValid(row.prefix16) || !provenanceValid(row.share_percent)
        || !provenanceValid(row.nodes)) { continue; }
      var prefix = String(row.prefix16.value);
      if (view.prefix16 && prefix.indexOf(view.prefix16) < 0) { continue; }
      var share = numeric(row.share_percent.value);
      var drill = '#/network-health/16/' + encodeURIComponent(prefix);
      barRow(viewPanel.chart, prefix, share, 100, null, false, row.share_percent.source.ref, drill);
      var tr = tableRow(viewPanel.tbody, [
        prefix,
        String(share),
        String(row.nodes.value),
        row.share_percent.source.ref + ' (proposal)'
      ], false);
      tr.className = 'ph-h-table-row';
      tr.setAttribute('tabindex', '0');
      tr.setAttribute('data-drilldown', drill);
      (function (target) {
        var go = function () { location.hash = target; };
        tr.addEventListener('click', go);
        tr.addEventListener('keydown', function (event) {
          if (event.key === 'Enter' || event.key === ' ') { event.preventDefault(); go(); }
        });
      })(drill);
    }
  }

  function renderDomainView(blockId, slot, payload) {
    if (blockId === 'vrf-histograms') { renderVrf(slot, payload); return; }
    if (blockId === 'first-attempt-threshold') { renderFirstAttempt(slot, payload); return; }
    if (blockId === 'anchor-lag') { renderAnchorLag(slot, payload); return; }
    if (blockId === 'slot-concentration-16') { renderSlot16(slot, payload); }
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
        var fixtures = window.PH_NETWORK_HEALTH_FIXTURES || {};
        applyState(blockId, overrides[blockId], fixtures[blockId + ':' + overrides[blockId]] || null);
        continue;
      }
      if (!adapter || typeof adapter[blockId] !== 'function') {
        applyState(blockId, 'unavailable', null);
        continue;
      }
      var payload = null;
      try {
        if (blockId === 'vrf-histograms') {
          payload = adapter.vrf_histograms(query.route === 'vrf' ? query.value : view.epoch);
        } else if (blockId === 'first-attempt-threshold') {
          payload = adapter.first_attempt_threshold(query.route === 'threshold' ? query.value : view.epoch);
        } else if (blockId === 'anchor-lag') {
          payload = adapter.anchor_lag(query.route === 'anchor-lag' ? query.value : view.network);
        } else if (blockId === 'slot-concentration-16') {
          payload = adapter.slot_concentration_16(query.route === '16' ? query.value : view.prefix16);
        }
      } catch (error) {
        applyState(blockId, 'error', null);
        continue;
      }
      applyState(blockId, payload && payload.state ? payload.state : 'unavailable', payload);
    }
  }

  function parseRoute() {
    var hash = location.hash || '#/network-health';
    var parts = hash.replace(/^#\/?network-health\/?/, '').split('/');
    var route = parts[0] && ROUTE_TARGETS[parts[0]] ? parts[0] : 'network-health';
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

  applyQueryOverrides();
  applyRoute();
  window.addEventListener('hashchange', applyRoute);
  window.PHNetworkHealth = {
    refresh: refresh,
    applyState: applyState,
    route: parseRoute,
    thresholds: THRESHOLDS,
    setAdapter: function (next) { adapter = next; refresh(); }
  };
})();
"##
}

/// Экран Network health: доступная разметка, все 4 блока в `unavailable`,
/// шаблоны 3 локалей × 7 состояний из единого i18n-контура.
pub fn screen_html(catalog: &Catalog) -> Result<String, Vec<String>> {
    let mut out = String::new();
    let theme_script = "(function () { var params = new URLSearchParams(location.search); \
        var theme = params.get('theme'); if (theme === 'dark' || theme === 'light') { \
        document.documentElement.setAttribute('data-theme', theme); \
        document.documentElement.style.colorScheme = theme; } })();";
    out.push_str(&html_head(
        "PayHorizon — Network health (PH-S4B-U07)",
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
        "<body data-screen=\"network-health\" data-route=\"network-health\" data-adapter=\"disconnected\">\n\
         <a class=\"ph-skip-link\" href=\"#network-health-main\">{}</a>\n\
         <header class=\"ph-header\">\n\
         \x20 <nav class=\"ph-nav\" aria-label=\"{}\">\n\
         \x20   <span class=\"ph-nav-brand\">PayHorizon</span>\n\
         \x20   <span class=\"ph-nav-screen\" data-screen-unavailable=\"explorer\">{}</span>\n\
         \x20   <span class=\"ph-nav-screen\" data-screen-unavailable=\"agent-console\">{}</span>\n\
         \x20   <span class=\"ph-nav-screen\" data-screen-unavailable=\"wallet\">{}</span>\n\
         \x20   <a href=\"#/network-health\" data-route-link=\"network-health\" aria-current=\"page\">{}</a>\n\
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
         <main id=\"network-health-main\" class=\"ph-main\">\n\
         \x20 <h1 class=\"ph-h-heading\">{}</h1>\n\
         \x20 <p class=\"ph-h-subtitle\">PH-S4B-U07 · DataState · ValueWithSource · \
         prometheus_metric (proposal) · SLO > 25% / > 99% / 2 skips · {}</p>\n\
         \x20 <div class=\"ph-h-grid\" data-network-health-grid>\n",
        screen_label("network-health"),
        ph_i18n::ui_text("en", "adapter.disconnected").unwrap_or("adapter: disconnected"),
    );
    for block in network_health_blocks() {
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
         <footer class=\"ph-footer\">PH-S4B-U07 · stack-independent · U11 pending · \
         proposal Prometheus metrics · table alternative per chart · PNG baselines: Planned (PH-S4B-S10)</footer>\n",
    );
    // Шаблоны всех состояний на всех локалях — единственный источник строк (ph_i18n).
    for locale in LOCALES {
        for state in STATE_IDS {
            for block in network_health_blocks() {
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
        "<script>window.PH_NETWORK_HEALTH_CATALOG = {};</script>",
        embedded_catalog(catalog)
    );
    let _ = writeln!(
        out,
        "<script>window.PH_NETWORK_HEALTH_FIXTURES = {};</script>",
        embedded_fixtures()?
    );
    out.push_str(
        "<script src=\"network-health.js\"></script>\n\
         </body>\n\
         </html>\n",
    );
    Ok(out)
}

/// Витрина состояний экрана Network health: 4 блока × 7 состояний в обеих темах.
pub fn overview_html(catalog: &Catalog) -> Result<String, Vec<String>> {
    let mut out = String::new();
    let theme_script = "(function () { var params = new URLSearchParams(location.search); \
        var forced = params.get('theme'); if (forced === 'dark' || forced === 'light') { \
        document.documentElement.setAttribute('data-theme', forced); \
        document.documentElement.style.colorScheme = forced; } })();";
    out.push_str(&html_head(
        "PayHorizon — Network health states (PH-S4B-U07)",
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
         <h1>PayHorizon — Network health states</h1>\n\
         <p class=\"subtitle\">PH-S4B-U07 · 4 блока × 7 состояний · манифест: \
         <code>docs/SPEC/ui-network-health-fixtures.json</code> · PNG-базлайны: Planned (PH-S4B-S10)</p>\n\
         <div class=\"toolbar\">\n\
         \x20 <button class=\"ph-btn\" type=\"button\" data-set-theme=\"dark\">dark</button>\n\
         \x20 <button class=\"ph-btn\" type=\"button\" data-set-theme=\"light\">light</button>\n\
         \x20 <a class=\"ph-btn\" href=\"network-health.html\">network-health.html</a>\n\
         </div>\n",
    );
    for state in STATE_IDS {
        let _ = writeln!(out, "<h2 data-catalog-state=\"{state}\">{state}</h2>");
        out.push_str("<div class=\"catalog-grid\" data-state-group=\"");
        out.push_str(state);
        out.push_str("\">\n");
        for block in network_health_blocks() {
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
