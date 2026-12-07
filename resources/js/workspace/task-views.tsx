import * as stylex from "@stylexjs/stylex"
import {
  CalendarDays,
  Check,
  ChevronLeft,
  ChevronRight,
  Ellipsis,
  ListTodo,
  Plus,
  Tag,
} from "lucide-react"
import { useRef, useState } from "react"

import { Box } from "@/components/ui/box"
import { Button } from "@/components/ui/button"
import { Calendar } from "@/components/ui/calendar"
import {
  Empty,
  EmptyContent,
  EmptyDescription,
  EmptyHeader,
  EmptyMedia,
} from "@/components/ui/empty"
import { Heading } from "@/components/ui/heading"
import {
  Popover,
  PopoverPopup,
  PopoverTitle,
  PopoverTrigger,
} from "@/components/ui/popover"
import { useBrowserReady } from "@/hooks/use-browser-ready"

import type { CalendarSchedulePatch } from "./calendar-timeline"
import type { CalendarPeriod } from "./navigation"

import {
  CalendarTimeline,
  isTimedCalendarTask,
  useCalendarTimeline,
} from "./calendar-timeline"
import {
  addDays,
  dateKey,
  dateLabel,
  formatDate,
  fromDateKey,
  type Assignee,
  type Label,
  type Project,
  type Task,
  type TaskDraft,
} from "./domain"
import { styles } from "./views.styles"

export interface Group {
  id: string | null
  name: string
  tasks: Task[]
  date?: string
}

export interface TaskActions {
  onEdit: (task: Task) => void
  onToggle: (task: Task) => void
  onAdd: (draft?: Partial<TaskDraft>) => void
}

export type TaskContent = TaskActions & {
  tasks: Task[]
  today: string
  projects: Project[]
  labels: Label[]
  assignees: Assignee[]
  busy: boolean
}

function priorityStyle(priority: number) {
  if (priority === 1) return styles.priority1

  if (priority === 2) return styles.priority2

  if (priority === 3) return styles.priority3

  return styles.normalPriority
}

export function TaskRow({
  task,
  childrenCount,
  today,
  projects,
  labels,
  assignees,
  busy,
  onToggle,
  onEdit,
}: Omit<TaskContent, "tasks" | "onAdd"> & {
  task: Task
  childrenCount: number
}) {
  const project = projects.find((candidate) => candidate.id === task.project_id)
  const assignee = assignees.find(({ userId }) => userId === task.assignee_id)

  return (
    <Box xstyle={styles.row}>
      <Button
        variant="outline"
        size="icon-xs"
        xstyle={[styles.check, priorityStyle(task.priority)]}
        data-priority={task.priority}
        aria-label={`${task.completed ? "Reopen" : "Complete"} ${task.title}`}
        disabled={busy}
        onClick={() => onToggle(task)}
      >
        <Check
          size={13}
          aria-hidden
          {...stylex.props(
            styles.checkIcon,
            task.completed && styles.checkIconVisible,
          )}
        />
      </Button>
      <Button
        variant="ghost"
        xstyle={styles.taskButton}
        onClick={() => onEdit(task)}
      >
        <Box
          render={<span />}
          xstyle={[styles.taskTitle, task.completed && styles.complete]}
        >
          {task.title}
        </Box>
        {task.description && (
          <Box render={<span />} xstyle={styles.description}>
            {task.description}
          </Box>
        )}
        <Box render={<span />} xstyle={styles.meta}>
          {assignee && (
            <Box render={<span />} xstyle={styles.metaItem}>
              Assigned to {assignee.name}
            </Box>
          )}
          {task.due_date && (
            <Box
              render={<span />}
              xstyle={[
                styles.metaItem,
                !task.completed && task.due_date < today && styles.overdue,
              ]}
            >
              <CalendarDays
                size={13}
                aria-hidden
                {...stylex.props(styles.metaIcon)}
              />{" "}
              {dateLabel(task.due_date, today)}
              {task.due_time && `, ${task.due_time.slice(0, 5)}`}
            </Box>
          )}
          {labels
            .filter((label) => task.labels.includes(label.id))
            .map((label) => (
              <Box render={<span />} key={label.id} xstyle={styles.metaItem}>
                <Tag
                  size={12}
                  aria-hidden
                  {...stylex.props(styles.metaIcon, styles.accent(label.color))}
                />{" "}
                {label.name}
              </Box>
            ))}
          {project && (
            <Box render={<span />} xstyle={styles.metaItem}>
              <i
                {...stylex.props(
                  styles.projectDot,
                  styles.projectColor(project.color),
                )}
              />{" "}
              {project.name}
            </Box>
          )}
          {childrenCount > 0 && (
            <Box render={<span />} xstyle={styles.metaItem}>
              {childrenCount} {childrenCount === 1 ? "subtask" : "subtasks"}
            </Box>
          )}
        </Box>
      </Button>
    </Box>
  )
}

export function TaskGroups({
  groups,
  content,
  board,
  onEditSection,
  showAdd,
}: {
  groups: Group[]
  content: TaskContent
  board: boolean
  showAdd: boolean
  onEditSection?: (id: string) => void
}) {
  return (
    <Box
      xstyle={board ? styles.board : styles.groups}
      data-layout={board ? "board" : "list"}
    >
      {groups.map((group) => {
        const sectionId = group.id

        return (
          <Box
            render={<section />}
            xstyle={[styles.group, board && styles.boardGroup]}
            key={group.date ?? group.id ?? "main"}
          >
            {group.name && (
              <Box xstyle={styles.groupHeader}>
                <Heading xstyle={styles.groupTitle}>
                  {group.name}{" "}
                  <Box render={<span />} xstyle={styles.groupCount}>
                    {group.tasks.length}
                  </Box>
                </Heading>
                {sectionId !== null && onEditSection && (
                  <Button
                    type="button"
                    variant="ghost"
                    size="icon-sm"
                    aria-label={`Edit ${group.name} section`}
                    onClick={() => onEditSection(sectionId)}
                  >
                    <Ellipsis size={16} aria-hidden />
                  </Button>
                )}
              </Box>
            )}
            {group.tasks.map((task) => (
              <TaskRow
                key={task.id}
                {...content}
                task={task}
                childrenCount={
                  content.tasks.filter((child) => child.parent_id === task.id)
                    .length
                }
              />
            ))}
            {showAdd && group.name !== "Overdue" && (
              <Button
                variant="ghost"
                size="sm"
                xstyle={styles.add}
                onClick={() => {
                  const draft: Partial<TaskDraft> = { section_id: group.id }

                  if (group.date) draft.due_date = group.date
                  content.onAdd(draft)
                }}
              >
                <Plus size={16} /> Add task
              </Button>
            )}
          </Box>
        )
      })}
    </Box>
  )
}

export function EmptyTasks({
  kind,
  onAdd,
}: {
  kind: "today" | "inbox" | "completed" | "other"
  onAdd?: () => void
}) {
  const words = {
    today: [
      "Your day is clear",
      "Add something you want to get done today, or plan ahead in Upcoming.",
    ],
    inbox: [
      "Your inbox is empty",
      "Capture a task here now. You can decide where it belongs later.",
    ],
    completed: [
      "No completed tasks yet",
      "Tasks show up here when you mark them complete.",
    ],
    other: ["No tasks here yet", "Add a task to get started."],
  }

  const [title, description] = words[kind]

  return (
    <Empty xstyle={styles.empty}>
      <EmptyHeader>
        <EmptyMedia variant="icon" xstyle={styles.emptyMedia} aria-hidden>
          <ListTodo size={18} />
        </EmptyMedia>
        <Heading xstyle={styles.viewTitle}>{title}</Heading>
        <EmptyDescription>{description}</EmptyDescription>
      </EmptyHeader>
      {onAdd && (
        <EmptyContent>
          <Button variant="outline" onClick={onAdd}>
            <Plus size={16} /> Add a task
          </Button>
        </EmptyContent>
      )}
    </Empty>
  )
}

export function CalendarTaskText({ task }: { task: Task }) {
  return (
    <Box render={<span />} xstyle={[styles.calendarText, styles.calendarLabel]}>
      {Boolean(task.due_time ?? task.duration_minutes) && (
        <Box
          render={<span />}
          xstyle={[styles.calendarTime, styles.calendarLabelTime]}
        >
          {task.due_time && `${task.due_time.slice(0, 5)} `}
          {task.duration_minutes ? `· ${task.duration_minutes} min ` : ""}
        </Box>
      )}
      <Box render={<span />} xstyle={styles.calendarLabelTitle}>
        {task.title}
      </Box>
    </Box>
  )
}

const calendarPeriods = [
  { key: "month", label: "Month", region: "Monthly calendar" },
  { key: "week", label: "Week", region: "Weekly calendar" },
  { key: "3 days", label: "3 days", region: "3-day calendar" },
] as const

interface CalendarViewProps {
  date: string
  onNavigate: (date: string, period: CalendarPeriod) => void
  period?: CalendarPeriod
  today: string
  tasks: Task[]
  onAdd: TaskActions["onAdd"]
  onEdit: TaskActions["onEdit"]
  onReschedule: (task: Task, patch: CalendarSchedulePatch) => void
  busy: boolean
}

export function CalendarView({
  date,
  onNavigate,
  period: requestedPeriod,
  today,
  tasks,
  onAdd,
  onEdit,
  onReschedule,
  busy,
}: CalendarViewProps) {
  const browserReady = useBrowserReady()

  const defaultPeriod =
    browserReady && globalThis.window.matchMedia("(max-width: 720px)").matches
      ? "3 days"
      : "month"

  const [datePickerOpen, setDatePickerOpen] = useState(false)
  const period = requestedPeriod ?? defaultPeriod
  const month = period === "month"
  const threeDays = period === "3 days"
  const columns = threeDays ? 3 : 7
  const anchor = fromDateKey(date)

  const first = month
    ? new Date(anchor.getFullYear(), anchor.getMonth(), 1)
    : anchor

  const offset = (first.getDay() + 6) % 7
  const start = threeDays ? anchor : addDays(first, -offset)

  const days = Array.from({ length: month ? 42 : columns }, (_, index) =>
    addDays(start, index),
  )

  const title = month
    ? formatDate(first, { month: "long", year: "numeric" })
    : new Intl.DateTimeFormat("en-US", {
        month: "short",
        day: "numeric",
        year: "numeric",
      })
        .formatRange(start, addDays(start, columns - 1))
        // Node and browsers can use different spaces in the same date range.
        .replaceAll(/[\u00A0\u2009\u202F]/g, " ")

  function step(delta: number) {
    const next = month
      ? new Date(first.getFullYear(), first.getMonth() + delta, 1)
      : addDays(anchor, delta * columns)

    onNavigate(dateKey(next), period)
  }

  return (
    <Box
      render={<section />}
      xstyle={styles.calendarFrame}
      aria-label={calendarPeriods.find(({ key }) => key === period)?.region}
    >
      <Box xstyle={styles.calendarBar}>
        <Heading aria-live="polite" xstyle={styles.viewTitle}>
          {title}
        </Heading>
        <Box xstyle={styles.calendarNav}>
          <Box
            xstyle={styles.periodSwitch}
            role="group"
            aria-label="Calendar period"
          >
            {calendarPeriods.map(({ key, label }) => (
              <Button
                key={key}
                variant={key === period ? "outline" : "ghost"}
                size="sm"
                aria-pressed={key === period}
                onClick={() => onNavigate(date, key)}
              >
                {label}
              </Button>
            ))}
          </Box>
          <Box xstyle={styles.calendarNav}>
            <Popover open={datePickerOpen} onOpenChange={setDatePickerOpen}>
              <PopoverTrigger
                render={<Button variant="ghost" size="icon-sm" />}
                aria-label="Jump to date"
              >
                <CalendarDays size={17} />
              </PopoverTrigger>
              <PopoverPopup align="end">
                <PopoverTitle>Jump to date</PopoverTitle>
                <Calendar
                  mode="single"
                  required
                  weekStartsOn={1}
                  defaultMonth={anchor}
                  selected={anchor}
                  onSelect={(day) => {
                    onNavigate(dateKey(day), period)
                    setDatePickerOpen(false)
                  }}
                />
              </PopoverPopup>
            </Popover>
            <Button
              variant="outline"
              size="sm"
              onClick={() => onNavigate(today, period)}
            >
              Today
            </Button>
            <Button
              variant="ghost"
              size="icon-sm"
              aria-label={`Previous ${period}`}
              onClick={() => step(-1)}
            >
              <ChevronLeft size={17} />
            </Button>
            <Button
              variant="ghost"
              size="icon-sm"
              aria-label={`Next ${period}`}
              onClick={() => step(1)}
            >
              <ChevronRight size={17} />
            </Button>
          </Box>
        </Box>
      </Box>
      <CalendarGrid
        days={days}
        period={period}
        firstMonth={first.getMonth()}
        today={today}
        tasks={tasks}
        onAdd={onAdd}
        onEdit={onEdit}
        onReschedule={onReschedule}
        busy={busy}
      />
    </Box>
  )
}

export function CalendarGrid({
  days,
  period,
  firstMonth,
  today,
  tasks,
  onAdd,
  onEdit,
  onReschedule,
  busy,
}: Pick<
  CalendarViewProps,
  "today" | "tasks" | "onAdd" | "onEdit" | "onReschedule" | "busy"
> & {
  days: Date[]
  period: CalendarPeriod
  firstMonth: number
}) {
  const draggedTask = useRef<Task | null>(null)
  const [dropDay, setDropDay] = useState<string>()

  const { preview, taskEvents } = useCalendarTimeline(
    busy,
    onReschedule,
    onEdit,
  )

  const month = period === "month"
  const threeDays = period === "3 days"
  const columns = threeDays ? 3 : 7

  return (
    <Box xstyle={styles.calendarScroll}>
      <Box
        xstyle={[styles.calendarGrid, threeDays && styles.calendarShortGrid]}
        data-calendar-time-grid={month ? undefined : ""}
      >
        {days.slice(0, columns).map((date) => (
          <Box xstyle={styles.calendarWeekday} key={dateKey(date)}>
            {formatDate(date, { weekday: "short" })}
          </Box>
        ))}
        {days.map((date, index) => {
          const key = dateKey(date)

          const dayTasks = tasks
            .filter((task) => task.due_date === key)
            .sort((a, b) => (a.due_time ?? "").localeCompare(b.due_time ?? ""))

          return (
            <Box
              render={<section />}
              xstyle={[
                styles.calendarDay,
                !month && styles.calendarRangeDay,
                month && date.getMonth() !== firstMonth && styles.outsideMonth,
                dropDay === key && styles.dropDay,
              ]}
              key={key}
              aria-label={formatDate(date, { dateStyle: "full" })}
              data-outside={month && date.getMonth() !== firstMonth}
              data-calendar-day={key}
              onDragOver={(event) => {
                if (
                  busy ||
                  !draggedTask.current ||
                  draggedTask.current.due_date === key
                )
                  return
                event.preventDefault()
                event.dataTransfer.dropEffect = "move"

                if (dropDay !== key) setDropDay(key)
              }}
              onDragLeave={(event) => {
                if (
                  event.relatedTarget instanceof Node &&
                  event.currentTarget.contains(event.relatedTarget)
                )
                  return
                setDropDay((day) => (day === key ? undefined : day))
              }}
              onDrop={(event) => {
                const task = draggedTask.current

                if (!task) return
                event.preventDefault()
                draggedTask.current = null
                setDropDay(undefined)

                if (!busy && task.due_date !== key)
                  onReschedule(task, { due_date: key })
              }}
            >
              <Box xstyle={!month && styles.calendarShelf}>
                <Box xstyle={styles.dayHeader}>
                  <time
                    {...stylex.props(
                      styles.dayNumber,
                      key === today && styles.todayNumber,
                    )}
                    dateTime={key}
                    aria-current={key === today ? "date" : undefined}
                  >
                    {date.getDate()}
                  </time>
                  <Button
                    type="button"
                    variant="ghost"
                    size="icon-xs"
                    xstyle={styles.dayAdd}
                    aria-label={`Add task on ${key}`}
                    onClick={() => onAdd({ due_date: key })}
                  >
                    <Plus size={13} />
                  </Button>
                </Box>
                {dayTasks
                  .filter((task) => month || !isTimedCalendarTask(task))
                  .map((task) => (
                    <Button
                      key={task.id}
                      variant="secondary"
                      size="xs"
                      xstyle={[
                        styles.calendarTask,
                        priorityStyle(task.priority),
                      ]}
                      data-priority={task.priority}
                      draggable={!busy}
                      onDragStart={(event) => {
                        draggedTask.current = task
                        event.dataTransfer.effectAllowed = "move"
                        event.dataTransfer.setData(
                          "application/x-todo-task",
                          String(task.id),
                        )
                      }}
                      onDragEnd={() => {
                        draggedTask.current = null
                        setDropDay(undefined)
                      }}
                      onClick={() => onEdit(task)}
                    >
                      <CalendarTaskText task={task} />
                    </Button>
                  ))}
              </Box>
              {!month && (
                <CalendarTimeline
                  day={key}
                  showHours={index === 0}
                  tasks={dayTasks.filter(isTimedCalendarTask)}
                  preview={preview}
                  renderTask={(task) => (
                    <Button
                      variant="secondary"
                      size="xs"
                      xstyle={[
                        styles.calendarTask,
                        styles.timelineTask,
                        priorityStyle(task.priority),
                      ]}
                      data-priority={task.priority}
                      {...taskEvents(task)}
                    >
                      <CalendarTaskText task={task} />
                      <Box
                        render={<span />}
                        xstyle={styles.timelineGrip}
                        data-calendar-resize=""
                        aria-hidden="true"
                        title="Drag to resize"
                      />
                    </Button>
                  )}
                />
              )}
            </Box>
          )
        })}
      </Box>
    </Box>
  )
}
