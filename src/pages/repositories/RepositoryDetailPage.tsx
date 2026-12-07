import {
  ArrowLeft,
  CircleDot,
  CloudDownload,
  Code2,
  ExternalLink,
  FileDiff,
  FolderOpen,
  GitBranch,
  GitCommitHorizontal,
  Info,
  PlayCircle,
  RefreshCw,
  Tag,
} from "lucide-react";
import { useCallback, useEffect, useState } from "react";
import { ErrorBox } from "@/components/common";
import {
  describeLocalStatus,
  describeSyncState,
  repositoriesBridge,
  type ActionsPage,
  type CollaborationPage,
  type ReleasesPage,
  type RepositorySnapshot,
} from "@/services/repositories";
import { useRepositories } from "@/state";
import { ActionsTab } from "./ActionsTab";
import { BranchesTab } from "./BranchesTab";
import { ChangesTab } from "./ChangesTab";
import { CollaborationTab } from "./CollaborationTab";
import { HistoryTab } from "./HistoryTab";
import { ReleasesTab } from "./ReleasesTab";
import { RepositoryOverview } from "./RepositoryOverview";

type RepoTabId =
  | "overview"
  | "branches"
  | "history"
  | "changes"
  | "actions"
  | "releases"
  | "collaboration";

const REPO_TABS: readonly {
  id: RepoTabId;
  icon: typeof Info;
  label: string;
}[] = [
  { id: "overview", icon: Info, label: "Overview" },
  { id: "branches", icon: GitBranch, label: "Branches" },
  { id: "history", icon: GitCommitHorizontal, label: "History" },
  { id: "changes", icon: FileDiff, label: "Changes" },
  { id: "actions", icon: PlayCircle, label: "Actions" },
  { id: "releases", icon: Tag, label: "Releases & tags" },
  { id: "collaboration", icon: CircleDot, label: "Issues & PRs" },
];

export interface RepositoryDetailPageProps {
  repository: RepositorySnapshot;
  onBack: () => void;
}

export function RepositoryDetailPage({
  repository,
  onBack,
}: RepositoryDetailPageProps) {
  const { refreshingIds, refreshOne, savePath } = useRepositories();
  const [tab, setTab] = useState<RepoTabId>("overview");
  const [actionError, setActionError] = useState("");

  const [actionsData, setActionsData] = useState<ActionsPage | null>(null);
  const [actionsLoading, setActionsLoading] = useState(false);

  const [releasesData, setReleasesData] = useState<ReleasesPage | null>(null);
  const [releasesLoading, setReleasesLoading] = useState(false);

  const [collabData, setCollabData] = useState<CollaborationPage | null>(null);
  const [collabLoading, setCollabLoading] = useState(false);

  const isRefreshing = Boolean(refreshingIds[repository.id]);
  const hasLocal = repository.local.status === "ready";
  const localBadge = describeLocalStatus(repository.local);
  const syncBadge = describeSyncState(repository.sync);

  const fetchActions = useCallback(
    async (force = false) => {
      setActionsLoading(true);
      try {
        setActionsData(await repositoriesBridge.actions(repository.id, 1, force));
      } catch (err) {
        setActionError(String(err));
      } finally {
        setActionsLoading(false);
      }
    },
    [repository.id]
  );

  const fetchReleases = useCallback(
    async (force = false) => {
      setReleasesLoading(true);
      try {
        setReleasesData(
          await repositoriesBridge.releases(repository.id, 1, force)
        );
      } catch (err) {
        setActionError(String(err));
      } finally {
        setReleasesLoading(false);
      }
    },
    [repository.id]
  );

  const fetchCollab = useCallback(
    async (force = false) => {
      setCollabLoading(true);
      try {
        setCollabData(
          await repositoriesBridge.collaboration(repository.id, 1, force)
        );
      } catch (err) {
        setActionError(String(err));
      } finally {
        setCollabLoading(false);
      }
    },
    [repository.id]
  );

  useEffect(() => {
    if (tab === "actions" && !actionsData && !actionsLoading) {
      void fetchActions(false);
    } else if (tab === "releases" && !releasesData && !releasesLoading) {
      void fetchReleases(false);
    } else if (tab === "collaboration" && !collabData && !collabLoading) {
      void fetchCollab(false);
    }
  }, [
    tab,
    actionsData,
    actionsLoading,
    releasesData,
    releasesLoading,
    collabData,
    collabLoading,
    fetchActions,
    fetchReleases,
    fetchCollab,
  ]);

  const openLocation = async (editor: boolean) => {
    setActionError("");
    try {
      await repositoriesBridge.openLocation(repository.id, editor);
    } catch (err) {
      setActionError(String(err));
    }
  };

  const openUrl = async (url: string) => {
    setActionError("");
    try {
      await repositoriesBridge.openUrl(url);
    } catch (err) {
      setActionError(String(err));
    }
  };

  return (
    <div className="repository-detail-page">
      <button type="button" className="back-link" onClick={onBack}>
        <ArrowLeft size={14} />
        All repositories
      </button>

      <div className="page-heading project-heading">
        <div>
          <span className="eyebrow">
            {repository.owner} / {repository.repo}
          </span>
          <h1>{repository.name}</h1>
          <div className="repo-badges" style={{ marginTop: 10 }}>
            <span className={`repo-pill tone-${localBadge.tone}`}>
              {localBadge.label}
            </span>
            <span className={`repo-pill tone-${syncBadge.tone}`}>
              {syncBadge.label}
            </span>
          </div>
        </div>

        <div className="actions">
          <button
            type="button"
            className="btn small"
            disabled={isRefreshing}
            onClick={() =>
              void refreshOne(repository.id, {
                includeRemote: false,
                forceRemote: false,
              })
            }
          >
            <RefreshCw size={14} className={isRefreshing ? "spin" : ""} />
            Local
          </button>
          <button
            type="button"
            className="btn small"
            disabled={isRefreshing}
            onClick={() =>
              void refreshOne(repository.id, {
                includeRemote: true,
                forceRemote: true,
              })
            }
          >
            <CloudDownload size={14} />
            GitHub
          </button>
          <button
            type="button"
            className="btn small"
            onClick={() => void openUrl(repository.remote_url)}
          >
            Open on GitHub
            <ExternalLink size={13} />
          </button>
          <button
            type="button"
            className="btn small"
            disabled={!hasLocal}
            title={
              hasLocal
                ? "Open local checkout in File Explorer"
                : "Configure a local checkout path first"
            }
            onClick={() => void openLocation(false)}
          >
            <FolderOpen size={14} />
            Open folder
          </button>
          <button
            type="button"
            className="btn small primary"
            disabled={!hasLocal}
            title={
              hasLocal
                ? "Open local checkout in Visual Studio Code"
                : "Configure a local checkout path first"
            }
            onClick={() => void openLocation(true)}
          >
            <Code2 size={14} />
            Open in VS Code
          </button>
        </div>
      </div>

      {actionError && <ErrorBox>{actionError}</ErrorBox>}

      <nav className="workspace-tabs" aria-label="Repository views">
        {REPO_TABS.map(({ id, icon: Icon, label }) => (
          <button
            type="button"
            key={id}
            aria-current={tab === id ? "page" : undefined}
            className={tab === id ? "active" : ""}
            onClick={() => setTab(id)}
          >
            <Icon size={15} />
            {label}
            {id === "changes" && repository.local.working_tree.total > 0 && (
              <span className="count">
                {repository.local.working_tree.total}
              </span>
            )}
          </button>
        ))}
      </nav>

      {tab === "overview" && (
        <RepositoryOverview
          repository={repository}
          savingPath={isRefreshing}
          onSavePath={async nextPath => {
            await savePath(repository.id, nextPath);
          }}
        />
      )}

      {tab === "branches" && (
        <BranchesTab
          repository={repository}
          onOpenUrl={url => void openUrl(url)}
        />
      )}

      {tab === "history" && (
        <HistoryTab
          repository={repository}
          onOpenUrl={url => void openUrl(url)}
        />
      )}

      {tab === "changes" && <ChangesTab repository={repository} />}

      {tab === "actions" && (
        <ActionsTab
          data={actionsData}
          loading={actionsLoading}
          onRefresh={() => void fetchActions(true)}
          onOpenUrl={url => void openUrl(url)}
        />
      )}

      {tab === "releases" && (
        <ReleasesTab
          data={releasesData}
          loading={releasesLoading}
          onRefresh={() => void fetchReleases(true)}
          onOpenUrl={url => void openUrl(url)}
        />
      )}

      {tab === "collaboration" && (
        <CollaborationTab
          data={collabData}
          loading={collabLoading}
          onRefresh={() => void fetchCollab(true)}
          onOpenUrl={url => void openUrl(url)}
        />
      )}
    </div>
  );
}
