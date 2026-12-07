import type { Task } from "./domain.ts"

import { addDays, dateKey, fromDateKey } from "./domain.ts"

export type SavedFilterPredicate = (task: Task, today: string) => boolean

export type SavedFilterResult =
  | { ok: true; matches: SavedFilterPredicate }
  | { ok: false; error: string }

function compileTerm(term: string): SavedFilterPredicate {
  const quoted = term.startsWith('"')
  const separator = quoted ? -1 : term.indexOf(":")

  if (separator === -1) {
    const text = (quoted ? term.slice(1, -1) : term).toLowerCase()

    if (!text.trim()) throw new SyntaxError("Enter text between quotes.")

    return (task) =>
      task.title.toLowerCase().includes(text) ||
      (task.description?.toLowerCase().includes(text) ?? false)
  }

  const field = term.slice(0, separator).toLowerCase()
  const raw = term.slice(separator + 1)
  const value = raw.toLowerCase()

  switch (field) {
    case "priority": {
      if (!/^p[1-4]$/.test(value)) {
        throw new SyntaxError("Use priority:p1 through priority:p4.")
      }

      const priority = Number(value.slice(1))

      return (task) => task.priority === priority
    }

    case "due":
      switch (value) {
        case "today":
          return (task, today) => task.due_date === today
        case "tomorrow":
          return (task, today) =>
            task.due_date !== null &&
            task.due_date === dateKey(addDays(fromDateKey(today), 1))
        case "overdue":
          return (task, today) =>
            task.due_date !== null && task.due_date < today
        case "upcoming":
          return (task, today) =>
            task.due_date !== null && task.due_date > today
        case "none":
          return (task) => task.due_date === null
        default:
          if (
            /^\d{4}-\d{2}-\d{2}$/.test(value) &&
            new Date(`${value}T00:00:00Z`).toJSON()?.slice(0, 10) === value
          ) {
            return (task) => task.due_date === value
          }

          throw new SyntaxError(
            "Use due:today, due:tomorrow, due:overdue, due:upcoming, due:none, or a valid date like due:2026-12-31.",
          )
      }

    case "project":
    case "label":
      if (field === "project" && value === "inbox") {
        return (task) => task.project_id === null
      }

      if (!/^[-\w]{21}$/.test(raw)) {
        throw new SyntaxError(`Use a 21-character ID for ${field}.`)
      }

      return field === "project"
        ? (task) => task.project_id === raw
        : (task) => task.labels.includes(raw)
    case "is":
      if (value !== "open" && value !== "completed") {
        throw new SyntaxError("Use is:open or is:completed.")
      }

      return (task) => task.completed === (value === "completed")
    default:
      throw new SyntaxError(
        "Use priority, due, project, label, or is before a colon.",
      )
  }
}

/** Pass a local YYYY-MM-DD key to `matches`. Legacy queries treat operators as text. */
export function compileSavedFilter(
  query: string,
  syntax: "legacy" | "expression" = "expression",
): SavedFilterResult {
  const source = query.trim()

  const lexer =
    syntax === "legacy"
      ? /\s*("[^"]*"|[^\s"]+)(?=\s|$)/gy
      : /\s*([&|!()]|(?:"[^"]*"|[^\s"&|!()]+)(?=\s|[&|!()]|$))/gy

  const tokens: { value: string; spaced: boolean; operator: boolean }[] = []
  let index = 0
  let hasAlternative = false
  const statuses = new Set<string>()

  function operator() {
    const token = tokens[index]

    return token?.operator ? token.value : undefined
  }

  function parseTerm(): SavedFilterPredicate {
    const op = operator()
    const token = tokens[index++]

    if (op === "!") {
      hasAlternative = true
      const operand = parseTerm()

      return (task, today) => !operand(task, today)
    }

    if (op === "(") {
      const group = parseOr()

      if (operator() !== ")") throw new SyntaxError("Close each parenthesis.")
      index++

      return group
    }

    if (token === undefined || op !== undefined) {
      throw new SyntaxError("Enter a term for each operator or group.")
    }

    const predicate = compileTerm(token.value)
    const lower = token.value.toLowerCase()

    if (lower === "is:open" || lower === "is:completed") statuses.add(lower)

    return predicate
  }

  function parseAnd(): SavedFilterPredicate {
    const terms = [parseTerm()]

    while (index < tokens.length && operator() !== "|" && operator() !== ")") {
      if (operator() === "&") index++
      else if (!tokens[index]?.spaced) {
        throw new SyntaxError("Separate terms with a space or an operator.")
      }

      terms.push(parseTerm())
    }

    return (task, today) => terms.every((term) => term(task, today))
  }

  function parseOr(): SavedFilterPredicate {
    const alternatives = [parseAnd()]

    while (operator() === "|") {
      hasAlternative = true
      index++
      alternatives.push(parseAnd())
    }

    return (task, today) => alternatives.some((term) => term(task, today))
  }

  try {
    if (source.length > 500)
      throw new SyntaxError("Use 500 characters or fewer.")

    while (lexer.lastIndex < source.length) {
      const match = lexer.exec(source)
      const value = match?.[1]

      if (!match || !value) {
        throw new SyntaxError("Separate terms and close each quote.")
      }

      tokens.push({
        value,
        spaced: match[0].length > value.length,
        operator: syntax === "expression" && /^[&|!()]$/.test(value),
      })
    }

    if (tokens.length === 0)
      return { ok: true, matches: (task) => !task.completed }

    const predicate = parseOr()

    if (index !== tokens.length)
      throw new SyntaxError("Check for an extra closing parenthesis.")

    if (!hasAlternative && statuses.size > 1) {
      throw new SyntaxError("Do not combine is:open and is:completed with AND.")
    }

    const includesStatus = statuses.size > 0

    return {
      ok: true,
      matches: (task, today) =>
        (includesStatus || !task.completed) && predicate(task, today),
    }
  } catch (error) {
    if (!(error instanceof SyntaxError)) throw error

    return { ok: false, error: error.message }
  }
}
