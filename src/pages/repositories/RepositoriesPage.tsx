import { CloudDownload, GitBranch, RefreshCw } from "lucide-react";
import { useEffect, useState } from "react";
import {
  CountPill,
  EmptyState,
  ErrorBox,
  PageHeader,
} from "@/components/common";
import { repositoriesBridge } from "@/services/repositories";
import { useRepositories } from "@/state";
import { RepositoryCard } from "./RepositoryCard";

export interface RepositoriesPageProps {
  onSelectRepository: (repoId: string) => void;
}

export function RepositoriesPage({
  onSelectRepository,
}: RepositoriesPageProps) {
  const {
    repositories,
    loading,
    loaded,
    error,
    refreshingIds,
    ensureLoaded,
    refreshAll,
    refreshOne,
  } = useRepositories();
  const [actionError, setActionError] = useState("");

  useEffect(() => {
    void ensureLoaded();
  }, [ensureLoaded]);

  const localReadyCount = repositories.filter(
    repo => repo.local.status === "ready"
  ).length;
  const dirtyCount = repositories.filter(
    repo => repo.local.status === "ready" && !repo.local.working_tree.clean
  ).length;
  const remoteConnectedCount = repositories.filter(
    repo => repo.remote.status === "ok"
  ).length;

  const openGitHub = async (url: string) => {
    setActionError("");
    try {
      await repositoriesBridge.openUrl(url);
    } catch (err) {
      setActionError(String(err));
    }
  };

  return (
    <div className="repositories-page">
      <PageHeader
        eyebrow="ECOSYSTEM REPOSITORY INTELLIGENCE"
        title="Pinora repositories."
        description="Read-only local Git inspection and GitHub status for Template, CLI, and Studio."
        actions={
          <div className="actions">
            <button
              type="button"
              className="btn"
              disabled={loading}
              onClick={() =>
                void refreshAll({ includeRemote: false, forceRemote: false })
              }
            >
              <RefreshCw size={15} className={loading ? "spin" : ""} />
              Refresh local
            </button>
            <button
              type="button"
              className="btn primary"
              disabled={loading}
              onClick={() =>
                void refreshAll({ includeRemote: true, forceRemote: true })
              }
            >
              <CloudDownload size={15} />
              Refresh GitHub
            </button>
          </div>
        }
      />

      {error && (
        <ErrorBox
          retry={() =>
            void refreshAll({ includeRemote: true, forceRemote: false })
          }
        >
          <strong>Repository inspection needs attention</strong>
          <p>{error}</p>
        </ErrorBox>
      )}

      {actionError && <ErrorBox>{actionError}</ErrorBox>}

      {loaded && repositories.length > 0 && (
        <div className="overview-strip" role="group" aria-label="Repository summary">
          <div className="count-pills">
            <CountPill value={repositories.length} label="Core repos" />
            <CountPill value={localReadyCount} label="Local checkouts" />
            <CountPill value={dirtyCount} label="With local changes" />
            <CountPill value={remoteConnectedCount} label="GitHub connected" />
          </div>
          <span className="tiny muted">
            Read-only inspection · never mutates reference repositories
          </span>
        </div>
      )}

      {loading && repositories.length === 0 ? (
        <div className="repo-grid">
          {[1, 2, 3].map(item => (
            <div
              key={item}
              className="project-skeleton"
              aria-label="Loading repositories"
            />
          ))}
        </div>
      ) : repositories.length === 0 ? (
        <EmptyState
          className="surface"
          icon={<GitBranch size={28} />}
          title="No repositories loaded"
          description="Refresh to inspect the configured Pinora repositories."
          action={
            <button
              type="button"
              className="btn primary"
              onClick={() =>
                void refreshAll({ includeRemote: true, forceRemote: false })
              }
            >
              Load repositories
            </button>
          }
        />
      ) : (
        <div className="repo-grid">
          {repositories.map(repository => (
            <RepositoryCard
              key={repository.id}
              repository={repository}
              refreshing={Boolean(refreshingIds[repository.id])}
              onOpen={onSelectRepository}
              onRefresh={id =>
                void refreshOne(id, { includeRemote: true, forceRemote: true })
              }
              onOpenGitHub={url => void openGitHub(url)}
            />
          ))}
        </div>
      )}
    </div>
  );
}
