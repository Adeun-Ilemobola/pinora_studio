import { Hammer, Play, X, Zap } from "lucide-react";
import { toast } from "sonner";

import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import {
  Drawer,
  DrawerClose,
  DrawerContent,
  DrawerDescription,
  DrawerFooter,
  DrawerHeader,
  DrawerTitle,
} from "@/components/ui/drawer";
import { Separator } from "@/components/ui/separator";
import type { ProjectConfigType } from "@/lib/definition";

type ProjectDetailsDrawerProps = {
  project: ProjectConfigType | null;
  onOpenChange: (open: boolean) => void;
};

type DetailRowProps = {
  label: string;
  value: string;
  mono?: boolean;
};

function DetailRow({ label, value, mono = false }: DetailRowProps) {
  return (
    <div className="grid min-w-0 gap-1.5 sm:grid-cols-[7.5rem_minmax(0,1fr)] sm:gap-4">
      <dt className="text-xs font-medium text-muted-foreground">{label}</dt>
      <dd
        className={
          mono
            ? "min-w-0 break-all rounded-md border bg-muted/40 px-2.5 py-2 font-mono text-[0.6875rem] leading-relaxed text-foreground"
            : "min-w-0 break-words text-xs text-foreground"
        }
        title={value}
      >
        {value || "Not configured"}
      </dd>
    </div>
  );
}

export default function ProjectDetailsDrawer({
  project,
  onOpenChange,
}: ProjectDetailsDrawerProps) {
  function handleRunDev() {
    // TODO: Invoke the Run Dev Tauri command here when one is registered.
    toast.info("Run Dev is not available in the current backend.");
  }

  function handleBuild() {
    // TODO: Invoke the Build Tauri command here when one is registered.
    toast.info("Build is not available in the current backend.");
  }

  function handleFlash() {
    // TODO: Invoke the Flash Tauri command here when one is registered.
    toast.info("Flash is not available in the current backend.");
  }

  return (
    <Drawer
      direction="right"
      open={project !== null}
      onOpenChange={onOpenChange}
    >
      <DrawerContent className="data-[vaul-drawer-direction=right]:w-full data-[vaul-drawer-direction=right]:sm:max-w-lg">
        {project && (
          <>
            <DrawerHeader className="relative gap-1 px-5 pb-4 pt-5 pr-12">
              <DrawerTitle
                className="truncate text-base font-semibold"
                title={project.project_name}
              >
                {project.project_name}
              </DrawerTitle>
              <DrawerDescription>
                Project configuration and actions
              </DrawerDescription>
              <DrawerClose asChild>
                <Button
                  variant="ghost"
                  size="icon"
                  className="absolute right-3 top-3"
                  aria-label="Close project details"
                >
                  <X />
                </Button>
              </DrawerClose>
            </DrawerHeader>

            <Separator />

            <div className="min-h-0 flex-1 overflow-y-auto px-5 py-5">
              <dl className="flex flex-col gap-5">
                <DetailRow label="Project Name" value={project.project_name} />
                <DetailRow label="Project ID" value={project.id} mono />
                <Separator />
                <DetailRow label="Firmware" value={project.firmware_path} mono />
                <DetailRow label="UI" value={project.ui_path} mono />
                <Separator />
                <DetailRow label="Build Command" value={project.build_command} mono />
                <DetailRow label="Flash Command" value={project.flash_command} mono />
              </dl>

              <div className="mt-5 space-y-2">
                <p className="text-xs font-medium text-muted-foreground">
                  Installed Components
                </p>
                {project.install_components.length > 0 ? (
                  <div className="flex flex-wrap gap-1.5">
                    {project.install_components.map((component) => (
                      <Badge key={component} variant="outline">
                        {component}
                      </Badge>
                    ))}
                  </div>
                ) : (
                  <p className="text-xs text-muted-foreground">
                    No components installed.
                  </p>
                )}
              </div>
            </div>

            <Separator />

            <DrawerFooter className="grid grid-cols-3 gap-2 p-4">
              <Button onClick={handleRunDev}>
                <Play data-icon="inline-start" />
                Run Dev
              </Button>
              <Button onClick={handleBuild}>
                <Hammer data-icon="inline-start" />
                Build
              </Button>
              <Button onClick={handleFlash}>
                <Zap data-icon="inline-start" />
                Flash
              </Button>
            </DrawerFooter>
          </>
        )}
      </DrawerContent>
    </Drawer>
  );
}
