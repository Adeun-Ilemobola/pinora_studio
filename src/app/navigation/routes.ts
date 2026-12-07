import type { LucideIcon } from "lucide-react";
import {
  Activity,
  Folders,
  GitBranch,
  Info,
  Layers,
  Settings2,
  Star,
  Terminal,
} from "lucide-react";

export type StudioRoute =
  | "portfolio"
  | "favorites"
  | "project"
  | "activity"
  | "repositories"
  | "repository"
  | "template"
  | "cli"
  | "studio"
  | "settings"
  | "group";

export interface NavItem {
  route: StudioRoute;
  label: string;
  breadcrumb: string;
  icon: LucideIcon;
  shortcutKey: string;
  shortcutHint: string;
  matchesRoute?: (active: StudioRoute) => boolean;
}

/**
 * Centralized navigation registry for Pinora Studio.
 * Future ecosystem pages (Repositories, Template, CLI, Studio Info) register here
 * without modifying Sidebar, Topbar, or keyboard shortcut wiring.
 */
export const PRIMARY_NAV_ITEMS: readonly NavItem[] = [
  {
    route: "portfolio",
    label: "Projects",
    breadcrumb: "Portfolio",
    icon: Folders,
    shortcutKey: "1",
    shortcutHint: "Ctrl+1",
    matchesRoute: active => active === "portfolio" || active === "project",
  },
  {
    route: "favorites",
    label: "Favorites",
    breadcrumb: "Favorites",
    icon: Star,
    shortcutKey: "2",
    shortcutHint: "Ctrl+2",
  },
  {
    route: "activity",
    label: "Activity",
    breadcrumb: "Activity",
    icon: Activity,
    shortcutKey: "3",
    shortcutHint: "Ctrl+3",
  },
  {
    route: "repositories",
    label: "Repositories",
    breadcrumb: "Repositories",
    icon: GitBranch,
    shortcutKey: "4",
    shortcutHint: "Ctrl+4",
    matchesRoute: active => active === "repositories" || active === "repository",
  },
  {
    route: "template",
    label: "Template",
    breadcrumb: "Template",
    icon: Layers,
    shortcutKey: "5",
    shortcutHint: "Ctrl+5",
  },
  {
    route: "cli",
    label: "CLI",
    breadcrumb: "Pinora CLI",
    icon: Terminal,
    shortcutKey: "6",
    shortcutHint: "Ctrl+6",
  },
  {
    route: "studio",
    label: "Studio",
    breadcrumb: "Studio & Diagnostics",
    icon: Info,
    shortcutKey: "7",
    shortcutHint: "Ctrl+7",
  },
];

export const SETTINGS_NAV_ITEM: NavItem = {
  route: "settings",
  label: "Settings & tools",
  breadcrumb: "Settings & tools",
  icon: Settings2,
  shortcutKey: ",",
  shortcutHint: "Ctrl+,",
};

export function resolveBreadcrumb(
  route: StudioRoute,
  options: { projectName?: string; groupName?: string; repositoryName?: string }
): string {
  if (route === "project") {
    return options.projectName ?? "Project";
  }
  if (route === "repository") {
    return options.repositoryName ?? "Repository";
  }
  if (route === "group") {
    return options.groupName || "Collection";
  }
  if (route === SETTINGS_NAV_ITEM.route) {
    return SETTINGS_NAV_ITEM.breadcrumb;
  }
  const matched = PRIMARY_NAV_ITEMS.find(item => item.route === route);
  return matched ? matched.breadcrumb : route;
}
