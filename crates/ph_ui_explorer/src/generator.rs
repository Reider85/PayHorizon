//! Детерминированные генераторы HTML/CSS/JS, витрины состояний, спеки и манифеста.

use std::fmt::Write as _;

use ph_i18n::{Catalog, UNAVAILABLE_MARKERS};
use ph_ui_states::{labels, render_block, skeleton_geometry};

use crate::fixtures::{disconnected_state, explorer_blocks, fixture_state, validate_model};
use crate::{
    BLOCK_IDS, DOC_VERSION, EXPLORER_CSS_PATH, EXPLORER_DIR, EXPLORER_HTML_PATH, EXPLORER_JS_PATH,
    EXPLORER_STATES_HTML_PATH, FIXTURES_MANIFEST_PATH, GENERATED_NOTICE, LOCALES, ROUTES,
    SCREEN_ID, SPEC_PATH, STATE_IDS, THEMES,
};

/// Полный набор генерируемых файлов экрана Explorer.
pub fn artifacts(catalog: &Catalog) -> Result<Vec<(&'static str, String)>, Vec<String>> {
    validate_model(catalog)?;
    Ok(vec![
        (EXPLORER_CSS_PATH, explorer_css()),
        (EXPLORER_JS_PATH, explorer_js()),
        (EXPLORER_HTML_PATH, screen_html(catalog)?),
        (EXPLORER_STATES_HTML_PATH, overview_html(catalog)?),
        (SPEC_PATH, spec_markdown()),
        (FIXTURES_MANIFEST_PATH, fixtures_manifest()),
    ])
}

fn json_string(value: &str) -> String {
    let mut out = String::from("\"");
    for ch in value.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 32 => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Встроенный i18n-контур: только ключи экрана `explorer` из `ph_i18n` (единственный источник).
fn embedded_catalog(catalog: &Catalog) -> String {
    let mut out = String::from("{");
    for (index, locale) in LOCALES.iter().enumerate() {
        if index > 0 {
            out.push(',');
        }
        let _ = write!(out, "{}:{{", json_string(locale));
        let entries: Vec<_> = catalog
            .files
            .iter()
            .filter(|file| file.locale == *locale && file.screen == SCREEN_ID)
            .flat_map(|file| file.entries.iter())
            .collect();
        for (entry_index, (key, value)) in entries.iter().enumerate() {
            if entry_index > 0 {
                out.push(',');
            }
            let _ = write!(out, "{}:{}", json_string(key), json_string(value));
        }
        let marker = UNAVAILABLE_MARKERS
            .iter()
            .find(|(code, _)| code == locale)
            .map(|(_, marker)| *marker)
            .unwrap_or("");
        let comp = labels(locale).expect("локаль из ADR-PH-0007");
        let _ = write!(
            out,
            ",\"__unavailable\":{},\"__retry\":{},\"__refresh\":{},\"__partial\":{},\"__offline\":{},\"__source\":{}}}",
            json_string(marker),
            json_string(comp.retry),
            json_string(comp.refresh),
            json_string(comp.partial_marker),
            json_string(comp.offline_marker),
            json_string(comp.source_prefix),
        );
    }
    out.push('}');
    out
}

/// Фикстурные данные для URL `?state=<block>:<state>`: плейсхолдер источника + provenance.
/// Без числовых значений (AI-8, V-UI-02); источник берётся из `ph_ui_screens`.
fn embedded_fixtures() -> Result<String, Vec<String>> {
    let mut out = String::from("{");
    let mut first = true;
    for block in explorer_blocks() {
        let sources = crate::fixtures::block_unavailable_sources(block)?;
        let primary = &sources[0];
        let source_json = format!(
            "{{\"kind\":{},\"ref\":{},\"proposal\":{}}}",
            json_string(primary.kind().as_str()),
            json_string(&primary.tooltip_text()),
            if block.sources[0].proposal {
                "true"
            } else {
                "false"
            }
        );
        for state in crate::STATE_IDS {
            if !first {
                out.push(',');
            }
            first = false;
            let values = if state == "ready" || state == "partial" || state == "offline" {
                let placeholder = if state == "offline" {
                    "<last known value>"
                } else if state == "partial" {
                    "<available source value>"
                } else {
                    "<source value>"
                };
                format!(
                    "[{{\"value\":{},\"source\":{source_json}}}]",
                    json_string(placeholder)
                )
            } else {
                "[]".to_owned()
            };
            let unavailable = sources
                .iter()
                .map(|item| json_string(&item.tooltip_text()))
                .collect::<Vec<_>>()
                .join(",");
            let _ = write!(
                out,
                "{}:{{\"state\":{},\"values\":{values},\"unavailable\":[{unavailable}]}}",
                json_string(&format!("{}:{state}", block.id)),
                json_string(state),
            );
        }
    }
    out.push('}');
    Ok(out)
}

/// CSS экрана: только `var(--ph-*)` из tokens.toml v1 и states.css.
pub fn explorer_css() -> String {
    "/* ".to_owned()
        + GENERATED_NOTICE
        + r##" — PH-S4B-U04; только токены из tools/design/tokens.css */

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
.ph-field select {
  height: var(--ph-component-input-height);
  padding: 0 var(--ph-component-input-padding-x);
  border: var(--ph-component-input-border-width) solid var(--ph-color-component-input-border);
  border-radius: var(--ph-component-input-radius);
  background: var(--ph-color-component-input-bg);
  color: var(--ph-color-component-input-text);
  font: inherit;
}
.ph-field select:focus-visible, .ph-btn:focus-visible, .ph-dht-canvas:focus-visible,
.ph-explorer-row:focus-visible, .ph-explorer-link:focus-visible {
  outline: var(--ph-component-chart-edge-width) solid var(--ph-color-component-button-focus-ring);
  outline-offset: var(--ph-space-1);
}

.ph-main { padding: var(--ph-space-5); }
.ph-explorer-heading {
  margin: 0 0 var(--ph-space-2);
  font-size: var(--ph-font-size_xl);
  color: var(--ph-color-text);
}
.ph-explorer-subtitle {
  margin: 0 0 var(--ph-space-5);
  font-family: var(--ph-font-mono);
  font-size: var(--ph-font-size_xs);
  color: var(--ph-color-text-muted);
}
.ph-explorer-grid {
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
.ph-dht-canvas {
  display: block;
  width: 100%;
  height: var(--ph-space-8);
  border: var(--ph-component-table-border-width) solid var(--ph-color-component-chart-grid);
  border-radius: var(--ph-radius-sm);
  background: var(--ph-color-component-table-bg);
  cursor: grab;
}
.ph-dht-canvas[hidden] { display: none; }
.ph-explorer-list, .ph-explorer-values {
  margin: var(--ph-space-3) 0 0;
  padding: 0;
  list-style: none;
  display: grid;
  gap: var(--ph-space-2);
}
.ph-explorer-row {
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
.ph-explorer-row[data-drilldown] { cursor: pointer; }
.ph-explorer-row[data-drilldown]:hover { background: var(--ph-color-component-table-row-hover); }
.ph-explorer-row[data-flag="fork"] { border-color: var(--ph-color-state-border-error); }
.ph-explorer-link {
  color: var(--ph-color-accent);
  font-family: var(--ph-font-mono);
  font-size: var(--ph-font-size_xs);
}
.ph-explorer-field {
  display: flex;
  flex-wrap: wrap;
  gap: var(--ph-space-2);
  align-items: baseline;
  padding: var(--ph-space-1) 0;
  font-family: var(--ph-font-mono);
  font-size: var(--ph-font-size_xs);
  color: var(--ph-color-text);
}
.ph-explorer-field .ph-value-source {
  color: var(--ph-color-component-table-header-text);
}
.ph-explorer-note {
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

/// Ванильный JS: роутинг, темы, локали, состояния, адаптер, canvas DHT, keyboard-first.
pub fn explorer_js() -> String {
    "/* ".to_owned()
        + GENERATED_NOTICE
        + r##" — PH-S4B-U04; ванильный JS без выбора rendering-стека.
 * Honesty (AI-8): без подключённого window.__PH_EXPLORER_ADAPTER__ ни один блок
 * не показывает значение; источник обязателен для каждого отображаемого поля.
 */"## + r##"
(function () {
  'use strict';

  var BLOCKS = ["dht-map", "source-chain-browser", "witness-rounds", "anchors", "tx-agent-detail"];
  var STATES = ["loading", "empty", "partial", "error", "offline", "unavailable", "ready"];
  var LOCALES = ["en", "ru", "zh"];
  var ROUTE_TARGETS = {
    explorer: [],
    tx: ["tx-agent-detail"],
    agent: ["source-chain-browser", "tx-agent-detail"],
    round: ["witness-rounds"],
    anchor: ["anchors"]
  };

  var catalog = window.PH_EXPLORER_CATALOG || {};
  var params = new URLSearchParams(location.search);
  var lang = LOCALES.indexOf(params.get('lang')) >= 0 ? params.get('lang') : 'en';
  var adapter = window.__PH_EXPLORER_ADAPTER__ || null;
  var subscription = null;
  var focusBeforeRoute = null;
  var dhtView = { zoom: 1, offsetX: 0, offsetY: 0, selected: -1, peers: [], unavailable: [] };

  function text(key) {
    var locale = catalog[lang] || {};
    return locale[key] || key;
  }
  function labels() {
    return catalog[lang] || {};
  }
  function token(name) {
    return getComputedStyle(document.documentElement).getPropertyValue(name).trim();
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
    var extras = slot.querySelectorAll('[data-explorer-extra]');
    for (var i = 0; i < extras.length; i++) { extras[i].remove(); }
  }

  function appendValueList(slot, values) {
    if (!Array.isArray(values) || values.length === 0) { return; }
    var list = document.createElement('div');
    list.setAttribute('data-explorer-extra', 'values');
    list.className = 'ph-explorer-values';
    for (var i = 0; i < values.length; i++) {
      if (!provenanceValid(values[i])) { return; }
      var row = document.createElement('div');
      row.className = 'ph-value';
      row.setAttribute('data-component', 'ValueWithSource');
      row.setAttribute('data-source-kind', values[i].source.kind);
      row.setAttribute('data-source-ref', values[i].source.ref);
      row.setAttribute('data-proposal', values[i].source.proposal ? 'true' : 'false');
      var value = document.createElement('span');
      value.className = 'ph-value-text';
      value.textContent = String(values[i].value);
      var source = document.createElement('span');
      source.className = 'ph-value-source';
      source.textContent = labels().__source + ': ' + values[i].source.ref;
      row.appendChild(value);
      row.appendChild(source);
      list.appendChild(row);
    }
    slot.appendChild(list);
  }

  function applyState(blockId, stateId, payload) {
    var slot = document.querySelector('[data-block-slot="' + blockId + '"]');
    if (!slot) { return; }
    clearExtras(slot);
    var state = STATES.indexOf(stateId) >= 0 ? stateId : 'unavailable';
    var statePayload = payload || {};
    if (state === 'unavailable' || state === 'empty' || state === 'loading'
      || state === 'error' || state === 'partial' || state === 'offline' || state === 'ready') {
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
    } else {
      slot.innerHTML = templateHtml(blockId, 'unavailable');
    }
  }

  function note(slot, message) {
    var p = document.createElement('p');
    p.setAttribute('data-explorer-extra', 'note');
    p.className = 'ph-explorer-note';
    p.textContent = message;
    slot.appendChild(p);
  }

  function tools(slot) {
    var bar = document.createElement('div');
    bar.setAttribute('data-explorer-extra', 'tools');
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

  function filterSelect(bar, options, onChange) {
    var label = document.createElement('label');
    label.className = 'ph-field';
    label.textContent = 'filter';
    var select = document.createElement('select');
    for (var i = 0; i < options.length; i++) {
      var option = document.createElement('option');
      option.value = options[i];
      option.textContent = options[i];
      select.appendChild(option);
    }
    select.addEventListener('change', function () { onChange(select.value); });
    label.appendChild(select);
    bar.appendChild(label);
    return select;
  }

  function renderDhtMap(slot, payload) {
    var peers = Array.isArray(payload.peers) ? payload.peers : [];
    for (var i = 0; i < peers.length; i++) {
      if (!provenanceValid(peers[i].node_id) || !provenanceValid(peers[i].prefix16)) { return; }
    }
    dhtView.peers = peers;
    dhtView.unavailable = Array.isArray(payload.unavailable_buckets) ? payload.unavailable_buckets : [];
    var bar = tools(slot);
    filterSelect(bar, ['all', '16'], function (value) {
      dhtView.prefixFilter = value;
      drawDht();
    });
    button(bar, '+', function () { dhtView.zoom *= 1.2; drawDht(); });
    button(bar, '-', function () { dhtView.zoom /= 1.2; drawDht(); });
    button(bar, '0', function () { dhtView.zoom = 1; dhtView.offsetX = 0; dhtView.offsetY = 0; drawDht(); });
    var canvas = document.createElement('canvas');
    canvas.setAttribute('data-explorer-extra', 'dht-canvas');
    canvas.className = 'ph-dht-canvas';
    canvas.setAttribute('tabindex', '0');
    canvas.setAttribute('role', 'img');
    canvas.setAttribute('aria-label', text('explorer.dht-map.title.default'));
    slot.appendChild(canvas);
    if (dhtView.unavailable.length > 0) {
      var list = document.createElement('ul');
      list.setAttribute('data-explorer-extra', 'unavailable-buckets');
      list.className = 'ph-source-list';
      for (var j = 0; j < dhtView.unavailable.length; j++) {
        var li = document.createElement('li');
        li.className = 'ph-source-item';
        li.textContent = labels().__source + ': ' + String(dhtView.unavailable[j]);
        list.appendChild(li);
      }
      slot.appendChild(list);
    }
    drawDht();
    var dragging = false;
    canvas.addEventListener('mousedown', function () { dragging = true; });
    window.addEventListener('mouseup', function () { dragging = false; });
    canvas.addEventListener('mousemove', function (event) {
      if (!dragging) { return; }
      dhtView.offsetX += event.movementX;
      dhtView.offsetY += event.movementY;
      drawDht();
    });
    canvas.addEventListener('click', function (event) {
      var rect = canvas.getBoundingClientRect();
      selectNearest(event.clientX - rect.left, event.clientY - rect.top);
    });
    canvas.addEventListener('keydown', function (event) {
      var step = 12;
      if (event.key === 'ArrowLeft') { dhtView.offsetX += step; }
      else if (event.key === 'ArrowRight') { dhtView.offsetX -= step; }
      else if (event.key === 'ArrowUp') { dhtView.offsetY += step; }
      else if (event.key === 'ArrowDown') { dhtView.offsetY -= step; }
      else if (event.key === '+' || event.key === '=') { dhtView.zoom *= 1.2; }
      else if (event.key === '-') { dhtView.zoom /= 1.2; }
      else if (event.key === 'Enter' || event.key === ' ') {
        event.preventDefault();
        dhtView.selected = (dhtView.selected + 1) % Math.max(1, dhtView.peers.length);
      } else { return; }
      event.preventDefault();
      drawDht();
    });
  }

  function drawDht() {
    var canvas = document.querySelector('[data-explorer-extra="dht-canvas"]');
    if (!canvas) { return; }
    var ctx = canvas.getContext('2d');
    var w = canvas.clientWidth || 320;
    var h = canvas.clientHeight || 120;
    var ratio = window.devicePixelRatio || 1;
    canvas.width = w * ratio;
    canvas.height = h * ratio;
    ctx.setTransform(ratio, 0, 0, ratio, 0, 0);
    ctx.clearRect(0, 0, w, h);
    ctx.strokeStyle = token('--ph-color-component-chart-grid');
    ctx.fillStyle = token('--ph-color-component-chart-dag-node');
    ctx.strokeStyle = token('--ph-color-component-chart-dag-edge');
    ctx.lineWidth = 1;
    var step = 32 * dhtView.zoom;
    for (var x = ((dhtView.offsetX % step) + step) % step; x < w; x += step) {
      ctx.beginPath(); ctx.moveTo(x, 0); ctx.lineTo(x, h); ctx.stroke();
    }
    for (var y = ((dhtView.offsetY % step) + step) % step; y < h; y += step) {
      ctx.beginPath(); ctx.moveTo(0, y); ctx.lineTo(w, y); ctx.stroke();
    }
    ctx.strokeStyle = token('--ph-color-component-chart-dag-edge-active');
    var radius = parseFloat(token('--ph-component-chart-node-radius')) || 10;
    for (var i = 0; i < dhtView.peers.length; i++) {
      var peer = dhtView.peers[i];
      if (dhtView.prefixFilter && dhtView.prefixFilter !== 'all'
        && String(peer.prefix16.value) !== dhtView.prefixFilter) { continue; }
      var px = ((i * 53) % w) + dhtView.offsetX;
      var py = ((i * 37) % h) + dhtView.offsetY;
      ctx.beginPath();
      ctx.arc(px, py, i === dhtView.selected ? radius + 2 : radius, 0, Math.PI * 2);
      ctx.stroke();
      if (i === dhtView.selected) {
        var detail = document.createElement('div');
        detail.setAttribute('data-explorer-extra', 'selected-node');
        detail.className = 'ph-explorer-note';
        detail.textContent = String(peer.node_id.value) + ' | ' + String(peer.node_id.source.ref);
        var old = document.querySelector('[data-explorer-extra="selected-node"]');
        if (old) { old.remove(); }
        slotOfCanvas(canvas).appendChild(detail);
      }
    }
  }

  function slotOfCanvas(canvas) {
    return canvas.closest('.ph-block-slot') || document.body;
  }

  function selectNearest(x, y) {
    var best = -1;
    var bestDist = Infinity;
    for (var i = 0; i < dhtView.peers.length; i++) {
      var px = ((i * 53) % 320) + dhtView.offsetX;
      var py = ((i * 37) % 120) + dhtView.offsetY;
      var dist = Math.pow(px - x, 2) + Math.pow(py - y, 2);
      if (dist < bestDist) { bestDist = dist; best = i; }
    }
    dhtView.selected = best;
    drawDht();
  }

  function renderRows(slot, rows, drillPrefix) {
    var previous = slot.querySelectorAll('[data-explorer-extra="rows"], [data-explorer-extra="external-link"]');
    for (var k = 0; k < previous.length; k++) { previous[k].remove(); }
    var list = document.createElement('ol');
    list.setAttribute('data-explorer-extra', 'rows');
    list.className = 'ph-explorer-list';
    for (var i = 0; i < rows.length; i++) {
      var row = rows[i];
      var li = document.createElement('li');
      li.className = 'ph-explorer-row';
      li.setAttribute('tabindex', '0');
      if (row.flag) { li.setAttribute('data-flag', String(row.flag)); }
      for (var j = 0; j < row.fields.length; j++) {
        var field = row.fields[j];
        if (!provenanceValid(field)) { return; }
        var div = document.createElement('div');
        div.className = 'ph-explorer-field';
        div.setAttribute('data-source-kind', field.source.kind);
        div.setAttribute('data-source-ref', field.source.ref);
        div.setAttribute('data-proposal', field.source.proposal ? 'true' : 'false');
        var value = document.createElement('span');
        value.className = 'ph-value-text';
        value.textContent = String(field.value);
        var source = document.createElement('span');
        source.className = 'ph-value-source';
        source.textContent = labels().__source + ': ' + field.source.ref;
        div.appendChild(value);
        div.appendChild(source);
        li.appendChild(div);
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

  function renderDomainView(blockId, slot, payload) {
    if (blockId === 'dht-map') { renderDhtMap(slot, payload); return; }
    if (blockId === 'source-chain-browser') {
      var rows = Array.isArray(payload.records) ? payload.records : [];
      renderRows(slot, rows, '#/explorer/tx/');
      return;
    }
    if (blockId === 'witness-rounds') {
      var rounds = Array.isArray(payload.rounds) ? payload.rounds : [];
      var bar = tools(slot);
      filterSelect(bar, ['all', '16', '64'], function (value) {
        var filtered = value === 'all'
          ? rounds
          : rounds.filter(function (item) { return item.committee_class && String(item.committee_class.value).indexOf(value) >= 0; });
        renderRows(slot, filtered, '#/explorer/tx/');
      });
      renderRows(slot, rounds, '#/explorer/tx/');
      return;
    }
    if (blockId === 'anchors') {
      var anchors = Array.isArray(payload.anchors) ? payload.anchors : [];
      var bar2 = tools(slot);
      filterSelect(bar2, ['all', 'BTC', 'ETH'], function (value) {
        var filtered = value === 'all'
          ? anchors
          : anchors.filter(function (item) { return item.network && String(item.network.value) === value; });
        renderRows(slot, filtered, '#/explorer/anchor/');
      });
      renderRows(slot, anchors, '#/explorer/anchor/');
      for (var i = 0; i < anchors.length; i++) {
        var anchor = anchors[i];
        if (!provenanceValid(anchor.anchor_id)) { continue; }
        var network = anchor.network && String(anchor.network.value);
        var base = network === 'ETH' ? 'https://etherscan.io/tx/' : 'https://mempool.space/tx/';
        var link = document.createElement('a');
        link.setAttribute('data-explorer-extra', 'external-link');
        link.className = 'ph-explorer-link';
        link.href = base + encodeURIComponent(String(anchor.anchor_id.value));
        link.target = '_blank';
        link.rel = 'noopener noreferrer';
        link.textContent = String(anchor.anchor_id.value);
        slot.appendChild(link);
      }
      return;
    }
    if (blockId === 'tx-agent-detail') {
      if (payload.tx && Array.isArray(payload.tx.fields)) {
        renderRows(slot, [{ fields: payload.tx.fields }], '');
      }
      if (payload.agent && Array.isArray(payload.agent.balances)) {
        renderRows(slot, [{ fields: payload.agent.balances }], '');
      }
      if (payload.a2a_card && provenanceValid(payload.a2a_card)) {
        appendValueList(slot, [payload.a2a_card]);
      }
    }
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
    for (var i = 0; i < BLOCKS.length; i++) {
      var blockId = BLOCKS[i];
      if (overrides[blockId]) {
        var fixtures = window.PH_EXPLORER_FIXTURES || {};
        applyState(blockId, overrides[blockId], fixtures[blockId + ':' + overrides[blockId]] || null);
        continue;
      }
      if (!adapter || typeof adapter[blockId] !== 'function') {
        applyState(blockId, 'unavailable', null);
        continue;
      }
      var query = parseRoute();
      var payload = null;
      try {
        if (blockId === 'dht-map') { payload = adapter.dht_map(query.value || 'all'); }
        else if (blockId === 'source-chain-browser') { payload = adapter.source_chain(query.value || ''); }
        else if (blockId === 'witness-rounds') { payload = adapter.witness_rounds('all'); }
        else if (blockId === 'anchors') { payload = adapter.anchors('all'); }
        else if (blockId === 'tx-agent-detail') {
          payload = query.route === 'agent'
            ? adapter.agent_detail(query.value || '')
            : adapter.tx_detail(query.value || '');
        }
      } catch (error) {
        applyState(blockId, 'error', null);
        continue;
      }
      applyState(blockId, payload && payload.state ? payload.state : 'unavailable', payload);
    }
  }

  function parseRoute() {
    var hash = location.hash || '#/explorer';
    var parts = hash.replace(/^#\/?explorer\/?/, '').split('/');
    var route = parts[0] && ROUTE_TARGETS[parts[0]] ? parts[0] : 'explorer';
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
      subscription = adapter.subscribe(['finalized', 'witness_round', 'anchor'], function (event) {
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
  window.PHExplorer = {
    refresh: refresh,
    applyState: applyState,
    route: parseRoute,
    setAdapter: function (next) { adapter = next; bindSubscriptions(); refresh(); }
  };
})();
"##
}

/// Экран Explorer: доступная разметка, все 5 блоков в `unavailable`, шаблоны 3 локалей × 7 состояний.
pub fn screen_html(catalog: &Catalog) -> Result<String, Vec<String>> {
    let mut out = String::new();
    out.push_str(
        "<!doctype html>\n\
         <!-- ",
    );
    let screen_label = |id: &str| {
        ph_i18n::ui_text("en", &format!("screen.{id}"))
            .map(str::to_owned)
            .unwrap_or_else(|| id.to_owned())
    };
    out.push_str(GENERATED_NOTICE);
    let _ = write!(
        out,
        " — PH-S4B-U04: стек-независимый экран Explorer.\n\
              Цвета ТОЛЬКО через токены из tools/design/tokens.css.\n\
              Honesty (AI-8, V-UI-02): без адаптера все блоки unavailable, ни одного фиктивного значения. -->\n\
         <html lang=\"en\" data-theme=\"dark\">\n\
         <head>\n\
         \x20 <meta charset=\"utf-8\" />\n\
         \x20 <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\" />\n\
         \x20 <title>PayHorizon — Explorer (PH-S4B-U04)</title>\n\
         \x20 <script src=\"../theme/bootstrap.js\"></script>\n\
         \x20 <script>\n\
         \x20   (function () {{\n\
         \x20     var params = new URLSearchParams(location.search);\n\
         \x20     var theme = params.get('theme');\n\
         \x20     if (theme === 'dark' || theme === 'light') {{\n\
         \x20       document.documentElement.setAttribute('data-theme', theme);\n\
         \x20       document.documentElement.style.colorScheme = theme;\n\
         \x20     }}\n\
         \x20   }})();\n\
         \x20 </script>\n\
         \x20 <link rel=\"stylesheet\" href=\"../tokens.css\" />\n\
         \x20 <link rel=\"stylesheet\" href=\"../states/states.css\" />\n\
         \x20 <link rel=\"stylesheet\" href=\"explorer.css\" />\n\
         </head>\n\
         <body data-screen=\"explorer\" data-route=\"explorer\" data-adapter=\"disconnected\">\n\
         <a class=\"ph-skip-link\" href=\"#explorer-main\">{}</a>\n\
         <header class=\"ph-header\">\n\
         \x20 <nav class=\"ph-nav\" aria-label=\"{}\">\n\
         \x20   <span class=\"ph-nav-brand\">PayHorizon</span>\n\
         \x20   <a href=\"#/explorer\" data-route-link=\"explorer\" aria-current=\"page\">{}</a>\n\
         \x20   <span class=\"ph-nav-screen\" data-screen-unavailable=\"agent-console\">{}</span>\n\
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
         <main id=\"explorer-main\" class=\"ph-main\">\n\
         \x20 <h1 class=\"ph-explorer-heading\">{}</h1>\n\
         \x20 <p class=\"ph-explorer-subtitle\">PH-S4B-U04 · DataState · ValueWithSource · \
         i18n en/ru/zh · {}</p>\n\
         \x20 <div class=\"ph-explorer-grid\" data-explorer-grid>\n",
        screen_label("explorer"),
        ph_i18n::ui_text("en", "adapter.disconnected").unwrap_or("adapter: disconnected"),
    );
    for block in explorer_blocks() {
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
         <footer class=\"ph-footer\">PH-S4B-U04 · stack-independent · U11/U12 pending · \
         PNG baselines: Planned (PH-S4B-S10)</footer>\n",
    );
    // Шаблоны всех состояний на всех локалях — единственный источник строк (ph_i18n).
    for locale in LOCALES {
        for state in STATE_IDS {
            for block in explorer_blocks() {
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
        "<script>window.PH_EXPLORER_CATALOG = {};</script>",
        embedded_catalog(catalog)
    );
    let _ = writeln!(
        out,
        "<script>window.PH_EXPLORER_FIXTURES = {};</script>",
        embedded_fixtures()?
    );
    out.push_str("<script src=\"explorer.js\"></script>\n</body>\n</html>\n");
    Ok(out)
}

/// Витрина состояний экрана Explorer: 5 блоков × 7 состояний в обеих темах.
pub fn overview_html(catalog: &Catalog) -> Result<String, Vec<String>> {
    let mut out = String::new();
    out.push_str("<!doctype html>\n<!-- ");
    out.push_str(GENERATED_NOTICE);
    out.push_str(
        " — PH-S4B-U04: витрина состояний экрана Explorer.\n\
         Honesty (AI-8, V-UI-02): только плейсхолдеры источников, без чисел. -->\n\
         <html lang=\"en\" data-theme=\"dark\">\n\
         <head>\n\
         \x20 <meta charset=\"utf-8\" />\n\
         \x20 <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\" />\n\
         \x20 <title>PayHorizon — Explorer states (PH-S4B-U04)</title>\n\
         \x20 <script src=\"../theme/bootstrap.js\"></script>\n\
         \x20 <script>\n\
         \x20   (function () {\n\
         \x20     var params = new URLSearchParams(location.search);\n\
         \x20     var forced = params.get('theme');\n\
         \x20     if (forced === 'dark' || forced === 'light') {\n\
         \x20       document.documentElement.setAttribute('data-theme', forced);\n\
         \x20       document.documentElement.style.colorScheme = forced;\n\
         \x20     }\n\
         \x20   })();\n\
         \x20 </script>\n\
         \x20 <link rel=\"stylesheet\" href=\"../tokens.css\" />\n\
         \x20 <link rel=\"stylesheet\" href=\"../states/states.css\" />\n\
         \x20 <style>\n\
         \x20   * { box-sizing: border-box; }\n\
         \x20   body { margin: 0; padding: var(--ph-space-6); background: var(--ph-color-bg); color: var(--ph-color-text); font-family: var(--ph-font-family); font-size: var(--ph-font-size_md); }\n\
         \x20   h1 { font-size: var(--ph-font-size_xl); margin: 0 0 var(--ph-space-2); }\n\
         \x20   h2 { font-size: var(--ph-font-size_lg); margin: var(--ph-space-6) 0 var(--ph-space-3); }\n\
         \x20   .subtitle { color: var(--ph-color-text-muted); margin: 0 0 var(--ph-space-5); font-family: var(--ph-font-mono); font-size: var(--ph-font-size_xs); }\n\
         \x20   .toolbar { display: flex; flex-wrap: wrap; gap: var(--ph-space-2); margin-bottom: var(--ph-space-5); }\n\
         \x20   .catalog-grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(22rem, 1fr)); gap: var(--ph-space-4); }\n\
         \x20 </style>\n\
         </head>\n\
         <body>\n\
         <h1>PayHorizon — Explorer states</h1>\n\
         <p class=\"subtitle\">PH-S4B-U04 · 5 блоков × 7 состояний · манифест: \
         <code>docs/SPEC/ui-explorer-fixtures.json</code> · PNG-базлайны: Planned (PH-S4B-S10)</p>\n\
         <div class=\"toolbar\">\n\
         \x20 <button class=\"ph-btn\" type=\"button\" data-set-theme=\"dark\">dark</button>\n\
         \x20 <button class=\"ph-btn\" type=\"button\" data-set-theme=\"light\">light</button>\n\
         \x20 <a class=\"ph-btn\" href=\"explorer.html\">explorer.html</a>\n\
         </div>\n",
    );
    for state in STATE_IDS {
        let _ = writeln!(out, "<h2 data-catalog-state=\"{state}\">{state}</h2>");
        out.push_str("<div class=\"catalog-grid\" data-state-group=\"");
        out.push_str(state);
        out.push_str("\">\n");
        for block in explorer_blocks() {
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

/// Спека экрана `docs/SPEC/ui-explorer-v0.md`.
pub fn spec_markdown() -> String {
    let mut out = String::new();
    let _ = writeln!(out, "# PayHorizon — экран Explorer v0 (PH-S4B-U04)");
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "> **Версия:** {DOC_VERSION}. **Статус:** стек-независимый экран и витрина состояний реализованы (PH-S4B-U04); SPA-интеграция, data-adapter и реальные live-подписки — `Planned` до PH-S4B-U11/U12."
    );
    let _ = writeln!(
        out,
        "> **Основание:** [ARCHITECT.md](../../analytics/ARCHITECT.md) §14; [ui-screens-v0.md](ui-screens-v0.md) §2.1, §3, §4; [ui-states-v0.md](ui-states-v0.md); [ui-i18n-v0.md](ui-i18n-v0.md); [tokens.toml v1](../../tools/design/tokens.toml); [ADR-PH-0008](../../docs/ADR/ADR-PH-0008-ui-stack-deferred.md)."
    );
    let _ = writeln!(
        out,
        "> **Honesty (AI-8, V-UI-02):** стек рендеринга не выбран (триггер PH-S4B-U11 не закрыт), PH-S4B-U12 не реализован. В автономном режиме все 5 блоков находятся в `Unavailable` с тултипом-источником; в фикстурах нет ни одного числового значения — только плейсхолдеры источников."
    );
    let _ = writeln!(out);
    let _ = writeln!(out, "## 1. Артефакты и кодген");
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "Единый источник — [`crates/ph_ui_explorer`](../../crates/ph_ui_explorer). Генерация: `cargo run -p ph_ui_explorer --bin gen_explorer`; сверка: `-- --check` (блокирующий CI-гейт)."
    );
    let _ = writeln!(out);
    let _ = writeln!(out, "| Файл | Роль |");
    let _ = writeln!(out, "|---|---|");
    let _ = writeln!(
        out,
        "| [`tools/design/explorer/explorer.html`](../../tools/design/explorer/explorer.html) | экран: 5 блоков, hash-роутинг, темы `?theme=dark\\|light`, локали `?lang=en\\|ru\\|zh`, фикстуры `?state=<block>:<state>`, шаблоны всех 3 локалей × 7 состояний |"
    );
    let _ = writeln!(
        out,
        "| [`tools/design/explorer/explorer.css`](../../tools/design/explorer/explorer.css) | только `var(--ph-*)`, линт `check_color_literals` |"
    );
    let _ = writeln!(
        out,
        "| [`tools/design/explorer/explorer.js`](../../tools/design/explorer/explorer.js) | ванильный JS (не выбор стека): роутинг, keyboard-first, canvas DHT, рендер по `DataState`, проверка provenance, подписки |"
    );
    let _ = writeln!(
        out,
        "| [`tools/design/explorer/explorer-states.html`](../../tools/design/explorer/explorer-states.html) | витрина 5 блоков × 7 состояний, обе темы |"
    );
    let _ = writeln!(
        out,
        "| [`docs/SPEC/ui-explorer-fixtures.json`](ui-explorer-fixtures.json) | детерминированный манифест 210 скриншот-фикстур (PH-S4B-S10) |"
    );
    let _ = writeln!(out);
    let _ = writeln!(out, "## 2. Блоки, источники и интерактив");
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "| Блок | Источник (PH-S0-U02) | Интерактив и honesty |"
    );
    let _ = writeln!(out, "|---|---|---|");
    let _ = writeln!(
        out,
        "| `dht-map` | `dht_key`: `dht://buckets/{{prefix}}/peers` (proposal) | canvas 2D: zoom/pan, выделение узла, фильтр /16, клавиатура (стрелки/`+`/`-`/Enter); недоступные ведра — `unavailable` + перечень источников, не пустая карта и не «0 узлов» |"
    );
    let _ = writeln!(
        out,
        "| `source-chain-browser` | `dht_key`: `chain://agent/{{addr}}`; `txid` записей | линейный список подписанных записей, навигация по записям, проверка подписи, признак форка/эквивокации только от источника; непроиндексированная цепочка — `unavailable` |"
    );
    let _ = writeln!(
        out,
        "| `witness-rounds` | `round`: `round + get_witness_proof(txid)` | beacon-источник (`drand round` / `fallback`), число долей, статус порога `t = floor(2n/3)+1`, фильтр по классу n=16/64, drill-down к txid и BLS-агрегату; нет proof — `unavailable`, не «0 подписей» |"
    );
    let _ = writeln!(
        out,
        "| `anchors` | `anchor_id` (BTC OP_RETURN / ETH calldata); `round`: `get_anchor_status(round)` | последние чекпоинты (round, внешний txid/anchor_id, lag), фильтр BTC/ETH, merkle-путь, ссылка на внешний эксплорер по реальному `anchor_id`; нет якоря — `unavailable` |"
    );
    let _ = writeln!(
        out,
        "| `tx-agent-detail` | `txid`: `get_tx(txid)`; `dht_key`: `chain://agent/{{addr}}` | tx detail: три уровня финальности (локальная / вероятностная по агрегату / детерминированная по якорю), BLS-агрегат, класс комитета (n=16/64), witness-комитет; agent detail: source chain, балансы, карточка A2A (Stage 4A); неизвестный txid — `unavailable` |"
    );
    let _ = writeln!(out);
    let _ = writeln!(out, "## 3. Роутинг и подписки");
    let _ = writeln!(out);
    let _ = writeln!(out, "| Hash-маршрут | Фокус блока |");
    let _ = writeln!(out, "|---|---|");
    for (route, target) in ROUTES {
        let _ = writeln!(out, "| `{route}` | `{target}` |");
    }
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "Live-события из `ui-screens-v0.md` §3: `finalized` (`source-chain-browser`, `tx-agent-detail`), `witness_round` (`witness-rounds`), `anchor` (`anchors`); `dht-map` — без live. Подписка задаётся контрактом [`ExplorerAdapter`](../../crates/ph_ui_explorer/src/lib.rs) через `window.__PH_EXPLORER_ADAPTER__.subscribe`; при потере соединения блоки переходят в `Offline` (`data-stale=\"true\"`). В автономном режиме подписок нет, события не эмулируются."
    );
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "Контракт адаптера возвращает только `DataState<T>` из `ph_ui_states`; `Unavailable` не имеет поля значения на уровне типа. JS-рендер дополнительно отклоняет любое значение без `source.kind` / `source.ref`."
    );
    let _ = writeln!(out);
    let _ = writeln!(out, "## 4. i18n и доступность");
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "Все локализуемые строки берутся из `tools/design/i18n/{{en,ru,zh}}/explorer.toml` (35 ключей на локаль, грамматика `screen.block.element.state`) и встроены в шаблоны генератором; технические идентификаторы (txid, round, anchor_id, `n=16/64`, `drand`, `BTC`/`ETH`, `BLS`) не переводятся. Паритет проверяется `check_i18n_parity`."
    );
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "Skip-link, видимый focus-ring через токен, `aria-current`, `aria-busy` на скелетоне, `role=\"alert\"` на `ErrorBanner`, `tabindex=\"0\"` + `aria-describedby` на `unavailable`-бейдже, клавиатурный доступ к canvas и строкам drill-down. Контраст ≥ 4.5:1 обеспечивается токенами v1 (`check_contrast`)."
    );
    let _ = writeln!(out);
    let _ = writeln!(out, "## 5. Definition of Done (PH-S4B-U04)");
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "- [x] Пять блоков из `ui-screens-v0.md` §2.1, все 7 состояний через `DataState` + `ValueWithSource`, provenance у каждого значения."
    );
    let _ = writeln!(
        out,
        "- [x] Интерактив: canvas DHT (zoom/pan/выделение), source chain, witness-раунды, якоря BTC/ETH, tx/agent detail, hash-роутинг и drill-down."
    );
    let _ = writeln!(
        out,
        "- [x] i18n en/ru/zh из одного контура; скриншот-фикстуры 210 комбинаций и манифест для PH-S4B-S10."
    );
    let _ = writeln!(
        out,
        "- [x] Блокирующий CI-гейт `gen_explorer --check` и линт литеральных цветов."
    );
    let _ = writeln!(
        out,
        "- [ ] SPA-интеграция по выбранному в U11 стеку, реальный data-adapter U12 и живые SSE/WebSocket-события — `Planned`."
    );
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "Каталог фикстур: `tools/design/explorer/explorer.html?theme={{theme}}&lang={{locale}}&state={{block}}:{{state}}` ( `{{theme}}` ∈ dark/light, `{{locale}}` ∈ en/ru/zh )."
    );
    out
}

/// Детерминированный манифест скриншот-фикстур (5 × 7 × 2 × 3 = 210).
pub fn fixtures_manifest() -> String {
    let mut out = String::new();
    let _ = writeln!(out, "{{");
    let _ = writeln!(out, "  \"work_item\": \"PH-S4B-U04\",");
    let _ = writeln!(out, "  \"generated_by\": \"ph_ui_explorer\",");
    let _ = writeln!(out, "  \"notice\": {},", json_string(GENERATED_NOTICE));
    let _ = writeln!(out, "  \"screen\": \"{}\",", SCREEN_ID);
    let _ = writeln!(out, "  \"directory\": \"{}\",", EXPLORER_DIR);
    let _ = writeln!(
        out,
        "  \"screen_page\": \"tools/design/explorer/explorer.html?theme={{theme}}&lang={{locale}}\","
    );
    let _ = writeln!(
        out,
        "  \"states_page\": \"tools/design/explorer/explorer-states.html?theme={{theme}}\","
    );
    let _ = writeln!(out, "  \"blocks\": [");
    for (index, block) in BLOCK_IDS.iter().enumerate() {
        let comma = if index + 1 == BLOCK_IDS.len() {
            ""
        } else {
            ","
        };
        let _ = writeln!(out, "    {}{comma}", json_string(block));
    }
    let _ = writeln!(out, "  ],");
    let _ = writeln!(out, "  \"states\": [");
    for (index, state) in STATE_IDS.iter().enumerate() {
        let comma = if index + 1 == STATE_IDS.len() {
            ""
        } else {
            ","
        };
        let _ = writeln!(out, "    {}{comma}", json_string(state));
    }
    let _ = writeln!(out, "  ],");
    let _ = writeln!(out, "  \"themes\": [\"dark\", \"light\"],");
    let _ = writeln!(out, "  \"locales\": [\"en\", \"ru\", \"zh\"],");
    let _ = writeln!(out, "  \"routes\": [");
    for (index, (route, target)) in ROUTES.iter().enumerate() {
        let comma = if index + 1 == ROUTES.len() { "" } else { "," };
        let _ = writeln!(
            out,
            "    {{\"route\": {}, \"target\": {}}}{comma}",
            json_string(route),
            json_string(target)
        );
    }
    let _ = writeln!(out, "  ],");
    let _ = writeln!(out, "  \"png_baselines\": \"Planned (PH-S4B-S10)\",");
    let _ = writeln!(
        out,
        "  \"honesty\": \"no fake values; value requires provenance\","
    );
    let _ = writeln!(out, "  \"fixtures\": [");
    let mut first = true;
    let blocks = explorer_blocks();
    for theme in THEMES {
        for locale in LOCALES {
            for block in &blocks {
                let geometry = skeleton_geometry(block);
                for state in STATE_IDS {
                    if !first {
                        out.push_str(",\n");
                    }
                    first = false;
                    let _ = writeln!(
                        out,
                        "    {{\"block\": \"{}\", \"state\": \"{}\", \"theme\": {}, \"locale\": {}, \"skeleton_variant\": \"{}\", \"url\": {}}}",
                        block.id,
                        state,
                        json_string(theme),
                        json_string(locale),
                        geometry.variant.as_str(),
                        json_string(&format!(
                            "tools/design/explorer/explorer.html?theme={theme}&lang={locale}&state={}:{state}",
                            block.id
                        )),
                    );
                }
            }
        }
    }
    let _ = writeln!(out, "  ]");
    let _ = writeln!(out, "}}");
    out
}
