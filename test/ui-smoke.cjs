const { createRequire } = require("node:module");
const fs = require("node:fs/promises");
const fsSync = require("node:fs");
const os = require("node:os");
const path = require("node:path");
const assert = require("node:assert/strict");

const BASE_URL = process.env.STUDIO_SMOKE_URL || "http://localhost:1420";
const OUTPUT_DIR = path.resolve(
  process.env.STUDIO_SMOKE_OUT || path.join(os.tmpdir(), "pinora-studio-ui-smoke")
);

function resolvePlaywright() {
  if (process.env.PLAYWRIGHT_PACKAGE) {
    const customRequire = createRequire(path.resolve(process.env.PLAYWRIGHT_PACKAGE));
    try {
      return customRequire("playwright");
    } catch {
      return customRequire("playwright-core");
    }
  }

  for (const pkg of ["playwright", "playwright-core"]) {
    try {
      return require(pkg);
    } catch {
      // Try next candidate.
    }
  }

  throw new Error(
    "Playwright is not installed. Set PLAYWRIGHT_PACKAGE to a Playwright package.json or install playwright-core in a local harness."
  );
}

function detectBrowserExecutable() {
  if (process.env.PLAYWRIGHT_EXECUTABLE_PATH) {
    return process.env.PLAYWRIGHT_EXECUTABLE_PATH;
  }

  const candidates =
    process.platform === "win32"
      ? [
          "C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe",
          "C:/Program Files/Microsoft/Edge/Application/msedge.exe",
          "C:/Program Files/Google/Chrome/Application/chrome.exe",
        ]
      : process.platform === "darwin"
        ? [
            "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
            "/Applications/Microsoft Edge.app/Contents/MacOS/Microsoft Edge",
          ]
        : [
            "/usr/bin/chromium",
            "/usr/bin/chromium-browser",
            "/usr/bin/google-chrome",
            "/usr/bin/microsoft-edge",
          ];

  return candidates.find(candidate => fsSync.existsSync(candidate));
}

async function syntheticStudioFixture() {
  const callbacks = new Map();
  const listeners = new Map();
  let serial = 0;

  const makePart = (kind, label, partPath) => ({
    kind,
    label,
    path: partPath,
    available: true,
    evidence: "Synthetic test manifest inspected",
  });

  const makeProject = (name, id, overrides = {}) => ({
    key: `${id}|c:/test/${name}`,
    id,
    name,
    root: `C:/test/${name}`,
    kind: "pinora",
    status: "ready",
    diagnostic: "Synthetic isolated UI fixture.",
    registered: true,
    workflows: ["build", "check", "test", "dev"],
    parts: [
      makePart("firmware", "Firmware", `C:/test/${name}/Firmware`),
      makePart("protocol", "Shared protocol", `C:/test/${name}/protocol`),
      makePart("ui", "Desktop app", `C:/test/${name}/UI`),
    ],
    sources: [
      {
        name: "led",
        firmware: `C:/test/${name}/Firmware/src/modules/actuators/led.rs`,
        ui: `C:/test/${name}/UI/src/lib/Modules/Led/index.ts`,
        available: true,
        declared: true,
      },
    ],
    provenance: {
      source: "C:/test/template",
      revision: null,
      cli_version: "0.1.0",
    },
    app_version: "0.8.0-alpha",
    ...overrides,
  });

  const garden = makeProject(
    "garden_controller",
    "8f31a240-1234-4abc-8abc-012345678901"
  );
  const desk = makeProject(
    "desk_light",
    "b772c119-5678-4abc-8abc-012345678901"
  );
  const localCatalog = makeProject(
    "sandbox_notes",
    "d772c119-5678-4abc-8abc-012345678901",
    {
      kind: "folder",
      registered: false,
      workflows: [],
      parts: [],
      sources: [],
      provenance: null,
      app_version: null,
      diagnostic: "Opened via Studio catalog only.",
    }
  );
  const missingLong = makeProject(
    "long_project_name_for_window_and_path_readability_checks",
    "c772c119-5678-4abc-8abc-012345678901",
    {
      status: "missing",
      workflows: [],
      diagnostic: "Synthetic missing location",
    }
  );

  const initialWorkspace = {
    projects: [garden, desk, localCatalog, missingLong],
    registry_path: "C:/test/registry/esp_rust_projects.json",
    registry_error: null,
    store_path: "C:/test/studio/studio.json",
    store: {
      schema_version: 1,
      settings: {
        cli_path: "C:/test/pinora.exe",
        template_path: "C:/test/template",
        theme: "dark",
        view: "grid",
      },
      catalog: [
        {
          key: localCatalog.key,
          id: localCatalog.id,
          name: localCatalog.name,
          root: localCatalog.root,
          added: Date.now(),
        },
      ],
      metadata: {
        [garden.key]: {
          favorite: true,
          group: "Weekend builds",
          tags: ["rust", "garden"],
          notes:
            "Tune the sampling interval.\nKeep the board wiring documented.",
          tasks: [
            {
              id: "task-1",
              title: "Inspect sensor initialization",
              status: "doing",
              milestone: "First prototype",
            },
          ],
        },
      },
      history: [],
    },
  };

  const state = {
    workspace:
      JSON.parse(localStorage.getItem("studio-fixture") || "null") ||
      initialWorkspace,
    runs: [],
    requests: [],
    readyAtStart: false,
    scenario: "success",
    directory: null,
    listOperationsCalls: 0,
    fingerprintVersion: 1,
    capabilities: { supports_tree_stop: true, platform: "windows" },
  };

  const persist = () => {
    localStorage.setItem("studio-fixture", JSON.stringify(state.workspace));
    state.fingerprintVersion += 1;
  };

  const emitEvent = (eventName, payload) => {
    listeners.forEach(listener => {
      if (listener.event === eventName) {
        callbacks.get(listener.handler)?.({
          event: eventName,
          id: 0,
          payload: structuredClone(payload),
        });
      }
    });
  };

  const emitOperationUpdate = (kind, operation) => {
    emitEvent("studio-operation-updated", { kind, operation });
  };

  window.isTauri = true;
  window.__TAURI_EVENT_PLUGIN_INTERNALS__ = {
    unregisterListener: (_, id) => listeners.delete(id),
  };
  window.__TAURI_INTERNALS__ = {
    transformCallback: cb => {
      callbacks.set(++serial, cb);
      return serial;
    },
    unregisterCallback: id => callbacks.delete(id),
    invoke: async (cmd, args = {}) => {
      if (cmd === "plugin:event|listen") {
        listeners.set(++serial, args);
        return serial;
      }
      if (cmd === "plugin:event|unlisten") return;
      if (cmd === "runtime_capabilities") {
        return structuredClone(state.capabilities);
      }
      if (cmd === "workspace_fingerprint") {
        return {
          registry_stamp: `reg:${state.fingerprintVersion}`,
          store_stamp: `store:${state.fingerprintVersion}`,
        };
      }
      if (cmd === "load_workspace") {
        return structuredClone(state.workspace);
      }
      if (cmd === "list_operations") {
        state.listOperationsCalls += 1;
        return structuredClone(state.runs);
      }
      if (cmd === "save_metadata") {
        state.workspace.store.metadata[args.key] = structuredClone(
          args.metadata
        );
        persist();
        emitEvent("studio-workspace-changed", {
          reason: "metadata_saved",
          project_key: args.key,
        });
        return;
      }
      if (cmd === "save_settings") {
        state.workspace.store.settings = structuredClone(args.settings);
        persist();
        emitEvent("studio-workspace-changed", { reason: "settings_saved" });
        return;
      }
      if (cmd === "forget_catalog") {
        state.workspace.projects = state.workspace.projects.filter(
          project => project.key !== args.key
        );
        state.workspace.store.catalog = state.workspace.store.catalog.filter(
          entry => entry.key !== args.key
        );
        persist();
        emitEvent("studio-workspace-changed", {
          reason: "catalog_updated",
          project_key: args.key,
        });
        return;
      }
      if (cmd === "plugin:dialog|open") return state.directory;
      if (cmd === "tool_diagnostics") {
        return {
          cli_path: "C:/test/pinora.exe",
          cli_found: true,
          cli_source: "configured",
          compatible: true,
          outdated_cli: false,
          version: "pinora 0.1.0",
          detail: "Synthetic diagnostics for browser-only UI verification.",
          tools: ["just", "cargo", "bun", "git"].map(name => ({
            name,
            path: `C:/test/tools/${name}.exe`,
            detail: "Synthetic tool presence",
          })),
        };
      }
      if (cmd === "plugin:clipboard-manager|write_text") return;
      if (cmd === "open_project_location") {
        state.requests.push(args);
        return;
      }
      if (cmd === "export_operation") return null;
      if (cmd === "start_operation") {
        state.readyAtStart = [...listeners.values()].some(
          listener => listener.event === "studio-operation-updated"
        );
        state.requests.push(args.request);
        const op = {
          id: `fixture-${Date.now()}-${state.requests.length}`,
          project_key: args.request.project_key || null,
          label:
            args.request.action === "create"
              ? `Create ${args.request.name}`
              : args.request.action,
          command: `C:/test/pinora.exe ${args.request.action}`,
          cwd: "C:/test/project",
          status: "running",
          started: Date.now(),
          ended: null,
          exit_code: null,
          message: "Preparing project template",
          progress: {
            task: "create",
            stage: "Started",
            message: "Preparing project template",
            detail: null,
            step: 0,
            total: 0,
          },
          logs: [
            {
              sequence: 1,
              time: Date.now(),
              stream: "stdout",
              text: "raw subprocess output",
              progress: null,
            },
          ],
          dropped: 0,
        };
        state.runs.unshift(op);
        emitOperationUpdate("created", op);

        if (state.scenario !== "running") {
          setTimeout(() => {
            op.progress = {
              task: "create",
              stage: "Finished",
              message: "Template files copied",
              detail: null,
              step: 3,
              total: 3,
            };
            op.status = state.scenario === "failure" ? "failed" : "succeeded";
            op.exit_code = state.scenario === "failure" ? 7 : 0;
            op.ended = Date.now();
            op.message = op.exit_code
              ? "Process exited 7. Inspect stderr and retained destination."
              : "Process exited successfully.";
            op.logs.push({
              sequence: 2,
              time: Date.now(),
              stream: "stderr",
              text: op.exit_code
                ? "late diagnostic: synthetic failure"
                : "synthetic warning",
              progress: null,
            });
            emitOperationUpdate(
              op.exit_code ? "failed" : "completed",
              op
            );
          }, 350);
        }
        return structuredClone(op);
      }
      if (cmd === "stop_operation") {
        const op = state.runs.find(item => item.id === args.id);
        if (op) {
          op.status = "cancelled";
          op.ended = Date.now();
          op.message = "Synthetic tree stopped";
          emitOperationUpdate("cancelled", op);
        }
        return;
      }
      throw new Error(`Unexpected test invoke: ${cmd}`);
    },
  };

  window.__TEST = { state, persist, emitEvent, emitOperationUpdate, listeners };

  addEventListener("DOMContentLoaded", () => {
    const label = document.createElement("div");
    label.textContent = "SYNTHETIC UI TEST · NOT NATIVE INTEGRATION";
    label.style.cssText =
      "position:fixed;bottom:2px;right:12px;z-index:1000;font:9px monospace;color:#81946f;pointer-events:none";
    document.body.append(label);
  });
}

async function main() {
  const { chromium } = resolvePlaywright();
  const executablePath = detectBrowserExecutable();
  await fs.mkdir(OUTPUT_DIR, { recursive: true });

  const browser = await chromium.launch({
    headless: true,
    ...(executablePath ? { executablePath } : {}),
  });
  let assertions = 0;

  try {
    const page = await browser.newPage({
      viewport: { width: 1440, height: 900 },
    });
    const errors = [];
    page.on("pageerror", err => errors.push(err.message));
    await page.addInitScript(syntheticStudioFixture);
    await page.goto(BASE_URL);
    await page
      .getByRole("heading", { name: "garden_controller", exact: true })
      .waitFor();

    const shot = name =>
      page.screenshot({ path: path.join(OUTPUT_DIR, `${name}.png`) });
    const assertFitsViewport = async () => {
      const dims = await page.evaluate(() => ({
        width: innerWidth,
        scroll: document.documentElement.scrollWidth,
      }));
      assert.ok(dims.scroll <= dims.width, "No root horizontal clipping");
      assertions += 1;
    };

    // Verify zero idle polling (MOD-0006): list_operations must not increase while idle.
    const callsAfterBoot = await page.evaluate(
      () => __TEST.state.listOperationsCalls
    );
    await page.waitForTimeout(3000);
    const callsAfterIdle = await page.evaluate(
      () => __TEST.state.listOperationsCalls
    );
    assert.equal(
      callsAfterIdle,
      callsAfterBoot,
      "Expected zero idle list_operations polls"
    );
    assertions += 1;

    await shot("portfolio-dark-1440");
    await assertFitsViewport();

    // Search, empty state, and grid/list views.
    await page.getByRole("textbox", { name: "Search projects" }).fill("nothing_here");
    await page.getByRole("heading", { name: "No matching projects" }).waitFor();
    assertions += 1;
    await page.getByRole("button", { name: "Clear search and filters" }).click();

    await page.getByRole("button", { name: "List view", exact: true }).click();
    await page.locator(".project-list").waitFor();
    assertions += 1;
    await shot("portfolio-list");
    await page.getByRole("button", { name: "Grid view", exact: true }).click();

    // Project workspace architecture & planning.
    await page.getByRole("button", { name: /^garden_controller C:/ }).click();
    await page
      .getByRole("heading", { name: "The parts. And the connections." })
      .waitFor();
    await page.locator(".architecture-node").last().click();
    await page
      .locator(".part-inspector h3")
      .filter({ hasText: "Desktop app" })
      .waitFor();
    assertions += 1;
    await shot("architecture-dark-1440");

    await page.getByRole("button", { name: "Project plan", exact: false }).click();
    await page
      .getByRole("textbox", { name: "Project notes" })
      .fill("Updated synthetic note");
    await page
      .getByRole("textbox", { name: "New task title" })
      .fill("Verify local store");
    await page.getByRole("button", { name: "Add task", exact: true }).click();
    await page.getByRole("button", { name: "Save plan", exact: true }).click();
    await page.getByRole("button", { name: "Saved", exact: true }).waitFor();
    assert.equal(
      await page.evaluate(
        () => Object.values(__TEST.state.workspace.store.metadata)[0].notes
      ),
      "Updated synthetic note"
    );
    assertions += 1;
    await shot("planning-dark-1440");

    // Studio-only catalog removal confirmation.
    await page.getByRole("button", { name: /^Projects \d/ }).click();
    await page.getByRole("button", { name: /^sandbox_notes C:/ }).click();
    await page
      .getByRole("button", { name: "Identity & origin", exact: false })
      .click();
    await page
      .getByRole("button", { name: "Remove from Studio catalog", exact: true })
      .click();
    await page
      .getByRole("button", { name: "Confirm removal", exact: true })
      .click();
    await page
      .getByRole("heading", { name: "garden_controller", exact: true })
      .waitFor();
    assertions += 1;

    // Settings sync, reset, and theme toggle (MOD-0008).
    await page.getByRole("button", { name: "Settings & tools", exact: true }).click();
    await page.getByText("CLI contract verified", { exact: true }).waitFor();
    assert.equal(
      await page.getByRole("button", { name: "Save preferences", exact: true }).isDisabled(),
      true
    );
    assertions += 1;
    await shot("settings-dark-1440");

    await page.getByRole("button", { name: "Paper", exact: true }).click();
    await page.getByRole("button", { name: "Reset", exact: true }).click();
    assert.equal(
      await page.getByRole("button", { name: "Save preferences", exact: true }).isDisabled(),
      true
    );
    assertions += 1;

    await page.getByRole("button", { name: "Paper", exact: true }).click();
    await page.getByRole("button", { name: "Save preferences", exact: true }).click();
    await page.waitForFunction(
      () => !document.documentElement.classList.contains("dark")
    );
    assertions += 1;
    await shot("settings-light-1440");

    await page.getByRole("button", { name: /^Projects \d/ }).click();
    await shot("portfolio-light-1440");

    // Responsive checks across 1280x800 and 800x600.
    for (const [width, height] of [
      [1280, 800],
      [800, 600],
    ]) {
      await page.evaluate(() => {
        __TEST.state.workspace.store.settings.theme = "light";
        __TEST.persist();
      });
      await page.reload();
      await page
        .getByRole("heading", { name: "garden_controller", exact: true })
        .waitFor();
      await page.setViewportSize({ width, height });
      await assertFitsViewport();
      await shot(`portfolio-light-${width}`);

      await page.getByRole("button", { name: /^garden_controller C:/ }).click();
      await assertFitsViewport();
      await shot(`architecture-light-${width}`);

      await page.getByRole("button", { name: "Settings & tools", exact: true }).click();
      await page.getByRole("button", { name: "Graphite", exact: true }).click();
      await page.getByRole("button", { name: "Save preferences", exact: true }).click();
      await page.waitForFunction(() =>
        document.documentElement.classList.contains("dark")
      );
      await page.getByRole("button", { name: /^Projects \d/ }).click();
      await assertFitsViewport();
      await shot(`portfolio-dark-${width}`);
    }

    // Repeated project creation lifecycle (MOD-0012).
    await page.setViewportSize({ width: 1440, height: 900 });
    await page.evaluate(() => {
      __TEST.state.scenario = "success";
    });
    await page.getByRole("button", { name: "New project", exact: true }).click();
    await page.getByRole("textbox", { name: "Project name", exact: true }).fill("first_proj");
    await page.getByRole("textbox", { name: "Parent directory", exact: false }).fill("C:/test");
    await page.getByRole("button", { name: /Local template/ }).click();
    await page.getByRole("button", { name: "Create project", exact: true }).click();
    await page.getByText("Process exited successfully.", { exact: true }).waitFor();
    await page.getByRole("button", { name: "Close dialog", exact: true }).click();

    // Reopening after completed run must reset and allow creating a second project.
    await page.getByRole("button", { name: "New project", exact: true }).click();
    assert.equal(
      await page.getByRole("textbox", { name: "Project name", exact: true }).inputValue(),
      ""
    );
    assert.equal(
      await page.getByRole("button", { name: "Create project", exact: true }).isDisabled(),
      false
    );
    assertions += 1;

    // Live active run + tree stop via backend runtime_capabilities (MOD-0011).
    await page.getByRole("textbox", { name: "Project name", exact: true }).fill("abc");
    await page.evaluate(() => {
      __TEST.state.scenario = "running";
    });
    await page.getByRole("button", { name: "Create project", exact: true }).click();
    await page.getByText("Preparing project template", { exact: true }).waitFor();
    assert.equal(await page.evaluate(() => __TEST.state.readyAtStart), true);
    assert.equal(
      await page.locator("[role=progressbar]").getAttribute("aria-valuenow"),
      null
    );
    assertions += 1;
    await shot("create-indeterminate-dark");

    await page.getByRole("button", { name: "Close dialog", exact: true }).click();
    await page.getByRole("button", { name: "Activity", exact: true }).click();
    await page.getByRole("heading", { name: "Create abc", exact: true }).waitFor();
    await shot("active-run-dark");
    await page.getByRole("button", { name: "Stop process tree" }).click();
    await page.getByText("Synthetic tree stopped", { exact: true }).waitFor();
    assertions += 1;

    // Failure scenario + command palette + reduced motion.
    await page.evaluate(() => {
      __TEST.state.scenario = "failure";
    });
    await page.getByRole("button", { name: /^Projects \d/ }).click();
    await page.getByRole("button", { name: /^garden_controller C:/ }).click();
    await page.getByRole("button", { name: /Check project/ }).click();
    await page
      .getByText("Process exited 7. Inspect stderr and retained destination.", {
        exact: true,
      })
      .waitFor();
    await page
      .getByText("late diagnostic: synthetic failure", { exact: true })
      .waitFor();
    assertions += 1;
    await shot("failed-run-dark");

    await page.keyboard.press("Control+k");
    await page.getByRole("dialog").waitFor();
    await page.getByRole("textbox", { name: "Command search" }).fill("garden");
    await page
      .getByRole("dialog")
      .getByRole("button", { name: /garden_controller/ })
      .waitFor();
    await page.keyboard.press("Escape");
    assert.equal(await page.getByRole("dialog").count(), 0);
    assertions += 1;

    // Registry error + empty state + reduced motion.
    await page.evaluate(() => {
      __TEST.state.workspace.registry_error =
        "Synthetic corrupted registry; original preserved.";
      __TEST.state.workspace.projects = [];
      __TEST.persist();
    });
    await page.reload();
    await page.getByText("Registry needs attention", { exact: true }).waitFor();
    await shot("registry-error");
    assertions += 1;

    await page.evaluate(() => {
      __TEST.state.workspace.registry_error = null;
      __TEST.persist();
    });
    await page.reload();
    await page
      .getByRole("heading", { name: "Your next idea belongs here." })
      .waitFor();
    await shot("empty-portfolio");
    assertions += 1;

    await page.emulateMedia({ reducedMotion: "reduce" });
    assert.equal(
      await page.evaluate(
        () => getComputedStyle(document.querySelector(".workbench-drawing")).animationName
      ),
      "none"
    );
    assertions += 1;

    assert.deepEqual(errors, []);
    await fs.writeFile(
      path.join(OUTPUT_DIR, "results.json"),
      JSON.stringify(
        {
          passed: assertions,
          pageErrors: errors,
          outputDir: OUTPUT_DIR,
          note: "Synthetic browser verification (NOT native Tauri integration).",
        },
        null,
        2
      )
    );
    console.log(
      `Passed ${assertions} synthetic UI interaction/layout assertions; no page errors. Output: ${OUTPUT_DIR}`
    );
  } finally {
    await browser.close();
  }
}

main().catch(err => {
  console.error(err);
  process.exitCode = 1;
});
