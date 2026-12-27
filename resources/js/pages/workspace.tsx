import type { MouseEvent } from "react"

import { Head, router, usePage } from "@inertiajs/react"
import * as stylex from "@stylexjs/stylex"
import {
  CalendarDaysIcon,
  CheckCircle2Icon,
  ChevronRightIcon,
  Columns3Icon,
  EllipsisIcon,
  HashIcon,
  ListIcon,
  PanelLeftCloseIcon,
  PanelLeftOpenIcon,
  PencilIcon,
  PlusIcon,
} from "lucide-react"
import { useRef, useState, useSyncExternalStore, type RefObject } from "react"
import { flushSync } from "react-dom"

import { Badge } from "@/components/ui/badge"
import { Box } from "@/components/ui/box"
import { Button } from "@/components/ui/button"
import { Container } from "@/components/ui/container"
import { Heading } from "@/components/ui/heading"
import { HStack } from "@/components/ui/hstack"
import { Text } from "@/components/ui/text"
import { useBrowserReady } from "@/hooks/use-browser-ready"
import { useEventCallback } from "@/hooks/use-event-callback"
import { trackEvent } from "@/lib/analytics"
import { styles } from "@/workspace/app.styles"
import {
  addDays,
  dateKey,
  dateLabel,
  formatDate,
  fromDateKey,
  makeDraft,
  matchesView,
  viewId,
  type Layout,
  type Task,
  type TaskDraft,
  type View,
  type WorkspaceData,
} from "@/workspace/domain"
import {
  NameEditor,
  SearchDialog,
  TaskEditor,
  type EntryEditor,
} from "@/workspace/editors"
import {
  rememberLayout,
  workspaceHref,
  workspaceLocation,
  type CalendarPeriod,
} from "@/workspace/navigation"
import { ResourceLifecycle } from "@/workspace/resource-lifecycle"
import { SavedFilterEditor } from "@/workspace/saved-filter-editor"
import {
  readSavedFilters,
  storeSavedFilters,
  type SavedFilter,
} from "@/workspace/saved-filter-store"
import { compileSavedFilter } from "@/workspace/saved-filters"
import { Sidebar } from "@/workspace/sidebar"
import { TaskReminders } from "@/workspace/task-reminders"
import {
  EmptyTasks,
  CalendarView,
  TaskGroups,
  type Group,
  type TaskContent,
} from "@/workspace/task-views"
import { UserMenu } from "@/workspace/user-menu"
import { WorkspaceMembers, type Member } from "@/workspace/workspace-members"

const mobileNavigation = "(max-width: 720px)"

const emptyFilters: SavedFilter[] = []

let previousWorkspacePath: string | undefined

function focusWorkspaceHeading(heading: HTMLHeadingElement, url: string) {
  const path = new URL(url, window.location.origin).pathname

  const changed =
    previousWorkspacePath !== undefined && previousWorkspacePath !== path

  previousWorkspacePath = path

  if (changed) heading.focus()
}

function subscribeToMobileNavigation(onChange: () => void) {
  const media = matchMedia(mobileNavigation)
  media.addEventListener("change", onChange)

  return () => media.removeEventListener("change", onChange)
}

function hasMobileNavigation() {
  return matchMedia(mobileNavigation).matches
}

function hasServerMobileNavigation() {
  return false
}

const names: Partial<Record<View, string>> = {
  today: "Today",
  inbox: "Inbox",
  upcoming: "Upcoming",
  completed: "Completed",
  drafts: "Drafts",
  trash: "Trash",
  priority: "Priority 1",
  undated: "No date",
}

const subtitles: Partial<Record<View, string>> = {
  inbox: "A place to capture tasks before you organize them.",
  upcoming: "See what is scheduled and make time for what comes next.",
  completed: "Review what you finished or reopen a task.",
  drafts: "Edit drafts and set them to Active when ready.",
  trash: "Restore items or delete them permanently.",
  priority: "Tasks with your highest priority.",
  undated: "Tasks that do not have a date yet.",
}

const layouts = [
  { value: "list", name: "List", icon: ListIcon },
  { value: "board", name: "Board", icon: Columns3Icon },
  { value: "calendar", name: "Calendar", icon: CalendarDaysIcon },
] as const

function taskGroups(
  data: WorkspaceData,
  view: View,
  projectId: string | null,
  today: string,
  filter?: SavedFilter,
): Group[] {
  const query = filter && compileSavedFilter(filter.query)

  const visible = data.tasks.filter((task) =>
    query
      ? query.ok && query.matches(task, today)
      : matchesView(task, view, today),
  )

  const tasks = visible.filter(
    (task) =>
      task.parent_id === null ||
      !visible.some((parent) => parent.id === task.parent_id),
  )

  if (projectId !== null) {
    return [
      {
        id: null,
        name: "No section",
        tasks: tasks.filter((task) => task.section_id === null),
      },
      ...data.sections
        .filter((section) => section.project_id === projectId)
        .map((section) => ({
          id: section.id,
          name: section.name,
          status: section.status,
          tasks: tasks.filter((task) => task.section_id === section.id),
        })),
    ]
  }

  if (view === "upcoming") {
    const dates = [
      ...new Set([
        today,
        ...tasks.flatMap((task) => (task.due_date ? [task.due_date] : [])),
      ]),
    ].sort()

    return dates.map((date) => ({
      id: null,
      date,
      name: dateLabel(date, today),
      tasks: tasks.filter((task) => task.due_date === date),
    }))
  }

  if (
    view === "today" &&
    tasks.some((task) => task.due_date && task.due_date < today)
  ) {
    return [
      {
        id: null,
        name: "Overdue",
        tasks: tasks.filter((task) => task.due_date !== today),
      },
      {
        id: null,
        date: today,
        name: "Due today",
        tasks: tasks.filter((task) => task.due_date === today),
      },
    ]
  }

  return [{ id: null, name: "", tasks }]
}

export function WeekPreview({
  today,
  data,
  onDay,
}: {
  today: string
  data: WorkspaceData
  onDay: (key: string) => void
}) {
  const first = fromDateKey(today)
  const days = Array.from({ length: 7 }, (_, index) => addDays(first, index))

  const next = data.tasks
    .filter((task) => !task.completed && task.due_date && task.due_date > today)
    .sort((a, b) => (a.due_date ?? "").localeCompare(b.due_date ?? ""))[0]

  const openDate = useEventCallback((event: MouseEvent<HTMLButtonElement>) => {
    const { value } = event.currentTarget
    onDay(value)
  })

  const openNext = useEventCallback(() => onDay(next?.due_date ?? today))

  return (
    <Box render={<aside />} xstyle={styles.week} aria-label="Week at a glance">
      <Box xstyle={styles.weekHeader}>
        <CalendarDaysIcon size={17} />
        <Heading xstyle={styles.weekTitle}>Week at a glance</Heading>
      </Box>
      <Box xstyle={styles.weekDays}>
        {days.map((date) => {
          const key = dateKey(date)

          const hasTasks = data.tasks.some(
            (task) => !task.completed && task.due_date === key,
          )

          return (
            <Button
              type="button"
              key={key}
              aria-label={`Open calendar for ${formatDate(date, { dateStyle: "full" })}${hasTasks ? ", tasks scheduled" : ""}`}
              variant={key === today ? "secondary" : "ghost"}
              size="sm"
              xstyle={styles.weekDay}
              aria-current={key === today ? "date" : undefined}
              value={key}
              onClick={openDate}
            >
              <Box render={<span />}>
                {formatDate(date, { weekday: "short" })}
              </Box>
              <strong {...stylex.props(styles.weekDate)}>
                {date.getDate()}
              </strong>
              <i
                {...stylex.props(
                  styles.weekDot,
                  hasTasks && styles.scheduledDot,
                )}
              />
            </Button>
          )
        })}
      </Box>
      <Box xstyle={styles.weekFooter}>
        <Box render={<span />}>
          {next?.due_date
            ? `Next task: ${dateLabel(next.due_date, today)}`
            : "Nothing scheduled after today"}
        </Box>
        <Button
          variant="ghost"
          size="icon"
          aria-label="Open Upcoming calendar"
          onClick={openNext}
        >
          <ChevronRightIcon size={17} />
        </Button>
      </Box>
    </Box>
  )
}

interface WorkspaceProps extends WorkspaceData {
  activeTaskIds: string[]
  accountId: string | null
  accountName: string | null
  accountEmail: string | null
  workspaceId: string
  workspaceName: string
  role: "owner" | "member"
  members: Member[]
}

export function Workspace(data: WorkspaceProps) {
  return (
    <WorkspaceContent
      key={`${data.accountId}:${data.workspaceId}`}
      data={data}
    />
  )
}

function activeWorkspaceData(all: WorkspaceProps) {
  const projectIds = new Set(
    all.projects
      .filter(({ status }) => status === "active")
      .map(({ id }) => id),
  )

  const activeTaskIds = new Set(all.activeTaskIds)

  return {
    ...all,
    projects: all.projects.filter(({ id }) => projectIds.has(id)),
    sections: all.sections.filter(
      ({ status, project_id }) =>
        status === "active" && projectIds.has(project_id),
    ),
    labels: all.labels.filter(({ status }) => status === "active"),
    tasks: all.tasks.filter(({ id }) => activeTaskIds.has(id)),
  }
}

function workspacePresentation(
  data: WorkspaceProps,
  view: View,
  filters: SavedFilter[],
  today: string,
) {
  const project = data.projects.find(
    (item) => item.id === viewId(view, "project"),
  )

  const label = data.labels.find((item) => item.id === viewId(view, "label"))

  const filter = filters.find((item) => item.id === view)
  const name = project?.name ?? label?.name ?? filter?.name ?? names[view]
  const unavailable = name === undefined
  const title = name ?? "View unavailable"

  const subtitle =
    view === "today"
      ? formatDate(fromDateKey(today), {
          weekday: "long",
          month: "long",
          day: "numeric",
        })
      : (filter?.query ??
        subtitles[view] ??
        (project
          ? "Organize your tasks into sections."
          : "Tasks with this label."))

  const description = unavailable
    ? view.startsWith("filter:")
      ? "This saved filter is not available in this browser."
      : "This project or label does not exist."
    : subtitle

  return { project, label, filter, title, unavailable, description }
}

function workspaceTaskSummary(
  data: WorkspaceProps,
  view: View,
  project: WorkspaceData["projects"][number] | undefined,
  filter: SavedFilter | undefined,
  unavailable: boolean,
  requestedLayout: Layout,
  today: string,
) {
  const layout = unavailable ? "list" : requestedLayout
  const groups = taskGroups(data, view, project?.id ?? null, today, filter)
  const done = view === "completed"
  const lifecycleView = view === "drafts" || view === "trash"
  const showAdd = !done && !filter && !unavailable && view !== "trash"
  const count = groups.reduce((total, group) => total + group.tasks.length, 0)
  const empty = count === 0 && !project && view !== "upcoming"

  const calendarTasks = data.tasks.filter((task) =>
    view === "upcoming"
      ? !task.completed && task.due_date
      : matchesView(task, view, today),
  )

  return {
    layout,
    calendarTasks,
    groups,
    done,
    lifecycleView,
    showAdd,
    count,
    empty,
  }
}

export function WorkspaceContent({ data: all }: { data: WorkspaceProps }) {
  const data = activeWorkspaceData(all)

  const base = `/workspaces/${data.workspaceId}`
  const scope = `${data.accountId ?? "anonymous"}:${data.workspaceId}`
  const [showMembers, setShowMembers] = useState(false)
  const browserReady = useBrowserReady()
  const { url, props } = usePage<{ authEnabled: boolean; renderDate: string }>()

  const today = useSyncExternalStore(
    subscribeToDay,
    localDay,
    () => props.renderDate,
  )

  const [savedFilters, setFilters] = useState<SavedFilter[]>()

  const filters =
    savedFilters ?? (browserReady ? readSavedFilters(scope) : emptyFilters)

  const location = workspaceLocation(base, url)
  const { view, date, period } = location
  const [filterEditor, setFilterEditor] = useState<{ filter?: SavedFilter }>()
  const [navigationOpen, setMobileOpen] = useState(false)
  const [sidebarCollapsed, setSidebarCollapsed] = useState(false)

  const isMobileNavigation = useSyncExternalStore(
    subscribeToMobileNavigation,
    hasMobileNavigation,
    hasServerMobileNavigation,
  )

  const mobileOpen = navigationOpen && isMobileNavigation
  const sidebarExpanded = isMobileNavigation ? mobileOpen : !sidebarCollapsed
  const navigationTrigger = useRef<HTMLButtonElement>(null)
  const [entry, setEntry] = useState<EntryEditor>()
  const [editor, setEditor] = useState<{ draft: TaskDraft; task?: Task }>()
  const [search, setSearch] = useState(false)
  const [busy, setBusy] = useState(false)
  const [mutationError, setMutationError] = useState(false)

  const { project, label, filter, title, unavailable, description } =
    workspacePresentation(data, view, filters, today)

  const {
    layout,
    calendarTasks,
    groups,
    done,
    lifecycleView,
    showAdd,
    count,
    empty,
  } = workspaceTaskSummary(
    data,
    view,
    project,
    filter,
    unavailable,
    location.layout,
    today,
  )

  const closeNavigation = useEventCallback(() => {
    if (!mobileOpen) return
    flushSync(() => setMobileOpen(false))
    navigationTrigger.current?.focus()
  })

  const changeView = useEventCallback(
    (next: View, layout?: Layout, date?: string, period?: CalendarPeriod) => {
      const href = workspaceHref(base, next, { layout, date, period })

      if (layout) rememberLayout(scope, next, layout)
      closeNavigation()
      setMutationError(false)

      if (href !== url)
        router.push({ url: href, preserveState: true, preserveScroll: true })
    },
  )

  const saveFilter = useEventCallback((next: SavedFilter) => {
    const updated = filters.some((item) => item.id === next.id)
      ? filters.map((item) => (item.id === next.id ? next : item))
      : [...filters, next]

    if (!storeSavedFilters(scope, updated)) return false
    setFilters(updated)
    setFilterEditor(undefined)
    changeView(next.id)

    return true
  })

  const deleteFilter = useEventCallback((removed: SavedFilter) => {
    const remaining = filters.filter((item) => item.id !== removed.id)

    if (!storeSavedFilters(scope, remaining)) return false
    setFilters(remaining)
    setFilterEditor(undefined)
    changeView("today")

    return true
  })

  const addTask = useEventCallback((change?: Partial<TaskDraft>) => {
    setMobileOpen(false)
    setEditor({
      draft: makeDraft(done || unavailable ? "inbox" : view, today, change),
    })
  })

  const editTask = useEventCallback((task: Task) => {
    if (task.status === "in_trash") return

    setSearch(false)
    const { id: _id, status, ...draft } = task
    setEditor({ task, draft: { ...draft, status } })
  })

  const updateTask = useEventCallback(
    (
      task: Task,
      changes: Partial<Pick<TaskDraft, "completed" | "due_date">>,
    ) => {
      if (busy) return
      setMutationError(false)
      router.patch(`${base}/tasks/${task.id}`, changes, {
        preserveScroll: true,
        onStart: () => setBusy(true),
        onSuccess: () => {
          if (!task.completed && changes.completed === true) {
            trackEvent("task_completed")
          }

          if (changes.completed !== undefined) {
            requestAnimationFrame(() => {
              if (document.activeElement === document.body) {
                document.getElementById("workspace-content")?.focus()
              }
            })
          }
        },
        onError: () => setMutationError(true),
        onFinish: () => setBusy(false),
      })
    },
  )

  const openDay = useEventCallback((key: string) => {
    changeView("upcoming", "calendar", key)
  })

  const editSection = useEventCallback((id: string) => {
    const section = all.sections.find((item) => item.id === id)

    if (section)
      setEntry({
        kind: "section",
        id,
        projectId: section.project_id,
        name: section.name,
        status: section.status,
      })
  })

  const showSearch = useEventCallback(() => {
    setSearch(true)
    setMobileOpen(false)
  })

  const addFilter = useEventCallback(() => {
    setMobileOpen(false)
    setFilterEditor({})
  })

  const openEntry = useEventCallback((item: EntryEditor) => {
    setEntry(item)
    setMobileOpen(false)
  })

  const toggleNavigation = useEventCallback(() => {
    if (isMobileNavigation) setMobileOpen(true)
    else setSidebarCollapsed(!sidebarCollapsed)
  })

  return (
    <Box xstyle={[styles.shell, sidebarCollapsed && styles.shellCollapsed]}>
      <Head title={`${title} · Todo`} />
      <a
        {...stylex.props(styles.control, styles.skipLink)}
        href="#workspace-content"
        tabIndex={mobileOpen ? -1 : undefined}
      >
        Skip to tasks
      </a>
      <Sidebar
        data={data}
        base={base}
        scope={scope}
        view={view}
        today={today}
        mobileOpen={mobileOpen}
        desktopCollapsed={sidebarCollapsed}
        onHide={closeNavigation}
        onNavigate={closeNavigation}
        onSearch={showSearch}
        onAdd={addTask}
        filters={filters}
        onAddFilter={addFilter}
        onEntry={openEntry}
      />
      <Box render={<main />} xstyle={styles.main} inert={mobileOpen}>
        <WorkspaceToolbar
          data={data}
          title={title}
          project={project}
          label={label}
          sidebarExpanded={sidebarExpanded}
          navigationTrigger={navigationTrigger}
          authEnabled={props.authEnabled}
          setEntry={setEntry}
          setShowMembers={setShowMembers}
          onToggleNavigation={toggleNavigation}
        />
        <WorkspaceTasks
          base={base}
          data={data}
          all={all}
          project={project}
          filter={filter}
          title={title}
          description={description}
          showAdd={showAdd}
          view={view}
          layout={layout}
          groups={groups}
          count={count}
          browserReady={browserReady}
          lifecycleView={lifecycleView}
          unavailable={unavailable}
          date={date}
          period={period}
          today={today}
          scope={scope}
          calendarTasks={calendarTasks}
          busy={busy}
          mutationError={mutationError}
          done={done}
          empty={empty}
          setEntry={setEntry}
          setFilterEditor={setFilterEditor}
          addTask={addTask}
          editTask={editTask}
          editSection={editSection}
          updateTask={updateTask}
          changeView={changeView}
          openDay={openDay}
        />
      </Box>
      <WorkspaceDialogs
        showMembers={showMembers}
        base={base}
        data={data}
        setShowMembers={setShowMembers}
        entry={entry}
        setEntry={setEntry}
        filterEditor={filterEditor}
        saveFilter={saveFilter}
        deleteFilter={deleteFilter}
        setFilterEditor={setFilterEditor}
        editor={editor}
        all={all}
        setEditor={setEditor}
        editTask={editTask}
        addTask={addTask}
        search={search}
        setSearch={setSearch}
      />
    </Box>
  )
}

export function WorkspaceTasks({
  base,
  data,
  all,
  project,
  filter,
  title,
  description,
  showAdd,
  view,
  layout,
  groups,
  count,
  browserReady,
  lifecycleView,
  unavailable,
  date,
  period,
  today,
  scope,
  calendarTasks,
  busy,
  mutationError,
  done,
  empty,
  setEntry,
  setFilterEditor,
  addTask,
  editTask,
  editSection,
  updateTask,
  changeView,
  openDay,
}: {
  base: string
  data: WorkspaceProps
  all: WorkspaceProps
  project: WorkspaceData["projects"][number] | undefined
  filter: SavedFilter | undefined
  title: string
  description: string
  showAdd: boolean
  view: View
  layout: Layout
  groups: Group[]
  count: number
  browserReady: boolean
  lifecycleView: boolean
  unavailable: boolean
  date: string | undefined
  period: CalendarPeriod | undefined
  today: string
  scope: string
  calendarTasks: Task[]
  busy: boolean
  mutationError: boolean
  done: boolean
  empty: boolean
  setEntry: (entry: EntryEditor) => void
  setFilterEditor: (editor: { filter?: SavedFilter }) => void
  addTask: (change?: Partial<TaskDraft>) => void
  editTask: (task: Task) => void
  editSection: (id: string) => void
  updateTask: (
    task: Task,
    changes: Partial<Pick<TaskDraft, "completed" | "due_date">>,
  ) => void
  changeView: (
    view: View,
    layout?: Layout,
    date?: string,
    period?: CalendarPeriod,
  ) => void
  openDay: (key: string) => void
}) {
  const toggleTask = useEventCallback((task: Task) =>
    updateTask(task, { completed: !task.completed }),
  )

  const navigateCalendar = useEventCallback(
    (date: string, period: CalendarPeriod) =>
      changeView(view, "calendar", date, period),
  )

  return (
    <Container xstyle={[styles.gutter, styles.content]}>
      <WorkspaceHeading
        project={project}
        filter={filter}
        title={title}
        description={description}
        showAdd={showAdd}
        view={view}
        layout={layout}
        setEntry={setEntry}
        setFilterEditor={setFilterEditor}
        addTask={addTask}
        changeView={changeView}
      />
      {mutationError && (
        <Text role="alert" xstyle={styles.errors}>
          Could not update the task. Try again.
        </Text>
      )}
      {browserReady &&
        !lifecycleView &&
        !unavailable &&
        data.tasks.some(
          (task) => !task.completed && task.reminder_minutes != null,
        ) && (
          <TaskReminders scope={scope} tasks={data.tasks} onEdit={editTask} />
        )}
      {(view === "drafts" || view === "trash") && (
        <ResourceLifecycle
          base={base}
          data={all}
          view={view}
          onEditTask={editTask}
          onEditEntry={setEntry}
          onEditSection={editSection}
        />
      )}
      {!lifecycleView && !unavailable && (
        <Box xstyle={[styles.body, view === "today" && styles.todayBody]}>
          <Box>
            {layout === "calendar" ? (
              <CalendarView
                date={date ?? today}
                period={period}
                onNavigate={navigateCalendar}
                today={today}
                tasks={calendarTasks}
                onAdd={addTask}
                onEdit={editTask}
                onReschedule={updateTask}
                busy={busy}
              />
            ) : (
              <WorkspaceTaskList
                project={project}
                view={view}
                done={done}
                count={count}
                empty={empty}
                showAdd={showAdd}
                addTask={addTask}
                groups={groups}
                data={data}
                today={today}
                busy={busy}
                onEdit={editTask}
                onToggle={toggleTask}
                layout={layout}
                editSection={editSection}
              />
            )}
          </Box>
          {view === "today" && (
            <WeekPreview today={today} data={data} onDay={openDay} />
          )}
        </Box>
      )}
    </Container>
  )
}

export function WorkspaceDialogs({
  showMembers,
  base,
  data,
  setShowMembers,
  entry,
  setEntry,
  filterEditor,
  saveFilter,
  deleteFilter,
  setFilterEditor,
  editor,
  all,
  setEditor,
  editTask,
  addTask,
  search,
  setSearch,
}: {
  showMembers: boolean
  base: string
  data: WorkspaceProps
  setShowMembers: (show: boolean) => void
  entry: EntryEditor | undefined
  setEntry: (entry: EntryEditor | undefined) => void
  filterEditor: { filter?: SavedFilter } | undefined
  saveFilter: (filter: SavedFilter) => boolean
  deleteFilter: (filter: SavedFilter) => boolean
  setFilterEditor: (editor: { filter?: SavedFilter } | undefined) => void
  editor: { draft: TaskDraft; task?: Task } | undefined
  all: WorkspaceProps
  setEditor: (editor: { draft: TaskDraft; task?: Task } | undefined) => void
  editTask: (task: Task) => void
  addTask: (change?: Partial<TaskDraft>) => void
  search: boolean
  setSearch: (search: boolean) => void
}) {
  const closeMembers = useEventCallback(() => setShowMembers(false))

  const closeEntry = useEventCallback(() => setEntry(undefined))

  const closeFilter = useEventCallback(() => setFilterEditor(undefined))

  const closeEditor = useEventCallback(() => setEditor(undefined))

  const addChild = useEventCallback((parent: Task) =>
    addTask({
      parent_id: parent.id,
      project_id: parent.project_id,
      section_id: parent.section_id,
    }),
  )

  const closeSearch = useEventCallback(() => setSearch(false))

  return (
    <>
      {showMembers && (
        <WorkspaceMembers
          base={base}
          members={data.members}
          onClose={closeMembers}
        />
      )}
      {entry && (
        <NameEditor
          base={base}
          key={`${entry.kind}:${entry.id ?? "new"}`}
          entry={entry}
          onClose={closeEntry}
        />
      )}
      {filterEditor && (
        <SavedFilterEditor
          filter={filterEditor.filter}
          onSave={saveFilter}
          onDelete={deleteFilter}
          onClose={closeFilter}
        />
      )}
      {editor && (
        <TaskEditor
          base={base}
          key={`${editor.task?.id ?? "new"}:${editor.draft.parent_id ?? ""}`}
          task={editor.task}
          draft={editor.draft}
          data={all}
          onClose={closeEditor}
          onEditTask={editTask}
          onAddChild={addChild}
        />
      )}
      {search && (
        <SearchDialog
          tasks={data.tasks}
          onClose={closeSearch}
          onEdit={editTask}
        />
      )}
    </>
  )
}

export function WorkspaceHeading({
  project,
  filter,
  title,
  description,
  showAdd,
  view,
  layout,
  setEntry,
  setFilterEditor,
  addTask,
  changeView,
}: {
  project: WorkspaceData["projects"][number] | undefined
  filter: SavedFilter | undefined
  title: string
  description: string
  showAdd: boolean
  view: View
  layout: Layout
  setEntry: (entry: EntryEditor) => void
  setFilterEditor: (editor: { filter?: SavedFilter }) => void
  addTask: (change?: Partial<TaskDraft>) => void
  changeView: (
    view: View,
    layout?: Layout,
    date?: string,
    period?: CalendarPeriod,
  ) => void
}) {
  const { url } = usePage()

  const focusHeading = useEventCallback(
    (element: HTMLHeadingElement | null) => {
      if (element) focusWorkspaceHeading(element, url)
    },
  )

  const addSection = useEventCallback(() => {
    if (project) setEntry({ kind: "section", projectId: project.id })
  })

  const editFilter = useEventCallback(() => {
    if (filter) setFilterEditor({ filter })
  })

  const createTask = useEventCallback(() => addTask())

  const selectLayout = useEventCallback(
    (event: MouseEvent<HTMLButtonElement>) => {
      const { value } = event.currentTarget
      const selected = layouts.find((item) => item.value === value)

      if (selected) changeView(view, selected.value)
    },
  )

  return (
    <>
      <HStack xstyle={styles.headingRow}>
        <Box>
          <Heading
            key={url}
            render={
              <h1 id="workspace-content" tabIndex={-1} ref={focusHeading}>
                {project && (
                  <HashIcon
                    aria-hidden
                    size={30}
                    {...stylex.props(
                      styles.titleIcon,
                      styles.accent(project.color),
                    )}
                  />
                )}
                {title}
              </h1>
            }
            xstyle={styles.title}
          />
          <Text tone="muted" size="small" xstyle={styles.subtitle}>
            {description}
          </Text>
        </Box>
        <Box xstyle={styles.actions}>
          {project && (
            <Button variant="outline" onClick={addSection}>
              <PlusIcon size={16} /> Section
            </Button>
          )}
          {filter && (
            <Button variant="outline" onClick={editFilter}>
              <PencilIcon size={16} /> Edit filter
            </Button>
          )}
          {showAdd && (
            <Button onClick={createTask}>
              <PlusIcon size={16} /> Add task
            </Button>
          )}
        </Box>
      </HStack>
      {(project !== undefined || view === "upcoming") && (
        <Box
          xstyle={styles.layoutSwitch}
          render={<fieldset />}
          aria-label="Layout"
        >
          {layouts.map(({ value, name, icon: Icon }) =>
            !project && value === "board" ? null : (
              <Button
                variant={layout === value ? "outline" : "ghost"}
                size="sm"
                key={value}
                aria-pressed={layout === value}
                value={value}
                onClick={selectLayout}
              >
                <Icon size={16} {...stylex.props(styles.layoutIcon)} />
                <Box render={<span />}>{name}</Box>
              </Button>
            ),
          )}
        </Box>
      )}
    </>
  )
}

export function WorkspaceToolbar({
  data,
  title,
  project,
  label,
  sidebarExpanded,
  navigationTrigger,
  authEnabled,
  setEntry,
  setShowMembers,
  onToggleNavigation,
}: {
  data: WorkspaceProps
  title: string
  project: WorkspaceData["projects"][number] | undefined
  label: WorkspaceData["labels"][number] | undefined
  sidebarExpanded: boolean
  navigationTrigger: RefObject<HTMLButtonElement | null>
  authEnabled: boolean
  setEntry: (entry: EntryEditor) => void
  setShowMembers: (show: boolean) => void
  onToggleNavigation: () => void
}) {
  const SidebarToggleIcon = sidebarExpanded
    ? PanelLeftCloseIcon
    : PanelLeftOpenIcon

  const editProject = useEventCallback(() => {
    if (project) setEntry({ kind: "project", ...project })
  })

  const editLabel = useEventCallback(() => {
    if (label) setEntry({ kind: "label", ...label })
  })

  const openMembers = useEventCallback(() => setShowMembers(true))

  return (
    <Box render={<header />} xstyle={styles.toolbar}>
      <Container xstyle={[styles.gutter, styles.bar]}>
        <Box xstyle={styles.location}>
          <Button
            size="icon"
            variant="ghost"
            xstyle={styles.sidebarToggle}
            ref={navigationTrigger}
            aria-label={
              sidebarExpanded ? "Collapse navigation" : "Open navigation"
            }
            aria-controls="workspace-sidebar"
            aria-expanded={sidebarExpanded}
            onClick={onToggleNavigation}
          >
            <SidebarToggleIcon size={18} />
          </Button>
          <Box render={<span />} xstyle={styles.locationHint}>
            {data.workspaceName}
          </Box>
          <ChevronRightIcon size={15} {...stylex.props(styles.locationIcon)} />
          <strong {...stylex.props(styles.locationName)}>{title}</strong>
        </Box>
        <Box xstyle={styles.tools}>
          {project && (
            <Button
              variant="ghost"
              size="icon"
              aria-label="Edit project"
              onClick={editProject}
            >
              <EllipsisIcon size={19} />
            </Button>
          )}
          {label && (
            <Button
              variant="ghost"
              size="icon"
              aria-label="Edit label"
              onClick={editLabel}
            >
              <EllipsisIcon size={19} />
            </Button>
          )}
          <UserMenu
            accountName={data.accountName}
            accountEmail={data.accountEmail}
            workspaceName={data.workspaceName}
            authEnabled={authEnabled}
            onMembers={data.role === "owner" ? openMembers : undefined}
          />
        </Box>
      </Container>
    </Box>
  )
}

export function WorkspaceTaskList({
  project,
  view,
  done,
  count,
  empty,
  showAdd,
  addTask,
  groups,
  data,
  today,
  busy,
  onEdit,
  onToggle,
  layout,
  editSection,
}: {
  project: WorkspaceData["projects"][number] | undefined
  view: View
  done: boolean
  count: number
  empty: boolean
  showAdd: boolean
  addTask: (change?: Partial<TaskDraft>) => void
  groups: Group[]
  data: WorkspaceData
  today: string
  busy: boolean
  onEdit: TaskContent["onEdit"]
  onToggle: TaskContent["onToggle"]
  layout: Layout
  editSection: (id: string) => void
}) {
  const createTask = useEventCallback(() => addTask())

  return (
    <>
      {!project && view !== "upcoming" && (
        <Box xstyle={styles.summary}>
          <Box xstyle={styles.summaryRow}>
            <CheckCircle2Icon size={16} />
            <strong {...stylex.props(styles.summaryTitle)}>
              {done ? "Completed tasks" : "Tasks"}
            </strong>
          </Box>
          <Badge variant="secondary">{count}</Badge>
        </Box>
      )}
      {empty ? (
        <EmptyTasks
          kind={
            view === "today" || view === "inbox" || view === "completed"
              ? view
              : "other"
          }
          onAdd={showAdd ? createTask : undefined}
        />
      ) : (
        <TaskGroups
          groups={groups}
          data={data}
          today={today}
          busy={busy}
          onEdit={onEdit}
          onToggle={onToggle}
          onAdd={addTask}
          board={layout === "board"}
          showAdd={showAdd}
          onEditSection={project ? editSection : undefined}
        />
      )}
    </>
  )
}

function localDay() {
  return dateKey(new Date())
}

function subscribeToDay(notify: () => void) {
  window.addEventListener("focus", notify)
  const timer = window.setInterval(notify, 60000)

  return () => {
    window.removeEventListener("focus", notify)
    window.clearInterval(timer)
  }
}
