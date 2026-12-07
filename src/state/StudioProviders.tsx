import type { ReactNode } from "react";
import { useTheme } from "@/theme/useTheme";
import { CliProvider } from "./CliContext";
import { OperationsProvider } from "./OperationsContext";
import { RepositoriesProvider } from "./RepositoriesContext";
import { StudioInfoProvider } from "./StudioInfoContext";
import { TemplateProvider } from "./TemplateContext";
import { useWorkspaceState, WorkspaceProvider } from "./WorkspaceContext";

function ThemeSynchronizer() {
  const { workspace } = useWorkspaceState();
  useTheme(workspace?.store.settings.theme);
  return null;
}

export function StudioProviders({ children }: { children: ReactNode }) {
  return (
    <WorkspaceProvider>
      <ThemeSynchronizer />
      <OperationsProvider>
        <RepositoriesProvider>
          <TemplateProvider>
            <CliProvider>
              <StudioInfoProvider>{children}</StudioInfoProvider>
            </CliProvider>
          </TemplateProvider>
        </RepositoriesProvider>
      </OperationsProvider>
    </WorkspaceProvider>
  );
}
