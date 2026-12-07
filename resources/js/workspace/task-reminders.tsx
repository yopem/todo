import * as stylex from "@stylexjs/stylex"
import { useState, useSyncExternalStore } from "react"

import { Box } from "@/components/ui/box"
import { Button } from "@/components/ui/button"
import { HStack } from "@/components/ui/hstack"
import { Text } from "@/components/ui/text"
import { reminderOffsetLabel, type Task } from "@/workspace/domain"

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

function activeReminder(tasks: Task[], time: number, dismissed: Set<string>) {
  for (const task of tasks) {
    const {
      due_date: date,
      due_time: startTime,
      reminder_offsets: offsets,
    } = task

    if (task.completed || !date || !startTime || offsets.length === 0) continue

    const start = `${date}T${startTime}`
    const startMs = new Date(start).getTime()

    for (const offset of offsets) {
      const key = `${task.id}:${start}:${offset}`

      if (startMs - offset * 60_000 <= time && !dismissed.has(key)) {
        return { task, offset, key }
      }
    }
  }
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

  const current = activeReminder(tasks, time, dismissed)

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
        <Text
          role="status"
          tone="muted"
          size="small"
          xstyle={styles.utilityCopy}
        >
          Reminder:{" "}
          <strong {...stylex.props(styles.utilityTitle, styles.reminderTitle)}>
            {current.task.title}
          </strong>{" "}
          · {reminderOffsetLabel(current.offset)}
        </Text>
        <HStack xstyle={styles.utilityActions}>
          <Button
            variant="outline"
            size="sm"
            onClick={() => onEdit(current.task)}
          >
            Open task
          </Button>
          <Button
            variant="ghost"
            size="sm"
            onClick={() => dismiss(current.key)}
          >
            Dismiss reminder
          </Button>
        </HStack>
      </HStack>
    </Box>
  )
}
