export type ResourceStatus = "active" | "draft" | "in_trash"

export type EditableStatus = Exclude<ResourceStatus, "in_trash">

export interface Project {
  id: string
  status: ResourceStatus
  name: string
  color: string
}

export type Label = Project

export interface Section {
  id: string
  status: ResourceStatus
  project_id: string
  name: string
}

export type Recurrence = "daily" | "weekly" | "monthly"

export interface Task {
  id: string
  status: ResourceStatus
  project_id: string | null
  section_id: string | null
  parent_id: string | null
  title: string
  description: string | null
  due_date: string | null
  due_time: string | null
  duration_minutes: number | null
  reminder_offsets: number[]
  recurrence: Recurrence | null
  priority: number
  completed: boolean
  labels: string[]
}

export interface WorkspaceData {
  projects: Project[]
  sections: Section[]
  labels: Label[]
  tasks: Task[]
}

export type TaskDraft = Omit<Task, "id" | "status"> & { status: EditableStatus }

export type View =
  | "inbox"
  | "today"
  | "upcoming"
  | "completed"
  | "drafts"
  | "trash"
  | "priority"
  | "undated"
  | `project:${string}`
  | `label:${string}`
  | `filter:${string}`

export type Layout = "list" | "board" | "calendar"

export const colors = [
  ["#475569", "Slate"],
  ["#14786d", "Jade"],
  ["#b34359", "Rose"],
  ["#946014", "Gold"],
  ["#3369a5", "Blue"],
  ["#707780", "Gray"],
]

export function dateKey(date: Date) {
  const month = String(date.getMonth() + 1).padStart(2, "0")
  const day = String(date.getDate()).padStart(2, "0")

  return `${date.getFullYear()}-${month}-${day}`
}

export function fromDateKey(value: string) {
  return new Date(`${value}T12:00:00`)
}

export function addDays(date: Date, offset: number) {
  return new Date(
    date.getFullYear(),
    date.getMonth(),
    date.getDate() + offset,
    12,
  )
}

export function formatDate(date: Date, options: Intl.DateTimeFormatOptions) {
  return new Intl.DateTimeFormat("en-US", options).format(date)
}

export function viewId(view: View, kind: "project" | "label") {
  return view.startsWith(`${kind}:`) ? view.slice(kind.length + 1) : null
}

export function matchesView(task: Task, view: View, today: string) {
  if (view === "completed") return task.completed

  if (task.completed) return false

  switch (view) {
    case "inbox":
      return task.project_id === null
    case "today":
      return task.due_date !== null && task.due_date <= today
    case "upcoming":
      return task.due_date !== null && task.due_date >= today
    case "priority":
      return task.priority === 1
    case "undated":
      return task.due_date === null
    case "drafts":
    case "trash":
      return false
    default: {
      const project = viewId(view, "project")
      const label = viewId(view, "label")

      return project !== null
        ? task.project_id === project
        : label !== null && task.labels.includes(label)
    }
  }
}

export function makeDraft(
  view: View,
  today: string,
  change: Partial<TaskDraft> = {},
): TaskDraft {
  const label = viewId(view, "label")

  return {
    status: view === "drafts" ? "draft" : "active",
    title: "",
    description: null,
    project_id: viewId(view, "project"),
    section_id: null,
    parent_id: null,
    due_date: view === "today" || view === "upcoming" ? today : null,
    due_time: null,
    duration_minutes: null,
    reminder_offsets: [],
    recurrence: null,
    priority: view === "priority" ? 1 : 4,
    completed: false,
    labels: label === null ? [] : [label],
    ...change,
  }
}

export function reminderOffsetLabel(minutes: number) {
  if (minutes === 0) return "At start"

  if (minutes === 1) return "1 minute before start"

  return `${minutes} minutes before start`
}

export function dateLabel(key: string, today: string) {
  if (key === today) return "Today"

  if (key === dateKey(addDays(fromDateKey(today), 1))) return "Tomorrow"

  return formatDate(fromDateKey(key), {
    month: "short",
    day: "numeric",
    year: key.slice(0, 4) === today.slice(0, 4) ? undefined : "numeric",
  })
}
