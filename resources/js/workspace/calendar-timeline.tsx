import type { PointerEvent, ReactNode } from "react"

import * as stylex from "@stylexjs/stylex"
import { useRef, useState } from "react"

import { Box } from "@/components/ui/box"

import type { Task } from "./domain"

import { styles } from "./views.styles"

const dayMinutes = 1440

const defaultDuration = 30

const minBlockHeight = 22

const snapMinutes = 15

const hours = Array.from({ length: 8 }, (_, index) => index * 180)

export type CalendarSchedulePatch = Partial<
  Pick<Task, "due_date" | "due_time" | "duration_minutes">
>

export type TimedCalendarTask = Task & { due_date: string; due_time: string }

export function isTimedCalendarTask(task: Task): task is TimedCalendarTask {
  return task.due_date !== null && task.due_time !== null
}

function startMinutes(time: string) {
  return Number(time.slice(0, 2)) * 60 + Number(time.slice(3, 5))
}

function clock(minutes: number) {
  const hour = String(Math.floor(minutes / 60)).padStart(2, "0")
  const minute = String(minutes % 60).padStart(2, "0")

  return `${hour}:${minute}`
}

function blockHeight(start: number, duration: number) {
  return Math.max(minBlockHeight, Math.min(dayMinutes - start, duration))
}

interface Placement {
  task: TimedCalendarTask
  start: number
  height: number
  column: number
}

function placeTasks(tasks: TimedCalendarTask[]) {
  const groups: { blocks: Placement[]; columns: number }[] = []
  let ends: number[] = []
  let blocks: Placement[] = []

  for (const task of tasks) {
    const start = startMinutes(task.due_time)
    const height = blockHeight(start, task.duration_minutes ?? defaultDuration)

    if (ends.length > 0 && ends.every((end) => end <= start)) {
      groups.push({ blocks, columns: ends.length })
      blocks = []
      ends = []
    }

    const freeColumn = ends.findIndex((end) => end <= start)
    const column = freeColumn < 0 ? ends.length : freeColumn
    ends[column] = start + height
    blocks.push({ task, start, height, column })
  }

  if (ends.length > 0) groups.push({ blocks, columns: ends.length })

  return groups
}

interface Preview {
  task: TimedCalendarTask
  day: string
  start: number
  duration: number | null
}

interface Gesture {
  task: TimedCalendarTask
  pointer: number
  x: number
  y: number
  offset: number
  timeline: HTMLElement
  resize: boolean
}

function timelineTarget(
  gesture: Gesture,
  event: PointerEvent<HTMLButtonElement>,
) {
  const { task, timeline } = gesture
  const grid = timeline.closest("[data-calendar-time-grid]")

  const hit = timeline.ownerDocument.elementFromPoint(
    event.clientX,
    event.clientY,
  )

  const day = hit?.closest<HTMLElement>("[data-calendar-day]")
  const key = day?.dataset.calendarDay

  if (!key || !grid?.contains(day ?? null)) return

  const start = startMinutes(task.due_time)
  const cursor = event.clientY - timeline.getBoundingClientRect().top

  const delta =
    Math.round((cursor - gesture.offset) / snapMinutes) * snapMinutes

  const duration = task.duration_minutes ?? defaultDuration

  if (gesture.resize) {
    return {
      task,
      day: task.due_date,
      start,
      duration:
        delta === 0
          ? task.duration_minutes
          : Math.max(1, Math.min(dayMinutes, duration + delta)),
    }
  }

  return {
    task,
    day: key,
    start: hit?.closest("[data-calendar-timeline]")
      ? Math.max(0, Math.min(dayMinutes - 1, start + delta))
      : start,
    duration: task.duration_minutes,
  }
}

export function useCalendarTimeline(
  busy: boolean,
  onReschedule: (task: Task, patch: CalendarSchedulePatch) => void,
  onEdit: (task: Task) => void,
) {
  const gesture = useRef<Gesture | null>(null)
  const suppressClick = useRef(false)
  const [preview, setPreview] = useState<Preview>()

  function cancel() {
    gesture.current = null
    setPreview(undefined)
  }

  function target(event: PointerEvent<HTMLButtonElement>) {
    const active = gesture.current

    if (!active || active.pointer !== event.pointerId || busy) return

    if (
      !suppressClick.current &&
      Math.hypot(event.clientX - active.x, event.clientY - active.y) < 5
    )
      return
    suppressClick.current = true

    return timelineTarget(active, event)
  }

  function taskEvents(
    task: TimedCalendarTask,
  ): Pick<
    React.ComponentProps<"button">,
    | "onPointerDown"
    | "onPointerMove"
    | "onPointerUp"
    | "onPointerCancel"
    | "onLostPointerCapture"
    | "onKeyDown"
    | "onClick"
  > {
    return {
      onPointerDown(event) {
        if (!event.isPrimary || event.button !== 0) return
        suppressClick.current = false

        if (busy || event.pointerType === "touch") return

        const timeline = event.currentTarget.closest<HTMLElement>(
          "[data-calendar-timeline]",
        )

        if (!timeline) return

        gesture.current = {
          task,
          pointer: event.pointerId,
          x: event.clientX,
          y: event.clientY,
          offset: event.clientY - timeline.getBoundingClientRect().top,
          timeline,
          resize:
            event.target instanceof Element &&
            Boolean(event.target.closest("[data-calendar-resize]")),
        }
        event.currentTarget.setPointerCapture(event.pointerId)
      },
      onPointerMove(event) {
        if (gesture.current?.pointer !== event.pointerId) return
        const next = target(event)
        setPreview((previous) =>
          previous?.day === next?.day &&
          previous?.start === next?.start &&
          previous?.duration === next?.duration
            ? previous
            : next,
        )
      },
      onPointerUp(event) {
        if (gesture.current?.pointer !== event.pointerId) return
        const next = target(event)
        cancel()

        if (!next) return

        const patch: CalendarSchedulePatch = {}

        if (next.day !== task.due_date) patch.due_date = next.day

        if (next.start !== startMinutes(task.due_time))
          patch.due_time = clock(next.start)

        if (next.duration !== task.duration_minutes)
          patch.duration_minutes = next.duration

        if (Object.keys(patch).length > 0) onReschedule(task, patch)
      },
      onPointerCancel(event) {
        if (gesture.current?.pointer === event.pointerId) cancel()
      },
      onLostPointerCapture(event) {
        if (gesture.current?.pointer === event.pointerId) cancel()
      },
      onKeyDown(event) {
        if (event.key !== "Escape" || !gesture.current) return
        suppressClick.current = true
        cancel()
      },
      onClick(event) {
        if (event.detail === 0 || !suppressClick.current) onEdit(task)
        suppressClick.current = false
      },
    }
  }

  return { preview, taskEvents }
}

export function CalendarTimeline({
  day,
  showHours,
  tasks,
  preview,
  renderTask,
  taskEvents,
}: {
  day: string
  showHours: boolean
  tasks: Task[]
  preview?: Preview
  taskEvents: ReturnType<typeof useCalendarTimeline>["taskEvents"]
  renderTask: (
    task: TimedCalendarTask,
    events: ReturnType<typeof useCalendarTimeline>["taskEvents"],
  ) => ReactNode
}) {
  return (
    <Box xstyle={styles.timeline} data-calendar-timeline="">
      {showHours &&
        hours.map((minute) => (
          <Box
            key={minute}
            render={
              <span
                {...stylex.props(
                  styles.timelineHour,
                  styles.timelineTop(`${minute}px`),
                )}
              />
            }
            aria-hidden="true"
          >
            {clock(minute)}
          </Box>
        ))}
      <Box
        render={
          <div
            {...stylex.props(
              styles.timelineLane,
              showHours && styles.timelineLaneWithHours,
            )}
          />
        }
      >
        {placeTasks(tasks.filter(isTimedCalendarTask)).flatMap(
          ({ blocks, columns }) =>
            blocks.map(({ task, start, height, column }) => (
              <Box
                key={task.id}
                render={
                  <div
                    {...stylex.props(
                      styles.timelineBlock,
                      styles.timelinePlacement(
                        `${start}px`,
                        `${height}px`,
                        `${(column * 100) / columns}%`,
                        `${100 / columns}%`,
                      ),
                      preview?.task.id === task.id && styles.timelineMoving,
                    )}
                  />
                }
              >
                {renderTask(task, taskEvents)}
              </Box>
            )),
        )}
        {preview?.day === day && (
          <Box
            render={
              <div
                {...stylex.props(
                  styles.timelineBlock,
                  styles.timelinePlacement(
                    `${preview.start}px`,
                    `${blockHeight(preview.start, preview.duration ?? defaultDuration)}px`,
                    "0%",
                    "100%",
                  ),
                  styles.timelinePreview,
                )}
              />
            }
            data-calendar-preview=""
            aria-hidden="true"
          >
            <Box render={<span />} xstyle={styles.calendarText}>
              <Box render={<span />} xstyle={styles.calendarTime}>
                {clock(preview.start)}
                {preview.duration !== null && ` · ${preview.duration} min`}{" "}
              </Box>
              {preview.task.title}
            </Box>
          </Box>
        )}
      </Box>
    </Box>
  )
}
