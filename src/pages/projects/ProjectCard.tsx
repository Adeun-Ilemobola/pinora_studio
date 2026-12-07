import { ArrowRight, Boxes, CircuitBoard, FolderOpen, Star } from "lucide-react";
import { StatusBadge } from "@/components/common";
import type { Metadata, Operation, Project } from "@/services/schemas";

export interface ProjectCardProps {
  project: Project;
  metadata: Metadata;
  latestRun?: Operation;
  onOpen: (projectKey: string) => void;
  onToggleFavorite: (project: Project) => void;
}

export function ProjectCard({
  project,
  metadata,
  latestRun,
  onOpen,
  onToggleFavorite,
}: ProjectCardProps) {
  const isPinora = project.kind === "pinora";

  return (
    <article
      className={`project-tile ${isPinora ? "pinora-tile" : "folder-tile"}`}
    >
      <div className="tile-top">
        <span className="project-symbol">
          {isPinora ? (
            <CircuitBoard size={25} strokeWidth={1.5} />
          ) : (
            <FolderOpen size={25} strokeWidth={1.5} />
          )}
        </span>
        <span className="tile-type">
          {isPinora ? "PINORA / ESP32" : "LOCAL / FOLDER"}
        </span>
        <button
          type="button"
          className={`icon-btn star ${metadata.favorite ? "is-favorite" : ""}`}
          aria-label={`${metadata.favorite ? "Unfavorite" : "Favorite"} ${project.name}`}
          aria-pressed={metadata.favorite}
          onClick={() => onToggleFavorite(project)}
        >
          <Star size={17} fill={metadata.favorite ? "currentColor" : "none"} />
        </button>
      </div>

      <button
        type="button"
        className="project-open"
        onClick={() => onOpen(project.key)}
      >
        <h3 title={project.name}>{project.name}</h3>
        <span title={project.root}>{project.root}</span>
      </button>

      <div className="tile-parts">
        {project.parts.length > 0 ? (
          project.parts.map(part => (
            <span
              key={part.kind}
              className={part.available ? "detected" : "unknown"}
            >
              <i />
              {part.label}
            </span>
          ))
        ) : (
          <span>
            <Boxes size={13} />
            Local organization
          </span>
        )}
      </div>

      <div className="tile-tags">
        {metadata.group && <span>{metadata.group}</span>}
        {metadata.tags.slice(0, 3).map(tag => (
          <span key={tag}>#{tag}</span>
        ))}
      </div>

      <footer>
        <StatusBadge value={project.status} />
        <button
          type="button"
          className="tile-link"
          onClick={() => onOpen(project.key)}
          aria-label={`Open ${project.name}`}
        >
          Workspace
          <ArrowRight size={15} />
        </button>
      </footer>

      {latestRun && (
        <div className="tile-last-run">
          <span>{latestRun.label}</span>
          <StatusBadge value={latestRun.status} />
        </div>
      )}
    </article>
  );
}
