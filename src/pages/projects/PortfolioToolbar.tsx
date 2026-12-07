import { ArrowDownAZ, LayoutGrid, List, Search } from "lucide-react";
import type { PortfolioFilter } from "@/services/projects";

export type { PortfolioFilter };
export type PortfolioSort = "name" | "favorites";

export interface PortfolioToolbarProps {
  search: string;
  filter: PortfolioFilter;
  sort: PortfolioSort;
  view: "grid" | "list";
  onSearchChange: (value: string) => void;
  onFilterChange: (value: PortfolioFilter) => void;
  onToggleSort: () => void;
  onViewChange: (view: "grid" | "list") => void;
}

export function PortfolioToolbar({
  search,
  filter,
  sort,
  view,
  onSearchChange,
  onFilterChange,
  onToggleSort,
  onViewChange,
}: PortfolioToolbarProps) {
  const sortLabel =
    sort === "name" ? "Sort favorites first" : "Sort by name";

  return (
    <div className="library-tools">
      <div className="search-field">
        <Search size={16} />
        <input
          aria-label="Search projects"
          placeholder="Find a project, path, provider, or tag…"
          value={search}
          onChange={event => onSearchChange(event.target.value)}
        />
      </div>

      <select
        aria-label="Filter project status"
        value={filter}
        onChange={event => onFilterChange(event.target.value as PortfolioFilter)}
      >
        <option value="all">All projects</option>
        <optgroup label="Metadata & Schema">
          <option value="pinora">All Pinora projects</option>
          <option value="modern">Modern (Schema v2)</option>
          <option value="legacy">Legacy (Schema v1)</option>
          <option value="folder">Local folders</option>
        </optgroup>
        <optgroup label="Components & UI">
          <option value="firmware">Has firmware</option>
          <option value="gpui">GPUI desktop UI</option>
          <option value="tauri">Tauri desktop UI</option>
        </optgroup>
        <optgroup label="Origin & Health">
          <option value="registered">CLI registered</option>
          <option value="studio_only">Studio catalog only</option>
          <option value="healthy">Healthy configuration</option>
          <option value="attention">Needs attention</option>
          <option value="missing">Missing location</option>
        </optgroup>
      </select>

      <button
        type="button"
        className="icon-btn"
        aria-label={sortLabel}
        title={sortLabel}
        onClick={onToggleSort}
      >
        <ArrowDownAZ size={17} />
      </button>

      <div className="segmented" aria-label="Project view">
        <button
          type="button"
          aria-label="Grid view"
          aria-pressed={view === "grid"}
          className={view === "grid" ? "selected" : ""}
          onClick={() => onViewChange("grid")}
        >
          <LayoutGrid size={16} />
        </button>
        <button
          type="button"
          aria-label="List view"
          aria-pressed={view === "list"}
          className={view === "list" ? "selected" : ""}
          onClick={() => onViewChange("list")}
        >
          <List size={17} />
        </button>
      </div>
    </div>
  );
}
