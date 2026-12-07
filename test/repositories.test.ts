import { describe, expect, test } from "bun:test";
import {
  PRIMARY_NAV_ITEMS,
  resolveBreadcrumb,
} from "../src/app/navigation/routes";
import {
  ActionsPageSchema,
  CollaborationPageSchema,
  CommitDetailSchema,
  CommitHistoryPageSchema,
  ReleasesPageSchema,
  RepositorySnapshotSchema,
  describeLocalStatus,
  describeRemoteStatus,
  describeSyncState,
} from "../src/services/repositories";

describe("Phase 05 repository IPC schemas and status helpers", () => {
  test("RepositorySnapshot and lazy detail payloads validate cleanly", () => {
    const snapshot = RepositorySnapshotSchema.parse({
      id: "pinora_template",
      name: "Pinora Template",
      purpose: "ESP32 firmware templates, shared protocol, and UI reference",
      owner: "Adeun-Ilemobola",
      repo: "Pinora_Templat",
      remote_url: "https://github.com/Adeun-Ilemobola/Pinora_Templat",
      configured_local_path: null,
      resolved_local_path: "C:/work/Pinora_Templat",
      local_path_source: "sibling",
      local: {
        status: "ready",
        git_available: true,
        git_version: "git version 2.55.0",
        root: "C:/work/Pinora_Templat",
        active_branch: "feature/ui-gpui-migration",
        detached_head: false,
        head_commit: {
          sha: "f38253e89e8cd561573e46f39d23a5fdb5a7061c",
          short_sha: "f38253e",
          author: "Adeun",
          date: "2026-12-04T12:00:00Z",
          subject: "test(lidar): verify 3D Point Map",
          parents: ["b4911cee6fb36bb2b2806b9d0b4caa6def2ab93a"],
          refs: ["HEAD -> feature/ui-gpui-migration"],
          files_changed: 3,
          insertions: 45,
          deletions: 10,
          remote_present: true,
          html_url:
            "https://github.com/Adeun-Ilemobola/Pinora_Templat/commit/f38253e89e8cd561573e46f39d23a5fdb5a7061c",
        },
        upstream_branch: "origin/feature/ui-gpui-migration",
        tracking_ahead: 0,
        tracking_behind: 0,
        tracking_status: "up_to_date",
        remotes: [
          {
            name: "origin",
            fetch_url: "https://github.com/Adeun-Ilemobola/Pinora_Templat.git",
            push_url: "https://github.com/Adeun-Ilemobola/Pinora_Templat.git",
          },
        ],
        local_branches: [],
        remote_tracking_branches: [],
        tags: [],
        working_tree: {
          clean: false,
          staged: 1,
          unstaged: 2,
          untracked: 1,
          renamed: 0,
          deleted: 0,
          conflicted: 0,
          total: 4,
          truncated: false,
          files: [
            {
              path: "Firmware_Templates/src/lib.rs",
              original_path: null,
              category: "unstaged",
              index_status: ".",
              worktree_status: "M",
            },
          ],
        },
        manifest_version: "0.8.0-alpha",
        manifest_source: "pinora.toml",
        observed_at: 1_700_000_000_000,
        error: null,
      },
      remote: {
        status: "ok",
        description: "Pinora template repository",
        default_branch: "main",
        visibility: "public",
        archived: false,
        pushed_at: "2026-12-04T12:00:00Z",
        open_issues_count: 1,
        html_url: "https://github.com/Adeun-Ilemobola/Pinora_Templat",
        branches: [],
        tags: [],
        observed_at: 1_700_000_000_000,
        stale: false,
        rate_limit: {
          limit: 60,
          remaining: 57,
          reset_at: 1_700_003_600,
          authenticated: false,
        },
        error: null,
      },
      sync: {
        state: "synced",
        comparison_ref: "GitHub feature/ui-gpui-migration",
        remote_branch: "feature/ui-gpui-migration",
        remote_sha: "f38253e89e8cd561573e46f39d23a5fdb5a7061c",
        ahead: 0,
        behind: 0,
        detail: "Matches freshly observed remote commit.",
      },
      diagnostics: [],
      last_refreshed_at: 1_700_000_000_000,
    });

    expect(describeLocalStatus(snapshot.local)).toEqual({
      label: "4 local changes",
      tone: "warn",
    });
    expect(describeSyncState(snapshot.sync)).toEqual({
      label: "Synchronized",
      tone: "ok",
    });
    expect(describeRemoteStatus(snapshot.remote)).toEqual({
      label: "GitHub connected",
      tone: "ok",
    });

    expect(
      CommitHistoryPageSchema.parse({
        repo_id: "pinora_template",
        source: "local",
        branch: "main",
        items: [],
        page: 1,
        per_page: 15,
        has_more: false,
        notice: null,
      }).page
    ).toBe(1);

    expect(
      CommitDetailSchema.parse({
        sha: "abcdef1234567890",
        short_sha: "abcdef1",
        author: "Adeun",
        date: "2026-12-04T12:00:00Z",
        subject: "fix: demo",
        body: "",
        parents: [],
        files_changed: 1,
        insertions: 3,
        deletions: 1,
        files: [
          {
            path: "README.md",
            previous_path: null,
            status: "modified",
            additions: 3,
            deletions: 1,
          },
        ],
        files_truncated: false,
        html_url: null,
      }).files_changed
    ).toBe(1);

    expect(
      ActionsPageSchema.parse({
        repo_id: "pinora_template",
        status: "ok",
        items: [],
        page: 1,
        has_more: false,
        observed_at: 1_700_000_000_000,
        stale: false,
        error: null,
      }).status
    ).toBe("ok");

    expect(
      ReleasesPageSchema.parse({
        repo_id: "pinora_template",
        status: "ok",
        releases: [],
        remote_tags: [],
        local_tags: [],
        manifest_version: "0.8.0-alpha",
        manifest_source: "pinora.toml",
        page: 1,
        has_more: false,
        observed_at: 1_700_000_000_000,
        stale: false,
        error: null,
      }).manifest_version
    ).toBe("0.8.0-alpha");

    expect(
      CollaborationPageSchema.parse({
        repo_id: "pinora_template",
        status: "ok",
        issues: [],
        pull_requests: [],
        page: 1,
        has_more: false,
        observed_at: 1_700_000_000_000,
        stale: false,
        error: null,
      }).issues
    ).toHaveLength(0);
  });

  test("sync and remote status helpers distinguish offline, stale, unfetched, and diverged states", () => {
    expect(
      describeSyncState({
        state: "remote_commit_not_in_local_db",
        comparison_ref: "GitHub main",
        remote_branch: "main",
        remote_sha: "abc1234",
        ahead: null,
        behind: null,
        detail: "Unfetched",
      })
    ).toEqual({ label: "Remote updated (unfetched)", tone: "warn" });

    expect(
      describeSyncState({
        state: "diverged",
        comparison_ref: "GitHub main",
        remote_branch: "main",
        remote_sha: "abc1234",
        ahead: 2,
        behind: 3,
        detail: "Diverged",
      })
    ).toEqual({ label: "Diverged +2/-3", tone: "warn" });

    expect(
      describeRemoteStatus({
        status: "ok",
        description: null,
        default_branch: "main",
        visibility: "public",
        archived: false,
        pushed_at: null,
        open_issues_count: null,
        html_url: "https://github.com/Adeun-Ilemobola/pinora_cli",
        branches: [],
        tags: [],
        observed_at: 123,
        stale: true,
        rate_limit: null,
        error: "Offline",
      })
    ).toEqual({ label: "Stale cache", tone: "warn" });
  });

  test("centralized navigation includes Repositories route and breadcrumbs", () => {
    const repoNav = PRIMARY_NAV_ITEMS.find(
      item => item.route === "repositories"
    );
    expect(repoNav?.shortcutKey).toBe("4");
    expect(repoNav?.matchesRoute?.("repository")).toBe(true);
    expect(resolveBreadcrumb("repositories", {})).toBe("Repositories");
    expect(
      resolveBreadcrumb("repository", { repositoryName: "Pinora Template" })
    ).toBe("Pinora Template");
  });
});
