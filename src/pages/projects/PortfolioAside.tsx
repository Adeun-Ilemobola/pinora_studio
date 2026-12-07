import { Boxes, CircuitBoard, LayoutGrid } from "lucide-react";
import { StatusBadge } from "@/components/common";
import type { Operation } from "@/services/schemas";

export interface PortfolioAsideProps {
  runs: Operation[];
}

export function PortfolioAside({ runs }: PortfolioAsideProps) {
  return (
    <aside className="portfolio-aside">
      <section className="workbench-note">
        <span className="eyebrow">THE PINORA WAY</span>
        <h3>
          One project.
          <br />
          Connected parts.
        </h3>
        <div className="mini-stack">
          <span>
            <CircuitBoard size={17} />
            Firmware
            <i>01</i>
          </span>
          <b>↕</b>
          <span>
            <Boxes size={17} />
            Shared protocol
            <i>02</i>
          </span>
          <b>↕</b>
          <span>
            <LayoutGrid size={17} />
            Desktop app
            <i>03</i>
          </span>
        </div>
        <p>Explore how your code fits together, then put it to work.</p>
      </section>

      <section className="recent-note">
        <div className="section-heading">
          <h3>From the workbench</h3>
          <span className="tiny muted">LOCAL</span>
        </div>

        {runs.length > 0 ? (
          runs.slice(0, 3).map(operation => (
            <div className="recent-summary" key={operation.id}>
              <StatusBadge value={operation.status} />
              <strong>{operation.label}</strong>
              <small>
                {new Date(operation.started).toLocaleDateString(undefined, {
                  month: "short",
                  day: "numeric",
                })}
              </small>
            </div>
          ))
        ) : (
          <p>
            Your builds and checks will leave a trail here. Start a workflow
            from a project workspace.
          </p>
        )}

        <div className="note-rule" />
        <p className="tiny">
          No account. No cloud dependency.
          <br />
          Just your projects and the tools to make them.
        </p>
      </section>
    </aside>
  );
}
