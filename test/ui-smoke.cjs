const { createRequire } = require("node:module");
const { spawn } = require("node:child_process");
const fs = require("node:fs/promises");
const fsSync = require("node:fs");
const http = require("node:http");
const net = require("node:net");
const os = require("node:os");
const path = require("node:path");
const assert = require("node:assert/strict");

const OUTPUT_DIR = path.resolve(
  process.env.STUDIO_SMOKE_OUT ||
    path.join(os.tmpdir(), "pinora-studio-ui-smoke")
);

function resolvePlaywright() {
  if (process.env.PLAYWRIGHT_PACKAGE) {
    const customRequire = createRequire(
      path.resolve(process.env.PLAYWRIGHT_PACKAGE)
    );
    try {
      return customRequire("playwright");
    } catch {
      return customRequire("playwright-core");
    }
  }

  for (const pkg of ["playwright-core", "playwright"]) {
    try {
      return require(pkg);
    } catch {
      // Try next candidate.
    }
  }

  throw new Error(
    "Playwright is not installed. Run `bun install --frozen-lockfile` (includes playwright-core) or set PLAYWRIGHT_PACKAGE."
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
            "/Applications/Microsoft Edge.app/Contents/MacOS/Microsoft Edge",
            "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
          ]
        : [
            "/usr/bin/chromium",
            "/usr/bin/chromium-browser",
            "/usr/bin/google-chrome",
            "/usr/bin/microsoft-edge",
          ];

  return candidates.find(candidate => fsSync.existsSync(candidate));
}

function findFreePort() {
  return new Promise((resolve, reject) => {
    const server = net.createServer();
    server.unref();
    server.on("error", reject);
    server.listen(0, "127.0.0.1", () => {
      const { port } = server.address();
      server.close(() => resolve(port));
    });
  });
}

function waitForHttp(url, timeoutMs = 15000) {
  const deadline = Date.now() + timeoutMs;
  return new Promise((resolve, reject) => {
    const attempt = () => {
      const req = http.get(url, res => {
        res.resume();
        if (res.statusCode && res.statusCode < 500) {
          resolve();
        } else if (Date.now() < deadline) {
          setTimeout(attempt, 150);
        } else {
          reject(new Error(`Server at ${url} returned status ${res.statusCode}`));
        }
      });
      req.on("error", () => {
        if (Date.now() < deadline) {
          setTimeout(attempt, 150);
        } else {
          reject(new Error(`Timed out waiting for Vite dev server at ${url}`));
        }
      });
      req.end();
    };
    attempt();
  });
}

async function ensureDevServer() {
  if (process.env.STUDIO_SMOKE_URL) {
    return { url: process.env.STUDIO_SMOKE_URL, stop: async () => {} };
  }

  const port = await findFreePort();
  const url = `http://127.0.0.1:${port}`;
  const repoRoot = path.resolve(__dirname, "..");
  const viteBin = path.join(repoRoot, "node_modules", "vite", "bin", "vite.js");
  const child = spawn(
    process.execPath,
    [viteBin, "--host", "127.0.0.1", "--port", String(port), "--strictPort"],
    {
      cwd: repoRoot,
      stdio: ["ignore", "pipe", "pipe"],
    }
  );

  let stderr = "";
  child.stderr.on("data", chunk => {
    stderr += chunk.toString();
  });

  try {
    await waitForHttp(url);
  } catch (err) {
    child.kill();
    throw new Error(`${err.message}\n${stderr}`);
  }

  return {
    url,
    stop: async () => {
      if (!child.killed) {
        child.kill();
      }
    },
  };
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
      {
        name: "dht22",
        firmware: `C:/test/${name}/Firmware/src/modules/sensors/dht22.rs`,
        ui: null,
        available: true,
        declared: false,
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
    "8f31a240-1234-4abc-8abc-012345678901",
    {
      schema_version: 2,
      metadata_format: "v2_composable",
      registry_sources: ["modern_index", "legacy_registry"],
      ui_variant: "gpui",
      workflow_engine: "providers-v1",
      profile: "gpui_dev",
      project_version: "0.9.0-beta",
      has_git: true,
      git_branch: "main",
      has_pinora_toml: true,
      component_providers: {
        firmware: "esp_idf_rust",
        protocol: "rust",
        ui: "gpui",
      },
      compatibility: "compatible",
      diagnostic_count: 0,
      parts: [
        {
          ...makePart("firmware", "Firmware", "C:/test/garden_controller/Firmware"),
          provider: "esp_idf_rust",
          framework: "ESP-IDF Rust",
          origin: "declared_and_found",
          version: "0.9.0-beta",
        },
        {
          ...makePart("protocol", "Shared protocol", "C:/test/garden_controller/protocol"),
          provider: "rust",
          framework: "Rust Library",
          origin: "declared_and_found",
          version: "0.9.0-beta",
        },
        {
          ...makePart("ui", "Desktop app (GPUI)", "C:/test/garden_controller/UI_GPUI"),
          provider: "gpui",
          framework: "GPUI (gpui-kit)",
          origin: "declared_and_found",
          version: "0.9.0-beta",
        },
      ],
    }
  );
  const desk = makeProject(
    "desk_light",
    "b772c119-5678-4abc-8abc-012345678901",
    {
      schema_version: 1,
      metadata_format: "v1_legacy",
      registry_sources: ["legacy_registry"],
      ui_variant: "tauri",
      workflow_engine: "legacy-justfile",
      has_git: false,
      compatibility: "legacy",
      diagnostic_count: 0,
    }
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
    loadWorkspaceCalls: 0,
    fingerprintCalls: 0,
    projectDetailCalls: 0,
    creationOptionsCalls: 0,
    fingerprintVersion: 1,
    capabilities: JSON.parse(
      localStorage.getItem("studio-capabilities") ||
        JSON.stringify({ supports_tree_stop: true, platform: "windows" })
    ),
  };

  const persist = () => {
    localStorage.setItem("studio-fixture", JSON.stringify(state.workspace));
    state.fingerprintVersion += 1;
  };

  const setCapabilities = caps => {
    state.capabilities = caps;
    localStorage.setItem("studio-capabilities", JSON.stringify(caps));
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
        state.fingerprintCalls += 1;
        return {
          registry_stamp: `reg:${state.fingerprintVersion}`,
          store_stamp: `store:${state.fingerprintVersion}`,
        };
      }
      if (cmd === "load_workspace") {
        state.loadWorkspaceCalls += 1;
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
      if (cmd === "import_project") {
        const key = `imported|${args.root.toLowerCase()}`;
        if (!state.workspace.projects.some(p => p.key === key)) {
          state.workspace.projects.push(
            makeProject("imported_proj", "e772c119-5678-4abc-8abc-012345678901", {
              key,
              root: args.root,
              registered: false,
            })
          );
          persist();
        }
        return key;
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
          detail: "Synthetic diagnostics for mocked-IPC UI verification.",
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
      if (cmd === "list_repositories" || cmd === "refresh_repository") {
        state.repoListCalls = (state.repoListCalls || 0) + 1;
        const makeRepo = (id, name, repo, branch, sha, overrides = {}) => ({
          id,
          name,
          purpose: `${name} ecosystem repository`,
          owner: "Adeun-Ilemobola",
          repo,
          remote_url: `https://github.com/Adeun-Ilemobola/${repo}`,
          configured_local_path: null,
          resolved_local_path: `C:/test/repos/${repo}`,
          local_path_source: "sibling",
          local: {
            status: "ready",
            git_available: true,
            git_version: "git version 2.55.0",
            root: `C:/test/repos/${repo}`,
            active_branch: branch,
            detached_head: false,
            head_commit: {
              sha,
              short_sha: sha.slice(0, 7),
              author: "Adeun",
              date: "2026-12-06T12:00:00Z",
              subject: `feat(${id}): synthetic commit summary`,
              parents: ["1111111111111111111111111111111111111111"],
              refs: [`HEAD -> ${branch}`],
              files_changed: 3,
              insertions: 42,
              deletions: 7,
              remote_present: true,
              html_url: `https://github.com/Adeun-Ilemobola/${repo}/commit/${sha}`,
            },
            upstream_branch: `origin/${branch}`,
            tracking_ahead: 0,
            tracking_behind: 0,
            tracking_status: "up_to_date",
            remotes: [
              {
                name: "origin",
                fetch_url: `https://github.com/Adeun-Ilemobola/${repo}.git`,
                push_url: `https://github.com/Adeun-Ilemobola/${repo}.git`,
              },
            ],
            local_branches: [
              {
                name: branch,
                kind: "local",
                sha,
                short_sha: sha.slice(0, 7),
                is_current: true,
                is_default: false,
                upstream: `origin/${branch}`,
                ahead: 0,
                behind: 0,
                track_status: "up_to_date",
                last_commit_date: "2026-12-06T12:00:00Z",
                last_commit_subject: `feat(${id}): synthetic commit summary`,
                html_url: null,
              },
            ],
            remote_tracking_branches: [
              {
                name: `origin/${branch}`,
                kind: "remote_tracking",
                sha,
                short_sha: sha.slice(0, 7),
                is_current: false,
                is_default: false,
                upstream: null,
                ahead: null,
                behind: null,
                track_status: null,
                last_commit_date: "2026-12-06T12:00:00Z",
                last_commit_subject: `feat(${id}): synthetic commit summary`,
                html_url: null,
              },
            ],
            tags: [
              {
                name: "v0.8.0-alpha",
                sha,
                short_sha: sha.slice(0, 7),
                source: "local",
                date: "2026-12-04T12:00:00Z",
                message: "Alpha tag",
              },
            ],
            working_tree: {
              clean: true,
              staged: 0,
              unstaged: 0,
              untracked: 0,
              renamed: 0,
              deleted: 0,
              conflicted: 0,
              total: 0,
              truncated: false,
              files: [],
            },
            manifest_version: id === "pinora_template" ? "0.8.0-alpha" : "0.1.0",
            manifest_source:
              id === "pinora_template"
                ? "pinora.toml"
                : id === "pinora_studio"
                  ? "package.json"
                  : "Cargo.toml",
            observed_at: Date.now(),
            error: null,
          },
          remote: {
            status: "ok",
            description: `${name} GitHub repository`,
            default_branch: "main",
            visibility: "public",
            archived: false,
            pushed_at: "2026-12-06T12:00:00Z",
            open_issues_count: 1,
            html_url: `https://github.com/Adeun-Ilemobola/${repo}`,
            branches: [
              {
                name: "main",
                kind: "remote_github",
                sha: "b4911cee6fb36bb2b2806b9d0b4caa6def2ab93a",
                short_sha: "b4911ce",
                is_current: false,
                is_default: true,
                upstream: null,
                ahead: null,
                behind: null,
                track_status: null,
                last_commit_date: null,
                last_commit_subject: null,
                html_url: `https://github.com/Adeun-Ilemobola/${repo}/tree/main`,
              },
              ...(branch !== "main"
                ? [
                    {
                      name: branch,
                      kind: "remote_github",
                      sha,
                      short_sha: sha.slice(0, 7),
                      is_current: false,
                      is_default: false,
                      upstream: null,
                      ahead: null,
                      behind: null,
                      track_status: null,
                      last_commit_date: null,
                      last_commit_subject: null,
                      html_url: `https://github.com/Adeun-Ilemobola/${repo}/tree/${branch}`,
                    },
                  ]
                : []),
            ],
            tags: [
              {
                name: "v0.8.0-alpha",
                sha,
                short_sha: sha.slice(0, 7),
                source: "remote",
                date: null,
                message: null,
              },
            ],
            observed_at: Date.now(),
            stale: false,
            rate_limit: {
              limit: 60,
              remaining: 54,
              reset_at: Math.floor(Date.now() / 1000) + 3000,
              authenticated: false,
            },
            error: null,
          },
          sync: {
            state: "synced",
            comparison_ref: `GitHub ${branch}`,
            remote_branch: branch,
            remote_sha: sha,
            ahead: 0,
            behind: 0,
            detail: `Local branch \`${branch}\` matches freshly observed GitHub \`${branch}\`.`,
          },
          diagnostics: [],
          last_refreshed_at: Date.now(),
          ...overrides,
        });

        const templateRepo = makeRepo(
          "pinora_template",
          "Pinora Template",
          "Pinora_Templat",
          "feature/ui-gpui-migration",
          "f38253e89e8cd561573e46f39d23a5fdb5a7061c"
        );
        templateRepo.local.working_tree = {
          clean: false,
          staged: 1,
          unstaged: 1,
          untracked: 1,
          renamed: 0,
          deleted: 0,
          conflicted: 0,
          total: 3,
          truncated: false,
          files: [
            {
              path: "Firmware_Templates/src/modules/composite/hc595.rs",
              original_path: null,
              category: "untracked",
              index_status: "?",
              worktree_status: "?",
            },
            {
              path: "UI_GPUI/src/pages/dashboard.rs",
              original_path: null,
              category: "unstaged",
              index_status: ".",
              worktree_status: "M",
            },
            {
              path: "pinora.toml",
              original_path: null,
              category: "staged",
              index_status: "M",
              worktree_status: ".",
            },
          ],
        };

        const cliRepo = makeRepo(
          "pinora_cli",
          "Pinora CLI",
          "pinora_cli",
          "main",
          "eb1745609b1c2da2a6ae9b901ec8dff287bb0e9a"
        );
        cliRepo.remote.status = "offline";
        cliRepo.remote.error = "Synthetic offline remote test state.";
        cliRepo.sync.state = "offline";
        cliRepo.sync.detail = "Remote GitHub status unavailable (offline).";

        const studioRepo = makeRepo(
          "pinora_studio",
          "Pinora Studio",
          "pinora_studio",
          "feature/studio-modernization",
          "462605c3b9080a1e9f7658ce791813cf268a2539"
        );

        const all = [templateRepo, cliRepo, studioRepo];
        if (cmd === "refresh_repository") {
          return all.find(r => r.id === args.repoId) || all[0];
        }
        return all;
      }
      if (cmd === "save_repository_path") {
        return {
          ...(await window.__TAURI_INTERNALS__.invoke("refresh_repository", {
            repoId: args.repoId,
          })),
          configured_local_path: args.localPath || null,
        };
      }
      if (cmd === "load_repository_history") {
        return {
          repo_id: args.repoId,
          source: args.source,
          branch: args.branch || "feature/ui-gpui-migration",
          items: [
            {
              sha: "f38253e89e8cd561573e46f39d23a5fdb5a7061c",
              short_sha: "f38253e",
              author: "Adeun",
              date: "2026-12-04T12:00:00Z",
              subject: "test(lidar): verify 3D Point Map and docs",
              parents: ["b4911cee6fb36bb2b2806b9d0b4caa6def2ab93a"],
              refs: ["HEAD -> feature/ui-gpui-migration"],
              files_changed: 4,
              insertions: 120,
              deletions: 18,
              remote_present: true,
              html_url:
                "https://github.com/Adeun-Ilemobola/Pinora_Templat/commit/f38253e89e8cd561573e46f39d23a5fdb5a7061c",
            },
          ],
          page: args.page || 1,
          per_page: args.perPage || 15,
          has_more: false,
          notice: null,
        };
      }
      if (cmd === "load_commit_detail") {
        return {
          sha: args.sha,
          short_sha: args.sha.slice(0, 7),
          author: "Adeun",
          date: "2026-12-04T12:00:00Z",
          subject: "test(lidar): verify 3D Point Map and docs",
          body: "Synthetic commit detail body.",
          parents: ["b4911cee6fb36bb2b2806b9d0b4caa6def2ab93a"],
          files_changed: 1,
          insertions: 12,
          deletions: 2,
          files: [
            {
              path: "UI_GPUI/src/lidar/renderer.rs",
              previous_path: null,
              status: "modified",
              additions: 12,
              deletions: 2,
            },
          ],
          files_truncated: false,
          html_url: `https://github.com/Adeun-Ilemobola/Pinora_Templat/commit/${args.sha}`,
        };
      }
      if (cmd === "load_repository_actions") {
        return {
          repo_id: args.repoId,
          status: "ok",
          items: [
            {
              id: 501,
              name: "CI",
              display_title: "Verify firmware and UI",
              status: "completed",
              conclusion: "success",
              branch: "feature/ui-gpui-migration",
              head_sha: "f38253e89e8cd561573e46f39d23a5fdb5a7061c",
              short_sha: "f38253e",
              event: "push",
              created_at: "2026-12-04T12:00:00Z",
              updated_at: "2026-12-04T12:03:00Z",
              html_url:
                "https://github.com/Adeun-Ilemobola/Pinora_Templat/actions/runs/501",
            },
          ],
          page: 1,
          has_more: false,
          observed_at: Date.now(),
          stale: false,
          error: null,
        };
      }
      if (cmd === "load_repository_releases") {
        return {
          repo_id: args.repoId,
          status: "ok",
          releases: [
            {
              id: 601,
              tag_name: "v0.8.0-alpha",
              name: "0.8.0 Alpha",
              draft: false,
              prerelease: true,
              published_at: "2026-12-01T12:00:00Z",
              body_excerpt: "Synthetic pre-release notes.",
              html_url:
                "https://github.com/Adeun-Ilemobola/Pinora_Templat/releases/tag/v0.8.0-alpha",
            },
          ],
          remote_tags: [
            {
              name: "v0.8.0-alpha",
              sha: "f38253e89e8cd561573e46f39d23a5fdb5a7061c",
              short_sha: "f38253e",
              source: "remote",
              date: null,
              message: null,
            },
          ],
          local_tags: [
            {
              name: "v0.8.0-alpha",
              sha: "f38253e89e8cd561573e46f39d23a5fdb5a7061c",
              short_sha: "f38253e",
              source: "local",
              date: "2026-12-01T12:00:00Z",
              message: "Alpha",
            },
          ],
          manifest_version: "0.8.0-alpha",
          manifest_source: "pinora.toml",
          page: 1,
          has_more: false,
          observed_at: Date.now(),
          stale: false,
          error: null,
        };
      }
      if (cmd === "load_repository_collaboration") {
        return {
          repo_id: args.repoId,
          status: "ok",
          issues: [
            {
              number: 12,
              kind: "issue",
              title: "Support HC595 shift register module",
              state: "open",
              draft: false,
              author: "adeun",
              labels: ["firmware"],
              created_at: "2026-12-01T00:00:00Z",
              updated_at: "2026-12-02T00:00:00Z",
              comments: 2,
              html_url:
                "https://github.com/Adeun-Ilemobola/Pinora_Templat/issues/12",
            },
          ],
          pull_requests: [
            {
              number: 15,
              kind: "pull_request",
              title: "GPUI 3D LiDAR polish",
              state: "open",
              draft: false,
              author: "adeun",
              labels: ["ui"],
              created_at: "2026-12-03T00:00:00Z",
              updated_at: "2026-12-04T00:00:00Z",
              comments: 1,
              html_url:
                "https://github.com/Adeun-Ilemobola/Pinora_Templat/pull/15",
            },
          ],
          page: 1,
          has_more: false,
          observed_at: Date.now(),
          stale: false,
          error: null,
        };
      }
      if (
        cmd === "open_repository_location" ||
        cmd === "open_repository_url" ||
        cmd === "open_template_path" ||
        cmd === "open_cli_path"
      ) {
        state.requests.push({ cmd, ...args });
        return;
      }
      if (cmd === "inspect_cli_workspace") {
        state.cliInspectCalls = (state.cliInspectCalls || 0) + 1;
        const repoSnap = await window.__TAURI_INTERNALS__.invoke(
          "refresh_repository",
          { repoId: "pinora_cli", includeRemote: false, forceRemote: false }
        );
        return {
          executable: {
            status: "incompatible",
            configured_path: null,
            resolved_path: "C:/Users/Owner/.cargo/bin/pinora.exe",
            discovery_source: "path",
            available: true,
            reported_version: "Legacy (pre-contract)",
            binary_name: "pinora.exe",
            supported_commands: ["create", "build", "run", "add", "listcomponents"],
            missing_capabilities: ["check", "test", "dev", "--template", "--ref"],
            supports_json_output: false,
            supports_provider_flags: false,
            detail:
              "Discovered an outdated Pinora CLI binary that does not support `--version` or current Studio workflow commands.",
            provenance_note:
              "Build provenance (source commit / dirty state) is not embedded in `--version` output and is treated as unknown.",
            probe_error: null,
            probe_ms: 38,
            probe_cached: false,
          },
          source: {
            available: true,
            root_path: "C:/test/repos/pinora_cli",
            path_source: "sibling",
            crate_name: "pinora",
            binary_name: "pinora",
            manifest_version: "0.1.0",
            edition: "2024",
            clap_version: "=4.6.1",
            source_commands: [
              "module",
              "project",
              "init",
              "info",
              "status",
              "doctor",
              "config",
              "source",
              "profile",
              "create",
              "build",
              "check",
              "dev",
              "test",
              "run",
              "flash",
              "monitor",
              "add",
              "listcomponents",
            ],
            implemented_providers: [
              "esp_idf_rust",
              "rust",
              "gpui",
              "tauri",
              "legacy_template",
            ],
            supports_versioned_config: true,
            supports_versioned_projects: true,
            supports_json_envelope: true,
            docs: [
              { title: "README.md", relative_path: "README.md", size_bytes: 3400 },
            ],
            error: null,
          },
          repository: repoSnap,
          commands: [
            {
              id: "cli-cmd:create",
              name: "create",
              category: "project",
              summary:
                "Scaffold a Pinora project from a local template, Git source, or composable provider profile.",
              invocation:
                "pinora create <name> [--path <dir>] [--template <dir> | --ref <ref>] [--profile <name>]",
              subcommands: [],
              arguments: ["<name> (required, 3..100 ASCII identifier)"],
              flags: ["--path <dir>", "--template <dir>", "--ref <ref>", "--profile <name>"],
              prerequisites: ["Git (for remote templates) or local Template path"],
              available_in_installed: true,
              available_in_source: true,
              studio_integrated: true,
              writes_hardware: false,
              evidence: "Verified in installed binary help & local `src/cli.rs`",
              limitation: null,
            },
            {
              id: "cli-cmd:project",
              name: "project",
              category: "project",
              summary:
                "Manage versioned project identity/location index (`projects.json`) and explicit schema migrations.",
              invocation: "pinora project <subcommand>",
              subcommands: ["list", "show", "migrate", "repair"],
              arguments: [],
              flags: ["--json", "--project <id|path>"],
              prerequisites: ["CLI build with versioned project support"],
              available_in_installed: false,
              available_in_source: true,
              studio_integrated: false,
              writes_hardware: false,
              evidence: "Declared in local `src/cli.rs` (not in installed binary)",
              limitation:
                "Present in local CLI source checkout, but not supported by the currently installed executable.",
            },
          ],
          registry: {
            pinora_home_override: null,
            legacy_registry_path: "C:/Users/Owner/esp_rust_projects.json",
            legacy_registry_exists: true,
            legacy_registry_status: "valid",
            legacy_entry_count: 1,
            versioned_index_path: "C:/Users/Owner/.pinora/projects.json",
            versioned_index_exists: false,
            versioned_index_status: "missing",
            versioned_schema_version: null,
            versioned_entry_count: 0,
            unresolved_legacy_count: 0,
            duplicate_ids: [],
            missing_count: 0,
            invalid_count: 0,
            entries: [
              {
                id: "11111111-1111-4111-8111-111111111111",
                name: "garden_controller",
                root: "C:/test/projects/garden_controller",
                source: "legacy_registry",
                status: "ok",
                project_config_schema: "v1_flat",
                project_config_path:
                  "C:/test/projects/garden_controller/.pinora/project_config.json",
                has_pinora_toml: true,
                studio_project_key:
                  "11111111-1111-4111-8111-111111111111|c:/test/projects/garden_controller",
                note: null,
              },
            ],
            consistency_summary: "1 healthy registered project across active CLI registries.",
          },
          configuration: {
            path: "C:/Users/Owner/.pinora/config.json",
            exists: false,
            status: "using_defaults",
            pinora_home_override: null,
            schema_version: 1,
            active_profile: "default",
            profiles: [
              {
                name: "default",
                is_active: true,
                template: "classic_template",
                firmware: null,
                ui: null,
                protocol: null,
              },
            ],
            sources: [
              {
                name: "classic_template",
                kind: "git",
                provider: "legacy_template",
                location: "https://github.com/Adeun-Ilemobola/Pinora_Templat.git",
                reference: "main",
                commit: null,
                subdirectory: null,
              },
            ],
            module_locations_count: 0,
            defaults: {
              firmware_toolchain: "esp-1.93 (built-in default)",
              firmware_profile: "dev (built-in default)",
            },
            output_preferences: {
              progress: "json-lines (built-in default)",
            },
            openable: false,
            error: null,
          },
          providers: [
            {
              id: "gpui",
              display_name: "Native Rust GPUI Desktop",
              component_role: "ui",
              output_path: "UI_GPUI",
              status: "implemented_in_source",
              verified_in_source: true,
              verified_in_installed: false,
              required_files: ["Cargo.toml (w/ gpui-kit)", "Cargo.lock", "src/main.rs", "src/lib.rs"],
              configured_sources: [],
              template_match: "Matches local `UI_GPUI` (Rust GPUI (gpui-kit))",
              workflow_summary:
                "Runs, builds, checks, and tests native GPUI companion via `cargo --locked`.",
              note: "Implemented in local `pinora_cli` source, but not verified in the currently installed executable.",
            },
            {
              id: "legacy_template",
              display_name: "Legacy Monolithic Template",
              component_role: "template",
              output_path: "Firmware + protocol + UI",
              status: "legacy_default",
              verified_in_source: true,
              verified_in_installed: false,
              required_files: ["justfile", "pinora.toml", "UI/package.json"],
              configured_sources: ["classic_template (git)"],
              template_match:
                "Local Template has `UI/` (legacy) AND `UI_GPUI/` (GPUI); legacy scaffold ignores `UI_GPUI/`.",
              workflow_summary: "Classic full-tree scaffold via `scaffold.rs`.",
              note: null,
            },
          ],
          compatibility: [
            {
              id: "compat:gpui-provider",
              area: "GPUI & Tauri UI Scaffolding (MOD-0007)",
              status: "partial",
              summary:
                "GPUI provider implemented in `pinora_cli` source, not active in default/installed CLI (MOD-0007)",
              detail:
                "Local `pinora_cli/src/providers.rs` implements `gpui` (`UI_GPUI`), while built-in default uses `legacy_template`.",
              evidence: "Source gpui=true · Installed gpui=false",
            },
          ],
          diagnostics: [
            {
              id: "diag:cli-version-drift",
              severity: "warning",
              category: "version",
              title: "Installed CLI executable differs from local `pinora_cli` source",
              detail:
                "Installed binary reports `Legacy (pre-contract)` (5 commands) whereas local source v0.1.0 declares 19 commands.",
              remediation:
                "Build or point Settings to an updated `pinora` binary manually.",
            },
          ],
          metrics: {
            total_ms: 112,
            probe_ms: 38,
            source_ms: 14,
            from_cache: false,
            github_requests: 0,
          },
          observed_at: Date.now(),
          fingerprint: "fedcba9876543210",
        };
      }
      if (cmd === "inspect_template_workspace") {
        state.templateInspectCalls = (state.templateInspectCalls || 0) + 1;
        const repoSnap = await window.__TAURI_INTERNALS__.invoke(
          "refresh_repository",
          { repoId: "pinora_template", includeRemote: false, forceRemote: false }
        );
        return {
          template_name: "Pinora_Template",
          declared_version: "0.8.0-alpha",
          root_path: "C:/test/repos/Pinora_Templat",
          path_source: "sibling",
          workspace_status: "ready",
          repository: repoSnap,
          manifest: {
            status: "valid",
            relative_path: "pinora.toml",
            schema_version: 1,
            project_name: "Pinora_Template",
            project_version: "0.8.0-alpha",
            declared_paths: {
              firmware: "Firmware_Templates",
              ui: "UI",
              config: ".espConfig",
            },
            ui_config: {},
            firmware_config: {},
            protocol_config: {},
            extra_fields: [],
            error: null,
          },
          components: [
            {
              id: "firmware",
              name: "Firmware_Templates",
              category: "firmware",
              origin: "declared_and_discovered",
              availability: "available",
              relative_path: "Firmware_Templates",
              absolute_path: "C:/test/repos/Pinora_Templat/Firmware_Templates",
              framework: "ESP-IDF (Rust)",
              language: "Rust",
              package_name: "Firmware_Templates",
              declared_version: "0.8.0-alpha",
              build_system: "Cargo + ESP-IDF",
              entry_point: "Firmware_Templates/src/main.rs",
              description: "Embedded ESP32 Rust firmware workspace.",
              manifest_files: ["Firmware_Templates/Cargo.toml"],
              config_files: [
                "Firmware_Templates/.cargo/config.toml",
                "Firmware_Templates/rust-toolchain.toml",
                "Firmware_Templates/sdkconfig.defaults",
              ],
              dependencies: ["pinora-protocol", "esp-idf-svc"],
              notes: ["Configured Rust target: xtensa-esp32-espidf"],
              github_url:
                "https://github.com/Adeun-Ilemobola/Pinora_Templat/tree/feature/ui-gpui-migration/Firmware_Templates",
            },
            {
              id: "protocol",
              name: "pinora-protocol",
              category: "protocol",
              origin: "discovered_additional",
              availability: "available",
              relative_path: "protocol",
              absolute_path: "C:/test/repos/Pinora_Templat/protocol",
              framework: "Rust Library Crate",
              language: "Rust",
              package_name: "pinora-protocol",
              declared_version: "0.8.0-alpha",
              build_system: "Cargo",
              entry_point: "protocol/src/lib.rs",
              description: "Shared wire types, line framing, and HMAC auth.",
              manifest_files: ["protocol/Cargo.toml"],
              config_files: [],
              dependencies: ["serde", "serde_json"],
              notes: [],
              github_url:
                "https://github.com/Adeun-Ilemobola/Pinora_Templat/tree/feature/ui-gpui-migration/protocol",
            },
            {
              id: "comp:ui",
              name: "Tauri Desktop UI (UI)",
              category: "ui",
              origin: "declared_and_discovered",
              availability: "available",
              relative_path: "UI",
              absolute_path: "C:/test/repos/Pinora_Templat/UI",
              framework: "Tauri 2 + React + Vite",
              language: "TypeScript + Rust",
              package_name: "ui",
              declared_version: "0.8.0-alpha",
              build_system: "Bun + Vite + Cargo (Tauri 2)",
              entry_point: "UI/src/main.tsx",
              description: "Tauri 2 + React desktop UI implementation.",
              manifest_files: ["UI/package.json", "UI/src-tauri/Cargo.toml"],
              config_files: ["UI/src-tauri/tauri.conf.json"],
              dependencies: ["react", "pinora-protocol"],
              notes: [],
              github_url:
                "https://github.com/Adeun-Ilemobola/Pinora_Templat/tree/feature/ui-gpui-migration/UI",
            },
            {
              id: "comp:ui-gpui",
              name: "GPUI Desktop Companion (UI_GPUI)",
              category: "ui",
              origin: "discovered_additional",
              availability: "available",
              relative_path: "UI_GPUI",
              absolute_path: "C:/test/repos/Pinora_Templat/UI_GPUI",
              framework: "Rust GPUI (gpui-kit)",
              language: "Rust",
              package_name: "pinora-studio",
              declared_version: "0.8.0-alpha",
              build_system: "Cargo",
              entry_point: "UI_GPUI/src/main.rs",
              description:
                "Native Rust GPUI desktop workspace for Pinora ESP32 hardware",
              manifest_files: ["UI_GPUI/Cargo.toml"],
              config_files: [],
              dependencies: ["pinora-protocol", "gpui-kit"],
              notes: [
                "Crate `pinora-studio` in `UI_GPUI/Cargo.toml` is the Template's native Rust GPUI ESP32 hardware companion app — distinct from this standalone Pinora Studio project-management workbench.",
              ],
              github_url:
                "https://github.com/Adeun-Ilemobola/Pinora_Templat/tree/feature/ui-gpui-migration/UI_GPUI",
            },
          ],
          firmware: {
            root_relative_path: "Firmware_Templates",
            variants: [
              {
                id: "firmware",
                name: "Firmware_Templates",
                relative_path: "Firmware_Templates",
                crate_name: "Firmware_Templates",
                version: "0.8.0-alpha",
                edition: "2021",
                rust_version: "1.88",
                toolchain_channel: "esp-1.93",
                target_triple: "xtensa-esp32-espidf",
                mcu: "esp32",
                esp_idf_version: "v5.5.3",
                target_dir_override: "C:/t",
                runner: "espflash flash --monitor",
                cargo_workspace: false,
                entry_point: "Firmware_Templates/src/main.rs",
                protocol_dependency: "pinora-protocol (../protocol)",
                protocol_features: ["auth"],
                key_dependencies: ["pinora-protocol", "esp-idf-svc"],
                patched_crates: ["esp-idf-sys", "esp-idf-hal", "esp-idf-svc"],
                config_files: [
                  "Firmware_Templates/Cargo.toml",
                  "Firmware_Templates/.cargo/config.toml",
                ],
                build_commands: ["just build-firmware", "just check-firmware"],
              },
            ],
            transports: ["USB Serial", "Bluetooth SPP", "Wi-Fi TCP"],
            module_families: {
              actuators: ["led", "servo", "stepper"],
              sensors: ["button", "imu", "rangefinder", "rfid"],
              composite: ["hc595", "lidar"],
            },
            board_files: ["Firmware_Templates/src/board/mod.rs"],
            docs: ["Firmware_Templates/BLUETOOTH_TRANSPORT.md"],
          },
          protocol: {
            relative_path: "protocol",
            crate_name: "pinora-protocol",
            version: "0.8.0-alpha",
            edition: "2024",
            wire_version: null,
            wire_version_note:
              "Wire version is not declared as a Cargo manifest field; `src/lib.rs` documents Protocol v2.",
            features: ["auth"],
            public_modules: ["auth", "command", "framing", "module"],
            entry_point: "protocol/src/lib.rs",
            dependencies: ["serde", "serde_json"],
            test_files: ["protocol/tests/wire_format.rs"],
            docs: [],
            verified_consumers: ["firmware", "comp:ui", "comp:ui-gpui"],
            github_url:
              "https://github.com/Adeun-Ilemobola/Pinora_Templat/tree/feature/ui-gpui-migration/protocol",
          },
          ui_variants: [
            {
              id: "comp:ui",
              display_name: "Tauri Desktop UI (UI)",
              relative_path: "UI",
              framework: "Tauri 2 + React + Vite",
              language: "TypeScript + Rust",
              package_name: "ui",
              declared_version: "0.8.0-alpha",
              build_tooling: "Bun + Vite + Cargo (Tauri 2)",
              entry_point: "UI/src/main.tsx",
              config_files: ["UI/src-tauri/tauri.conf.json"],
              manifest_files: ["UI/package.json", "UI/src-tauri/Cargo.toml"],
              protocol_integration: "pinora-protocol (../../protocol)",
              protocol_features: ["auth"],
              dev_commands: ["just legacy-ui-run", "bun run dev"],
              available_locally: true,
              declared_in_manifest: true,
              targeted_by_default_just: false,
              product_identity_note: null,
              github_url:
                "https://github.com/Adeun-Ilemobola/Pinora_Templat/tree/feature/ui-gpui-migration/UI",
            },
            {
              id: "comp:ui-gpui",
              display_name: "GPUI Desktop Companion (UI_GPUI)",
              relative_path: "UI_GPUI",
              framework: "Rust GPUI (gpui-kit)",
              language: "Rust",
              package_name: "pinora-studio",
              declared_version: "0.8.0-alpha",
              build_tooling: "Cargo (Rust stable)",
              entry_point: "UI_GPUI/src/main.rs",
              config_files: [],
              manifest_files: ["UI_GPUI/Cargo.toml"],
              protocol_integration: "pinora-protocol (../protocol)",
              protocol_features: ["auth"],
              dev_commands: ["just run-ui", "just test-ui"],
              available_locally: true,
              declared_in_manifest: false,
              targeted_by_default_just: true,
              product_identity_note:
                "Crate `pinora-studio` in `UI_GPUI/Cargo.toml` is the Template's native Rust GPUI ESP32 hardware companion app — distinct from this standalone Pinora Studio project-management workbench.",
              github_url:
                "https://github.com/Adeun-Ilemobola/Pinora_Templat/tree/feature/ui-gpui-migration/UI_GPUI",
            },
          ],
          configs: [
            {
              id: "cfg:pinora.toml",
              name: "pinora.toml",
              relative_path: "pinora.toml",
              category: "manifest",
              status: "valid",
              summary: "schema v1 · Pinora_Template 0.8.0-alpha · 3 declared path(s)",
              error: null,
              openable: true,
            },
            {
              id: "cfg:justfile",
              name: "justfile",
              relative_path: "justfile",
              category: "build",
              status: "valid",
              summary: "22 recipes · 5 aliases · default UI: UI_GPUI",
              error: null,
              openable: true,
            },
          ],
          commands: [
            {
              id: "just:run-ui",
              name: "run-ui",
              invocation: "just run-ui",
              description: "Incrementally build and run native GPUI companion.",
              source: "justfile",
              component_id: "comp:ui-gpui",
              working_dir: ".",
              prerequisites: ["just", "Rust / Cargo toolchain"],
              ui_variant: "GPUI Desktop Companion (UI_GPUI)",
              category: "run",
              available: true,
              writes_hardware: false,
              limitation: null,
            },
            {
              id: "just:flash",
              name: "flash",
              invocation: "just flash",
              description: "Build and flash an ESP32 board.",
              source: "justfile",
              component_id: "firmware",
              working_dir: ".",
              prerequisites: [
                "just",
                "ESP-IDF Rust toolchain (esp-1.93)",
                "Connected ESP32 hardware",
              ],
              ui_variant: null,
              category: "hardware",
              available: true,
              writes_hardware: true,
              limitation:
                "Writes or probes physical ESP32 hardware; inspect-only in Studio Phase 06.",
            },
          ],
          relationships: [
            {
              id: "rel:dep:firmware:protocol",
              from_id: "firmware",
              from_label: "Firmware_Templates",
              to_id: "protocol",
              to_label: "pinora-protocol",
              kind: "declared_dependency",
              label: "Depends on `pinora-protocol` (features: auth)",
              evidence: "Cargo.toml path dependency `pinora-protocol` -> `../protocol`",
            },
            {
              id: "rel:justfile:default-ui:comp:ui-gpui",
              from_id: "build:justfile",
              from_label: "justfile",
              to_id: "comp:ui-gpui",
              to_label: "GPUI Desktop Companion (UI_GPUI)",
              kind: "build_orchestration",
              label: "Default UI recipes (`run-ui`, `build-ui`, `check-ui`)",
              evidence: "justfile references `UI_GPUI/` in default UI recipes",
            },
          ],
          docs: [
            {
              id: "doc:README.md",
              title: "README.md",
              relative_path: "README.md",
              category: "readme",
              size_bytes: 4096,
              github_url:
                "https://github.com/Adeun-Ilemobola/Pinora_Templat/blob/feature/ui-gpui-migration/README.md",
            },
          ],
          tests: [
            {
              id: "test:firmware-host",
              name: "pinora-firmware-host-tests",
              relative_path: "tests/firmware-host",
              category: "firmware_host",
              runner_hint: "just test-firmware-host",
              file_count: 18,
              note: "Host-side tests compiling hardware-independent firmware modules.",
            },
          ],
          diagnostics: [
            {
              id: "diag:mod0007-ui-config-mismatch",
              severity: "warning",
              category: "compatibility",
              title:
                "UI configuration discrepancy between `pinora.toml` and `justfile` (MOD-0007)",
              detail:
                "`pinora.toml` declares `[paths].ui = \"UI\"`, while `justfile` targets `UI_GPUI` for default UI recipes.",
              relative_path: "pinora.toml",
              remediation:
                "Review UI variant selection before scaffolding or updating `pinora_cli`.",
            },
          ],
          observed_at: Date.now(),
          from_cache: false,
          fingerprint: "abcdef0123456789",
        };
      }
      if (cmd === "export_operation") return "C:/test/exports/operation.log";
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
            emitOperationUpdate(op.exit_code ? "failed" : "completed", op);
          }, 300);
        }
        return structuredClone(op);
      }
      if (cmd === "inspect_project_detail") {
        state.projectDetailCalls += 1;
        const proj = state.workspace.projects.find(p => p.key === args.key) || garden;
        const isGpui = proj.ui_variant === "gpui";
        return {
          project: structuredClone(proj),
          inspected_at: Date.now(),
          from_cache: !args.forceRefresh && state.projectDetailCalls > 1,
          components: proj.parts.map(part => ({
            id: `comp:${part.kind}`,
            role: part.kind,
            label: part.label,
            relative_path: part.kind === "ui" && isGpui ? "UI_GPUI" : part.kind === "firmware" ? "Firmware" : part.kind === "ui" ? "UI" : "protocol",
            absolute_path: part.path,
            provider: part.provider || (part.kind === "firmware" ? "esp_idf_rust" : part.kind === "ui" ? (isGpui ? "gpui" : "tauri") : "rust"),
            framework: part.framework || (part.kind === "firmware" ? "ESP-IDF Rust" : part.kind === "ui" ? (isGpui ? "GPUI (gpui-kit)" : "Tauri 2 + React") : "Rust Library"),
            origin: part.origin || "declared_and_found",
            available: part.available,
            external: false,
            version: part.version || "0.9.0-beta",
            manifest_path: part.kind === "ui" && !isGpui ? "UI/package.json" : `${part.kind === "ui" ? "UI_GPUI" : part.kind === "firmware" ? "Firmware" : "protocol"}/Cargo.toml`,
            build_system: part.kind === "ui" ? (isGpui ? "Cargo (Native GPUI)" : "Bun / Vite + Cargo") : "Cargo",
            dependencies: part.kind === "ui" && isGpui ? ["gpui-kit", "pinora-protocol"] : ["pinora-protocol"],
            commands: [],
            issues: [],
          })),
          pinora_toml: proj.kind === "pinora" ? {
            status: "valid",
            relative_path: "pinora.toml",
            schema_version: 1,
            project_name: proj.name,
            project_version: "0.9.0-beta",
            declared_paths: { firmware: "Firmware", ui: isGpui ? "UI_GPUI" : "UI" },
            ui_config: {},
            firmware_config: {},
            protocol_config: {},
            extra_fields: [],
            error: null,
          } : null,
          config_files: proj.kind === "pinora" ? [
            {
              id: "cfg:project-config",
              name: ".pinora/project_config.json",
              relative_path: ".pinora/project_config.json",
              category: "manifest",
              status: "valid",
              summary: isGpui ? "schema v2 (v2_composable) · 3 declared component(s)" : "schema v1 (v1_legacy) · 2 declared component(s)",
              error: null,
              openable: true,
            },
            {
              id: "cfg:pinora.toml",
              name: "pinora.toml",
              relative_path: "pinora.toml",
              category: "manifest",
              status: "valid",
              summary: "schema v1 · 2 declared path(s)",
              error: null,
              openable: true,
            },
          ] : [],
          commands: proj.kind === "pinora" ? [
            {
              id: "cli:build:ui",
              name: isGpui ? "Build GPUI desktop app" : "Build Tauri desktop app",
              command: "pinora build --ui",
              category: "build",
              component: "ui",
              source_file: isGpui ? "UI_GPUI/Cargo.toml" : "UI/package.json",
              writes_hardware: false,
              runnable_via_cli: true,
              cli_action: "build",
              cli_target: "ui",
              notes: null,
            },
            {
              id: "just:flash",
              name: "flash",
              command: "just flash",
              category: "hardware",
              component: "firmware",
              source_file: "justfile",
              writes_hardware: true,
              runnable_via_cli: false,
              cli_action: null,
              cli_target: null,
              notes: "Flashes ESP32 hardware",
            },
          ] : [],
          diagnostics: proj.kind === "pinora" ? [
            {
              id: "diag:sample-info",
              severity: "info",
              category: "compatibility",
              title: isGpui ? "Composable GPUI providers-v1 active" : "Legacy schema v1 project metadata",
              detail: "Inspected read-only without mutating manifests.",
              path: ".pinora/project_config.json",
            },
          ] : [],
          git: proj.has_git ? {
            available: true,
            status: "ready",
            branch: "main",
            head_sha: "abc1234567890abcdef1234567890abcdef12345",
            head_short_sha: "abc1234",
            head_subject: "feat(gpui): wire initial workspace layout",
            head_date: "2026-12-06T12:00:00Z",
            detached: false,
            is_dirty: false,
            staged: 0,
            unstaged: 0,
            untracked: 0,
            upstream: "origin/main",
            ahead: 0,
            behind: 0,
            remotes: [
              {
                name: "origin",
                display_url: "https://github.com/example/garden_controller.git",
                openable_https_url: "https://github.com/example/garden_controller",
              },
            ],
            recent_commits: [
              {
                sha: "abc1234567890abcdef1234567890abcdef12345",
                short_sha: "abc1234",
                author: "Pinora Maintainer",
                date: "2026-12-06T12:00:00Z",
                subject: "feat(gpui): wire initial workspace layout",
                parents: [],
                refs: ["HEAD -> main"],
                files_changed: 3,
                insertions: 45,
                deletions: 4,
                remote_present: null,
                html_url: null,
              },
            ],
            error: null,
          } : {
            available: false,
            status: "not_a_repo",
            detached: false,
            is_dirty: false,
            staged: 0,
            unstaged: 0,
            untracked: 0,
            ahead: 0,
            behind: 0,
            remotes: [],
            recent_commits: [],
            error: "Directory is not inside a Git repository.",
          },
          operations: [
            { action: "build", target: null, label: "Build project", status: "available", reason: "Verified on installed CLI", command_preview: "pinora build", writes_hardware: false },
            { action: "check", target: null, label: "Check project", status: "available", reason: "Verified on installed CLI", command_preview: "pinora check", writes_hardware: false },
            { action: "build", target: "ui", label: "Build desktop UI", status: "available", reason: "Component target verified", command_preview: "pinora build --ui", writes_hardware: false },
            { action: "doctor", target: null, label: "CLI Doctor", status: "available", reason: "Read-only inspection", command_preview: "pinora doctor", writes_hardware: false },
            { action: "flash", target: null, label: "Flash firmware", status: "hardware_gated", reason: "Hardware operations are gated in Studio.", command_preview: "pinora flash --port <PORT>", writes_hardware: true },
          ],
          unknown_fields: [],
        };
      }
      if (cmd === "get_project_creation_options") {
        state.creationOptionsCalls += 1;
        return {
          cli_compatible: true,
          cli_supports_composable: true,
          cli_supports_legacy: true,
          cli_version: "pinora 0.2.0-dev.1",
          cli_status: "compatible",
          cli_detail: "Synthetic compatible CLI 0.2.0-dev.1",
          config_status: "valid",
          active_profile: "default",
          default_parent: null,
          profiles: [
            { name: "default", is_active: true, template: "classic_template", firmware: null, ui: null, protocol: null },
            { name: "gpui_dev", is_active: false, template: null, firmware: "fw_esp", ui: "ui_gpui", protocol: "proto_rust" },
          ],
          sources: [
            { name: "classic_template", kind: "git", provider: "legacy_template", location: "https://github.com/Adeun-Ilemobola/Pinora_Templat.git", reference: "main", commit: null, subdirectory: null },
            { name: "fw_esp", kind: "local", provider: "esp_idf_rust", location: "C:/Dev/Pinora/Pinora_Templat/Firmware_Templates", reference: null, commit: null, subdirectory: null },
            { name: "proto_rust", kind: "local", provider: "rust", location: "C:/Dev/Pinora/Pinora_Templat/protocol", reference: null, commit: null, subdirectory: null },
            { name: "ui_gpui", kind: "local", provider: "gpui", location: "C:/Dev/Pinora/Pinora_Templat/UI_GPUI", reference: null, commit: null, subdirectory: null },
            { name: "ui_tauri", kind: "local", provider: "tauri", location: "C:/Dev/Pinora/Pinora_Templat/UI", reference: null, commit: null, subdirectory: null },
          ],
          provider_rules: [
            "Only one desktop UI provider (gpui or tauri) can be selected per project.",
          ],
        };
      }
      if (cmd === "preview_project_creation") {
        const req = args.request || {};
        const name = (req.name || "").trim();
        const parent = (req.parent || "").trim();
        const dest = parent && name ? `${parent}/${name}` : "";
        const errors = [];
        if (!name) errors.push("Project name is required.");
        if (!parent) errors.push("Select an existing parent directory.");
        const cmdArgs = ["create"];
        if (name) cmdArgs.push(name);
        if (parent) cmdArgs.push("--path", parent);
        if (req.profile) cmdArgs.push("--profile", req.profile);
        if (req.ui_source) cmdArgs.push("--ui", req.ui_source);
        if (req.template_path) cmdArgs.push("--template", req.template_path);
        if (req.git_ref) cmdArgs.push("--ref", req.git_ref);
        return {
          valid: errors.length === 0,
          is_dry_run: false,
          preview_note: "Expected plan computed from verified Pinora CLI rules (not a CLI dry run).",
          project_name: name,
          destination_path: dest,
          destination_exists: false,
          profile_used: req.profile || "default",
          template_source: req.template_path ? `local (${req.template_path})` : "classic_template (legacy_template)",
          git_ref: req.git_ref || null,
          expected_components: [
            { role: "firmware", provider: "esp_idf_rust", expected_path: "Firmware", source_name: "fw_esp", source_kind: "local", source_location: "C:/test" },
            { role: "ui", provider: req.ui_source === "ui_gpui" ? "gpui" : "tauri", expected_path: req.ui_source === "ui_gpui" ? "UI_GPUI" : "UI", source_name: req.ui_source || "classic_template", source_kind: "local", source_location: "C:/test" },
          ],
          command_executable: "pinora",
          command_args: cmdArgs,
          command_preview: ["pinora", ...cmdArgs].join(" "),
          prerequisites: ["Compatible Pinora CLI executable configured."],
          warnings: [],
          errors,
        };
      }
      if (cmd === "open_project_subpath" || cmd === "open_project_remote_url" || cmd === "open_studio_path") {
        return;
      }
      if (cmd === "inspect_studio_info") {
        state.studioInfoCalls = (state.studioInfoCalls || 0) + 1;
        const remoteChecked = Boolean(args && args.includeRemote);
        const studioRepo = (await window.__TAURI_INTERNALS__.invoke("refresh_repository", {
          repoId: "pinora_studio",
        }));
        return {
          inspected_at: Date.now(),
          build: {
            app_name: "Pinora Studio",
            version: "0.1.0",
            identifier: "com.adeun.pinora-studio",
            git_sha: "462605c3b9080a1e9f7658ce791813cf268a2539",
            git_short_sha: "462605c",
            git_branch: "feature/studio-modernization",
            git_dirty: "false",
            build_timestamp: "2026-12-06T20:00:00Z",
            build_timestamp_source: "source_date_epoch",
            profile: "release",
            target: "x86_64-pc-windows-msvc",
            target_os: "windows",
            target_arch: "x86_64",
            rustc_version: "rustc 1.93.0",
          },
          versions: {
            running_version: "0.1.0",
            package_json_version: "0.1.0",
            cargo_toml_version: "0.1.0",
            tauri_conf_version: "0.1.0",
            source_available: true,
            source_aligned: true,
            running_matches_source_version: true,
            running_matches_source_commit: true,
            comparison_status: "aligned",
            comparison_detail: "Running binary v0.1.0 matches local source checkout (462605c).",
          },
          studio_repo: studioRepo,
          releases: {
            remote_status: remoteChecked ? "available" : "not_checked",
            remote_default_branch: remoteChecked ? "main" : null,
            remote_head_sha: remoteChecked ? "94631d5" : null,
            latest_stable_release: null,
            latest_prerelease: null,
            releases: [],
            tags: remoteChecked
              ? [
                  {
                    name: "v0.1.0-dev",
                    sha: "462605c3b9080a1e9f7658ce791813cf268a2539",
                    short_sha: "462605c",
                    source: "remote",
                    date: "2026-12-06T12:00:00Z",
                    message: "Development tag (not a published release)",
                  },
                ]
              : [],
            note: remoteChecked
              ? "GitHub checked: no published releases yet; 1 Git tag found (tags alone are not treated as updates)."
              : "Remote GitHub releases have not been checked yet. Use Check GitHub to query on demand.",
          },
          health: [
            {
              id: "studio_app",
              name: "Pinora Studio Application",
              category: "application",
              status: "healthy",
              summary: "v0.1.0 · com.adeun.pinora-studio",
              detail: "Running binary matches local source checkout.",
              cached: false,
            },
            {
              id: "studio_storage",
              name: "Studio Persistence & Migration",
              category: "storage",
              status: "healthy",
              summary: "store valid (schema v1) · migrated safely",
              detail: "Legacy studio.json copied atomically; original preserved.",
              cached: false,
            },
            {
              id: "studio_repo",
              name: "Pinora Studio Repository",
              category: "repository",
              status: "healthy",
              summary: "Branch feature/studio-modernization (clean)",
              detail: "Local checkout available and verified.",
              cached: true,
            },
            {
              id: "template_workspace",
              name: "Pinora Template Workspace",
              category: "template",
              status: "not_inspected",
              summary: "Not inspected yet",
              detail: "Open Template workspace to populate cached diagnostics.",
              cached: false,
            },
            {
              id: "cli_subsystem",
              name: "Pinora CLI Subsystem",
              category: "cli",
              status: "warning",
              summary: "Installed CLI incompatible with modern Pinora contract",
              detail: "Legacy binary detected; modern source exists in sibling pinora_cli checkout.",
              cached: true,
            },
            {
              id: "projects_workspace",
              name: "Projects & Registries",
              category: "projects",
              status: "healthy",
              summary: "2 projects loaded across modern and legacy registries",
              detail: "Dual-registry inspection healthy.",
              cached: false,
            },
          ],
          storage: {
            app_data_dir: "C:/Users/Test/AppData/Roaming/com.adeun.pinora-studio",
            active_store_path: "C:/Users/Test/AppData/Roaming/com.adeun.pinora-studio/studio.json",
            legacy_data_dir: "C:/Users/Test/AppData/Roaming/com.adeun.pinora_studio",
            pinora_studio_home_override: false,
            schema_version: 1,
            store_status: "valid",
            store_size_bytes: 3420,
            backup_path: "C:/Users/Test/AppData/Roaming/com.adeun.pinora-studio/studio.json.bak",
            backup_exists: true,
            store_lock_present: false,
            runner_lock_present: false,
            log_dir: "C:/Users/Test/AppData/Local/com.adeun.pinora-studio/logs",
            migration: {
              status: "migrated",
              legacy_dir: "C:/Users/Test/AppData/Roaming/com.adeun.pinora_studio",
              target_dir: "C:/Users/Test/AppData/Roaming/com.adeun.pinora-studio",
              detail: "Copied studio.json atomically from legacy com.adeun.pinora_studio; legacy folder preserved untouched.",
              requires_user_action: false,
              backup_copied: true,
            },
            cache_summary: [
              "Repositories cache: 3 repositories warm",
              "CLI inspection cache: 1 snapshot warm",
            ],
            diagnostics: [],
          },
          diagnostics: [
            {
              id: "diag:cli-legacy",
              severity: "warning",
              category: "cli",
              title: "Installed CLI executable is pre-contract",
              detail: "Detected legacy pinora executable; configure a modern build in Settings to enable composable scaffolding.",
            },
          ],
          capabilities: state.capabilities,
        };
      }
      if (cmd === "preview_diagnostic_report") {
        state.studioPreviewCalls = (state.studioPreviewCalls || 0) + 1;
        const fmt = args.format === "json" ? "json" : "markdown";
        const includePaths = Boolean(args.includeLocalPaths);
        const storeDisplay = includePaths
          ? "C:/Users/Test/AppData/Roaming/com.adeun.pinora-studio/studio.json"
          : "<HOME>/AppData/Roaming/com.adeun.pinora-studio/studio.json";
        const content =
          fmt === "json"
            ? JSON.stringify(
                {
                  app: "Pinora Studio",
                  version: "0.1.0",
                  identifier: "com.adeun.pinora-studio",
                  include_local_paths: includePaths,
                  store_path: storeDisplay,
                },
                null,
                2
              )
            : `# Pinora Studio Diagnostic Report\n\n- Application: Pinora Studio v0.1.0\n- Identifier: com.adeun.pinora-studio\n- Store: ${storeDisplay}\n`;
        return {
          format: fmt,
          include_local_paths: includePaths,
          redaction_notes: [
            includePaths
              ? "Local filesystem paths included by explicit user opt-in."
              : "User home directory paths replaced with <HOME>.",
            "GitHub tokens, bearer strings, and credentials are always scrubbed.",
          ],
          excluded_categories: [
            "GitHub personal access tokens & auth headers",
            "Host environment variables",
            "User project notes, tasks, and custom workspace files",
          ],
          content,
          byte_length: content.length,
        };
      }
      if (cmd === "export_diagnostic_report") {
        return args.format === "json"
          ? "C:/test/exports/pinora-studio-diagnostics.json"
          : "C:/test/exports/pinora-studio-diagnostics.md";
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

  window.__TEST = {
    state,
    persist,
    setCapabilities,
    emitEvent,
    emitOperationUpdate,
    makeProject,
    listeners,
  };

  addEventListener("DOMContentLoaded", () => {
    const label = document.createElement("div");
    label.textContent = "MOCKED IPC UI SMOKE · NOT NATIVE TAURI INTEGRATION";
    label.style.cssText =
      "position:fixed;bottom:2px;right:12px;z-index:1000;font:9px monospace;color:#81946f;pointer-events:none";
    document.body.append(label);
  });
}

async function main() {
  const { chromium } = resolvePlaywright();
  const executablePath = detectBrowserExecutable();
  if (!executablePath) {
    throw new Error(
      "No Chromium-family browser (Edge/Chrome/Chromium) detected. Set PLAYWRIGHT_EXECUTABLE_PATH."
    );
  }
  await fs.mkdir(OUTPUT_DIR, { recursive: true });

  const server = await ensureDevServer();
  const browser = await chromium.launch({
    headless: true,
    executablePath,
  });

  let assertions = 0;
  const metrics = {};

  try {
    const page = await browser.newPage({
      viewport: { width: 1440, height: 900 },
    });
    const errors = [];
    const consoleErrors = [];
    page.on("pageerror", err => errors.push(err.message));
    page.on("console", msg => {
      if (msg.type() === "error") consoleErrors.push(msg.text());
    });

    await page.addInitScript(syntheticStudioFixture);
    await page.goto(server.url);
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
      assert.ok(
        dims.scroll <= dims.width,
        `Horizontal overflow detected: scrollWidth=${dims.scroll} > innerWidth=${dims.width}`
      );
      assertions += 1;
    };

    // 1. Zero idle polling & zero eager project-detail/creation startup calls (MOD-0006 + Phase 08).
    const beforeIdle = await page.evaluate(() => ({
      listOps: __TEST.state.listOperationsCalls,
      loads: __TEST.state.loadWorkspaceCalls,
      projDetail: __TEST.state.projectDetailCalls,
      createOpts: __TEST.state.creationOptionsCalls,
    }));
    assert.equal(beforeIdle.projDetail, 0, "Expected zero eager inspect_project_detail calls at startup");
    assert.equal(beforeIdle.createOpts, 0, "Expected zero eager get_project_creation_options calls at startup");
    assertions += 2;
    await page.waitForTimeout(3200);
    const afterIdle = await page.evaluate(() => ({
      listOps: __TEST.state.listOperationsCalls,
      loads: __TEST.state.loadWorkspaceCalls,
    }));
    assert.equal(
      afterIdle.listOps,
      beforeIdle.listOps,
      "Expected zero idle list_operations calls"
    );
    assert.equal(
      afterIdle.loads,
      beforeIdle.loads,
      "Expected zero idle load_workspace calls"
    );
    metrics.idleListOperationsDeltaOver3200ms =
      afterIdle.listOps - beforeIdle.listOps;
    metrics.idleLoadWorkspaceDeltaOver3200ms =
      afterIdle.loads - beforeIdle.loads;
    assertions += 2;

    // 2. Focus-triggered external registry change detection via workspace_fingerprint.
    await page.evaluate(() => {
      const ext = __TEST.makeProject(
        "external_cli_project",
        "f772c119-5678-4abc-8abc-012345678901"
      );
      __TEST.state.workspace.projects.push(ext);
      __TEST.persist();
      window.dispatchEvent(new Event("focus"));
    });
    await page
      .getByRole("heading", { name: "external_cli_project", exact: true })
      .waitFor();
    assertions += 1;

    await shot("portfolio-dark-1440");
    await assertFitsViewport();

    // 3. Portfolio search, Phase 08 filters (modern/GPUI/Tauri), empty state, and grid/list views.
    await page.getByLabel("Filter project status").selectOption("gpui");
    await page.getByRole("heading", { name: "garden_controller", exact: true }).waitFor();
    assert.equal(await page.getByRole("heading", { name: "desk_light", exact: true }).count(), 0);
    await page.getByLabel("Filter project status").selectOption("tauri");
    await page.getByRole("heading", { name: "desk_light", exact: true }).waitFor();
    assert.equal(await page.getByRole("heading", { name: "garden_controller", exact: true }).count(), 0);
    await page.getByLabel("Filter project status").selectOption("all");
    assertions += 2;

    await page
      .getByRole("textbox", { name: "Search projects" })
      .fill("nothing_here");
    await page.getByRole("heading", { name: "No matching projects" }).waitFor();
    assertions += 1;
    await page.getByRole("button", { name: "Clear search and filters" }).click();

    await page.getByRole("button", { name: "List view", exact: true }).click();
    await page.locator(".project-list").waitFor();
    assertions += 1;
    await shot("portfolio-list-dark-1440");
    await page.getByRole("button", { name: "Grid view", exact: true }).click();

    // 4. Project Workspace tabs (Architecture, Config & Commands, Repository, Sources, Plan, Identity & Diagnostics).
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

    await page.getByRole("button", { name: "Config & Commands", exact: false }).click();
    await page.getByRole("heading", { name: "Manifests & workspace files", exact: true }).waitFor();
    await page.getByText("pinora build --ui", { exact: true }).waitFor();
    assertions += 2;
    await shot("project-config-dark-1440");

    await page.getByRole("button", { name: "Repository", exact: true }).click();
    await page.getByText("feat(gpui): wire initial workspace layout", { exact: true }).first().waitFor();
    assertions += 1;
    await shot("project-git-dark-1440");

    await page
      .getByRole("button", { name: "Source families", exact: false })
      .click();
    await page
      .getByRole("textbox", { name: "Search source families" })
      .fill("dht");
    await page.getByRole("heading", { name: "dht22", exact: true }).waitFor();
    assertions += 1;

    await page
      .getByRole("button", { name: "Project plan", exact: false })
      .click();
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

    // CLI-registered project must NOT show Studio catalog removal button.
    await page
      .getByRole("button", { name: "Identity & Diagnostics", exact: false })
      .click();
    await page.getByText("Composable GPUI providers-v1 active", { exact: true }).waitFor();
    assert.equal(
      await page
        .getByRole("button", { name: "Remove from Studio catalog", exact: true })
        .count(),
      0
    );
    assertions += 2;

    // 5. Studio catalog removal (forget_catalog): cancel preserves, confirm removes & persists.
    await page.getByRole("button", { name: /^Projects \d/ }).click();
    await page.getByRole("button", { name: /^sandbox_notes C:/ }).click();
    await page
      .getByRole("button", { name: "Identity & Diagnostics", exact: false })
      .click();
    await page
      .getByRole("button", { name: "Remove from Studio catalog", exact: true })
      .click();
    await page.getByRole("button", { name: "Cancel", exact: true }).click();
    await page
      .getByRole("button", { name: "Remove from Studio catalog", exact: true })
      .waitFor();
    assertions += 1;

    await page
      .getByRole("button", { name: "Remove from Studio catalog", exact: true })
      .click();
    await page
      .getByRole("button", { name: "Confirm removal", exact: true })
      .click();
    await page
      .getByRole("heading", { name: "garden_controller", exact: true })
      .waitFor();
    assert.equal(
      await page
        .getByRole("heading", { name: "sandbox_notes", exact: true })
        .count(),
      0
    );
    assertions += 1;

    // 6. Settings synchronization, Reset, non-conflicting merge, conflict banner & themes (MOD-0008).
    await page
      .getByRole("button", { name: "Settings & tools", exact: true })
      .click();
    await page.getByText("CLI contract verified", { exact: true }).waitFor();
    assert.equal(
      await page
        .getByRole("button", { name: "Save preferences", exact: true })
        .isDisabled(),
      true
    );
    assertions += 1;
    await shot("settings-dark-1440");

    // Reset dirty edits.
    await page.getByRole("button", { name: "Paper", exact: true }).click();
    await page.getByRole("button", { name: "Reset", exact: true }).click();
    assert.equal(
      await page
        .getByRole("button", { name: "Save preferences", exact: true })
        .isDisabled(),
      true
    );
    assertions += 1;

    // Non-conflicting external update (view changes while editing cli_path) must NOT show conflict.
    const cliInput = page.locator(".settings-form input").first();
    await cliInput.fill("C:/custom/pinora.exe");
    await page.evaluate(() => {
      __TEST.state.workspace.store.settings.view = "list";
      __TEST.persist();
      __TEST.emitEvent("studio-workspace-changed", { reason: "settings_saved" });
    });
    await page.waitForTimeout(100);
    assert.equal(await cliInput.inputValue(), "C:/custom/pinora.exe");
    assert.equal(await page.locator(".settings-conflict").count(), 0);
    assertions += 2;

    // Conflicting external update on cli_path must show alert banner with Keep / Reload actions.
    await page.evaluate(() => {
      __TEST.state.workspace.store.settings.cli_path = "C:/external/pinora.exe";
      __TEST.persist();
      __TEST.emitEvent("studio-workspace-changed", { reason: "settings_saved" });
    });
    await page
      .getByText("Saved settings changed outside this form", { exact: true })
      .waitFor();
    await shot("settings-conflict-dark-1440");
    await page
      .getByRole("button", { name: "Keep my edits", exact: true })
      .click();
    assert.equal(await cliInput.inputValue(), "C:/custom/pinora.exe");
    assertions += 1;

    // Trigger conflict again and test Reload saved.
    await page.evaluate(() => {
      __TEST.state.workspace.store.settings.cli_path = "C:/test/pinora.exe";
      __TEST.persist();
      __TEST.emitEvent("studio-workspace-changed", { reason: "settings_saved" });
    });
    await page
      .getByText("Saved settings changed outside this form", { exact: true })
      .waitFor();
    await page
      .getByRole("button", { name: "Reload saved", exact: true })
      .click();
    assert.equal(await cliInput.inputValue(), "C:/test/pinora.exe");
    assert.equal(
      await page
        .getByRole("button", { name: "Save preferences", exact: true })
        .isDisabled(),
      true
    );
    assertions += 2;

    // Switch to light theme (Paper).
    await page.getByRole("button", { name: "Paper", exact: true }).click();
    await page
      .getByRole("button", { name: "Save preferences", exact: true })
      .click();
    await page.waitForFunction(
      () => !document.documentElement.classList.contains("dark")
    );
    assertions += 1;
    await shot("settings-light-1440");

    await page.getByRole("button", { name: /^Projects \d/ }).click();
    assert.equal(
      await page.evaluate(
        () => document.getElementById("main-content")?.scrollTop ?? -1
      ),
      0,
      "Expected main content scrollTop to reset on route navigation"
    );
    assertions += 1;
    await page.waitForTimeout(200);
    await shot("portfolio-light-1440");

    // 7. Responsive verification across 1280x800 and 800x600 (both themes).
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
      await page.waitForFunction(
        () => !document.documentElement.classList.contains("dark")
      );
      await page.setViewportSize({ width, height });
      await page.waitForTimeout(200);
      await assertFitsViewport();
      await shot(`portfolio-light-${width}`);

      await page.getByRole("button", { name: /^garden_controller C:/ }).click();
      await assertFitsViewport();
      await shot(`architecture-light-${width}`);

      await page
        .getByRole("button", { name: "Settings & tools", exact: true })
        .click();
      await page.getByRole("button", { name: "Graphite", exact: true }).click();
      await page
        .getByRole("button", { name: "Save preferences", exact: true })
        .click();
      await page.waitForFunction(() =>
        document.documentElement.classList.contains("dark")
      );
      await page.getByRole("button", { name: /^Projects \d/ }).click();
      await assertFitsViewport();
      await shot(`portfolio-dark-${width}`);
    }

    // 8. Repeated project creation lifecycle (MOD-0012): success -> reopen -> active reopen -> failure recovery.
    await page.setViewportSize({ width: 1440, height: 900 });
    await page.evaluate(() => {
      __TEST.state.scenario = "success";
    });
    await page.getByRole("button", { name: "New project", exact: true }).click();
    await page
      .getByRole("textbox", { name: "Project name", exact: true })
      .fill("first_proj");
    await page
      .getByRole("textbox", { name: "Parent directory", exact: false })
      .fill("C:/test");
    await page.getByRole("button", { name: /Composable providers/ }).click();
    await page.getByLabel("Desktop UI source").selectOption("ui_gpui");
    await page.getByText("CREATION PREVIEW · EXPECTED PLAN (NOT A CLI DRY RUN)", { exact: true }).waitFor();
    await shot("create-preview-dark-1440");
    assertions += 1;
    await page.getByRole("button", { name: /Local template/ }).click();
    await page
      .getByRole("button", { name: "Create project", exact: true })
      .click();
    await page
      .getByText("Process exited successfully.", { exact: true })
      .waitFor();
    await page
      .getByRole("button", { name: "Close dialog", exact: true })
      .click();

    // Reopening after completed run must reset and allow creating a second project.
    await page.getByRole("button", { name: "New project", exact: true }).click();
    assert.equal(
      await page
        .getByRole("textbox", { name: "Project name", exact: true })
        .inputValue(),
      ""
    );
    assert.equal(
      await page
        .getByRole("button", { name: "Create project", exact: true })
        .isDisabled(),
      false
    );
    assertions += 2;

    // Live active run: closing & reopening dialog MUST keep active run attached!
    await page
      .getByRole("textbox", { name: "Project name", exact: true })
      .fill("abc");
    await page.evaluate(() => {
      __TEST.state.scenario = "running";
    });
    await page
      .getByRole("button", { name: "Create project", exact: true })
      .click();
    await page
      .getByText("Preparing project template", { exact: true })
      .waitFor();
    assert.equal(await page.evaluate(() => __TEST.state.readyAtStart), true);
    assert.equal(
      await page.locator("[role=progressbar]").getAttribute("aria-valuenow"),
      null
    );
    assertions += 2;
    await shot("create-indeterminate-dark");

    await page
      .getByRole("button", { name: "Close dialog", exact: true })
      .click();
    await page.getByRole("button", { name: "New project", exact: true }).click();
    await page
      .getByRole("dialog")
      .getByText("Create abc", { exact: true })
      .waitFor();
    assertions += 1;
    await page
      .getByRole("button", { name: "Close dialog", exact: true })
      .click();

    // Close-blocked event notice during active work.
    await page.evaluate(() => {
      __TEST.emitEvent("studio-close-blocked", "Active operation");
    });
    await page
      .getByText(
        "Stop or finish the active operation before closing Studio.",
        { exact: true }
      )
      .waitFor();
    await page
      .getByRole("button", { name: "Dismiss notice", exact: true })
      .click();
    assertions += 1;

    // 9. Activity & tree stop via backend runtime_capabilities (MOD-0011).
    await page.getByRole("button", { name: "Activity", exact: true }).click();
    await page.getByRole("heading", { name: "Create abc", exact: true }).waitFor();
    await shot("active-run-dark");
    await page.getByRole("button", { name: "Stop process tree" }).click();
    await page.getByText("Synthetic tree stopped", { exact: true }).waitFor();
    assertions += 1;

    // Failure scenario + stderr log filter + export log.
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
    await page
      .getByRole("combobox", { name: "Filter log stream" })
      .selectOption("stderr");
    await page
      .getByText("late diagnostic: synthetic failure", { exact: true })
      .waitFor();
    await page.getByRole("button", { name: "Export log", exact: true }).click();
    await page
      .getByText("Log exported to C:/test/exports/operation.log", {
        exact: true,
      })
      .waitFor();
    assertions += 3;
    await shot("failed-run-dark");

    // 10. Global shortcuts & Command Palette + Phase 05 Repositories views.
    assert.equal(
      await page.evaluate(() => __TEST.state.repoListCalls || 0),
      0,
      "Expected zero eager repository fetches before visiting Repositories"
    );
    assertions += 1;

    await page.keyboard.press("Control+1");
    await page
      .getByRole("heading", { name: "Made here. Built next.", exact: true })
      .waitFor();
    await page.keyboard.press("Control+2");
    await page
      .getByRole("heading", { name: "The favorites.", exact: true })
      .waitFor();
    await page.keyboard.press("Control+3");
    await page
      .getByRole("heading", { name: "Every run has a story.", exact: true })
      .waitFor();
    await page.keyboard.press("Control+4");
    await page
      .getByRole("heading", { name: "Pinora repositories.", exact: true })
      .waitFor();
    await page
      .getByRole("heading", { name: "Pinora Template", exact: true })
      .waitFor();
    await page
      .getByRole("heading", { name: "Pinora CLI", exact: true })
      .waitFor();
    await page
      .getByRole("heading", { name: "Pinora Studio", exact: true })
      .waitFor();
    await assertFitsViewport();
    await shot("repositories-dark-1440");
    assertions += 2;

    // Inspect Pinora Template details & all 7 tabs.
    await page.getByRole("button", { name: "Inspect" }).first().click();
    await page
      .getByRole("heading", { name: "Pinora Template", exact: true })
      .waitFor();
    await assertFitsViewport();
    await shot("repository-detail-dark-1440");

    await page.getByRole("button", { name: "Branches", exact: true }).click();
    await page
      .getByRole("textbox", { name: "Search branches" })
      .fill("gpui");
    await page.getByText("feature/ui-gpui-migration").first().waitFor();
    assertions += 1;

    await page.getByRole("button", { name: "History", exact: true }).click();
    await page
      .getByText("test(lidar): verify 3D Point Map and docs", { exact: true })
      .click();
    await page
      .getByText("UI_GPUI/src/lidar/renderer.rs", { exact: true })
      .waitFor();
    await shot("repository-history-dark-1440");
    assertions += 1;

    await page
      .getByRole("button", { name: /^Changes/ })
      .click();
    await page
      .getByText("Firmware_Templates/src/modules/composite/hc595.rs", {
        exact: true,
      })
      .waitFor();
    assertions += 1;

    await page.getByRole("button", { name: "Actions", exact: true }).click();
    await page
      .getByText("Verify firmware and UI", { exact: true })
      .waitFor();
    assertions += 1;

    await page
      .getByRole("button", { name: "Releases & tags", exact: true })
      .click();
    await page.getByText("0.8.0 Alpha", { exact: true }).waitFor();
    assertions += 1;

    await page
      .getByRole("button", { name: "Issues & PRs", exact: true })
      .click();
    await page.getByText("#15 GPUI 3D LiDAR polish", { exact: true }).waitFor();
    await page
      .getByText("#12 Support HC595 shift register module", { exact: true })
      .waitFor();
    assertions += 1;

    // Responsive 800x600 check on Repositories view.
    await page.getByRole("button", { name: "All repositories" }).click();
    await page.setViewportSize({ width: 800, height: 600 });
    await assertFitsViewport();
    await shot("repositories-dark-800");
    await page.setViewportSize({ width: 1440, height: 900 });

    // Light theme check on Repositories view via Settings theme preference.
    await page.keyboard.press("Control+,");
    await page.getByRole("button", { name: "Paper", exact: true }).click();
    await page.getByRole("button", { name: "Save preferences", exact: true }).click();
    await page.waitForFunction(
      () => !document.documentElement.classList.contains("dark")
    );
    await page.keyboard.press("Control+4");
    await page
      .getByRole("heading", { name: "Pinora Template", exact: true })
      .waitFor();
    await assertFitsViewport();
    await shot("repositories-light-1440");
    await page.keyboard.press("Control+,");
    await page.getByRole("button", { name: "Graphite", exact: true }).click();
    await page.getByRole("button", { name: "Save preferences", exact: true }).click();
    await page.waitForFunction(
      () => document.documentElement.classList.contains("dark")
    );

    // Verify Template workspace was NOT eagerly inspected before visiting Template.
    const eagerTemplateCalls = await page.evaluate(
      () => __TEST.state.templateInspectCalls || 0
    );
    assert.equal(
      eagerTemplateCalls,
      0,
      "Template workspace must be lazy-loaded, not fetched on startup"
    );
    assertions += 1;

    // 10b. Template Workspace navigation (Ctrl+5), tabs, responsive & light/dark verification.
    await page.keyboard.press("Control+5");
    await page
      .getByRole("heading", { name: "Pinora_Template.", exact: true })
      .waitFor();
    await page
      .getByRole("heading", { name: "GPUI Desktop Companion (UI_GPUI)", exact: true })
      .waitFor();
    await assertFitsViewport();
    await shot("template-dark-1440");
    assertions += 2;

    await page.getByRole("tab", { name: /^Components/ }).click();
    await page.getByText("ESP32 firmware configuration", { exact: true }).waitFor();
    await page.getByRole("button", { name: "Inspect" }).first().click();
    await page.getByText("Protocol crate details", { exact: true }).waitFor();
    await shot("template-components-dark-1440");
    assertions += 2;

    await page.getByRole("tab", { name: "Configuration", exact: true }).click();
    await page.getByText("Valid TOML", { exact: true }).waitFor();
    assertions += 1;

    await page.getByRole("tab", { name: /^Commands/ }).click();
    await page
      .getByRole("textbox", { name: "Filter development commands" })
      .fill("flash");
    await page.getByText("Hardware write", { exact: true }).waitFor();
    await shot("template-commands-dark-1440");
    assertions += 1;

    await page.getByRole("tab", { name: "Docs & tests", exact: true }).click();
    await page.getByText("pinora-firmware-host-tests", { exact: true }).waitFor();
    assertions += 1;

    await page.getByRole("tab", { name: /^Diagnostics/ }).click();
    await page
      .getByText(/MOD-0007/)
      .first()
      .waitFor();
    assertions += 1;

    // Responsive 800x600 and Paper light theme checks on Template Workspace.
    await page.getByRole("tab", { name: "Overview", exact: true }).click();
    await page.setViewportSize({ width: 800, height: 600 });
    await assertFitsViewport();
    await shot("template-dark-800");
    await page.setViewportSize({ width: 1440, height: 900 });

    await page.keyboard.press("Control+,");
    await page.getByRole("button", { name: "Paper", exact: true }).click();
    await page.getByRole("button", { name: "Save preferences", exact: true }).click();
    await page.waitForFunction(
      () => !document.documentElement.classList.contains("dark")
    );
    await page.keyboard.press("Control+5");
    await page
      .getByRole("heading", { name: "Pinora_Template.", exact: true })
      .waitFor();
    await assertFitsViewport();
    await shot("template-light-1440");
    await page.keyboard.press("Control+,");
    await page.getByRole("button", { name: "Graphite", exact: true }).click();
    await page.getByRole("button", { name: "Save preferences", exact: true }).click();
    await page.waitForFunction(() =>
      document.documentElement.classList.contains("dark")
    );
    assertions += 2;

    // 10c. CLI Management workspace (Ctrl+6): verify 0 eager startup calls, all 6 tabs, light/dark & 800x600.
    const eagerCliCalls = await page.evaluate(
      () => __TEST.state.cliInspectCalls || 0
    );
    assert.equal(
      eagerCliCalls,
      0,
      "CLI workspace must be lazy-loaded, not probed on startup"
    );
    assertions += 1;

    await page.keyboard.press("Control+6");
    await page
      .getByRole("heading", { name: "Pinora CLI.", exact: true })
      .waitFor();
    await page.getByText("Legacy (pre-contract)").first().waitFor();
    await assertFitsViewport();
    await shot("cli-dark-1440");
    assertions += 2;

    await page.getByRole("tab", { name: /^Commands/ }).click();
    await page
      .getByRole("textbox", { name: "Filter CLI commands" })
      .fill("project");
    await page.getByText("pinora project", { exact: true }).first().click();
    await page.getByText("Missing in installed", { exact: true }).waitFor();
    await shot("cli-commands-dark-1440");
    assertions += 1;

    await page.getByRole("tab", { name: /^Registry/ }).click();
    await page.getByText("esp_rust_projects.json", { exact: true }).waitFor();
    await page.getByText("projects.json", { exact: true }).waitFor();
    assertions += 1;

    await page.getByRole("tab", { name: /^Providers/ }).click();
    await page.getByText("Native Rust GPUI Desktop", { exact: true }).waitFor();
    await shot("cli-providers-dark-1440");
    assertions += 1;

    await page.getByRole("tab", { name: "Configuration", exact: true }).click();
    await page.getByText("Using built-in defaults", { exact: true }).waitFor();
    assertions += 1;

    await page.getByRole("tab", { name: /^Compatibility/ }).click();
    await page.getByText(/MOD-0007/).first().waitFor();
    assertions += 1;

    await page.getByRole("tab", { name: "Overview", exact: true }).click();
    await page.setViewportSize({ width: 800, height: 600 });
    await assertFitsViewport();
    await shot("cli-dark-800");
    await page.setViewportSize({ width: 1440, height: 900 });

    await page.keyboard.press("Control+,");
    await page.getByRole("button", { name: "Paper", exact: true }).click();
    await page.getByRole("button", { name: "Save preferences", exact: true }).click();
    await page.waitForFunction(
      () => !document.documentElement.classList.contains("dark")
    );
    await page.keyboard.press("Control+6");
    await page
      .getByRole("heading", { name: "Pinora CLI.", exact: true })
      .waitFor();
    await assertFitsViewport();
    await shot("cli-light-1440");
    await page.keyboard.press("Control+,");
    await page.getByRole("button", { name: "Graphite", exact: true }).click();
    await page.getByRole("button", { name: "Save preferences", exact: true }).click();
    await page.waitForFunction(() =>
      document.documentElement.classList.contains("dark")
    );
    assertions += 2;

    // 10d. Studio Self-Management workspace (Ctrl+7): verify 0 eager startup calls, all 6 tabs, redacted export, light/dark & 1280/800 viewports.
    const eagerStudioCalls = await page.evaluate(
      () => __TEST.state.studioInfoCalls || 0
    );
    assert.equal(
      eagerStudioCalls,
      0,
      "Studio info workspace must be lazy-loaded, not invoked on startup"
    );
    assertions += 1;

    await page.keyboard.press("Control+7");
    await page
      .getByRole("heading", { name: "Pinora Studio.", exact: true })
      .waitFor();
    await page.getByText("com.adeun.pinora-studio").first().waitFor();
    await page.getByRole("heading", { name: "Running application", exact: true }).waitFor();
    await page.getByRole("heading", { name: "Local source checkout", exact: true }).waitFor();
    await page.getByRole("heading", { name: "Remote GitHub & releases", exact: true }).waitFor();
    await assertFitsViewport();
    await shot("studio-dark-1440");
    assertions += 3;

    await page.getByRole("tab", { name: "Build & Versions", exact: true }).click();
    await page.getByRole("heading", { name: "Embedded build metadata", exact: true }).waitFor();
    await page.getByText("source_date_epoch", { exact: true }).waitFor();
    await shot("studio-build-dark-1440");
    assertions += 1;

    await page.getByRole("tab", { name: /^Ecosystem Health/ }).click();
    await page.getByText("Not inspected yet").first().waitFor();
    await shot("studio-health-dark-1440");
    assertions += 1;

    await page.getByRole("tab", { name: "Storage & Migration", exact: true }).click();
    await page.getByText("Migrated safely", { exact: true }).waitFor();
    await page.getByText("com.adeun.pinora_studio").first().waitFor();
    await shot("studio-storage-dark-1440");
    assertions += 1;

    await page.getByRole("tab", { name: /^Diagnostics & Export/ }).click();
    await page.getByRole("heading", { name: "Export redacted diagnostic report", exact: true }).waitFor();
    await page.getByLabel("Diagnostic report preview").waitFor();
    const mdPreview = await page.getByLabel("Diagnostic report preview").textContent();
    assert.ok(mdPreview.includes("<HOME>"), "Default diagnostic export preview must redact home paths");
    await page.getByRole("button", { name: "JSON (.json)", exact: true }).click();
    await page.waitForFunction(() => {
      const el = document.querySelector('[aria-label="Diagnostic report preview"]');
      return el && el.textContent && el.textContent.includes('"identifier": "com.adeun.pinora-studio"');
    });
    await page.getByRole("button", { name: "Save export…", exact: true }).click();
    await page.getByText(/Saved diagnostic report to .*pinora-studio-diagnostics\.json/).waitFor();
    await shot("studio-export-dark-1440");
    assertions += 3;

    await page.getByRole("tab", { name: "Releases", exact: true }).click();
    await page.getByRole("button", { name: "Check GitHub releases & tags", exact: true }).click();
    await page.getByText("v0.1.0-dev", { exact: true }).waitFor();
    assertions += 1;

    // Responsive 1280x800, 800x600 and Paper light theme checks on Studio workspace.
    await page.getByRole("tab", { name: "Overview", exact: true }).click();
    await page.setViewportSize({ width: 1280, height: 800 });
    await assertFitsViewport();
    await shot("studio-dark-1280");
    await page.setViewportSize({ width: 800, height: 600 });
    await assertFitsViewport();
    await shot("studio-dark-800");
    await page.setViewportSize({ width: 1440, height: 900 });

    await page.keyboard.press("Control+,");
    await page.getByRole("button", { name: "Paper", exact: true }).click();
    await page.getByRole("button", { name: "Save preferences", exact: true }).click();
    await page.waitForFunction(
      () => !document.documentElement.classList.contains("dark")
    );
    await page.keyboard.press("Control+7");
    await page
      .getByRole("heading", { name: "Pinora Studio.", exact: true })
      .waitFor();
    await assertFitsViewport();
    await shot("studio-light-1440");
    await page.keyboard.press("Control+,");
    await page.getByRole("button", { name: "Graphite", exact: true }).click();
    await page.getByRole("button", { name: "Save preferences", exact: true }).click();
    await page.waitForFunction(() =>
      document.documentElement.classList.contains("dark")
    );
    assertions += 3;

    await page.keyboard.press("Control+,");
    await page
      .getByRole("heading", { name: "Tools of the trade.", exact: true })
      .waitFor();
    await page.keyboard.press("Control+1");
    assertions += 4;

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

    // 11. Non-Windows runtime_capabilities hides Stop process tree and shows platform note.
    await page.evaluate(() => {
      __TEST.setCapabilities({ supports_tree_stop: false, platform: "linux" });
    });
    await page.reload();
    await page
      .getByRole("heading", { name: "garden_controller", exact: true })
      .waitFor();
    await page.evaluate(() => {
      __TEST.state.scenario = "running";
    });
    await page.getByRole("button", { name: /^garden_controller C:/ }).click();
    await page.getByRole("button", { name: /Check project/ }).click();
    await page
      .getByText("Process tree stop unavailable on this platform", {
        exact: true,
      })
      .waitFor();
    assert.equal(
      await page.getByRole("button", { name: "Stop process tree" }).count(),
      0
    );
    assertions += 1;

    // Restore Windows capabilities for remaining reloads.
    await page.evaluate(() => {
      __TEST.setCapabilities({ supports_tree_stop: true, platform: "windows" });
    });

    // 12. Registry error, empty state, and reduced motion.
    await page.evaluate(() => {
      __TEST.state.workspace.registry_error =
        "Synthetic corrupted registry; original preserved.";
      __TEST.state.workspace.projects = [];
      __TEST.persist();
    });
    await page.reload();
    await page.getByText("Legacy CLI registry needs attention", { exact: true }).waitFor();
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
        () =>
          getComputedStyle(document.querySelector(".workbench-drawing"))
            .animationName
      ),
      "none"
    );
    assertions += 1;

    assert.deepEqual(errors, [], `Uncaught page errors: ${errors.join("; ")}`);
    assert.deepEqual(
      consoleErrors,
      [],
      `Console errors: ${consoleErrors.join("; ")}`
    );

    const summary = {
      passed: assertions,
      pageErrors: errors,
      consoleErrors,
      browserExecutable: executablePath,
      outputDir: OUTPUT_DIR,
      metrics,
      category: "Mocked IPC integration & UI smoke (NOT native Tauri runtime)",
    };
    await fs.writeFile(
      path.join(OUTPUT_DIR, "results.json"),
      JSON.stringify(summary, null, 2)
    );
    console.log(
      `Passed ${assertions} mocked-IPC UI smoke assertions (0 page/console errors). Idle list_operations delta: ${metrics.idleListOperationsDeltaOver3200ms}. Output: ${OUTPUT_DIR}`
    );
  } finally {
    await browser.close();
    await server.stop();
  }
}

main().catch(err => {
  console.error(err);
  process.exitCode = 1;
});
