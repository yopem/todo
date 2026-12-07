import type { SavedFilter } from "./saved-filter-store"

import {
  dateLabel,
  matchesView,
  type Task,
  type View,
  type WorkspaceData,
} from "./domain"
import { compileSavedFilter } from "./saved-filters"

const fields = [
  { value: "priority", label: "Priority" },
  { value: "date", label: "Due date" },
  { value: "project", label: "Project" },
] as const

type Field = (typeof fields)[number]["value"]

export interface TaskDisplay {
  sort: "default" | Field
  group: "default" | Field
}

export interface Group {
  id: string | null
  name: string
  tasks: Task[]
  date?: string
  key?: string
}

export const defaultTaskDisplay: TaskDisplay = {
  sort: "default",
  group: "default",
}

export function taskDisplayFields(view: View) {
  return fields.filter(({ value }) => {
    if (value === "priority") return view !== "priority"

    if (value === "date") return view !== "undated"

    return view !== "inbox" && !view.startsWith("project:")
  })
}

export function taskDisplayKey(scope: string, view: View) {
  return `todo-display:${scope}:${view}`
}

export function parseTaskDisplay(
  view: View,
  stored: string | null,
): TaskDisplay {
  const [sort, group] = stored?.split(",") ?? []
  const options = taskDisplayFields(view)

  return {
    sort: options.find(({ value }) => value === sort)?.value ?? "default",
    group: options.find(({ value }) => value === group)?.value ?? "default",
  }
}

export function readTaskDisplay(key: string, view: View) {
  try {
    return parseTaskDisplay(view, localStorage.getItem(key))
  } catch {
    return defaultTaskDisplay
  }
}

export function rememberTaskDisplay(key: string, display: TaskDisplay) {
  try {
    localStorage.setItem(key, `${display.sort},${display.group}`)
  } catch {
    // The selection still works until the page reloads.
  }
}

function compareMissingLast(a: string | null, b: string | null): number {
  if (a === null) return b === null ? 0 : 1

  if (b === null) return -1

  return a.localeCompare(b)
}

function defaultGroups(
  tasks: Task[],
  data: WorkspaceData,
  view: View,
  projectId: string | null,
  today: string,
): Group[] {
  if (projectId !== null) {
    return [
      {
        id: null,
        name: "No section",
        tasks: tasks.filter((task) => task.section_id === null),
      },
      ...data.sections
        .filter((section) => section.project_id === projectId)
        .map((section) => ({
          id: section.id,
          name: section.name,
          tasks: tasks.filter((task) => task.section_id === section.id),
        })),
    ]
  }

  if (view === "upcoming") {
    const dates = [
      ...new Set([
        today,
        ...tasks.flatMap((task) => (task.due_date ? [task.due_date] : [])),
      ]),
    ].sort()

    return dates.map((date) => ({
      id: null,
      date,
      name: dateLabel(date, today),
      tasks: tasks.filter((task) => task.due_date === date),
    }))
  }

  if (
    view === "today" &&
    tasks.some((task) => task.due_date && task.due_date < today)
  ) {
    return [
      {
        id: null,
        name: "Overdue",
        tasks: tasks.filter((task) => task.due_date !== today),
      },
      {
        id: null,
        date: today,
        name: "Due today",
        tasks: tasks.filter((task) => task.due_date === today),
      },
    ]
  }

  return [{ id: null, name: "", tasks }]
}

export function taskGroups(
  data: WorkspaceData,
  view: View,
  projectId: string | null,
  today: string,
  filter?: SavedFilter,
  display = defaultTaskDisplay,
): Group[] {
  const query = filter && compileSavedFilter(filter.query)

  const visible = data.tasks.filter((task) =>
    query
      ? query.ok && query.matches(task, today)
      : matchesView(task, view, today),
  )

  const tasks = visible.filter(
    (task) =>
      task.parent_id === null ||
      !visible.some((parent) => parent.id === task.parent_id),
  )

  const { sort, group } = display

  if (sort === "default" && group === "default")
    return defaultGroups(tasks, data, view, projectId, today)

  const projectNames = new Map(data.projects.map(({ id, name }) => [id, name]))

  function orderTasks(items: Task[], field: Field) {
    return items.toSorted((a, b) => {
      if (field === "priority") return a.priority - b.priority

      if (field === "date") return compareMissingLast(a.due_date, b.due_date)

      return compareMissingLast(
        a.project_id === null
          ? null
          : (projectNames.get(a.project_id) ?? "Unknown project"),
        b.project_id === null
          ? null
          : (projectNames.get(b.project_id) ?? "Unknown project"),
      )
    })
  }

  const ordered = sort === "default" ? tasks : orderTasks(tasks, sort)

  if (group === "default")
    return defaultGroups(ordered, data, view, projectId, today)

  const buckets = new Map<string | null, Group>()

  for (const task of group === sort ? ordered : orderTasks(ordered, group)) {
    const key =
      group === "priority"
        ? String(task.priority)
        : group === "date"
          ? task.due_date
          : task.project_id

    const bucket = buckets.get(key)

    if (bucket) {
      bucket.tasks.push(task)
    } else {
      const name =
        group === "priority"
          ? `Priority ${task.priority}`
          : group === "date"
            ? key === null
              ? "No due date"
              : dateLabel(key, today)
            : key === null
              ? "Inbox"
              : (projectNames.get(key) ?? "Unknown project")

      buckets.set(key, {
        key: `${group}:${key}`,
        id: null,
        name,
        tasks: [task],
      })
    }
  }

  return Array.from(buckets.values())
}
