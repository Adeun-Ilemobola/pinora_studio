import { Check, ListTodo, Plus, Save, Trash2 } from "lucide-react";
import { useState, type FormEvent } from "react";
import type { Metadata, ProjectTask } from "@/services/schemas";

export interface PlanTabProps {
  draft: Metadata;
  dirty: boolean;
  saving: boolean;
  saved: boolean;
  onUpdate: (patch: Partial<Metadata>) => void;
  onSave: () => void;
}

export function PlanTab({
  draft,
  dirty,
  saving,
  saved,
  onUpdate,
  onSave,
}: PlanTabProps) {
  const [title, setTitle] = useState("");
  const [milestone, setMilestone] = useState("");

  const completedCount = draft.tasks.filter(
    task => task.status === "done"
  ).length;

  const handleAddTask = (event: FormEvent) => {
    event.preventDefault();
    if (!title.trim()) {
      return;
    }

    const nextTask: ProjectTask = {
      id: crypto.randomUUID(),
      title: title.trim(),
      milestone,
      status: "todo",
    };

    onUpdate({
      tasks: [...draft.tasks, nextTask],
    });
    setTitle("");
    setMilestone("");
  };

  const toggleTaskStatus = (taskId: string) => {
    onUpdate({
      tasks: draft.tasks.map(task =>
        task.id === taskId
          ? { ...task, status: task.status === "done" ? "todo" : "done" }
          : task
      ),
    });
  };

  const setTaskStatus = (taskId: string, status: ProjectTask["status"]) => {
    onUpdate({
      tasks: draft.tasks.map(task =>
        task.id === taskId ? { ...task, status } : task
      ),
    });
  };

  const removeTask = (taskId: string) => {
    onUpdate({
      tasks: draft.tasks.filter(task => task.id !== taskId),
    });
  };

  return (
    <section className="planning-view">
      <div className="section-heading">
        <div>
          <span className="eyebrow">LOCAL TO YOUR STUDIO</span>
          <h2>A little clarity for what comes next.</h2>
          <p>
            Notes and work items stay separate from your project and CLI
            metadata.
          </p>
        </div>
        <button
          type="button"
          className="btn primary"
          disabled={!dirty || saving}
          onClick={onSave}
        >
          <Save size={16} />
          {saving ? "Saving…" : saved ? "Saved" : "Save plan"}
        </button>
      </div>

      <div className="planning-columns">
        <section className="surface planning-notes">
          <label>
            Project notes
            <textarea
              placeholder="Ideas, decisions, useful links, the next thing to try…"
              value={draft.notes}
              onChange={event => onUpdate({ notes: event.target.value })}
              maxLength={100000}
              rows={12}
            />
          </label>

          <div className="planning-fields">
            <label>
              Collection
              <input
                placeholder="e.g. Weekend builds"
                value={draft.group}
                maxLength={100}
                onChange={event => onUpdate({ group: event.target.value })}
              />
            </label>
            <label>
              Tags <small>comma separated</small>
              <input
                placeholder="rust, garden, prototype"
                value={draft.tags.join(",")}
                onChange={event =>
                  onUpdate({
                    tags: event.target.value.split(",").slice(0, 30),
                  })
                }
              />
            </label>
          </div>

          <p className="tiny muted">
            {dirty
              ? "Unsaved changes. Save before leaving this project."
              : saved
                ? "Plan saved to Studio on this computer."
                : "Saved by project identity and location."}
          </p>
        </section>

        <section className="surface task-board">
          <div className="between">
            <h3>Next steps</h3>
            <span className="count">
              {completedCount}/{draft.tasks.length}
            </span>
          </div>

          <form className="new-task" onSubmit={handleAddTask}>
            <input
              aria-label="New task title"
              placeholder="Add something to work on…"
              value={title}
              onChange={event => setTitle(event.target.value)}
              maxLength={500}
              required
            />
            <div className="input-action">
              <input
                aria-label="Milestone label"
                placeholder="Milestone (optional)"
                value={milestone}
                onChange={event => setMilestone(event.target.value)}
                maxLength={100}
              />
              <button
                type="submit"
                className="btn"
                aria-label="Add task"
                disabled={draft.tasks.length >= 500}
              >
                <Plus size={17} />
              </button>
            </div>
          </form>

          {draft.tasks.length === 0 ? (
            <div className="task-empty">
              <ListTodo size={26} />
              <p>
                Small steps make good projects.
                <br />
                Add your first one above.
              </p>
            </div>
          ) : (
            <div className="task-list">
              {draft.tasks.map(task => (
                <div className={`task-item task-${task.status}`} key={task.id}>
                  <button
                    type="button"
                    className="task-check"
                    aria-label={`Mark ${task.title} ${task.status === "done" ? "to do" : "done"}`}
                    onClick={() => toggleTaskStatus(task.id)}
                  >
                    {task.status === "done" && <Check size={13} />}
                  </button>
                  <div>
                    <strong>{task.title}</strong>
                    {task.milestone && <small>{task.milestone}</small>}
                  </div>
                  <select
                    value={task.status}
                    aria-label={`Status for ${task.title}`}
                    onChange={event =>
                      setTaskStatus(
                        task.id,
                        event.target.value as ProjectTask["status"]
                      )
                    }
                  >
                    <option value="todo">To do</option>
                    <option value="doing">Doing</option>
                    <option value="done">Done</option>
                  </select>
                  <button
                    type="button"
                    className="icon-btn"
                    aria-label={`Remove task ${task.title}`}
                    onClick={() => removeTask(task.id)}
                  >
                    <Trash2 size={14} />
                  </button>
                </div>
              ))}
            </div>
          )}
        </section>
      </div>
    </section>
  );
}
