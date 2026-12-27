//! Переиспользуемый компонент DAG делегирований (CSS + ванильный JS).

use crate::GENERATED_NOTICE;

/// CSS переиспользуемого DAG-компонента: только `var(--ph-*)` из tokens.toml v1.
pub fn dag_css() -> String {
    "/* ".to_owned()
        + GENERATED_NOTICE
        + r##" — PH-S4B-U05: переиспользуемый компонент A2A delegation DAG */
/* Цвета ВСЕГДА через токены из tools/design/tokens.css (check_color_literals). */

.ph-dag {
  display: grid;
  gap: var(--ph-space-3);
}
.ph-dag-toolbar {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: var(--ph-space-2);
}
.ph-dag-canvas {
  width: 100%;
  overflow-x: auto;
  border: var(--ph-component-table-border-width) solid var(--ph-color-component-table-border);
  border-radius: var(--ph-radius-sm);
  background: var(--ph-color-component-table-bg);
}
.ph-dag-svg {
  display: block;
  min-width: 26rem;
}
.ph-dag-edge {
  fill: none;
  stroke: var(--ph-color-component-chart-dag-edge);
  stroke-width: var(--ph-component-chart-edge-width);
}
.ph-dag-edge[data-status="settle"] { stroke: var(--ph-color-success); }
.ph-dag-edge[data-status="timeout"] { stroke: var(--ph-color-warning); }
.ph-dag-edge[data-status="reject"] {
  stroke: var(--ph-color-state-error);
  stroke-dasharray: 6 4;
}
.ph-dag-edge[data-active="true"] { stroke: var(--ph-color-component-chart-dag-edge-active); }
.ph-dag-node {
  cursor: pointer;
}
.ph-dag-node rect {
  fill: var(--ph-color-component-table-bg-alt);
  stroke: var(--ph-color-component-chart-dag-node);
  stroke-width: var(--ph-component-chart-edge-width);
  transition: stroke var(--ph-duration-dag-expand) var(--ph-easing-dag);
}
.ph-dag-node[data-status="settle"] rect { stroke: var(--ph-color-success); }
.ph-dag-node[data-status="timeout"] rect { stroke: var(--ph-color-warning); }
.ph-dag-node[data-status="reject"] rect { stroke: var(--ph-color-state-error); }
.ph-dag-node[data-depth="3"] rect {
  stroke: var(--ph-color-component-chart-dag-edge-active);
}
.ph-dag-node[data-selected="true"] rect {
  stroke: var(--ph-color-component-button-focus-ring);
  stroke-width: var(--ph-component-button-border-width);
}
.ph-dag-node:focus-visible rect {
  stroke: var(--ph-color-component-button-focus-ring);
  stroke-width: var(--ph-component-button-border-width);
}
.ph-dag-node text {
  fill: var(--ph-color-component-table-text);
  font-family: var(--ph-font-mono);
  font-size: var(--ph-font-size_xs);
}
.ph-dag-node .ph-dag-depth {
  fill: var(--ph-color-component-chart-axis-text);
}
.ph-dag-detail {
  padding: var(--ph-space-2) var(--ph-space-3);
  border: var(--ph-component-table-border-width) solid var(--ph-color-border);
  border-radius: var(--ph-radius-sm);
  background: var(--ph-color-surface-alt);
  font-family: var(--ph-font-mono);
  font-size: var(--ph-font-size_xs);
  color: var(--ph-color-text);
}
.ph-dag-legend {
  display: flex;
  flex-wrap: wrap;
  gap: var(--ph-space-3);
  font-family: var(--ph-font-mono);
  font-size: var(--ph-font-size_xs);
  color: var(--ph-color-text-muted);
}
.ph-dag-legend span { white-space: nowrap; }
.ph-dag-table {
  width: 100%;
  border-collapse: collapse;
  font-family: var(--ph-font-mono);
  font-size: var(--ph-font-size_xs);
}
.ph-dag-table caption {
  text-align: left;
  color: var(--ph-color-component-table-header-text);
  padding-bottom: var(--ph-space-1);
}
.ph-dag-table th, .ph-dag-table td {
  padding: var(--ph-space-1) var(--ph-space-2);
  border: var(--ph-component-table-border-width) solid var(--ph-color-component-table-border);
  text-align: left;
  color: var(--ph-color-component-table-text);
}
.ph-dag-table th { background: var(--ph-color-component-table-bg-alt); }
.ph-dag-table td .ph-value-source { color: var(--ph-color-component-table-header-text); }
"##
}

/// Ванильный JS переиспользуемого DAG-компонента (`window.PHDelegationDag`).
pub fn dag_js() -> String {
    "/* ".to_owned()
        + GENERATED_NOTICE
        + r##" — PH-S4B-U05: переиспользуемый компонент A2A delegation DAG.
 * Интерфейс: PHDelegationDag.create(container, { text, onDrilldown }) -> { render(graph), destroy() }.
 * Ацикличность и depth <= 3 проверяются до рендера (AI-6); значение без provenance не рендерится.
 */"## + r##"
(function () {
  'use strict';

  var MAX_DEPTH = 3;
  var STATUSES = ['pending', 'settle', 'timeout', 'reject'];

  function provenanceValid(value) {
    return !!value && !!value.source && typeof value.source.kind === 'string'
      && value.source.kind.length > 0 && typeof value.source.ref === 'string'
      && value.source.ref.trim().length > 0 && value.value !== undefined && value.value !== null;
  }

  function validate(graph) {
    if (!graph || !Array.isArray(graph.nodes) || !Array.isArray(graph.edges)) {
      return 'delegation graph payload missing';
    }
    var ids = {};
    for (var i = 0; i < graph.nodes.length; i++) {
      var node = graph.nodes[i];
      if (!provenanceValid(node.agent_id) || !provenanceValid(node.depth)) {
        return 'delegation node without provenance';
      }
      if (Number(node.depth.value) > MAX_DEPTH || Number(node.depth.value) < 0) {
        return 'delegation depth exceeds ' + MAX_DEPTH;
      }
      ids[String(node.agent_id.value)] = true;
    }
    for (var j = 0; j < graph.edges.length; j++) {
      var edge = graph.edges[j];
      if (!provenanceValid(edge.from) || !provenanceValid(edge.to)
        || !provenanceValid(edge.capability) || !provenanceValid(edge.status)
        || !provenanceValid(edge.escrow_txid)) {
        return 'delegation edge without provenance';
      }
      if (!ids[String(edge.from.value)] || !ids[String(edge.to.value)]) {
        return 'delegation edge references unknown agent';
      }
      if (STATUSES.indexOf(String(edge.status.value)) < 0) {
        return 'unknown delegation status';
      }
    }
    // Топологическая проверка ацикличности (алгоритм Кана, AI-6).
    var remaining = graph.nodes.map(function (node) { return String(node.agent_id.value); });
    var progress = true;
    while (remaining.length > 0 && progress) {
      var current = remaining.slice();
      progress = false;
      remaining = current.filter(function (id) {
        return graph.edges.some(function (edge) {
          return String(edge.to.value) === id
            && current.indexOf(String(edge.from.value)) >= 0;
        });
      });
      if (remaining.length < current.length) { progress = true; }
    }
    if (remaining.length > 0) { return 'delegation cycle detected'; }
    return null;
  }

  function element(tag, className, textContent) {
    var el = document.createElement(tag);
    if (className) { el.className = className; }
    if (textContent !== undefined) { el.textContent = String(textContent); }
    return el;
  }

  function filterSelect(bar, labelText, options, onChange) {
    var label = element('label', 'ph-field');
    label.appendChild(element('span', '', labelText));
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

  function create(container, options) {
    var config = options || {};
    var text = config.text || {};
    var onDrilldown = typeof config.onDrilldown === 'function' ? config.onDrilldown : function () {};
    var root = element('div', 'ph-dag');
    root.setAttribute('data-component', 'DelegationDag');
    container.appendChild(root);

    var view = { graph: null, agent: 'all', capability: 'all', status: 'all', selected: null };
    var sourcePrefix = text.__source || 'source';

    function valueRow(value) {
      var row = element('div', 'ph-value');
      row.setAttribute('data-component', 'ValueWithSource');
      row.setAttribute('data-source-kind', value.source.kind);
      row.setAttribute('data-source-ref', value.source.ref);
      row.appendChild(element('span', 'ph-value-text', value.value));
      row.appendChild(element('span', 'ph-value-source', sourcePrefix + ': ' + value.source.ref));
      return row;
    }

    function filteredEdges() {
      if (!view.graph) { return []; }
      return view.graph.edges.filter(function (edge) {
        if (view.agent !== 'all'
          && String(edge.from.value) !== view.agent && String(edge.to.value) !== view.agent) {
          return false;
        }
        if (view.capability !== 'all' && String(edge.capability.value) !== view.capability) {
          return false;
        }
        if (view.status !== 'all' && String(edge.status.value) !== view.status) {
          return false;
        }
        return true;
      });
    }

    function edgeForNode(agentId, edges) {
      for (var i = 0; i < edges.length; i++) {
        if (String(edges[i].from.value) === agentId) { return edges[i]; }
      }
      for (var j = 0; j < edges.length; j++) {
        if (String(edges[j].to.value) === agentId) { return edges[j]; }
      }
      return null;
    }

    function renderDetail(edge) {
      var existing = root.querySelector('[data-dag-detail]');
      if (existing) { existing.remove(); }
      if (!edge) { return; }
      var detail = element('div', 'ph-dag-detail');
      detail.setAttribute('data-dag-detail', 'escrow');
      detail.appendChild(element('span', '', 'escrow_txid: '));
      detail.appendChild(valueRow(edge.escrow_txid));
      if (edge.settle_txid && provenanceValid(edge.settle_txid)) {
        detail.appendChild(element('span', '', 'settle_txid: '));
        detail.appendChild(valueRow(edge.settle_txid));
      }
      root.appendChild(detail);
    }

    function selectNode(agentId, edges, focusElement) {
      view.selected = agentId;
      var edge = edgeForNode(agentId, edges);
      var nodes = root.querySelectorAll('.ph-dag-node');
      for (var i = 0; i < nodes.length; i++) {
        nodes[i].setAttribute('data-selected',
          nodes[i].getAttribute('data-agent') === agentId ? 'true' : 'false');
      }
      renderDetail(edge);
      if (focusElement && typeof focusElement.focus === 'function') { focusElement.focus(); }
      if (edge) { onDrilldown(edge, agentId); }
    }

    function render() {
      root.innerHTML = '';
      if (!view.graph || validate(view.graph)) {
        root.appendChild(element('p', 'ph-explorer-note', text.__unavailable || 'unavailable'));
        return;
      }
      var bar = element('div', 'ph-dag-toolbar');
      bar.setAttribute('data-dag-toolbar', 'filters');
      var agents = ['all'];
      var capabilities = ['all'];
      var graph = view.graph;
      for (var i = 0; i < graph.nodes.length; i++) {
        var agentId = String(graph.nodes[i].agent_id.value);
        if (agents.indexOf(agentId) < 0) { agents.push(agentId); }
        for (var c = 0; c < graph.nodes[i].capabilities.length; c++) {
          var cap = String(graph.nodes[i].capabilities[c].value);
          if (capabilities.indexOf(cap) < 0) { capabilities.push(cap); }
        }
      }
      filterSelect(bar, 'agent', agents, function (value) { view.agent = value; render(); });
      filterSelect(bar, 'capability', capabilities, function (value) {
        view.capability = value;
        render();
      });
      filterSelect(bar, 'status', ['all'].concat(STATUSES), function (value) {
        view.status = value;
        render();
      });
      root.appendChild(bar);

      var legend = element('div', 'ph-dag-legend');
      legend.appendChild(element('span', '', 'settle'));
      legend.appendChild(element('span', '', 'timeout'));
      legend.appendChild(element('span', '', 'reject'));
      legend.appendChild(element('span', '', 'depth <= ' + MAX_DEPTH));
      root.appendChild(legend);

      var edges = filteredEdges();
      var visibleAgents = {};
      for (var e = 0; e < edges.length; e++) {
        visibleAgents[String(edges[e].from.value)] = true;
        visibleAgents[String(edges[e].to.value)] = true;
      }

      // Раскладка по глубине (depth <= 3 подсвечивается атрибутом data-depth).
      var positions = {};
      var depth = {};
      var depthRows = {};
      for (var n = 0; n < graph.nodes.length; n++) {
        var node = graph.nodes[n];
        var id = String(node.agent_id.value);
        if (!visibleAgents[id]) { continue; }
        var d = Math.min(MAX_DEPTH, Number(node.depth.value));
        depth[id] = d;
        var row = depthRows[d] || 0;
        positions[id] = { x: 24 + d * 180, y: 28 + row * 68 };
        depthRows[d] = row + 1;
      }
      var maxDepth = 0;
      var maxRows = 1;
      for (var key in depthRows) {
        if (Object.prototype.hasOwnProperty.call(depthRows, key)) {
          maxDepth = Math.max(maxDepth, Number(key));
          maxRows = Math.max(maxRows, depthRows[key]);
        }
      }
      var svgNs = 'http://www.w3.org/2000/svg';
      var canvas = element('div', 'ph-dag-canvas');
      canvas.setAttribute('data-dag-canvas', 'svg');
      var svg = document.createElementNS(svgNs, 'svg');
      svg.setAttribute('class', 'ph-dag-svg');
      svg.setAttribute('viewBox', '0 0 ' + (60 + (maxDepth + 1) * 180) + ' ' + (56 + maxRows * 68));
      svg.setAttribute('role', 'group');
      svg.setAttribute('aria-label', text['agent-console.delegation-graph.title.default'] || 'delegation graph');

      for (var j = 0; j < edges.length; j++) {
        var edge = edges[j];
        var from = positions[String(edge.from.value)];
        var to = positions[String(edge.to.value)];
        if (!from || !to) { continue; }
        var path = document.createElementNS(svgNs, 'path');
        var x1 = from.x + 148;
        var y1 = from.y + 18;
        var x2 = to.x;
        var y2 = to.y + 18;
        path.setAttribute('d', 'M' + x1 + ' ' + y1 + ' C' + ((x1 + x2) / 2) + ' ' + y1
          + ' ' + ((x1 + x2) / 2) + ' ' + y2 + ' ' + x2 + ' ' + y2);
        path.setAttribute('class', 'ph-dag-edge');
        path.setAttribute('data-status', String(edge.status.value));
        path.setAttribute('data-source-kind', edge.escrow_txid.source.kind);
        path.setAttribute('data-source-ref', edge.escrow_txid.source.ref);
        path.setAttribute('data-escrow-txid', String(edge.escrow_txid.value));
        svg.appendChild(path);
      }

      var focusable = [];
      for (var k = 0; k < graph.nodes.length; k++) {
        var item = graph.nodes[k];
        var agent = String(item.agent_id.value);
        var pos = positions[agent];
        if (!pos) { continue; }
        var group = document.createElementNS(svgNs, 'g');
        group.setAttribute('class', 'ph-dag-node');
        group.setAttribute('tabindex', '0');
        group.setAttribute('role', 'button');
        group.setAttribute('data-agent', agent);
        group.setAttribute('data-depth', String(depth[agent]));
        var incoming = edges.filter(function (edge) { return String(edge.to.value) === agent; });
        var status = incoming.length > 0 ? String(incoming[0].status.value) : 'pending';
        group.setAttribute('data-status', status);
        group.setAttribute('data-selected', view.selected === agent ? 'true' : 'false');
        group.setAttribute('aria-label', agent + ' (depth ' + depth[agent] + ', ' + status + ')');
        var rect = document.createElementNS(svgNs, 'rect');
        rect.setAttribute('x', String(pos.x));
        rect.setAttribute('y', String(pos.y));
        rect.setAttribute('width', '148');
        rect.setAttribute('height', '36');
        rect.setAttribute('rx', '4');
        group.appendChild(rect);
        var label = document.createElementNS(svgNs, 'text');
        label.setAttribute('x', String(pos.x + 8));
        label.setAttribute('y', String(pos.y + 16));
        label.textContent = agent.length > 18 ? agent.slice(0, 18) + '...' : agent;
        group.appendChild(label);
        var depthLabel = document.createElementNS(svgNs, 'text');
        depthLabel.setAttribute('class', 'ph-dag-depth');
        depthLabel.setAttribute('x', String(pos.x + 8));
        depthLabel.setAttribute('y', String(pos.y + 30));
        depthLabel.textContent = 'depth ' + depth[agent] + ' / ' + status;
        group.appendChild(depthLabel);
        (function (currentAgent) {
          group.addEventListener('click', function () {
            selectNode(currentAgent, edges, null);
          });
          group.addEventListener('keydown', function (event) {
            var index = focusable.indexOf(group);
            var next = null;
            if (event.key === 'Enter' || event.key === ' ') {
              event.preventDefault();
              selectNode(currentAgent, edges, group);
              return;
            }
            if (event.key === 'ArrowRight' || event.key === 'ArrowDown') {
              next = focusable[(index + 1) % focusable.length];
            } else if (event.key === 'ArrowLeft' || event.key === 'ArrowUp') {
              next = focusable[(index - 1 + focusable.length) % focusable.length];
            } else { return; }
            event.preventDefault();
            if (next && typeof next.focus === 'function') { next.focus(); }
          });
        })(agent);
        svg.appendChild(group);
        focusable.push(group);
      }
      canvas.appendChild(svg);
      root.appendChild(canvas);

      // Табличная альтернатива для screen readers и drill-down до escrow_txid.
      var table = element('table', 'ph-dag-table');
      var caption = element('caption', '', 'delegation hops (escrow_txid + provenance)');
      table.appendChild(caption);
      var thead = document.createElement('thead');
      var headRow = document.createElement('tr');
      ['from', 'to', 'capability', 'status', 'escrow_txid'].forEach(function (heading) {
        var th = document.createElement('th');
        th.textContent = heading;
        headRow.appendChild(th);
      });
      thead.appendChild(headRow);
      table.appendChild(thead);
      var tbody = document.createElement('tbody');
      for (var m = 0; m < edges.length; m++) {
        var rowEdge = edges[m];
        var tr = document.createElement('tr');
        tr.setAttribute('data-status', String(rowEdge.status.value));
        tr.setAttribute('tabindex', '0');
        [rowEdge.from, rowEdge.to, rowEdge.capability, rowEdge.status, rowEdge.escrow_txid]
          .forEach(function (value) {
            var td = document.createElement('td');
            td.appendChild(element('span', 'ph-value-text', value.value));
            td.appendChild(element('span', 'ph-value-source', sourcePrefix + ': ' + value.source.ref));
            tr.appendChild(td);
          });
        (function (selectedEdge) {
          function drill() { selectNode(String(selectedEdge.from.value), edges, null); }
          tr.addEventListener('click', drill);
          tr.addEventListener('keydown', function (event) {
            if (event.key === 'Enter' || event.key === ' ') { event.preventDefault(); drill(); }
          });
        })(rowEdge);
        tbody.appendChild(tr);
      }
      table.appendChild(tbody);
      root.appendChild(table);

      if (Array.isArray(graph.unavailable_cards) && graph.unavailable_cards.length > 0) {
        var list = element('ul', 'ph-source-list');
        for (var u = 0; u < graph.unavailable_cards.length; u++) {
          var li = element('li', 'ph-source-item', sourcePrefix + ': ' + graph.unavailable_cards[u]);
          list.appendChild(li);
        }
        root.appendChild(list);
      }
      if (view.selected) { renderDetail(edgeForNode(view.selected, edges)); }
    }

    render();
    return {
      render: function (graph) { view.graph = graph; render(); },
      destroy: function () { root.remove(); }
    };
  }

  window.PHDelegationDag = { create: create, validate: validate, MAX_DEPTH: MAX_DEPTH };
})();
"##
}
