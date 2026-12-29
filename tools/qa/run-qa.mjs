/* PH-S4B-S10 — блокирующий QA-раннер эталонного CI-раннера.
 * Читает единственный источник tools/qa/qa-config.json (сгенерирован ph_ui_qa)
 * и выполняет: axe-core (WCAG AA), Lighthouse ≥ 90/90, screenshot-diff
 * и honesty-проверки DOM (AI-8 / V-UI-02 / ADR-PH-0009).
 *
 * Запуск: node tools/qa/run-qa.mjs [--update-baselines] [--only=axe,lighthouse,screenshots,honesty]
 */
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

import AxeBuilder from '@axe-core/playwright';
import lighthouse from 'lighthouse';
import { chromium } from 'playwright';
import pixelmatch from 'pixelmatch';
import { PNG } from 'pngjs';

import { startServer } from './server.mjs';

const QA_DIR = path.dirname(fileURLToPath(import.meta.url));
const ROOT = path.resolve(QA_DIR, '../..');
const CONFIG = JSON.parse(fs.readFileSync(path.join(QA_DIR, 'qa-config.json'), 'utf8'));

const args = new Set(process.argv.slice(2));
const UPDATE_BASELINES = args.has('--update-baselines');
const onlyArg = [...args].find((arg) => arg.startsWith('--only='));
const ONLY = onlyArg
  ? new Set(onlyArg.slice('--only='.length).split(','))
  : new Set(['axe', 'lighthouse', 'screenshots', 'honesty']);
const wants = (name) => ONLY.has(name);

function ensureDir(relative) {
  const full = path.join(ROOT, relative);
  fs.mkdirSync(full, { recursive: true });
  return full;
}

function writeJson(relative, value) {
  const full = ensureDir(relative);
  fs.writeFileSync(full, JSON.stringify(value, null, 2) + '\n', 'utf8');
}

function median(values) {
  const sorted = [...values].sort((a, b) => a - b);
  return sorted[Math.floor(sorted.length / 2)];
}

function targetUrl(baseUrl, target) {
  const url = new URL(target.page, baseUrl);
  if (target.state_param) {
    url.searchParams.set('state', target.state_param);
  }
  return url.toString();
}

async function settle(page) {
  await page.waitForLoadState('load');
  await page.evaluate(async () => {
    if (document.fonts && document.fonts.ready) {
      await document.fonts.ready;
    }
    await new Promise((resolve) =>
      requestAnimationFrame(() => requestAnimationFrame(resolve)),
    );
  });
}

async function preparePage(page, baseUrl, target) {
  await page.goto(targetUrl(baseUrl, target), { waitUntil: 'load' });
  await settle(page);
  if (target.action === 'open_palette') {
    await page.evaluate(() => {
      if (window.PHInteractivity) {
        window.PHInteractivity.open();
      }
    });
    await page.locator('[role="dialog"][aria-modal="true"]').waitFor({ state: 'visible' });
    await settle(page);
  }
}

async function runAxe(browser, baseUrl) {
  const results = [];
  const details = [];
  const context = await browser.newContext({
    viewport: {
      width: CONFIG.runner.viewport.width,
      height: CONFIG.runner.viewport.height,
    },
    deviceScaleFactor: CONFIG.runner.viewport.device_scale_factor,
    reducedMotion: CONFIG.runner.viewport.reduced_motion,
    locale: CONFIG.runner.base_locale,
  });
  const page = await context.newPage();
  try {
    for (const target of CONFIG.targets.axe) {
      await preparePage(page, baseUrl, target);
      const report = await new AxeBuilder({ page })
        .withTags(CONFIG.gates.axe.tags)
        .analyze();
      const violations = report.violations.length;
      results.push({
        id: target.id,
        violations,
        passes: report.passes.length,
        tags: CONFIG.gates.axe.tags,
      });
      if (violations > 0) {
        details.push({
          id: target.id,
          page: target.page,
          violations: report.violations.map((item) => ({
            id: item.id,
            impact: item.impact,
            help: item.help,
            nodes: item.nodes.length,
            targets: item.nodes.map((node) => node.target),
          })),
        });
        console.error(`[axe] FAIL ${target.id}: ${violations} violations`);
      } else {
        console.log(`[axe] PASS ${target.id} (${report.passes.length} checks)`);
      }
    }
  } finally {
    await context.close();
  }
  writeJson('docs/SPEC/qa-results/axe-details.json', details);
  return results;
}

async function runLighthouse(baseUrl) {
  const results = [];
  process.env.CHROME_PATH = chromium.executablePath();
  const gate = CONFIG.gates.lighthouse;
  for (const target of CONFIG.targets.lighthouse) {
    const url = targetUrl(baseUrl, target);
    const perfRuns = [];
    const a11yRuns = [];
    for (let index = 0; index < gate.runs; index += 1) {
      const lhr = await lighthouse(url, {
        output: 'json',
        logLevel: 'error',
        onlyCategories: gate.only_categories,
        formFactor: 'desktop',
        screenEmulation: {
          mobile: false,
          width: CONFIG.runner.viewport.width,
          height: CONFIG.runner.viewport.height,
          deviceScaleFactor: CONFIG.runner.viewport.device_scale_factor,
          disabled: false,
        },
        throttlingMethod: gate.throttling_method,
        throttling: {
          rttMs: 40,
          throughputKbps: 10240,
          cpuSlowdownMultiplier: 1,
          requestLatencyMs: 0,
          downloadThroughputKbps: 0,
          uploadThroughputKbps: 0,
        },
        chromeFlags: ['--no-sandbox', '--disable-dev-shm-usage', '--headless=new'],
      });
      const parsed = typeof lhr === 'string' ? JSON.parse(lhr) : lhr;
      perfRuns.push(Math.round((parsed.categories.performance.score || 0) * 100));
      a11yRuns.push(Math.round((parsed.categories.accessibility.score || 0) * 100));
    }
    const performance = median(perfRuns);
    const accessibility = median(a11yRuns);
    results.push({ id: target.id, runs: perfRuns, performance, accessibility });
    const status =
      performance >= gate.min_performance && accessibility >= gate.min_accessibility
        ? 'PASS'
        : 'FAIL';
    console.log(
      `[lighthouse] ${status} ${target.id}: performance=${performance} accessibility=${accessibility} runs=${perfRuns.join(',')}`,
    );
  }
  return results;
}

async function checkHonesty(page) {
  return page.evaluate(() => {
    const visible = (element) => {
      if (!element) return false;
      const style = window.getComputedStyle(element);
      return (
        style.visibility !== 'hidden' &&
        style.display !== 'none' &&
        element.getClientRects().length > 0
      );
    };
    const badge = [
      ...document.querySelectorAll('[data-component="UnavailableBadge"], .fixture-unavailable'),
    ].find(visible);
    const unavailableBadge =
      !!badge && /unavailable|недоступно|不可用/i.test(badge.textContent || '');
    const values = [...document.querySelectorAll('[data-component="ValueWithSource"]')];
    const provenance =
      values.length === 0 ||
      values.every(
        (element) =>
          visible(element) &&
          !!element.getAttribute('data-source-kind') &&
          !!element.getAttribute('data-source-ref'),
      );
    const fakeValues = [...document.querySelectorAll('.ph-value-text')].filter((element) =>
      /\d/.test(element.textContent || ''),
    ).length;
    const bodyText = document.body.innerText || '';
    const privateKeys = (
      bodyText.match(/0x[0-9a-fA-F]{64}|PRIVATE KEY|private_key|secret_key|seed phrase/gi) || []
    ).length;
    return { unavailableBadge, provenance, fakeValues, privateKeys };
  });
}

async function runScreenshots(browser, baseUrl) {
  const results = [];
  const honesty = [];
  const gate = CONFIG.gates.screenshot_diff;
  const baselineDir = ensureDir(gate.baseline_dir);
  const diffDir = ensureDir(path.join(gate.results_dir, 'diffs'));

  const context = await browser.newContext({
    viewport: {
      width: CONFIG.runner.viewport.width,
      height: CONFIG.runner.viewport.height,
    },
    deviceScaleFactor: CONFIG.runner.viewport.device_scale_factor,
    reducedMotion: CONFIG.runner.viewport.reduced_motion,
    locale: CONFIG.runner.base_locale,
  });
  const page = await context.newPage();
  try {
    for (const target of CONFIG.targets.screenshots) {
      await preparePage(page, baseUrl, target);
      const actualPng = await page.screenshot({
        animations: gate.animations,
        caret: 'hide',
        fullPage: false,
      });
      const baselinePath = path.join(baselineDir, `${target.id}.png`);
      const relativeBaseline = path.posix.join(gate.baseline_dir, `${target.id}.png`);
      const actual = PNG.sync.read(actualPng);
      let status = 'match';
      let diffRatioBps = 0;

      if (UPDATE_BASELINES || !fs.existsSync(baselinePath)) {
        fs.writeFileSync(baselinePath, actualPng);
        status = 'match';
        if (!UPDATE_BASELINES) {
          status = 'missing_baseline';
        }
      } else {
        const expected = PNG.sync.read(fs.readFileSync(baselinePath));
        if (expected.width !== actual.width || expected.height !== actual.height) {
          status = 'diff';
          diffRatioBps = gate.max_diff_pixel_ratio_bps + 1;
        } else {
          const diff = new PNG({ width: actual.width, height: actual.height });
          const changed = pixelmatch(
            expected.data,
            actual.data,
            diff.data,
            actual.width,
            actual.height,
            { threshold: gate.threshold_bps / 10000 },
          );
          diffRatioBps = Math.round((changed / (actual.width * actual.height)) * 10000);
          status =
            diffRatioBps <= gate.max_diff_pixel_ratio_bps ? 'match' : 'diff';
          if (status === 'diff') {
            fs.writeFileSync(path.join(diffDir, `${target.id}.png`), PNG.sync.write(diff));
          }
        }
      }

      results.push({
        id: target.id,
        baseline: relativeBaseline,
        diff_ratio_bps: diffRatioBps,
        status,
      });
      if (wants('honesty')) {
        const dom = await checkHonesty(page);
        honesty.push({
          id: target.id,
          unavailable_badge: dom.unavailableBadge,
          provenance: dom.provenance,
          fake_values: dom.fakeValues,
          private_keys: dom.privateKeys,
        });
      }
      console.log(`[screenshot-diff] ${status.toUpperCase()} ${target.id} (${diffRatioBps} bps)`);
    }
  } finally {
    await context.close();
  }
  return { screenshots: results, honesty };
}

const { server, port } = await startServer();
const baseUrl = `http://127.0.0.1:${port}/`;
const browser = await chromium.launch({
  headless: true,
  args: ['--no-sandbox', '--disable-dev-shm-usage'],
});

const report = {
  work_item: CONFIG.work_item,
  runner: {
    os: CONFIG.runner.os,
    node: process.version,
    rustc: CONFIG.runner.rust_toolchain,
    axe_core: CONFIG.tools.axe_core,
    lighthouse: CONFIG.tools.lighthouse,
    playwright: CONFIG.tools.playwright,
  },
  axe: [],
  lighthouse: [],
  screenshots: [],
  honesty: [],
  ci: {
    no_mock_in_prod: process.env.PH_QA_NO_MOCK === 'true',
    i18n_parity: process.env.PH_QA_I18N_PARITY === 'true',
  },
};

let failed = false;
try {
  if (wants('axe')) {
    report.axe = await runAxe(browser, baseUrl);
    failed ||= report.axe.some((item) => item.violations > CONFIG.gates.axe.max_violations);
  }
  if (wants('lighthouse')) {
    report.lighthouse = await runLighthouse(baseUrl);
    failed ||= report.lighthouse.some(
      (item) =>
        item.performance < CONFIG.gates.lighthouse.min_performance ||
        item.accessibility < CONFIG.gates.lighthouse.min_accessibility,
    );
  }
  if (wants('screenshots') || wants('honesty')) {
    const shotResult = await runScreenshots(browser, baseUrl);
    report.screenshots = shotResult.screenshots;
    report.honesty = shotResult.honesty;
    failed ||= report.screenshots.some(
      (item) =>
        item.status !== 'match' ||
        item.diff_ratio_bps > CONFIG.gates.screenshot_diff.max_diff_pixel_ratio_bps,
    );
    failed ||= report.honesty.some(
      (item) =>
        !item.unavailable_badge ||
        !item.provenance ||
        item.fake_values > 0 ||
        item.private_keys > 0,
    );
  }
  failed ||= !report.ci.no_mock_in_prod || !report.ci.i18n_parity;
} finally {
  await browser.close();
  server.close();
}

const outName = wants('axe') && wants('lighthouse') && wants('screenshots') && wants('honesty')
  ? 'docs/SPEC/qa-results/qa-results.json'
  : 'docs/SPEC/qa-results/qa-results-partial.json';
writeJson(outName, report);
console.log(`PH-S4B-S10 QA: ${failed ? 'FAIL' : 'PASS'} → ${outName}`);
if (failed) {
  process.exitCode = 1;
}
