// wait-for-dev.js — Starts the Vite dev server and waits until it accepts
// connections on port 1420 before exiting, so Tauri only loads the WebView
// once the frontend is actually serving.
//
// Used as `beforeDevCommand` in src-tauri/tauri.conf.json.
//
// This prevents the ERR_CONNECTION_REFUSED / blank-page race condition where
// Tauri navigates the WebView to http://localhost:1420 before Vite has
// finished cold-starting (plugin init, dependency pre-bundling, HMR setup).
//
// Process lifecycle:
//   - Spawns `npm run dev` detached so Vite outlives this script (Tauri needs
//     the server running after beforeDevCommand exits).
//   - Shows Vite stdout/stderr (stdio inherited) so startup errors surface
//     instead of being silently swallowed.
//   - Kills Vite on timeout or failure so no orphaned process holds port 1420.

import { spawn } from "child_process";
import http from "http";

const PORT = 1420;
const READY_TIMEOUT_MS = 120_000; // 2 minutes max wait
const POLL_INTERVAL_MS = 500;

// Start Vite in the background (detached so it survives this script exiting).
// Inherit stdio so Vite startup/port errors are visible instead of swallowed.
// `shell: true` is required on Windows: `npm` is a `.cmd` batch file that
// Node cannot spawn directly (spawn ENOENT / EINVAL). `cmd /c npm run dev`
// launches Vite while keeping stdio inherited and detached.
const vite = spawn("npm", ["run", "dev"], {
  stdio: "inherit",
  detached: true,
  shell: true,
  windowsHide: true,
});
vite.unref();

// Track whether Vite has been successfully started so we can clean up on failure.
let viteReleased = false;

// Kill Vite on failure/timeout so no orphaned process holds port 1420.
function killVite() {
  if (viteReleased) return;
  viteReleased = true;
  try {
    // tree: true kills the whole process tree on Windows so Vite (a grandchild
    // of the npm/cmd wrapper spawned via shell: true) does not survive as an
    // orphan holding port 1420 after this script exits or fails.
    vite.kill("SIGTERM", { tree: true });
  } catch {
    // Ignore errors killing an already-exited process.
  }
}

// Poll the dev server until it accepts connections and responds successfully.
// Uses `localhost` (not `127.0.0.1`) so Windows tries both IPv4 (127.0.0.1)
// and IPv6 ([::1]), matching Vite's host: false / all-interface binding.
// Only accepts 2xx/3xx responses to avoid false positives from unrelated servers.
const waitForReady = () => {
  return new Promise((resolve, reject) => {
    const start = Date.now();
    const attempt = () => {
      const req = http
        .get(`http://localhost:${PORT}/`, (res) => {
          // Only accept successful HTTP responses (2xx/3xx), not 404/500 from unrelated servers.
          if (res.statusCode >= 200 && res.statusCode < 400) {
            resolve();
          } else {
            // Server responded but with an error status - keep waiting.
            if (Date.now() - start > READY_TIMEOUT_MS) {
              reject(
                new Error(
                  `Timed out after ${READY_TIMEOUT_MS / 1000}s waiting for Vite dev server on port ${PORT} (last status: ${res.statusCode})`
                )
              );
            } else {
              setTimeout(attempt, POLL_INTERVAL_MS);
            }
          }
        })
        .on("error", () => {
          if (Date.now() - start > READY_TIMEOUT_MS) {
            reject(
              new Error(
                `Timed out after ${READY_TIMEOUT_MS / 1000}s waiting for Vite dev server on port ${PORT}`
              )
            );
          } else {
            setTimeout(attempt, POLL_INTERVAL_MS);
          }
        });
      req.setTimeout(2000, () => {
        req.destroy();
        if (Date.now() - start > READY_TIMEOUT_MS) {
          reject(
            new Error(
              `Timed out after ${READY_TIMEOUT_MS / 1000}s waiting for Vite dev server on port ${PORT}`
            )
          );
        } else {
          setTimeout(attempt, POLL_INTERVAL_MS);
        }
      });
    };
    attempt();
  });
};

waitForReady()
  .then(() => {
    console.log(`[wait-for-dev] Vite dev server is ready on port ${PORT}`);
    process.exit(0);
  })
  .catch((err) => {
    console.error(`[wait-for-dev] ${err.message}`);
    killVite();
    process.exit(1);
  });
