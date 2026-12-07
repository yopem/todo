import * as stylex from "@stylexjs/stylex"

import { Box } from "@/components/ui/box"
import { Button } from "@/components/ui/button"
import { Checkbox } from "@/components/ui/checkbox"

import type { TaskContent } from "./task-views"

import { dateLabel, type Task } from "./domain"
import { TaskPriority } from "./editors"
import { styles } from "./views.styles"

const columns = ["Done", "Task", "Priority", "Scheduled", "Project", "Labels"]

export function TaskTable({
  tasks,
  title,
  content,
  onPriorityChange,
}: {
  tasks: Task[]
  title: string
  content: Omit<TaskContent, "tasks" | "onAdd">
  onPriorityChange: (task: Task, priority: number) => void
}) {
  return (
    <Box
      xstyle={styles.tableScroll}
      role="region"
      aria-label="Task table scroll area"
      tabIndex={0}
      data-layout="table"
    >
      <table {...stylex.props(styles.table)} aria-label={`${title} tasks`}>
        <thead>
          <tr>
            {columns.map((column) => (
              <th
                key={column}
                scope="col"
                {...stylex.props(styles.tableCell, styles.tableHeader)}
              >
                {column}
              </th>
            ))}
          </tr>
        </thead>
        <tbody>
          {tasks.map((task) => (
            <tr key={task.id}>
              <td {...stylex.props(styles.tableCell)}>
                <Checkbox
                  checked={task.completed}
                  aria-label={`Completed: ${task.title}`}
                  disabled={content.busy}
                  onCheckedChange={() => content.onToggle(task)}
                />
              </td>
              <th
                scope="row"
                {...stylex.props(styles.tableCell, styles.tableTask)}
              >
                <Button
                  variant="ghost"
                  xstyle={styles.taskButton}
                  aria-label={`Edit ${task.title}`}
                  onClick={() => content.onEdit(task)}
                >
                  <Box
                    render={<span />}
                    xstyle={[
                      styles.taskTitle,
                      task.completed && styles.complete,
                    ]}
                  >
                    {task.title}
                  </Box>
                </Button>
              </th>
              <td {...stylex.props(styles.tableCell)}>
                <TaskPriority
                  label={`Priority: ${task.title}`}
                  value={task.priority}
                  onChange={(priority) => onPriorityChange(task, priority)}
                />
              </td>
              <td {...stylex.props(styles.tableCell)}>
                {task.due_date ? (
                  <time
                    dateTime={
                      task.due_time
                        ? `${task.due_date}T${task.due_time}`
                        : task.due_date
                    }
                    {...stylex.props(
                      !task.completed &&
                        task.due_date < content.today &&
                        styles.overdue,
                    )}
                  >
                    {dateLabel(task.due_date, content.today)}
                    {task.due_time && `, ${task.due_time.slice(0, 5)}`}
                  </time>
                ) : (
                  "—"
                )}
              </td>
              <td {...stylex.props(styles.tableCell)}>
                {task.project_id === null
                  ? "Inbox"
                  : (content.projects.find(
                      (project) => project.id === task.project_id,
                    )?.name ?? "—")}
              </td>
              <td {...stylex.props(styles.tableCell)}>
                {content.labels
                  .filter((label) => task.labels.includes(label.id))
                  .map((label) => label.name)
                  .join(", ") || "—"}
              </td>
            </tr>
          ))}
        </tbody>
      </table>
    </Box>
  )
}
