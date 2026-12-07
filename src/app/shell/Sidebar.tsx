import { ArrowRight, Leaf, Search } from "lucide-react";
import { PRIMARY_NAV_ITEMS, SETTINGS_NAV_ITEM, type StudioRoute } from "@/app/navigation/routes";
import { STUDIO_VERSION } from "@/services/version";

export interface SidebarProps {
  activeRoute: StudioRoute;
  activeGroup: string;
  projectCount: number;
  groups: string[];
  hasActiveRun: boolean;
  onNavigate: (route: StudioRoute) => void;
  onSelectGroup: (group: string) => void;
  onOpenCommand: () => void;
  onOpenCreate: () => void;
}

export function Sidebar({
  activeRoute,
  activeGroup,
  projectCount,
  groups,
  hasActiveRun,
  onNavigate,
  onSelectGroup,
  onOpenCommand,
  onOpenCreate,
}: SidebarProps) {
  const SettingsIcon = SETTINGS_NAV_ITEM.icon;

  return (
    <aside className="sidebar">
      <button
        type="button"
        className="brand"
        onClick={() => onNavigate("portfolio")}
        aria-label="Pinora Studio home"
      >
        <span className="brand-mark">
          <Leaf size={24} strokeWidth={1.7} />
        </span>
        <span>
          pinora
          <span className="brand-sub">STUDIO</span>
        </span>
      </button>

      <button type="button" className="command-trigger" onClick={onOpenCommand}>
        <Search size={16} />
        <span>Find your way…</span>
        <kbd>Ctrl K</kbd>
      </button>

      <div className="nav-section-label">WORKSPACE</div>
      <nav className="main-nav" aria-label="Main navigation">
        {PRIMARY_NAV_ITEMS.map(item => {
          const Icon = item.icon;
          const isCurrent = item.matchesRoute
            ? item.matchesRoute(activeRoute)
            : activeRoute === item.route;

          return (
            <button
              key={item.route}
              type="button"
              className={isCurrent ? "active" : ""}
              title={`${item.label} (${item.shortcutHint})`}
              onClick={() => onNavigate(item.route)}
            >
              <Icon size={18} />
              <span>{item.label}</span>
              {item.route === "portfolio" && <span className="nav-count">{projectCount}</span>}
              {item.route === "activity" && hasActiveRun && <i className="busy-dot" />}
            </button>
          );
        })}
      </nav>

      <div className="nav-section-label collections-label">
        COLLECTIONS
        <span>{groups.length}</span>
      </div>
      <nav className="collection-nav" aria-label="Project collections">
        {groups.length > 0 ? (
          groups.map(name => (
            <button
              key={name}
              type="button"
              className={activeRoute === "group" && activeGroup === name ? "active" : ""}
              onClick={() => onSelectGroup(name)}
            >
              <span className="collection-marker" />
              <span title={name}>{name}</span>
            </button>
          ))
        ) : (
          <p>
            Give a project a collection
            <br />
            in its project plan.
          </p>
        )}
      </nav>

      <div className="sidebar-bottom">
        <div className="sidebar-invitation">
          <span className="sidebar-plus">+</span>
          <p>
            Have an idea?
            <br />
            <strong>Give it a workspace.</strong>
          </p>
          <button type="button" className="text-button" onClick={onOpenCreate}>
            Start something
            <ArrowRight size={14} />
          </button>
        </div>

        <button
          type="button"
          className={`settings-nav ${activeRoute === SETTINGS_NAV_ITEM.route ? "active" : ""}`}
          title={`${SETTINGS_NAV_ITEM.label} (${SETTINGS_NAV_ITEM.shortcutHint})`}
          onClick={() => onNavigate(SETTINGS_NAV_ITEM.route)}
        >
          <SettingsIcon size={17} />
          <span>{SETTINGS_NAV_ITEM.label}</span>
        </button>

        <div className="sidebar-footer">
          <span className="local-dot" />
          Local workspace
          <span>v{STUDIO_VERSION}</span>
        </div>
      </div>
    </aside>
  );
}
