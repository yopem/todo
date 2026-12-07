import assert from "node:assert/strict"
import { test } from "node:test"

import type { Task } from "./domain.ts"

import { readSavedFilters, storeSavedFilters } from "./saved-filter-store.ts"
import { compileSavedFilter } from "./saved-filters.ts"

const today = "2026-12-31"

const project = "ProjectId-12345678901"

const label = "LabelId_abC1234567890"

const task: Task = {
  id: "task",
  status: "active",
  project_id: project,
  section_id: null,
  parent_id: null,
  title: "Draft release notes for R&D! (v2)",
  description: "Send to QA: Lead",
  due_date: today,
  due_time: null,
  duration_minutes: null,
  reminder_minutes: null,
  recurrence: null,
  priority: 1,
  completed: false,
  labels: [label],
}

function matches(query: string, patch: Partial<Task> = {}) {
  const result = compileSavedFilter(query)

  if (!result.ok) assert.fail(result.error)

  return result.matches({ ...task, ...patch }, today)
}

await test("keep whitespace AND, exact phrases, case, fields, and status behavior", () => {
  assert.equal(matches(""), true)
  assert.equal(matches(" \t", { completed: true }), false)
  assert.equal(
    matches(
      `  dRaFt\t"Release Notes"\n"QA: Lead" PRIORITY:P1 Due:TODAY PROJECT:${project} LABEL:${label} IS:OPEN  `,
    ),
    true,
  )
  assert.equal(matches(`project:${project.toLowerCase()}`), false)
  assert.equal(matches("project:inbox", { project_id: null }), true)
  assert.equal(matches('"notes send"'), false)
  assert.equal(matches('"release  notes"'), false)
  assert.equal(matches('"R&D! (v2)"'), true)
  assert.equal(matches("draft missing"), false)
  assert.equal(matches("draft", { completed: true }), false)
  assert.equal(matches("is:completed draft"), false)
  assert.equal(
    matches("is:completed IS:COMPLETED draft", { completed: true }),
    true,
  )
  assert.equal(matches("is:open", { completed: true }), false)
})

await test("combine terms with NOT before AND before OR", () => {
  assert.equal(matches("draft|missing&missing"), true)
  assert.equal(matches("(draft|missing)&missing"), false)
  assert.equal(matches("missing | draft priority:p1"), true)
  assert.equal(matches("draft priority:p2 | missing"), false)
  assert.equal(
    matches('("release notes"|missing)&!(due:none | priority:p2)'),
    true,
  )
  assert.equal(matches("draft !priority:p1"), false)
  assert.equal(matches("!!draft"), true)
  assert.equal(matches("!missing", { completed: true }), false)
  assert.equal(matches("is:open | is:completed", { completed: true }), true)
  assert.equal(matches("!is:open", { completed: true }), true)
  assert.equal(matches("(is:completed draft) | (is:open missing)"), false)
  assert.equal(
    matches("(is:completed draft) | (is:open missing)", { completed: true }),
    true,
  )
  assert.equal(matches("is:open | draft", { completed: true }), true)
})

await test("match relative and exact local due dates", () => {
  assert.equal(matches("due:today"), true)
  assert.equal(matches("due:overdue", { due_date: "2026-12-30" }), true)
  assert.equal(matches("due:upcoming"), false)
  assert.equal(matches("due:upcoming", { due_date: "2027-01-01" }), true)
  assert.equal(matches("due:upcoming", { due_date: null }), false)
  assert.equal(matches("due:none", { due_date: null }), true)
  assert.equal(matches("due:tomorrow"), false)
  assert.equal(matches("due:tomorrow", { due_date: "2027-01-01" }), true)
  assert.equal(matches("due:tomorrow", { due_date: "2027-01-02" }), false)
  assert.equal(matches("due:tomorrow", { due_date: null }), false)
  assert.equal(matches("due:2028-02-29", { due_date: "2028-02-29" }), true)
  assert.equal(matches("due:2028-02-29"), false)
})

await test("reject malformed syntax and conflicting plain status terms", () => {
  for (const query of [
    "draft &",
    "| draft",
    "draft || missing",
    "draft && missing",
    "!",
    "! | draft",
    "()",
    "(draft",
    "draft)",
    "(draft | )",
    "(draft)(notes)",
    "draft!notes",
    '""',
    '"  "',
    '"unclosed',
    'ab"cd"',
    '"ab"cd',
    '"ab""cd"',
    'due:"today"',
    "is:open is:completed",
    "is:completed & is:open",
    "is:done",
    "tag:x",
    "due:",
    "due: today",
    "due:2026-02-29",
    "due:2026-02-30",
    "due:2026-13-01",
    "due:2026-1-01",
    "priority:p5",
    "label:123",
    "draft | priority:invalid",
  ]) {
    const result = compileSavedFilter(query)

    if (result.ok) assert.fail(`Accepted invalid query: ${query}`)
    assert.ok(result.error, query)
  }
})

await test("read literal punctuation in old records and expressions in new records", () => {
  const legacy = {
    id: "filter:11111111-1111-1111-1111-111111111111",
    name: "Literal",
    query: "R&D! (v2)",
  }

  const expression = {
    id: "filter:22222222-2222-2222-2222-222222222222",
    name: "Expression",
    query: "draft | missing",
    syntax: "expression",
  }

  const malformed = { ...expression, query: "(draft" }
  localStorage.setItem(
    "todo-saved-filters:fixture",
    JSON.stringify([legacy, expression, malformed]),
  )

  const filters = readSavedFilters("fixture")

  assert.deepEqual(filters, [legacy, expression])
  assert.equal(readSavedFilters("other-fixture").length, 0)
  assert.equal(storeSavedFilters("fixture", filters), true)
  assert.deepEqual(readSavedFilters("fixture"), filters)

  for (const filter of filters) {
    const result = compileSavedFilter(filter.query, filter.syntax ?? "legacy")

    if (!result.ok) assert.fail(result.error)
    assert.equal(result.matches(task, today), true)
  }

  const literal = compileSavedFilter("draft|missing", "legacy")

  if (!literal.ok) assert.fail(literal.error)
  assert.equal(literal.matches(task, today), false)
})
