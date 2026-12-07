import { compileSavedFilter } from "./saved-filters.ts"

const storageKey = "todo-saved-filters"

export interface SavedFilter {
  id: `filter:${string}`
  name: string
  query: string
  syntax?: "expression"
}

function isText(value: unknown): value is string {
  return !(value instanceof Object) && value === String(value)
}

function isSavedFilter(value: unknown): value is SavedFilter {
  return (
    value instanceof Object &&
    "id" in value &&
    isText(value.id) &&
    /^filter:[\da-f-]{36}$/.test(value.id) &&
    "name" in value &&
    isText(value.name) &&
    value.name.trim().length > 0 &&
    value.name.length <= 100 &&
    "query" in value &&
    isText(value.query) &&
    value.query.length <= 500 &&
    (!("syntax" in value) || value.syntax === "expression") &&
    compileSavedFilter(value.query, "syntax" in value ? "expression" : "legacy")
      .ok
  )
}

export function readSavedFilters(scope: string): SavedFilter[] {
  try {
    const value: unknown = JSON.parse(
      localStorage.getItem(`${storageKey}:${scope}`) ?? "[]",
    )

    return Array.isArray(value) ? value.filter(isSavedFilter) : []
  } catch {
    return []
  }
}

export function storeSavedFilters(scope: string, filters: SavedFilter[]) {
  try {
    localStorage.setItem(`${storageKey}:${scope}`, JSON.stringify(filters))

    return true
  } catch {
    return false
  }
}
