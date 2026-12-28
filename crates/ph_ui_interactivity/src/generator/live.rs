//! Генератор `tools/design/interactivity/live.js`: подписки, reconnect, Offline, инкрементальность.

use crate::generator::embedded_catalog;
use crate::GENERATED_NOTICE;

const LIVE_JS_TEMPLATE: &str = r#"/* __GENERATED_NOTICE__ — PH-S4B-U08: стек-независимый слой live-подписок.
 * Honesty (AI-8): обрыв → OfflineBanner + offline у затронутых блоков; штамп последнего
 * обновления только с provenance; без транспорта — unavailable, без фиктивных дат/чисел.
 * Инкрементальные апдейты: обновляются только блоки из маршрутов ph_ui_screens §3.
 */
(function (global) {
  'use strict';

  var CATALOG = __EMBEDDED_CATALOG__;
  var META = CATALOG.__meta;
  var ALLOWED = ['finalized', 'witness_round', 'anchor'];

  var state = {
    adapter: null,
    close: null,
    timer: null,
    attempt: 0,
    status: 'unavailable',
    lastUpdate: null
  };

  function byId(id) { return global.document.getElementById(id); }
  function t(key) {
    var locale = (global.PHInteractivity && global.PHInteractivity.getLocale())
      || global.document.body.getAttribute('data-locale') || 'en';
    var loc = CATALOG[locale] || CATALOG.en;
    return loc[key] || key;
  }
  function labels() {
    var locale = (global.PHInteractivity && global.PHInteractivity.getLocale())
      || global.document.body.getAttribute('data-locale') || 'en';
    return CATALOG[locale] || CATALOG.en;
  }
  function subscribedSlots() {
    return Array.prototype.slice.call(
      global.document.querySelectorAll('[data-live-subscribed="true"]')
    );
  }
  function setStatus(status) {
    state.status = status;
    global.document.body.setAttribute('data-live', status);
    var bar = byId('ph-live-status');
    if (!bar) { return; }
    bar.setAttribute('data-live-state', status);
    var badge = bar.querySelector('.ph-badge');
    if (badge) {
      badge.textContent = status === 'unavailable' ? labels().__unavailable
        : status === 'offline' ? labels().__offline
        : status === 'partial' ? labels().__partial
        : status;
      badge.setAttribute('data-component',
        status === 'unavailable' ? 'UnavailableBadge'
        : status === 'offline' ? 'OfflineBanner' : 'StateBadge');
    }
    var label = byId('ph-live-label');
    if (label) {
      label.textContent = status === 'connected' ? t('live.connected')
        : status === 'offline' ? t('live.offline')
        : status === 'partial' ? t('live.degraded')
        : t('live.unavailable');
    }
  }
  function setStamp(source) {
    var stamp = byId('ph-live-stamp');
    if (!stamp) { return; }
    var loc = labels();
    if (!source || typeof source.kind !== 'string' || typeof source.ref !== 'string'
      || source.ref.trim().length === 0) {
      state.lastUpdate = null;
      stamp.setAttribute('data-live-stamp', 'unavailable');
      stamp.setAttribute('title', 'network.connection');
      stamp.textContent = t('live.last_update') + ': ' + loc.__unavailable;
      return;
    }
    state.lastUpdate = { kind: source.kind, ref: source.ref, proposal: !!source.proposal };
    stamp.setAttribute('data-live-stamp', 'ready');
    stamp.setAttribute('data-source-kind', source.kind);
    stamp.setAttribute('data-source-ref', source.ref);
    stamp.setAttribute('title', loc.__source + ': ' + source.ref);
    stamp.textContent = t('live.last_update') + ': ' + source.ref + ' (' + loc.__source + ': ' + source.kind + ')';
  }
  function applyPatch(blockId, action) {
    var slot = global.document.querySelector('[data-block-slot="' + blockId + '"]');
    if (!slot) { return; }
    // Инкрементальный апдейт: только атрибут одного блока, без перерисовки экрана.
    slot.setAttribute('data-live-action', action);
    var block = slot.querySelector('[data-block]');
    if (block && action === 'offline') {
      block.setAttribute('data-state', 'offline');
      var banner = block.querySelector('.ph-offline');
      if (banner) { banner.setAttribute('data-stale', 'true'); }
    } else if (block && action === 'deferred') {
      slot.setAttribute('data-live-deferred', 'true');
      block.setAttribute('data-state', 'partial');
    } else if (block && action === 'refresh') {
      slot.removeAttribute('data-live-deferred');
    }
  }
  function blocksForEvent(kind) {
    var routes = META.live_routes || {};
    return Array.isArray(routes[kind]) ? routes[kind] : [];
  }
  function handleEvent(event) {
    if (!event || event.type === 'offline') {
      setStatus('offline');
      var slots = subscribedSlots();
      for (var i = 0; i < slots.length; i++) {
        var id = slots[i].getAttribute('data-block-slot');
        if (id) { applyPatch(id, 'offline'); }
      }
      scheduleReconnect();
      return;
    }
    if (event.type === 'reconnected') {
      state.attempt = 0;
      setStatus('connected');
      var reconnected = subscribedSlots();
      for (var j = 0; j < reconnected.length; j++) {
        var reconnectedId = reconnected[j].getAttribute('data-block-slot');
        if (reconnectedId) { applyPatch(reconnectedId, 'reload'); }
      }
      return;
    }
    if (ALLOWED.indexOf(event.type) < 0) { return; }
    // Коалесцинг по блоку + ограничение частоты на слабом железе.
    var unique = [];
    var candidates = blocksForEvent(event.type);
    for (var k = 0; k < candidates.length; k++) {
      if (unique.indexOf(candidates[k]) < 0) { unique.push(candidates[k]); }
    }
    var limit = META.max_patches_per_flush || 8;
    var ready = unique.slice(0, limit);
    var overflow = unique.slice(limit);
    for (var m = 0; m < ready.length; m++) { applyPatch(ready[m], 'refresh'); }
    for (var n = 0; n < overflow.length; n++) { applyPatch(overflow[n], 'deferred'); }
    setStatus(overflow.length > 0 ? 'partial' : 'connected');
    setStamp(event.source);
  }
  function delayForAttempt(attempt) {
    var delay = META.initial_backoff_ms || 500;
    var max = META.max_backoff_ms || 30000;
    for (var i = 0; i < attempt && delay < max; i++) {
      delay = Math.min(delay * 2, max);
    }
    return delay;
  }
  function scheduleReconnect() {
    if (state.timer !== null) { global.clearTimeout(state.timer); }
    var delay = delayForAttempt(state.attempt);
    state.attempt = Math.min(state.attempt + 1, META.max_backoff_attempts || 6);
    global.document.body.setAttribute('data-reconnect-delay-ms', String(delay));
    state.timer = global.setTimeout(function () {
      state.timer = null;
      start(state.adapter);
    }, delay);
  }
  function closeCurrent() {
    if (state.close && typeof state.close === 'function') {
      try { state.close(); } catch (e) { /* закрытие не должно ломать UI */ }
    }
    state.close = null;
  }
  function start(adapter) {
    closeCurrent();
    state.adapter = adapter || state.adapter;
    if (!state.adapter || typeof state.adapter.subscribe !== 'function') {
      setStatus('unavailable');
      setStamp(null);
      return false;
    }
    try {
      var close = state.adapter.subscribe(ALLOWED, handleEvent);
      if (typeof close !== 'function') { throw new Error('invalid subscription'); }
      state.close = close;
      state.attempt = 0;
      setStatus('connected');
      setStamp(null);
      return true;
    } catch (error) {
      setStatus('unavailable');
      setStamp(null);
      return false;
    }
  }
  function stop() {
    if (state.timer !== null) { global.clearTimeout(state.timer); state.timer = null; }
    closeCurrent();
    setStatus('unavailable');
  }
  function focusBlock(target) {
    var slot = global.document.querySelector('[data-block-slot="' + target + '"]');
    if (!slot) { return; }
    var focusable = slot.querySelector('[tabindex="0"], button, a[href]');
    if (focusable && typeof focusable.focus === 'function') { focusable.focus(); }
  }

  global.PHLive = {
    start: start,
    stop: stop,
    setAdapter: start,
    onEvent: handleEvent,
    focusBlock: focusBlock,
    delayForAttempt: delayForAttempt,
    status: function () { return state.status; },
    lastUpdate: function () { return state.lastUpdate; }
  };
})(window);
"#;

/// Ванильный JS слоя live-подписок, reconnect и инкрементальных апдейтов.
pub fn live_js() -> String {
    LIVE_JS_TEMPLATE
        .replace("__GENERATED_NOTICE__", GENERATED_NOTICE)
        .replace("__EMBEDDED_CATALOG__", &embedded_catalog())
}
