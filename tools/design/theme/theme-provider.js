/* PH-S4B-U02 — стек-независимый провайдер темизации (ADR-PH-0007).
 * Dark-first + light через [data-theme]; выбор сохраняется в localStorage['ph-theme'];
 * дефолт — prefers-color-scheme (light -> light, иначе dark).
 * После bootstrap.js не вызывает вспышки: initial-состояние уже применено до рендера.
 * Интеграция с выбранным rendering-стеком — PH-S4B-U12 (после ADR-PH-0008 amendment).
 */
(function (global) {
  'use strict';
  var KEY = 'ph-theme';
  var THEMES = ['dark', 'light'];
  var listeners = [];
  var media =
    typeof global.matchMedia === 'function'
      ? global.matchMedia('(prefers-color-scheme: light)')
      : null;

  function systemTheme() {
    return media && media.matches ? 'light' : 'dark';
  }

  function storedTheme() {
    try {
      var value = global.localStorage.getItem(KEY);
      return THEMES.indexOf(value) !== -1 ? value : null;
    } catch (e) {
      return null;
    }
  }

  function apply(theme) {
    var root = global.document.documentElement;
    root.setAttribute('data-theme', theme);
    root.style.colorScheme = theme;
    for (var i = 0; i < listeners.length; i++) {
      listeners[i](theme);
    }
    return theme;
  }

  function getTheme() {
    var attr = global.document.documentElement.getAttribute('data-theme');
    return THEMES.indexOf(attr) !== -1 ? attr : storedTheme() || systemTheme();
  }

  function setTheme(theme) {
    if (THEMES.indexOf(theme) === -1) {
      return getTheme();
    }
    try {
      global.localStorage.setItem(KEY, theme);
    } catch (e) {
      /* storage недоступен: тема применяется на текущую сессию */
    }
    return apply(theme);
  }

  function useSystemTheme() {
    try {
      global.localStorage.removeItem(KEY);
    } catch (e) {
      /* storage недоступен */
    }
    return apply(systemTheme());
  }

  function subscribe(listener) {
    listeners.push(listener);
    return function () {
      var index = listeners.indexOf(listener);
      if (index !== -1) {
        listeners.splice(index, 1);
      }
    };
  }

  function onSystemChange() {
    if (storedTheme() === null) {
      apply(systemTheme());
    }
  }

  if (media && typeof media.addEventListener === 'function') {
    media.addEventListener('change', onSystemChange);
  } else if (media && typeof media.addListener === 'function') {
    media.addListener(onSystemChange);
  }

  global.PHTheme = {
    KEY: KEY,
    THEMES: THEMES,
    getTheme: getTheme,
    setTheme: setTheme,
    useSystemTheme: useSystemTheme,
    subscribe: subscribe
  };
})(window);
