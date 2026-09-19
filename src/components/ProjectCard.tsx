import { ExternalLink, FolderCode, Info } from "lucide-react";

import { Button } from "@/components/ui/button";
import {
  Card,
  CardContent,
  CardDescription,
  CardHeader,
  CardTitle,
} from "@/components/ui/card";
import type { ProjectConfigType } from "@/lib/definition";

type ProjectCardProps = {
  data: ProjectConfigType;
  onOpenVs: (path: string) => void;
  onOpenDetails: (project: ProjectConfigType) => void;
};

function getProjectPath(firmwarePath: string) {
  return firmwarePath.replace(/[\\/]+Firmware[\\/]?$/i, "");
}

export default function ProjectCard({
  data,
  onOpenVs,
  onOpenDetails,
}: ProjectCardProps) {
  const projectPath = getProjectPath(data.firmware_path);

  return (
    <Card
      size="sm"
      className="transition-colors hover:bg-card/80 hover:ring-foreground/20 focus-within:ring-ring/40"
    >
      <CardHeader className="gap-1.5 sm:grid-cols-[minmax(0,1fr)_auto] sm:grid-rows-[auto_auto]">
        <CardTitle className="flex min-w-0 items-center gap-2 text-sm font-semibold">
          <span className="flex size-7 shrink-0 items-center justify-center rounded-md bg-primary/10 text-primary">
            <FolderCode className="size-4" />
          </span>
          <span className="truncate" title={data.project_name}>
            {data.project_name}
          </span>
        </CardTitle>

        <CardDescription
          className="min-w-0 truncate font-mono text-[0.6875rem] sm:col-start-1"
          title={projectPath}
        >
          {projectPath}
        </CardDescription>

        <CardContent className="flex gap-2 p-0 sm:col-start-2 sm:row-span-2 sm:row-start-1 sm:self-center">
          <Button variant="outline" onClick={() => onOpenVs(projectPath)}>
            <ExternalLink data-icon="inline-start" />
            Open VS Code
          </Button>
          <Button variant="secondary" onClick={() => onOpenDetails(data)}>
            <Info data-icon="inline-start" />
            Details
          </Button>
        </CardContent>
      </CardHeader>
    </Card>
  );
}
