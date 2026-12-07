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
    loadWorkspaceCalls: 0,
    fingerprintCalls: 0,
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
      if (cmd === "open_repository_location" || cmd === "open_repository_url") {
        state.requests.push({ cmd, ...args });
        return;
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

    // 1. Zero idle polling verification (MOD-0006, 3.2s idle window).
    const beforeIdle = await page.evaluate(() => ({
      listOps: __TEST.state.listOperationsCalls,
      loads: __TEST.state.loadWorkspaceCalls,
    }));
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

    // 3. Portfolio search, empty state, and grid/list views.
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

    // 4. Project Workspace tabs (Architecture, Sources, Plan, Identity).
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
      .getByRole("button", { name: "Identity & origin", exact: false })
      .click();
    assert.equal(
      await page
        .getByRole("button", { name: "Remove from Studio catalog", exact: true })
        .count(),
      0
    );
    assertions += 1;

    // 5. Studio catalog removal (forget_catalog): cancel preserves, confirm removes & persists.
    await page.getByRole("button", { name: /^Projects \d/ }).click();
    await page.getByRole("button", { name: /^sandbox_notes C:/ }).click();
    await page
      .getByRole("button", { name: "Identity & origin", exact: false })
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
