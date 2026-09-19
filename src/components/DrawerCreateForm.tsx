import { useEffect, useState } from "react";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { Progress } from "@/components/ui/progress";
import { Button } from "@/components/ui/button";
import { listen } from "@tauri-apps/api/event";
import { invoke } from "@tauri-apps/api/core";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { open } from "@tauri-apps/plugin-dialog";
import { CreateFormSchema } from "@/lib/definition";
import type {
  CreateFormSchemaType,
  ProgressSchemaType,
} from "@/lib/definition";
import { toast } from "sonner";

type DrawerCreateFormProps = {
  isOpen: boolean;
  onDialog: (open: boolean) => void;
  onCreate: () => void;
};

export default function DrawerCreateForm({
  isOpen,
  onDialog,
  onCreate,
}: DrawerCreateFormProps) {
  const [createProgress, setCreateProgress] =
    useState<ProgressSchemaType | null>(null);
  const [loading, setLoading] = useState(false);
  const [createForm, setCreateForm] = useState<CreateFormSchemaType>({
    path: "",
    project_name: "",
  });

  const [createFormError, setCreateFormError] = useState<CreateFormSchemaType>({
    path: "",
    project_name: "",
  });

  const progressValue = createProgress
    ? Math.min(
        100,
        Math.round(
          (createProgress.step / Math.max(createProgress.total, 1)) * 100,
        ),
      )
    : 0;

  useEffect(() => {
    let active = true;
    let stopListening: (() => void) | undefined;

    listen<ProgressSchemaType>("build-progress", (event) => {
      setCreateProgress(event.payload);
    }).then((unlisten) => {
      if (active) {
        stopListening = unlisten;
      } else {
        unlisten();
      }
    }).catch((error) => {
      console.error("Error in buildListener:", error);
      toast.error("Error occurred while building the project.");
    });

    return () => {
      active = false;
      stopListening?.();
    };
  }, []);

  function validateCreateForm() {
    const result = CreateFormSchema.safeParse(createForm);
    if (!result.success) {
      const errors = result.error.flatten().fieldErrors;
      setCreateFormError((state) => ({
        ...state,
        path: errors.path?.[0] || "",
        project_name: errors.project_name?.[0] || "",
      }));
      return false;
    }
    setCreateFormError({
      path: "",
      project_name: "",
    });
    return true;
  }

  async function openSelectDirectory() {
    const directory = await open({
      directory: true,
      multiple: false,
    });

    if (directory) {
      setCreateForm((state) => ({
        ...state,
        path: directory,
      }));
      console.log("Selected directory:", directory);
      setCreateFormError((state) => ({
        ...state,
        path: "",
      }));
    } else {
      console.error("failed to select directory:", directory);
      setCreateFormError((state) => ({
        ...state,
        path: "Failed to select directory",
      }));
    }
  }

  async function handleCreateFormChange() {
    try {
      setLoading(true);
      if (!validateCreateForm()) {
        // Form is invalid, handle errors
        toast.error("Please fix the errors in the form.");
        setLoading(false);
        return;
      }
      await invoke("create_project", {
        name: createForm.project_name,
        path: createForm.path,
      });
      onCreate();
      setLoading(false);
    } catch (error) {
      console.error("Error creating project:", error);
      toast.error("Error occurred while creating the project.");
      setLoading(false);
    }
  }

  return (
    <Dialog onOpenChange={onDialog} open={isOpen}>
      <DialogContent className="sm:max-w-lg">
        <DialogHeader className="pb-1">
          <DialogTitle>Create New Project</DialogTitle>
          <DialogDescription>
            Fill in the details below to create a new project.
          </DialogDescription>
        </DialogHeader>

        <div className="flex flex-col gap-6">
          {/* Form */}
          <div className="flex flex-col gap-4">
            {/* Project Name */}
            <div className="flex flex-col gap-2">
              <Label htmlFor="project_name">Project Name</Label>

              <Input
                id="project_name"
                value={createForm.project_name}
                onChange={(e) =>
                  setCreateForm((state) => ({
                    ...state,
                    project_name: e.target.value,
                  }))
                }
                placeholder="Enter project name"
                disabled={loading}
              />

              {createFormError.project_name && (
                <p className="text-sm text-red-500">
                  {createFormError.project_name}
                </p>
              )}
            </div>

            {/* Project Directory */}
            <div className="flex flex-col gap-2">
              <Label htmlFor="project_directory">Project Directory</Label>

              <Input
                id="project_directory"
                readOnly
                value={createForm.path}
                placeholder="Select project directory"
                onClick={openSelectDirectory}
                disabled={loading}
                className="cursor-pointer"
              />

              {createFormError.path && (
                <p className="text-sm text-red-500">{createFormError.path}</p>
              )}
            </div>

            {/* Actions */}
            <div className="flex gap-2">
              <Button
                type="button"
                variant="outline"
                onClick={() =>
                  setCreateForm({
                    project_name: "",
                    path: "",
                  })
                }
                disabled={loading}
              >
                Reset
              </Button>

              <Button
                type="button"
                className="flex-1"
                onClick={handleCreateFormChange}
                disabled={loading}
              >
                {loading ? "Creating..." : "Create Project"}
              </Button>
            </div>
          </div>

          {/* Progress */}
          {createProgress && (
            <div className="rounded-md border p-4">
              <div className="flex flex-col gap-3">
                <div className="flex items-center gap-2 text-sm font-medium">
                  <span className="min-w-0 truncate">
                    {createProgress.stage}:{createProgress.task}
                  </span>

                  <span className="ml-auto shrink-0">
                    {progressValue}%
                  </span>
                </div>

                <Progress value={progressValue} />

                {createProgress.detail && (
                  <p className="text-sm text-muted-foreground">
                    {createProgress.detail}
                  </p>
                )}

                {createProgress.message && (
                  <div
                    className={
                      createProgress.stage === "Failed"
                        ? "text-sm text-red-500"
                        : "text-sm text-blue-500"
                    }
                  >
                    <p className="break-words whitespace-pre-wrap font-mono text-xs leading-relaxed">
                      {createProgress.message}
                    </p>
                  </div>
                )}
              </div>
            </div>
          )}
        </div>
      </DialogContent>
    </Dialog>
  );
}
