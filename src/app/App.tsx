import { StudioProviders } from "@/state";
import { AppShell } from "./shell/AppShell";

export default function App() {
  return (
    <StudioProviders>
      <AppShell />
    </StudioProviders>
  );
}
