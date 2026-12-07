import { ArrowUpRight, HeartPulse } from "lucide-react";
import type { StudioRoute } from "@/app/navigation/routes";
import {
  describeHealthStatus,
  type EcosystemHealthItem,
} from "@/services/studio";

export interface EcosystemHealthTabProps {
  items: EcosystemHealthItem[];
  onNavigate: (route: StudioRoute) => void;
  onOpenRepository: (repoId: string) => void;
}

function targetActionFor(
  item: EcosystemHealthItem,
  onNavigate: (route: StudioRoute) => void,
  onOpenRepository: (repoId: string) => void
): { label: string; run: () => void } | null {
  switch (item.id) {
    case "studio_repo":
      return {
        label: "Open Studio repo",
        run: () => onOpenRepository("pinora_studio"),
      };
    case "github":
      return {
        label: "Open Repositories",
        run: () => onNavigate("repositories"),
      };
    case "pinora_template":
    case "template_workspace":
      return {
        label: "Open Template workspace",
        run: () => onNavigate("template"),
      };
    case "pinora_cli_bin":
    case "pinora_cli_source":
    case "cli_subsystem":
      return {
        label: "Open CLI management",
        run: () => onNavigate("cli"),
      };
    case "project_registries":
    case "registered_projects":
    case "projects_workspace":
      return {
        label: "Open Projects",
        run: () => onNavigate("portfolio"),
      };
    case "vs_code":
      return {
        label: "Open Settings",
        run: () => onNavigate("settings"),
      };
    default:
      return null;
  }
}

export function EcosystemHealthTab({
  items,
  onNavigate,
  onOpenRepository,
}: EcosystemHealthTabProps) {
  return (
    <section className="surface studio-panel">
      <header className="studio-panel-head">
        <div className="studio-card-title">
          <HeartPulse size={16} />
          <h2>Ecosystem health dashboard</h2>
        </div>
      </header>
      <p className="muted">
        Reuses cached inspection snapshots from existing Studio subsystems without launching background probes or unrequested GitHub fetches. Subsystems that have not been inspected yet are reported honestly as <strong>Not inspected yet</strong>.
      </p>

      <div className="studio-health-grid">
        {items.map(item => {
          const badge = describeHealthStatus(item.status);
          const action = targetActionFor(item, onNavigate, onOpenRepository);
          return (
            <article key={item.id} className="studio-health-card">
              <header className="studio-card-head">
                <div>
                  <h3>{item.name}</h3>
                  <span className="studio-meta-label">{item.category}</span>
                </div>
                <div className="studio-badge-cluster">
                  <span className={`repo-pill tone-${badge.tone}`}>{badge.label}</span>
                  <span className="repo-pill tone-muted">
                    {item.cached ? "cached" : "live"}
                  </span>
                </div>
              </header>
              <p className="studio-health-summary">{item.summary}</p>
              <p className="muted studio-health-detail">{item.detail}</p>
              {action && (
                <div className="studio-card-footer">
                  <button
                    type="button"
                    className="btn ghost"
                    onClick={action.run}
                  >
                    <span>{action.label}</span>
                    <ArrowUpRight size={14} />
                  </button>
                </div>
              )}
            </article>
          );
        })}
      </div>
    </section>
  );
}
