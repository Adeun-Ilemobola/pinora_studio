
import { z } from "zod";
export const ProjectConfig = z.object({
  project_name: z.string(),
  firmware_path: z.string(),
  ui_path: z.string(),
  id: z.string(),
  build_command: z.string(),
  flash_command: z.string(),
  install_components: z.array(z.string()),
});

export type ProjectConfigType = z.infer<typeof ProjectConfig>;

export const CreateFormSchema = z.object({
  path: z.string().min(5),
  project_name: z.string().min(4),

});

export type CreateFormSchemaType = z.infer<typeof CreateFormSchema>;

const ReactMessage = z.union([
  z.object({ Success: z.strictObject({
    text: z.string()
  })}),
  z.object({ Error: z.strictObject({
    text: z.string()
  })}),
]);
export type ReactMessageType = z.infer<typeof ReactMessage>;
export const ProgressTypeSchema = z.enum(["Started", "Step", "Finished", "Failed", "Complete"]);
export type ProgressTypeSchemaType = z.infer<typeof ProgressTypeSchema>;


export const ProgressSchema = z.object({
  task: z.string(),
  stage: ProgressTypeSchema,
  message: z.string(),
  detail: z.string().optional(),
  step: z.number().int(),
  total: z.number().int(),
});

export type ProgressSchemaType = z.infer<typeof ProgressSchema>;