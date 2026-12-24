/* PH-S4B-U02 — FOUC-защита.
 * Подключать синхронно в <head> ДО подключения tokens.css:
 *   <script src="tools/design/theme/bootstrap.js"></script>
 *   <link rel="stylesheet" href="tools/design/tokens.css">
 * Тема применяется к <html data-theme="..."> до первого рендера.
 * При строгом CSP допустимо инлайнить этот же код с hash/nonce.
 */
(function () {
  'use strict';
  var KEY = 'ph-theme';
  var root = document.documentElement;
  var stored = null;
  try {
    stored = localStorage.getItem(KEY);
  } catch (e) {
    stored = null;
  }
  var theme = 'dark';
  if (stored === 'dark' || stored === 'light') {
    theme = stored;
  } else if (
    typeof window.matchMedia === 'function' &&
    window.matchMedia('(prefers-color-scheme: light)').matches
  ) {
    theme = 'light';
  }
  root.setAttribute('data-theme', theme);
  root.style.colorScheme = theme;
})();
