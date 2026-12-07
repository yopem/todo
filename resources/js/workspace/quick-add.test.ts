import assert from "node:assert/strict"
import { test } from "node:test"

import type { TaskDraft, WorkspaceData } from "./domain"

import { reviewQuickAdd } from "./quick-add"

const now = new Date(2026, 0, 31, 23, 45)

const draft: TaskDraft = {
  title: "",
  description: null,
  due_date: null,
  due_time: null,
  duration_minutes: null,
  reminder_minutes: null,
  recurrence: null,
  project_id: null,
  section_id: null,
  parent_id: null,
  priority: 4,
  completed: false,
  status: "active",
  labels: [],
}

const data: Pick<WorkspaceData, "projects" | "labels"> = {
  projects: [
    { id: "road", name: "Road Map", status: "active", color: "" },
    { id: "work", name: "Work", status: "active", color: "" },
    { id: "old", name: "Old", status: "in_trash", color: "" },
  ],
  labels: [
    { id: "next", name: "Next Up", status: "active", color: "" },
    { id: "phone", name: "Phone", status: "active", color: "" },
    { id: "dup1", name: "Duplicate", status: "active", color: "" },
    { id: "dup2", name: "DUPLICATE", status: "active", color: "" },
  ],
}

await test("reviews a combined line and preserves unrelated form values", () => {
  const current: TaskDraft = {
    ...draft,
    title:
      'Call  Sam! tomorrow at 3:05 PM every week P1 #"road map" @Phone @"Next Up"',
    project_id: "work",
    section_id: "section",
    labels: ["phone"],
    description: "Ask about launch",
  }

  assert.deepEqual(reviewQuickAdd(current, data, now), {
    draft: {
      ...current,
      title: "Call  Sam!",
      due_date: "2026-02-01",
      due_time: "15:05",
      recurrence: "weekly",
      priority: 1,
      project_id: "road",
      section_id: null,
      labels: ["phone", "next"],
    },
  })
})

await test("reviews local dates, times, and the supported repeats", () => {
  const cases: [string, string, string | null, TaskDraft["recurrence"]][] = [
    ["Plan today at 12am every day", "2026-01-31", "00:00", "daily"],
    ["Plan on Monday at 12 pm monthly", "2026-02-02", "12:00", "monthly"],
    ["Plan Saturday at 0:05", "2026-01-31", "00:05", null],
    ["Plan at 23:59", "2026-01-31", "23:59", null],
    ["Plan every month", "2026-01-31", null, "monthly"],
  ]

  for (const [title, due_date, due_time, recurrence] of cases) {
    assert.ok(title)
    assert.deepEqual(reviewQuickAdd({ ...draft, title }, data, now), {
      draft: { ...draft, title: "Plan", due_date, due_time, recurrence },
    })
  }
})

await test("uses the selected date and section unless Quick Add changes them", () => {
  const current = {
    ...draft,
    title: "Plan at 8am #WORK p4",
    due_date: "2026-02-20",
    project_id: "work",
    section_id: "section",
  }

  assert.deepEqual(reviewQuickAdd(current, data, now), {
    draft: { ...current, title: "Plan", due_time: "08:00" },
  })
})

await test("leaves the full line available when it cannot safely fill fields", () => {
  const cases = [
    "Read the report",
    "Plan today tomorrow",
    "Plan p1 p2",
    "Plan p5",
    "Plan at 9",
    "Plan at 13pm",
    "Plan at 22:72 tomorrow",
    "Plan at 9am at 3pm",
    'Plan #Work #"Road Map"',
    "Plan #Missing tomorrow",
    "Plan #Old",
    "Plan @Duplicate",
    'Plan #"Road Map tomorrow',
    'Plan #"Road Map"work tomorrow',
    "Plan daily every week",
    "Plan every other Monday",
    "Plan every 2 weeks",
    "Plan next Monday",
    "tomorrow p1",
    "Plan",
  ]

  for (const title of cases) {
    const current = Object.freeze({ ...draft, title })
    assert.ok("message" in reviewQuickAdd(current, data, now), title)
    assert.equal(current.title, title)
  }
})

await test("keeps ordinary words before the supported suffix", () => {
  const title = "Call Taylor at the office about #404"
  const current = { ...draft, title: `${title} before lunch tomorrow` }
  assert.deepEqual(reviewQuickAdd(current, data, now), {
    draft: {
      ...current,
      title: `${title} before lunch`,
      due_date: "2026-02-01",
    },
  })
})

await test("does not set projects or repeats for subtasks", () => {
  for (const title of ["Plan #Work", "Plan daily"]) {
    assert.ok(
      "message" in
        reviewQuickAdd({ ...draft, title, parent_id: "parent" }, data, now),
    )
  }
})
