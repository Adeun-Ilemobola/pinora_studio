import { Boxes, CircuitBoard, ExternalLink } from "lucide-react";
import { useState } from "react";
import { CopyPath, EmptyState } from "@/components/common";
import type { Project } from "@/services/schemas";

export interface SourcesTabProps {
  project: Project;
  onOpenSource: (sourceName: string) => void;
}

export function SourcesTab({ project, onOpenSource }: SourcesTabProps) {
  const [sourceSearch, setSourceSearch] = useState("");
  const query = sourceSearch.toLowerCase();
  const filteredSources = project.sources.filter(source =>
    source.name.toLowerCase().includes(query)
  );

  return (
    <section className="sources-view">
      <div className="section-heading">
        <div>
          <span className="eyebrow">AVAILABLE CODE, NOT INSTALLED HARDWARE</span>
          <h2>Source families</h2>
          <p>
            Known families from the current CLI, checked against this project’s
            files.
          </p>
        </div>
        <input
          aria-label="Search source families"
          placeholder="Filter sources…"
          value={sourceSearch}
          onChange={event => setSourceSearch(event.target.value)}
        />
      </div>

      {project.sources.length > 0 ? (
        <div className="source-grid">
          {filteredSources.map(source => (
            <article className="source-card" key={source.name}>
              <div className="between">
                <CircuitBoard size={22} />
                <span
                  className={`source-state ${source.available ? "available" : ""}`}
                >
                  {source.available ? "Files present" : "Files missing"}
                </span>
              </div>
              <h3>{source.name.replace(/_/g, " ")}</h3>
              <p>
                {source.declared
                  ? "Declared in ProjectConfig"
                  : "Not declared in ProjectConfig"}
                {source.ui ? " · firmware + desktop" : " · firmware only"}
              </p>
              <CopyPath value={source.firmware} />
              {source.ui && <CopyPath value={source.ui} />}
              <button
                type="button"
                className="text-button"
                disabled={!source.available}
                onClick={() => onOpenSource(source.name)}
              >
                Open firmware source
                <ExternalLink size={13} />
              </button>
            </article>
          ))}
        </div>
      ) : (
        <EmptyState
          icon={<Boxes size={28} />}
          title="No supported source map"
          description="This project can still use local planning and native opening."
        />
      )}
    </section>
  );
}
