// Real-window end-to-end run: starts `tauri-driver`, runs the suite against the release
// binary through it, and tears everything down. Not part of `cargo xtask gate`.
import { spawn, spawnSync } from "node:child_process";
import { existsSync, mkdirSync, readdirSync, rmSync } from "node:fs";
import net from "node:net";
import { join } from "node:path";

import {
  APP_PROCESS,
  DRIVER_PORT,
  E2E_DIR,
  appBinary,
  appIsRunning,
  isolatedProfile,
  onPath,
  stopApp,
} from "./lib/environment.mjs";

function refuse(message) {
  console.error(`e2e: ${message}`);
  process.exit(2);
}

function nativeDriver() {
  if (process.platform === "win32") {
    const found = process.env.MSEDGEDRIVER || onPath("msedgedriver");
    if (!found || !existsSync(found)) {
      refuse(
        "msedgedriver not found. Download the build that matches the installed WebView2 " +
          "runtime (https://developer.microsoft.com/microsoft-edge/tools/webdriver/), then " +
          "put it on PATH or set MSEDGEDRIVER to its full path.",
      );
    }
    return ["--native-driver", found];
  }
  if (!onPath("WebKitWebDriver")) {
    refuse("WebKitWebDriver not found; on Debian/Ubuntu install the webkit2gtk-driver package.");
  }
  return [];
}

function waitForPort(port, timeoutMs) {
  const deadline = Date.now() + timeoutMs;
  return new Promise((resolveWait, rejectWait) => {
    const attempt = () => {
      const socket = net.connect(port, "127.0.0.1");
      socket.once("connect", () => {
        socket.destroy();
        resolveWait();
      });
      socket.once("error", () => {
        socket.destroy();
        if (Date.now() > deadline) rejectWait(new Error(`nothing listens on port ${port}`));
        else setTimeout(attempt, 200);
      });
    };
    attempt();
  });
}

/** The closing app and its web view can still be writing, and a leftover is not a failure. */
function removeProfile(home) {
  try {
    rmSync(home, { recursive: true, force: true, maxRetries: 10, retryDelay: 500 });
  } catch (error) {
    console.warn(`e2e: the temporary profile ${home} was left behind: ${error.message}`);
  }
}

async function main() {
  if (process.platform === "darwin") {
    refuse("macOS has no WebDriver for WKWebView, so the real-window suite cannot run there.");
  }
  const app = appBinary();
  if (!existsSync(app)) {
    refuse(
      `no release binary at ${app}. Build the frontend, then: ` +
        "cargo build --release -p homedeck-desktop --features tauri/custom-protocol",
    );
  }
  if (!onPath("tauri-driver")) {
    refuse("tauri-driver not found; run `cargo install tauri-driver --locked`.");
  }
  if (appIsRunning()) {
    refuse(`${APP_PROCESS} is already running; the app is single-instance, so close it first.`);
  }
  const driverArgs = nativeDriver();

  const profile = isolatedProfile();
  const artifacts = process.env.HOMEDECK_E2E_ARTIFACTS || join(E2E_DIR, "artifacts");
  mkdirSync(artifacts, { recursive: true });

  const driver = spawn("tauri-driver", ["--port", String(DRIVER_PORT), ...driverArgs], {
    env: { ...process.env, ...profile.env },
    stdio: "inherit",
  });
  let exitCode = 1;
  try {
    await waitForPort(DRIVER_PORT, 15000);
    const tests = readdirSync(join(E2E_DIR, "tests"))
      .filter((name) => name.endsWith(".test.mjs"))
      .map((name) => join("tests", name));
    const result = spawnSync(
      process.execPath,
      ["--test", "--test-concurrency=1", "--test-timeout=120000", ...tests],
      {
        cwd: E2E_DIR,
        stdio: "inherit",
        env: { ...process.env, HOMEDECK_E2E_APP: app, HOMEDECK_E2E_ARTIFACTS: artifacts },
      },
    );
    exitCode = result.status ?? 1;
  } finally {
    driver.kill();
    if (process.platform === "win32") {
      spawnSync("taskkill", ["/F", "/T", "/PID", String(driver.pid)], { stdio: "ignore" });
    }
    if (appIsRunning()) stopApp();
    removeProfile(profile.home);
  }
  process.exit(exitCode);
}

main().catch((error) => {
  console.error(error);
  stopApp();
  process.exit(1);
});
