import { useEffect } from "react";
import { PRIMARY_NAV_ITEMS, SETTINGS_NAV_ITEM, type StudioRoute } from "./routes";

export interface ShortcutHandlers {
  onToggleCommandPalette: () => void;
  onNavigate: (route: StudioRoute) => void;
}

function isEditableElement(target: EventTarget | null): boolean {
  if (!(target instanceof HTMLElement)) {
    return false;
  }
  const tag = target.tagName;
  return tag === "INPUT" || tag === "TEXTAREA" || tag === "SELECT" || target.isContentEditable;
}

export function useShortcuts({ onToggleCommandPalette, onNavigate }: ShortcutHandlers): void {
  useEffect(() => {
    const handleKeyDown = (event: KeyboardEvent) => {
      if (!(event.ctrlKey || event.metaKey) || event.altKey) {
        return;
      }

      const key = event.key.toLowerCase();
      if (key === "k") {
        event.preventDefault();
        onToggleCommandPalette();
        return;
      }

      if (isEditableElement(event.target)) {
        return;
      }

      if (key === SETTINGS_NAV_ITEM.shortcutKey) {
        event.preventDefault();
        onNavigate(SETTINGS_NAV_ITEM.route);
        return;
      }

      const navTarget = PRIMARY_NAV_ITEMS.find(item => item.shortcutKey === key);
      if (navTarget) {
        event.preventDefault();
        onNavigate(navTarget.route);
      }
    };

    window.addEventListener("keydown", handleKeyDown);
    return () => window.removeEventListener("keydown", handleKeyDown);
  }, [onToggleCommandPalette, onNavigate]);
}
