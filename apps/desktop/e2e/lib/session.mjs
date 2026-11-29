import { mkdirSync } from "node:fs";
import { join } from "node:path";

import { remote } from "webdriverio";

import { DRIVER_PORT, E2E_DIR, appBinary } from "./environment.mjs";

const WAIT = 20000;

export async function openApp() {
  return remote({
    hostname: "127.0.0.1",
    port: DRIVER_PORT,
    logLevel: "warn",
    connectionRetryCount: 1,
    capabilities: {
      "wdio:enforceWebDriverClassic": true,
      "tauri:options": { application: appBinary() },
    },
  });
}

export async function closeApp(browser) {
  if (browser) await browser.deleteSession().catch(() => undefined);
}

export async function screenshotOnFailure(browser, name, error) {
  const directory = process.env.HOMEDECK_E2E_ARTIFACTS || join(E2E_DIR, "artifacts");
  mkdirSync(directory, { recursive: true });
  const file = join(directory, `${name.replace(/[^a-z0-9]+/gi, "-")}.png`);
  await browser.saveScreenshot(file).catch(() => undefined);
  console.error(`e2e: "${name}" failed (${error.message}); screenshot at ${file}`);
}

export async function acceptConsentIfShown(browser) {
  const dialog = await browser.$('[aria-labelledby="consent-title"]');
  await browser.waitUntil(
    async () =>
      (await dialog.isExisting()) || (await browser.$('[data-testid="module-pack"]').isExisting()),
    { timeout: WAIT, timeoutMsg: "neither the consent gate nor the workspace appeared" },
  );
  if (await dialog.isExisting()) {
    await dialog.$("footer .btn-primary").click();
    await dialog.waitForExist({ reverse: true, timeout: WAIT });
  }
}

export async function activeModule(browser) {
  return browser.execute(
    () =>
      document.querySelector('nav [data-testid^="module-"][aria-current="page"]')?.dataset.testid ??
      null,
  );
}

export async function waitForModule(browser, id) {
  await browser.waitUntil(async () => (await activeModule(browser)) === `module-${id}`, {
    timeout: WAIT,
    timeoutMsg: `module ${id} never became the active one`,
  });
}

export async function pressAlt(browser, digit) {
  await browser.keys(["Alt", String(digit)]);
}

export async function pressDigit(browser, digit) {
  await browser.keys([String(digit)]);
}

export async function waitForRows(browser, testId, atLeast = 1) {
  await browser.waitUntil(
    async () => (await browser.$$(`[data-testid="${testId}"]`).length) >= atLeast,
    {
      timeout: WAIT,
      timeoutMsg: `no ${testId} rows appeared`,
    },
  );
}

export async function dockPosition(browser) {
  return (await browser.$('[data-testid="dock-position"]').getText()).replace(/\s+/g, "");
}

export async function waitForSlide(browser, position) {
  await browser.waitUntil(async () => (await dockPosition(browser)).startsWith(position), {
    timeout: WAIT,
    timeoutMsg: `slide ${position} never became the active one`,
  });
}
