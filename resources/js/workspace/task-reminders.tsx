import * as stylex from "@stylexjs/stylex"
import { useState, useSyncExternalStore } from "react"

import type { Task } from "@/workspace/domain"

import { Box } from "@/components/ui/box"
import { Button } from "@/components/ui/button"
import { HStack } from "@/components/ui/hstack"
import { useEventCallback } from "@/hooks/use-event-callback"

import { styles } from "./views.styles"

const storageKey = "todo-dismissed-reminders"

let now = Date.now()

function getTime() {
  return now
}

function subscribe(onChange: () => void) {
  function tick() {
    now = Date.now()
    onChange()
  }

  const timer = window.setInterval(tick, 15_000)

  window.addEventListener("focus", tick)
  tick()

  return () => {
    window.clearInterval(timer)
    window.removeEventListener("focus", tick)
  }
}

function readDismissals(key: string): Set<string> {
  try {
    return new Set(localStorage.getItem(key)?.split("\n"))
  } catch {
    return new Set()
  }
}

function reminderFor(task: Task) {
  const { due_date: date, due_time: time, reminder_minutes: lead } = task

  if (task.completed || !date || !time || lead == null) return

  const start = `${date}T${time}`
  const trigger = new Date(start).getTime() - lead * 60_000

  return { task, trigger, key: `${task.id}:${start}:${lead}` }
}

export function TaskReminders({
  scope,
  tasks,
  onEdit,
}: {
  scope: string
  tasks: Task[]
  onEdit: (task: Task) => void
}) {
  const time = useSyncExternalStore(subscribe, getTime)
  const key = `${storageKey}:${scope}`
  const [dismissed, setDismissed] = useState(() => readDismissals(key))

  const current = tasks
    .map(reminderFor)
    .find(
      (entry) => entry && entry.trigger <= time && !dismissed.has(entry.key),
    )

  const openReminder = useEventCallback(() => {
    if (current) onEdit(current.task)
  })

  const dismissReminder = useEventCallback(() => {
    if (current) dismiss(current.key)
  })

  if (!current) return null

  function dismiss(key: string) {
    const next = new Set(dismissed).add(key)

    setDismissed(next)

    try {
      localStorage.setItem(`${storageKey}:${scope}`, [...next].join("\n"))
    } catch {
      // Keep the dismissal in memory if the browser disables storage.
    }
  }

  return (
    <Box
      render={<section />}
      aria-label="Task reminder"
      xstyle={styles.reminder}
    >
      <HStack xstyle={styles.utilityRow}>
        <output {...stylex.props(styles.status, styles.utilityCopy)}>
          Reminder:{" "}
          <strong {...stylex.props(styles.utilityTitle, styles.reminderTitle)}>
            {current.task.title}
          </strong>
        </output>
        <HStack xstyle={styles.utilityActions}>
          <Button variant="outline" size="sm" onClick={openReminder}>
            Open task
          </Button>
          <Button variant="ghost" size="sm" onClick={dismissReminder}>
            Dismiss reminder
          </Button>
        </HStack>
      </HStack>
    </Box>
  )
}
