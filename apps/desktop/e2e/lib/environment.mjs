import { spawnSync } from "node:child_process";
import { existsSync, mkdtempSync } from "node:fs";
import { tmpdir } from "node:os";
import { delimiter, dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

export const E2E_DIR = resolve(dirname(fileURLToPath(import.meta.url)), "..");
export const REPO_ROOT = resolve(E2E_DIR, "..", "..", "..");
export const DRIVER_PORT = 4444;
export const SECRET_VARIABLE = "CODEPACK_E2E_API_TOKEN";
export const SECRET_VALUE = "codepack-e2e-not-a-real-secret";
export const APP_PROCESS =
  process.platform === "win32" ? "codepack-desktop.exe" : "codepack-desktop";

export function appBinary() {
  if (process.env.CODEPACK_E2E_APP) return resolve(process.env.CODEPACK_E2E_APP);
  return join(REPO_ROOT, "target", "release", APP_PROCESS);
}

export function onPath(name) {
  const names = process.platform === "win32" ? [`${name}.exe`, name] : [name];
  for (const directory of (process.env.PATH ?? "").split(delimiter)) {
    for (const candidate of names) {
      const full = join(directory, candidate);
      if (directory && existsSync(full)) return full;
    }
  }
  return null;
}

export function appIsRunning() {
  if (process.platform === "win32") {
    const listing = spawnSync(
      "tasklist",
      ["/FI", `IMAGENAME eq ${APP_PROCESS}`, "/FO", "CSV", "/NH"],
      { encoding: "utf8" },
    );
    return (listing.stdout ?? "").toLowerCase().includes(APP_PROCESS);
  }
  return spawnSync("pgrep", ["-x", APP_PROCESS]).status === 0;
}

export function stopApp() {
  if (process.platform === "win32") {
    spawnSync("taskkill", ["/F", "/T", "/IM", APP_PROCESS], { stdio: "ignore" });
  } else {
    spawnSync("pkill", ["-x", APP_PROCESS], { stdio: "ignore" });
  }
}

/**
 * A throwaway home for the app under test. Settings, history and the webview's own
 * storage (the consent record) all resolve below it, so a run neither reads nor writes
 * the real profile of whoever runs it.
 */
export function isolatedProfile() {
  const home = mkdtempSync(join(tmpdir(), "codepack-e2e-"));
  // USERPROFILE is left alone on Windows: moving it makes WebView2 fail to start
  // ("DevToolsActivePort file doesn't exist"). The app keeps its files under APPDATA and
  // LOCALAPPDATA there, and WebView2's own profile lives under LOCALAPPDATA.
  const where =
    process.platform === "win32"
      ? {
          APPDATA: join(home, "AppData", "Roaming"),
          LOCALAPPDATA: join(home, "AppData", "Local"),
        }
      : {
          HOME: home,
          XDG_CONFIG_HOME: join(home, ".config"),
          XDG_DATA_HOME: join(home, ".local", "share"),
          XDG_STATE_HOME: join(home, ".local", "state"),
          XDG_CACHE_HOME: join(home, ".cache"),
        };
  return { home, env: { ...where, [SECRET_VARIABLE]: SECRET_VALUE } };
}
