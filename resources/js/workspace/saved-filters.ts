import type { Task } from "./domain"

export type SavedFilterPredicate = (task: Task, today: string) => boolean

export type SavedFilterResult =
  | { ok: true; matches: SavedFilterPredicate }
  | { ok: false; error: string }

/** Compile whitespace-separated AND terms. Pass a local YYYY-MM-DD key to `matches`. */
export function compileSavedFilter(query: string): SavedFilterResult {
  const source = query.trim()
  const tokens = /\s*("[^"]*"|[^\s"]+)(?=\s|$)/gy
  const words: string[] = []
  const filters: SavedFilterPredicate[] = []
  const labels: string[] = []
  let status: "open" | "completed" | undefined

  while (tokens.lastIndex < source.length) {
    const token = tokens.exec(source)?.[1]

    if (!token)
      return {
        ok: false,
        error: "Separate terms with spaces and close each quote.",
      }

    if (token.startsWith('"')) {
      const phrase = token.slice(1, -1)

      if (!phrase.trim())
        return { ok: false, error: "Enter text between quotes." }
      words.push(phrase.toLowerCase())
      continue
    }

    const separator = token.indexOf(":")

    if (separator === -1) {
      words.push(token.toLowerCase())
      continue
    }

    const field = token.slice(0, separator).toLowerCase()
    const raw = token.slice(separator + 1)
    const value = raw.toLowerCase()

    switch (field) {
      case "priority": {
        if (!/^p[1-4]$/.test(value))
          return { ok: false, error: "Use priority:p1 through priority:p4." }
        const priority = Number(value.slice(1))
        filters.push((task) => task.priority === priority)
        break
      }

      case "due":
        switch (value) {
          case "today":
            filters.push((task, today) => task.due_date === today)
            break
          case "overdue":
            filters.push(
              (task, today) => task.due_date !== null && task.due_date < today,
            )
            break
          case "upcoming":
            filters.push(
              (task, today) => task.due_date !== null && task.due_date > today,
            )
            break
          case "none":
            filters.push((task) => task.due_date === null)
            break
          default:
            return {
              ok: false,
              error: "Use due:today, due:overdue, due:upcoming, or due:none.",
            }
        }

        break
      case "project":
      case "label": {
        if (field === "project" && value === "inbox") {
          filters.push((task) => task.project_id === null)
          break
        }

        const id = raw

        if (!/^[-\w]{21}$/.test(id)) {
          return { ok: false, error: `Use a 21-character ID for ${field}.` }
        }

        if (field === "project") filters.push((task) => task.project_id === id)
        else labels.push(id)
        break
      }

      case "is":
        if (value !== "open" && value !== "completed") {
          return { ok: false, error: "Use is:open or is:completed." }
        }

        if (status !== undefined && status !== value) {
          return {
            ok: false,
            error: "Do not combine is:open and is:completed.",
          }
        }

        status = value
        break
      default:
        return {
          ok: false,
          error: "Use priority, due, project, label, or is before a colon.",
        }
    }
  }

  const completed = status === "completed"

  return {
    ok: true,
    matches(task, today) {
      if (
        task.completed !== completed ||
        !filters.every((filter) => filter(task, today))
      )
        return false

      if (labels.length > 0) {
        const taskLabels = new Set(task.labels)

        if (!labels.every((label) => taskLabels.has(label))) return false
      }

      if (words.length === 0) return true

      const title = task.title.toLowerCase()
      const description = task.description?.toLowerCase() ?? ""

      return words.every(
        (word) => title.includes(word) || description.includes(word),
      )
    },
  }
}
