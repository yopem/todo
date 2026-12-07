import { addDays, dateKey, type TaskDraft, type WorkspaceData } from "./domain"

const weekdays = [
  "sunday",
  "monday",
  "tuesday",
  "wednesday",
  "thursday",
  "friday",
  "saturday",
]

function quickAddTime(value: string) {
  const match = /^(\d{1,2})(?::([0-5]\d))?\s*(am|pm)?$/u.exec(value)

  if (!match) return null

  const [, hour, minute, meridiem] = match
  const hours = Number(hour)

  if (meridiem ? hours < 1 || hours > 12 : !minute || hours > 23) return null

  const hour24 = meridiem ? (hours % 12) + (meridiem === "pm" ? 12 : 0) : hours

  return `${String(hour24).padStart(2, "0")}:${minute ?? "00"}`
}

export function reviewQuickAdd(
  fields: TaskDraft,
  data: Pick<WorkspaceData, "projects" | "labels">,
  now: Date,
) {
  const title = fields.title.trim()
  const words = [...title.matchAll(/[#@]"[^"]*(?:"\S*|$)|\S+/gu)]
  const updates: Partial<TaskDraft> = {}
  const labels = new Set(fields.labels)
  let end = title.length

  while (words.length) {
    const word = words.pop()

    if (!word) break

    const raw = word[0]
    const token = raw.toLowerCase()
    const previous = words.at(-1)?.[0].toLowerCase()
    const weekday = weekdays.indexOf(token)
    let start = word.index

    if (raw.startsWith("#") || raw.startsWith("@")) {
      const project = raw.startsWith("#")
      const kind = project ? "project" : "label"
      const name = /^[#@](?:"([^"]+)"|([^"\s]+))$/u.exec(raw)

      if (!name) return { message: `Check the ${kind} name and quotes.` }

      if (project && fields.parent_id)
        return { message: "A subtask uses its parent's project." }

      if (project && updates.project_id)
        return { message: "Use only one project." }

      const matches = (project ? data.projects : data.labels).filter(
        (item) =>
          item.status !== "in_trash" &&
          item.name.toLowerCase() === (name[1] ?? name[2]).toLowerCase(),
      )

      if (matches.length !== 1)
        return { message: `No single ${kind} matches ${raw}.` }

      const [{ id }] = matches

      if (project) {
        updates.project_id = id

        if (id !== fields.project_id) updates.section_id = null
      } else {
        labels.add(id)
      }
    } else if (/^p\d+$/u.test(token)) {
      if (updates.priority || !/^p[1-4]$/u.test(token)) {
        return { message: "Use one priority from p1 to p4." }
      }

      updates.priority = Number(token[1])
    } else if (token === "today" || token === "tomorrow" || weekday !== -1) {
      const prefix = title.slice(0, start).trimEnd()

      if (
        updates.due_date ||
        /(?:^|\s)(?:next|last|this|and|or|every!?)(?:\s+(?:other|\d+))?$/iu.test(
          prefix,
        )
      ) {
        return { message: "Use one date: today, tomorrow, or a weekday." }
      }

      const offset =
        weekday === -1
          ? Number(token === "tomorrow")
          : (weekday - now.getDay() + 7) % 7

      updates.due_date = dateKey(addDays(now, offset))

      if (previous === "on") start = words.pop()?.index ?? start
    } else if (
      token === "daily" ||
      token === "weekly" ||
      token === "monthly" ||
      (previous === "every" &&
        (token === "day" || token === "week" || token === "month"))
    ) {
      if (fields.parent_id || updates.recurrence) {
        return { message: "Use one repeat on a top-level task." }
      }

      updates.recurrence =
        token === "day" || token === "daily"
          ? "daily"
          : token.startsWith("week")
            ? "weekly"
            : "monthly"

      if (previous === "every") start = words.pop()?.index ?? start
    } else {
      const spacedMeridiem = token === "am" || token === "pm"
      const time = spacedMeridiem ? `${previous ?? ""} ${token}` : token
      const at = words.at(spacedMeridiem ? -2 : -1)

      if (at?.[0].toLowerCase() !== "at" || !/^\d/u.test(time)) break

      const parsed = quickAddTime(time)

      if (updates.due_time || !parsed)
        return { message: "Use one time, such as at 3pm or at 15:30." }
      updates.due_time = parsed

      if (spacedMeridiem) words.pop()
      words.pop()
      start = at.index
    }

    end = start
  }

  if (end === title.length)
    return {
      message: "No Quick Add details found at the end of the task name.",
    }

  const taskName = title.slice(0, end).trimEnd()

  if (!taskName)
    return { message: "Enter a task name before the Quick Add details." }

  return {
    draft: {
      ...fields,
      ...updates,
      title: taskName,
      due_date:
        updates.due_date ??
        fields.due_date ??
        (updates.due_time || updates.recurrence ? dateKey(now) : null),
      labels: [...labels],
    },
  }
}
