import { ArrowDownAZ, LayoutGrid, List, Search } from "lucide-react";

export type PortfolioFilter = "all" | "pinora" | "folder" | "attention";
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
          placeholder="Find a project, path, or tag…"
          value={search}
          onChange={event => onSearchChange(event.target.value)}
        />
      </div>

      <select
        aria-label="Filter project status"
        value={filter}
        onChange={event => onFilterChange(event.target.value as PortfolioFilter)}
      >
        <option value="all">All types & states</option>
        <option value="pinora">Pinora projects</option>
        <option value="folder">Local folders</option>
        <option value="attention">Needs attention</option>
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
