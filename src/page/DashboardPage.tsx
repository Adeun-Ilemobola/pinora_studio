import { useCallback, useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { FolderCode, Plus } from "lucide-react";
import { toast } from "sonner";

import DrawerCreateForm from "@/components/DrawerCreateForm";
import ProjectCard from "@/components/ProjectCard";
import ProjectDetailsDrawer from "@/components/ProjectDetailsDrawer";
import { Button } from "@/components/ui/button";
import {
  Empty,
  EmptyDescription,
  EmptyHeader,
  EmptyMedia,
  EmptyTitle,
} from "@/components/ui/empty";
import { Separator } from "@/components/ui/separator";
import type {
  ProjectConfigType,
  ReactMessageType,
} from "@/lib/definition";

export default function DashboardPage() {
  const [projects, setProjects] = useState<ProjectConfigType[]>([]);
  const [selectedProject, setSelectedProject] =
    useState<ProjectConfigType | null>(null);
  const [showCreateForm, setShowCreateForm] = useState(false);

  const loadDatabase = useCallback(async () => {
    const data = await invoke<ProjectConfigType[]>("load_database");
    setProjects(data);
  }, []);

  useEffect(() => {
    loadDatabase().catch((error) => {
      console.error("Error loading database:", error);
      toast.error("Error occurred while loading the database.");
    });
  }, [loadDatabase]);

  async function handleOpenVsCode(path: string) {
    try {
      const response = await invoke<ReactMessageType>("open_vs_code", { path });

      if ("Success" in response) {
        toast.success(response.Success.text);
      } else {
        toast.error(response.Error.text);
      }
    } catch (error) {
      console.error("Error opening VS Code:", error);
      toast.error(`Error occurred while opening VS Code: ${path}`);
    }
  }

  function handleProjectCreated() {
    setShowCreateForm(false);
    loadDatabase().catch((error) => {
      console.error("Error loading database:", error);
      toast.error("The project was created, but the dashboard could not refresh.");
    });
  }

  return (
    <main className="flex h-screen min-h-0 flex-col overflow-hidden bg-background text-foreground">
      <DrawerCreateForm
        isOpen={showCreateForm}
        onDialog={setShowCreateForm}
        onCreate={handleProjectCreated}
      />

      <ProjectDetailsDrawer
        project={selectedProject}
        onOpenChange={(open) => {
          if (!open) setSelectedProject(null);
        }}
      />

      <header className="shrink-0">
        <div className="mx-auto flex w-full max-w-5xl items-center justify-between gap-4 px-4 py-3 sm:px-6">
          <div className="min-w-0">
            <h1 className="font-heading text-base font-semibold tracking-tight">
              Projects
            </h1>
            <p className="text-xs text-muted-foreground">
              {projects.length === 0
                ? "Create a project to get started"
                : `${projects.length} ${projects.length === 1 ? "project" : "projects"}`}
            </p>
          </div>

          <Button size="lg" onClick={() => setShowCreateForm(true)}>
            <Plus data-icon="inline-start" />
            Create Project
          </Button>
        </div>
        <Separator />
      </header>

      <section className="min-h-0 flex-1 overflow-y-auto">
        <div className="mx-auto flex min-h-full w-full max-w-5xl flex-col px-4 py-5 sm:px-6 sm:py-6">
          {projects.length === 0 ? (
            <Empty className="min-h-64 flex-1 border">
              <EmptyHeader>
                <EmptyMedia variant="icon">
                  <FolderCode />
                </EmptyMedia>
                <EmptyTitle>No projects yet</EmptyTitle>
                <EmptyDescription>
                  Create your first Pinora project to see it here.
                </EmptyDescription>
              </EmptyHeader>
            </Empty>
          ) : (
            <div className="flex flex-col gap-3">
              {projects.map((project) => (
                <ProjectCard
                  key={project.id}
                  data={project}
                  onOpenVs={handleOpenVsCode}
                  onOpenDetails={setSelectedProject}
                />
              ))}
            </div>
          )}
        </div>
      </section>
    </main>
  );
}
