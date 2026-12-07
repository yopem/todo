import { dateKey, fromDateKey, type Layout, type View } from "./domain"

const paths = new Map<View, string>([
  ["inbox", "/inbox"],
  ["today", "/today"],
  ["upcoming", "/upcoming"],
  ["completed", "/completed"],
  ["drafts", "/drafts"],
  ["trash", "/trash"],
  ["priority", "/filters/priority"],
  ["undated", "/filters/no-date"],
])

export type CalendarPeriod = "month" | "week" | "3 days"

interface WorkspaceLocation {
  layout?: Layout
  date?: string
  period?: CalendarPeriod
}

export function workspaceHref(
  base: string,
  view: View,
  location: WorkspaceLocation = {},
) {
  const path = view.startsWith("project:")
    ? `/projects/${view.slice(8)}`
    : view.startsWith("label:")
      ? `/labels/${view.slice(6)}`
      : view.startsWith("filter:")
        ? `/filters/saved/${view.slice(7)}`
        : (paths.get(view) ?? "/today")

  const query = new URLSearchParams()

  if (location.layout && location.layout !== "list")
    query.set("layout", location.layout)

  if (location.layout === "calendar") {
    if (location.date) query.set("date", location.date)

    if (location.period)
      query.set(
        "period",
        location.period === "3 days" ? "3-days" : location.period,
      )
  }

  return query.size ? `${base}${path}?${query}` : `${base}${path}`
}

export function supportsLayout(view: View, layout: Layout) {
  const project = view.startsWith("project:")

  switch (layout) {
    case "list":
      return true
    case "board":
      return project
    case "calendar":
      return project || view === "upcoming"
    case "table":
      return project || view.startsWith("label:") || view.startsWith("filter:")
  }
}

function isAlternateLayout(value: string | null) {
  return value === "board" || value === "calendar" || value === "table"
}

export function workspaceLink(base: string, scope: string, view: View) {
  try {
    const layout = localStorage.getItem(`todo-layout:${scope}:${view}`)

    if (isAlternateLayout(layout) && supportsLayout(view, layout))
      return workspaceHref(base, view, { layout })
  } catch {
    // The link must work even when the browser blocks storage.
  }

  return workspaceHref(base, view)
}

export function rememberLayout(scope: string, view: View, layout: Layout) {
  try {
    localStorage.setItem(`todo-layout:${scope}:${view}`, layout)
  } catch {
    // The URL still records the selected layout.
  }
}

export function workspaceLocation(base: string, url: string) {
  const { pathname, searchParams } = new URL(url, "http://localhost")
  const path = pathname.slice(base.length).replace(/\/$/, "")
  const builtIn = Array.from(paths).find(([, href]) => href === path)?.[0]
  const project = path.match(/^\/projects\/([\w-]{21})$/)?.[1]
  const label = path.match(/^\/labels\/([\w-]{21})$/)?.[1]
  const filter = path.match(/^\/filters\/saved\/([\w-]+)$/)?.[1]

  const view: View = project
    ? `project:${project}`
    : label
      ? `label:${label}`
      : filter
        ? `filter:${filter}`
        : (builtIn ?? "today")

  const queryLayout = searchParams.get("layout")

  const layout: Layout =
    isAlternateLayout(queryLayout) && supportsLayout(view, queryLayout)
      ? queryLayout
      : "list"

  const queryDate = searchParams.get("date")

  const date =
    queryDate &&
    /^\d{4}-\d{2}-\d{2}$/.test(queryDate) &&
    dateKey(fromDateKey(queryDate)) === queryDate
      ? queryDate
      : undefined

  const queryPeriod = searchParams.get("period")

  const period: CalendarPeriod | undefined =
    queryPeriod === "month" || queryPeriod === "week"
      ? queryPeriod
      : queryPeriod === "3-days"
        ? "3 days"
        : undefined

  return { view, layout, date, period }
}
