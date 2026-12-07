import assert from "node:assert/strict"
import { test } from "node:test"

import type { Task, WorkspaceData } from "./domain"

import { parseTaskDisplay, taskDisplayKey, taskGroups } from "./task-display"

const today = "2026-12-05"

const yesterday = "2026-12-04"

const tomorrow = "2026-12-06"

function task(id: string, fields: Partial<Task> = {}): Task {
  return {
    id,
    status: "active",
    project_id: null,
    section_id: null,
    parent_id: null,
    title: id,
    description: null,
    due_date: null,
    due_time: null,
    duration_minutes: null,
    reminder_minutes: null,
    recurrence: null,
    priority: 4,
    completed: false,
    labels: [],
    ...fields,
  }
}

const data: WorkspaceData = {
  projects: [
    { id: "a", name: "Alpha", status: "active", color: "" },
    { id: "b", name: "Beta", status: "active", color: "" },
    { id: "c", name: "Beta", status: "active", color: "" },
  ],
  sections: [
    { id: "plan", name: "Plan", project_id: "a", status: "active" },
    { id: "empty", name: "Empty", project_id: "a", status: "active" },
  ],
  labels: [],
  tasks: [
    task("no-date", { project_id: "a" }),
    task("today-b", { project_id: "b", due_date: today, priority: 2 }),
    task("inbox", { due_date: today, priority: 1 }),
    task("child", {
      project_id: "a",
      parent_id: "late",
      due_date: yesterday,
      priority: 1,
    }),
    task("late", {
      project_id: "a",
      section_id: "plan",
      due_date: yesterday,
      priority: 3,
    }),
    task("today-c", { project_id: "c", due_date: today, priority: 2 }),
    task("future", {
      project_id: "a",
      section_id: "plan",
      due_date: tomorrow,
      priority: 1,
    }),
    task("done", {
      project_id: "a",
      due_date: today,
      priority: 2,
      completed: true,
    }),
  ],
}

function groupRows(groups: ReturnType<typeof taskGroups>) {
  return groups.map(({ name, tasks }) => [name, tasks.map(({ id }) => id)])
}

await test("default Today, Upcoming and Project groups keep their membership and order", () => {
  assert.deepEqual(groupRows(taskGroups(data, "today", null, today)), [
    ["Overdue", ["late"]],
    ["Due today", ["today-b", "inbox", "today-c"]],
  ])
  assert.deepEqual(groupRows(taskGroups(data, "upcoming", null, today)), [
    ["Today", ["today-b", "inbox", "today-c"]],
    ["Tomorrow", ["future"]],
  ])
  assert.deepEqual(groupRows(taskGroups(data, "project:a", "a", today)), [
    ["No section", ["no-date"]],
    ["Plan", ["late", "future"]],
    ["Empty", []],
  ])
  assert.deepEqual(
    groupRows(taskGroups({ ...data, tasks: [] }, "upcoming", null, today)),
    [["Today", []]],
  )
})

await test("sort is stable within default groups and does not mutate tasks", () => {
  const original = structuredClone(data)

  const priority = taskGroups(data, "today", null, today, undefined, {
    sort: "priority",
    group: "default",
  })

  assert.deepEqual(groupRows(priority), [
    ["Overdue", ["late"]],
    ["Due today", ["inbox", "today-b", "today-c"]],
  ])

  const project = taskGroups(data, "today", null, today, undefined, {
    sort: "project",
    group: "default",
  })

  assert.deepEqual(groupRows(project), [
    ["Overdue", ["late"]],
    ["Due today", ["today-b", "today-c", "inbox"]],
  ])
  assert.deepEqual(data, original)
})

await test("alternate groups keep each visible row once and allow an independent sort", () => {
  const groups = taskGroups(data, "today", null, today, undefined, {
    sort: "default",
    group: "project",
  })

  assert.deepEqual(groupRows(groups), [
    ["Alpha", ["late"]],
    ["Beta", ["today-b"]],
    ["Beta", ["today-c"]],
    ["Inbox", ["inbox"]],
  ])
  assert.equal(new Set(groups.map(({ key }) => key)).size, 4)

  const dates = taskGroups(data, "today", null, today, undefined, {
    sort: "priority",
    group: "date",
  })

  assert.deepEqual(groupRows(dates), [
    ["Dec 4", ["late"]],
    ["Today", ["inbox", "today-b", "today-c"]],
  ])

  const project = taskGroups(data, "project:a", "a", today, undefined, {
    sort: "date",
    group: "priority",
  })

  assert.deepEqual(groupRows(project), [
    ["Priority 1", ["future"]],
    ["Priority 3", ["late"]],
    ["Priority 4", ["no-date"]],
  ])
})

await test("dates sort earliest first with undated tasks last", () => {
  const sort = taskGroups(data, "project:a", "a", today, undefined, {
    sort: "date",
    group: "default",
  })

  assert.deepEqual(groupRows(sort), [
    ["No section", ["no-date"]],
    ["Plan", ["late", "future"]],
    ["Empty", []],
  ])

  const filter = {
    id: "filter:alpha",
    name: "Open tasks",
    query: "is:open",
  } as const

  const dateSort = taskGroups(data, filter.id, null, today, filter, {
    sort: "date",
    group: "default",
  })

  assert.deepEqual(
    dateSort.flatMap(({ tasks }) => tasks.map(({ id }) => id)),
    ["late", "today-b", "inbox", "today-c", "future", "no-date"],
  )

  const groups = taskGroups(data, "project:a", "a", today, undefined, {
    sort: "default",
    group: "date",
  })

  assert.deepEqual(groupRows(groups), [
    ["Dec 4", ["late"]],
    ["Tomorrow", ["future"]],
    ["No due date", ["no-date"]],
  ])
})

await test("Completed and saved filters preserve membership, including a matching child alone", () => {
  const completed = taskGroups(data, "completed", null, today, undefined, {
    sort: "default",
    group: "priority",
  })

  assert.deepEqual(groupRows(completed), [["Priority 2", ["done"]]])

  const filter = {
    id: "filter:urgent",
    name: "Urgent",
    query: "priority:p1",
  } as const

  const groups = taskGroups(data, filter.id, null, today, filter, {
    sort: "date",
    group: "project",
  })

  assert.deepEqual(groupRows(groups), [
    ["Alpha", ["child", "future"]],
    ["Inbox", ["inbox"]],
  ])
})

await test("stored preferences are scoped and reject unknown or inapplicable choices", () => {
  const keys = [
    taskDisplayKey("account:workspace", "project:a"),
    taskDisplayKey("account:workspace", "project:b"),
    taskDisplayKey("account:other", "project:a"),
    taskDisplayKey("other:workspace", "project:a"),
    taskDisplayKey("account:workspace", "today"),
  ]

  assert.equal(new Set(keys).size, keys.length)
  assert.deepEqual(parseTaskDisplay("today", "priority,project"), {
    sort: "priority",
    group: "project",
  })
  assert.deepEqual(parseTaskDisplay("today", null), {
    sort: "default",
    group: "default",
  })
  assert.deepEqual(parseTaskDisplay("project:a", "unknown,project"), {
    sort: "default",
    group: "default",
  })
  assert.deepEqual(parseTaskDisplay("undated", "date,priority"), {
    sort: "default",
    group: "priority",
  })
})
