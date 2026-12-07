import { Cpu } from "lucide-react";
import { useMemo, useState } from "react";
import { EmptyState } from "@/components/common";
import type { TemplateWorkspaceSnapshot } from "@/services/template";
import { ComponentCard } from "./ComponentCard";
import { ComponentDetail } from "./ComponentDetail";

export interface ComponentsTabProps {
  snapshot: TemplateWorkspaceSnapshot;
  selectedId: string;
  onSelect: (id: string) => void;
  onOpenPath: (relativePath: string, editor: boolean) => void;
  onOpenGitHub: (url: string) => void;
  onCopied: (text: string) => void;
}

const CATEGORIES = [
  { id: "all", label: "All" },
  { id: "firmware", label: "Firmware" },
  { id: "protocol", label: "Protocol" },
  { id: "ui", label: "Desktop UI" },
  { id: "tests", label: "Tests" },
  { id: "unknown", label: "Additional" },
] as const;

export function ComponentsTab({
  snapshot,
  selectedId,
  onSelect,
  onOpenPath,
  onOpenGitHub,
  onCopied,
}: ComponentsTabProps) {
  const [category, setCategory] = useState<string>("all");

  const filtered = useMemo(() => {
    if (category === "all") {
      return snapshot.components;
    }
    return snapshot.components.filter(c => c.category === category);
  }, [snapshot.components, category]);

  const activeComponent =
    snapshot.components.find(c => c.id === selectedId) ?? filtered[0] ?? null;

  if (snapshot.components.length === 0) {
    return (
      <EmptyState
        icon={<Cpu size={24} />}
        title="No components discovered"
        description="No recognizable Firmware, Protocol, UI, or Test manifests were found in the local Template directory."
      />
    );
  }

  return (
    <section>
      <div className="repo-toolbar">
        <div className="repo-toolbar-left">
          {CATEGORIES.map(cat => {
            const count =
              cat.id === "all"
                ? snapshot.components.length
                : snapshot.components.filter(c => c.category === cat.id).length;
            if (cat.id !== "all" && count === 0) {
              return null;
            }
            return (
              <button
                key={cat.id}
                type="button"
                className={`btn small ${category === cat.id ? "primary" : ""}`}
                onClick={() => setCategory(cat.id)}
              >
                {cat.label} ({count})
              </button>
            );
          })}
        </div>
        <span className="tiny muted">
          Dynamic manifest-grounded discovery · click Inspect for full details
        </span>
      </div>

      <div className="template-component-grid">
        {filtered.map(component => (
          <ComponentCard
            key={component.id}
            component={component}
            selected={activeComponent?.id === component.id}
            onSelect={onSelect}
            onOpenPath={onOpenPath}
            onOpenGitHub={onOpenGitHub}
          />
        ))}
      </div>

      {activeComponent && (
        <ComponentDetail
          component={activeComponent}
          snapshot={snapshot}
          onOpenPath={onOpenPath}
          onOpenGitHub={onOpenGitHub}
          onCopied={onCopied}
        />
      )}
    </section>
  );
}
