import { useForm, type InertiaFormProps } from "@inertiajs/react"
import * as stylex from "@stylexjs/stylex"
import { Plus, Trash2 } from "lucide-react"
import {
  useRef,
  useState,
  type ReactNode,
  type RefObject,
  type SubmitEvent,
} from "react"

import { Badge } from "@/components/ui/badge"
import { Box } from "@/components/ui/box"
import { Button } from "@/components/ui/button"
import { Checkbox } from "@/components/ui/checkbox"
import {
  Dialog,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogPanel,
  DialogPopup,
  DialogTitle,
} from "@/components/ui/dialog"
import { Input } from "@/components/ui/input"
import { Label } from "@/components/ui/label"
import {
  Select,
  SelectItem,
  SelectPopup,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select"
import { Text } from "@/components/ui/text"
import { Textarea } from "@/components/ui/textarea"
import { trackEvent } from "@/lib/analytics"

import {
  colors,
  type Task,
  type TaskDraft,
  type EditableStatus,
  type ResourceStatus,
  type WorkspaceData,
} from "./domain"
import { styles } from "./editor.styles"

export interface EntryEditor {
  kind: "project" | "section" | "label"
  id?: string
  projectId?: string
  name?: string
  color?: string
  status?: ResourceStatus
}

export function WorkspaceDialog({
  title,
  description,
  initialFocus,
  onClose,
  children,
}: {
  title: string
  description?: string
  initialFocus?: RefObject<HTMLInputElement | null>
  onClose: () => void
  children: ReactNode
}) {
  return (
    <Dialog
      open
      onOpenChange={(open) => {
        if (!open) onClose()
      }}
    >
      <DialogPopup initialFocus={initialFocus}>
        <DialogHeader>
          <DialogTitle xstyle={styles.dialogTitle}>{title}</DialogTitle>
          {description && (
            <DialogDescription xstyle={styles.wrap}>
              {description}
            </DialogDescription>
          )}
        </DialogHeader>
        {children}
      </DialogPopup>
    </Dialog>
  )
}

function FieldErrors({
  errors,
}: {
  errors: Record<string, string | undefined>
}) {
  const messages = Object.entries(errors).filter(([, message]) => message)

  return (
    messages.length > 0 && (
      <Box
        render={<ul />}
        role="alert"
        tabIndex={-1}
        id="editor-errors"
        xstyle={styles.errors}
      >
        {messages.map(([field, message]) => (
          <Box render={<li />} key={field} id={`editor-error-${field}`}>
            {message}
          </Box>
        ))}
      </Box>
    )
  )
}

function errorProps(errors: Record<string, string | undefined>, field: string) {
  return errors[field]
    ? {
        "aria-invalid": true as const,
        "aria-describedby": `editor-error-${field}`,
      }
    : {}
}

function focusError(
  errors: Record<string, string | undefined>,
  fields: Record<string, string>,
) {
  const first = Object.keys(fields).find((field) =>
    Object.keys(errors).some(
      (key) => key === field || key.startsWith(`${field}.`),
    ),
  )

  const target = first ? document.getElementById(fields[first]) : null

  if (target instanceof HTMLElement && !target.matches(":disabled"))
    target.focus()
  else document.getElementById("editor-errors")?.focus()
}

function DeleteAction({
  noun,
  onDelete,
  busy,
}: {
  noun: string
  onDelete: () => void
  busy: boolean
}) {
  const [confirm, setConfirm] = useState(false)

  return (
    <Box xstyle={styles.dangerAction}>
      <Button
        type="button"
        variant={confirm ? "destructive" : "ghost"}
        onClick={confirm ? onDelete : () => setConfirm(true)}
        disabled={busy}
      >
        {!confirm && <Trash2 size={15} aria-hidden="true" />}
        {confirm ? `Confirm move ${noun} to trash` : `Move ${noun} to trash`}
      </Button>
    </Box>
  )
}

function StatusField({
  value,
  onChange,
  error,
}: {
  error?: string
  value: EditableStatus
  onChange: (status: EditableStatus) => void
}) {
  return (
    <Box xstyle={styles.field}>
      <Label htmlFor="resource-status">Status</Label>
      <Choice
        id="resource-status"
        error={error}
        value={value}
        onChange={(status) => onChange(status === "draft" ? "draft" : "active")}
        options={[
          { value: "active", label: "Active" },
          { value: "draft", label: "Draft" },
        ]}
      />
    </Box>
  )
}

const recurrenceOptions = [
  { value: "none", label: "Does not repeat" },
  { value: "daily", label: "Daily" },
  { value: "weekly", label: "Weekly" },
  { value: "monthly", label: "Monthly" },
] as const

function Choice({
  id,
  value,
  onChange,
  options,
  error,
}: {
  id: string
  error?: string
  value: string
  onChange: (value: string) => void
  options: readonly { value: string; label: string }[]
}) {
  return (
    <Select
      items={options}
      value={value}
      onValueChange={(next) => {
        const selected = options.find((option) => option.value === next)

        if (selected) onChange(selected.value)
      }}
    >
      <SelectTrigger
        id={id}
        {...errorProps({ field: error }, "field")}
        aria-describedby={error ? `editor-error-${error}` : undefined}
      >
        <SelectValue />
      </SelectTrigger>
      <SelectPopup>
        {options.map((option) => (
          <SelectItem key={option.value} value={option.value}>
            {option.label}
          </SelectItem>
        ))}
      </SelectPopup>
    </Select>
  )
}

export function TaskLabels({
  labels,
  selected,
  onChange,
  error,
}: {
  error?: string
  labels: WorkspaceData["labels"]
  selected: string[]
  onChange: (labels: string[]) => void
}) {
  if (labels.length === 0) return null

  const selectedIds = new Set(selected)

  return (
    <fieldset
      id="task-labels"
      tabIndex={-1}
      aria-invalid={error ? true : undefined}
      aria-describedby={error ? `editor-error-${error}` : undefined}
      {...stylex.props(styles.labels)}
    >
      <legend>Labels</legend>
      <Box xstyle={styles.checks}>
        {labels.map((label) => (
          <Label key={label.id} xstyle={styles.wrap}>
            <Checkbox
              checked={selectedIds.has(label.id)}
              onCheckedChange={(checked) =>
                onChange(
                  checked
                    ? [...selected, label.id]
                    : selected.filter((id) => id !== label.id),
                )
              }
            />
            {label.name}
          </Label>
        ))}
      </Box>
    </fieldset>
  )
}

export function Subtasks({
  tasks,
  onEdit,
  onAdd,
}: {
  tasks: Task[]
  onEdit: (task: Task) => void
  onAdd: () => void
}) {
  return (
    <Box
      render={<section />}
      aria-labelledby="task-subtasks"
      xstyle={styles.section}
    >
      <Text
        id="task-subtasks"
        role="heading"
        aria-level={3}
        size="small"
        variant="label"
      >
        Subtasks
      </Text>
      {tasks.length > 0 && (
        <Box render={<ul />} xstyle={styles.results}>
          {tasks.map((task) => (
            <Box render={<li />} key={task.id}>
              <Button
                type="button"
                variant="ghost"
                size="sm"
                xstyle={styles.result}
                onClick={() => onEdit(task)}
              >
                <Box render={<span />}>
                  {task.completed ? "✓ " : ""}
                  {task.title}
                </Box>
              </Button>
            </Box>
          ))}
        </Box>
      )}
      <Box>
        <Button type="button" variant="outline" size="sm" onClick={onAdd}>
          <Plus size={15} aria-hidden="true" /> Add subtask
        </Button>
      </Box>
    </Box>
  )
}

function TaskScheduleFields({ form }: { form: InertiaFormProps<TaskDraft> }) {
  const fields = form.data

  return (
    <Box
      render={<section />}
      aria-labelledby="task-schedule"
      xstyle={styles.section}
    >
      <Text
        id="task-schedule"
        role="heading"
        aria-level={3}
        size="small"
        variant="label"
      >
        Schedule
      </Text>
      <Box xstyle={styles.pair}>
        <Box xstyle={styles.field}>
          <Label htmlFor="task-date">Date</Label>
          <Input
            id="task-date"
            {...errorProps(form.errors, "due_date")}
            type="date"
            value={fields.due_date ?? ""}
            onChange={(event) => {
              const date = event.target.value || null
              form.setData({
                ...fields,
                due_date: date,
                due_time: date ? fields.due_time : null,
                duration_minutes: date ? fields.duration_minutes : null,
                reminder_minutes: date ? fields.reminder_minutes : null,
                recurrence: date ? fields.recurrence : null,
              })
            }}
          />
        </Box>
        <Box xstyle={styles.field}>
          <Label htmlFor="task-time">Time</Label>
          <Input
            id="task-time"
            {...errorProps(form.errors, "due_time")}
            type="time"
            disabled={!fields.due_date}
            value={fields.due_time?.slice(0, 5) ?? ""}
            onChange={(event) => {
              const time = event.target.value || null

              form.setData({
                ...fields,
                due_time: time,
                duration_minutes: time ? fields.duration_minutes : null,
                reminder_minutes: time ? fields.reminder_minutes : null,
              })
            }}
          />
        </Box>
      </Box>
      {fields.due_date && fields.due_time && (
        <Box xstyle={styles.pair}>
          <Box xstyle={styles.field}>
            <Label htmlFor="task-duration">Duration (minutes)</Label>
            <Input
              id="task-duration"
              {...errorProps(form.errors, "duration_minutes")}
              type="number"
              min={1}
              max={1440}
              step={1}
              value={fields.duration_minutes ?? ""}
              onChange={(event) =>
                form.setData(
                  "duration_minutes",
                  event.target.value ? event.target.valueAsNumber : null,
                )
              }
            />
          </Box>
          <Box xstyle={styles.field}>
            <Label htmlFor="task-reminder">
              Reminder (minutes before start)
            </Label>
            <Input
              id="task-reminder"
              {...errorProps(form.errors, "reminder_minutes")}
              type="number"
              min={0}
              max={10080}
              step={1}
              value={fields.reminder_minutes ?? ""}
              placeholder="No reminder"
              onChange={(event) =>
                form.setData(
                  "reminder_minutes",
                  event.target.value ? event.target.valueAsNumber : null,
                )
              }
            />
          </Box>
        </Box>
      )}
      {fields.due_date && fields.parent_id === null && (
        <Box xstyle={styles.field}>
          <Label htmlFor="task-recurrence">Repeat</Label>
          <Choice
            id="task-recurrence"
            error={form.errors.recurrence ? "recurrence" : undefined}
            value={fields.recurrence ?? "none"}
            onChange={(value) => {
              const option = recurrenceOptions.find(
                (item) => item.value === value,
              )

              if (option)
                form.setData(
                  "recurrence",
                  option.value === "none" ? null : option.value,
                )
            }}
            options={recurrenceOptions}
          />
        </Box>
      )}
    </Box>
  )
}

function taskChoices(data: WorkspaceData, fields: TaskDraft) {
  const projectOptions = [
    { value: "none", label: "Inbox" },
    ...data.projects
      .filter(
        (project) =>
          project.status !== "in_trash" || project.id === fields.project_id,
      )
      .map((project) => ({
        value: String(project.id),
        label: project.name,
      })),
  ]

  const sectionOptions = [
    { value: "none", label: "No section" },
    ...data.sections
      .filter(
        (section) =>
          section.project_id === fields.project_id &&
          (section.status !== "in_trash" || section.id === fields.section_id),
      )
      .map((section) => ({ value: String(section.id), label: section.name })),
  ]

  const priorities = [1, 2, 3, 4].map((priority) => ({
    value: String(priority),
    label: priority === 4 ? "P4 · Normal" : `P${priority}`,
  }))

  return { projectOptions, sectionOptions, priorities }
}

function TaskOrganizationFields({
  form,
  data,
  parent,
  task,
}: {
  form: InertiaFormProps<TaskDraft>
  data: WorkspaceData
  parent: Task | undefined
  task: Task | undefined
}) {
  const fields = form.data
  const selectedLabels = new Set(fields.labels)

  const labelsError = Object.keys(form.errors).find(
    (field) => field === "labels" || field.startsWith("labels."),
  )

  const { projectOptions, sectionOptions, priorities } = taskChoices(
    data,
    fields,
  )

  return (
    <Box
      render={<section />}
      aria-labelledby="task-details"
      xstyle={styles.section}
    >
      <Text
        id="task-details"
        role="heading"
        aria-level={3}
        size="small"
        variant="label"
      >
        Organization
      </Text>
      {!parent && (
        <Box xstyle={styles.pair}>
          <Box xstyle={styles.field}>
            <Label htmlFor="task-project">Project</Label>
            <Choice
              id="task-project"
              error={form.errors.project_id ? "project_id" : undefined}
              value={String(fields.project_id ?? "none")}
              onChange={(value) =>
                form.setData({
                  ...fields,
                  project_id: value === "none" ? null : value,
                  section_id: null,
                })
              }
              options={projectOptions}
            />
          </Box>
          <Box xstyle={styles.field}>
            <Label htmlFor="task-section">Section</Label>
            <Choice
              id="task-section"
              error={form.errors.section_id ? "section_id" : undefined}
              value={String(fields.section_id ?? "none")}
              onChange={(value) =>
                form.setData("section_id", value === "none" ? null : value)
              }
              options={sectionOptions}
            />
          </Box>
        </Box>
      )}
      <Box xstyle={styles.pair}>
        <StatusField
          error={form.errors.status ? "status" : undefined}
          value={form.data.status}
          onChange={(status) => form.setData("status", status)}
        />
        <Box xstyle={styles.field}>
          <Label htmlFor="task-priority">Priority</Label>
          <Choice
            id="task-priority"
            error={form.errors.priority ? "priority" : undefined}
            value={String(fields.priority)}
            onChange={(value) => form.setData("priority", Number(value))}
            options={priorities}
          />
        </Box>
      </Box>
      <TaskLabels
        error={labelsError}
        labels={data.labels.filter(
          (label) =>
            label.status !== "in_trash" || selectedLabels.has(label.id),
        )}
        selected={fields.labels}
        onChange={(labels) => form.setData("labels", labels)}
      />
      {task && (
        <Label>
          <Checkbox
            checked={fields.completed}
            onCheckedChange={(checked) =>
              form.setData("completed", checked === true)
            }
          />{" "}
          Completed
        </Label>
      )}
    </Box>
  )
}

export function TaskEditor({
  base,
  task,
  draft,
  data,
  onClose,
  onAddChild,
  onEditTask,
}: {
  base: string
  task?: Task
  draft: TaskDraft
  data: WorkspaceData
  onClose: () => void
  onAddChild: (parent: Task) => void
  onEditTask: (task: Task) => void
}) {
  const titleInput = useRef<HTMLInputElement>(null)
  const form = useForm<TaskDraft>(draft)
  const fields = form.data

  const children = task
    ? data.tasks.filter(
        (child) => child.parent_id === task.id && child.status !== "in_trash",
      )
    : []

  const parent = data.tasks.find(
    (candidate) =>
      candidate.id === fields.parent_id && candidate.status !== "in_trash",
  )

  const options = {
    preserveScroll: true,
    onError: (errors: Record<string, string>) => {
      requestAnimationFrame(() =>
        focusError(errors, {
          title: "task-title",
          description: "task-description",
          project_id: "task-project",
          section_id: "task-section",
          status: "resource-status",
          priority: "task-priority",
          labels: "task-labels",
          due_date: "task-date",
          due_time: "task-time",
          duration_minutes: "task-duration",
          reminder_minutes: "task-reminder",
          recurrence: "task-recurrence",
        }),
      )
    },
    onSuccess: () => (parent ? onEditTask(parent) : onClose()),
  }

  function save(event: SubmitEvent<HTMLFormElement>) {
    event.preventDefault()

    if (task) {
      form.patch(`${base}/tasks/${task.id}`, options)
    } else {
      form.post(`${base}/tasks`, {
        ...options,
        onSuccess: () => {
          trackEvent("task_created")
          options.onSuccess()
        },
      })
    }
  }

  return (
    <WorkspaceDialog
      title={task ? "Edit task" : parent ? "Add subtask" : "Add task"}
      description={parent ? `Part of ${parent.title}` : undefined}
      initialFocus={titleInput}
      onClose={onClose}
    >
      <form onSubmit={save} {...stylex.props(styles.form)}>
        <DialogPanel xstyle={styles.fields}>
          <FieldErrors errors={form.errors} />
          <Box xstyle={styles.field}>
            <Label htmlFor="task-title">Task name</Label>
            <Input
              id="task-title"
              {...errorProps(form.errors, "title")}
              ref={titleInput}
              value={fields.title}
              required
              maxLength={255}
              placeholder="What needs to get done?"
              onChange={(event) => form.setData("title", event.target.value)}
            />
          </Box>
          <Box xstyle={styles.field}>
            <Label htmlFor="task-description">Description</Label>
            <Textarea
              id="task-description"
              {...errorProps(form.errors, "description")}
              value={fields.description ?? ""}
              placeholder="Add details"
              onChange={(event) =>
                form.setData("description", event.target.value || null)
              }
            />
          </Box>
          <TaskOrganizationFields
            form={form}
            data={data}
            parent={parent}
            task={task}
          />
          <TaskScheduleFields form={form} />
          {task && !parent && (
            <Subtasks
              tasks={children}
              onEdit={onEditTask}
              onAdd={() => onAddChild(task)}
            />
          )}
        </DialogPanel>
        <DialogFooter xstyle={styles.footer}>
          {task && (
            <DeleteAction
              noun="task"
              busy={form.processing}
              onDelete={() => form.delete(`${base}/tasks/${task.id}`, options)}
            />
          )}
          <Button type="button" variant="outline" onClick={onClose}>
            Cancel
          </Button>
          <Button type="submit" disabled={form.processing}>
            {task ? "Save changes" : "Add task"}
          </Button>
        </DialogFooter>
      </form>
    </WorkspaceDialog>
  )
}

function entryFormDefaults(entry: EntryEditor) {
  const status: EditableStatus = entry.status === "draft" ? "draft" : "active"
  const name = entry.name ?? ""

  return entry.kind === "section"
    ? { name, status, project_id: entry.projectId }
    : { name, status, color: entry.color ?? colors[0][0] }
}

const entryTrashNotes: Partial<Record<EntryEditor["kind"], string>> = {
  project: "Moving this project to trash also hides its sections and tasks.",
  section: "Moving this section to trash also hides its tasks.",
}

export function NameEditor({
  base,
  entry,
  onClose,
}: {
  base: string
  entry: EntryEditor
  onClose: () => void
}) {
  const nameInput = useRef<HTMLInputElement>(null)
  const { kind, id } = entry
  const hasColor = kind !== "section"
  const trashNote = entryTrashNotes[kind]

  const form = useForm<{
    name: string
    color?: string
    project_id?: string
    status: EditableStatus
  }>(entryFormDefaults(entry))

  const url = `${base}/${kind}s`

  const options = {
    preserveScroll: true,
    onSuccess: onClose,
    onError: (errors: Record<string, string>) => {
      requestAnimationFrame(() =>
        focusError(errors, {
          name: "entry-name",
          color: "entry-color",
          status: "resource-status",
        }),
      )
    },
  }

  const title = `${id ? "Edit" : "Add"} ${kind}`

  function save(event: SubmitEvent<HTMLFormElement>) {
    event.preventDefault()

    if (id) form.patch(`${url}/${id}`, options)
    else form.post(url, options)
  }

  return (
    <WorkspaceDialog title={title} initialFocus={nameInput} onClose={onClose}>
      <form onSubmit={save} {...stylex.props(styles.form)}>
        <DialogPanel xstyle={styles.fields}>
          <FieldErrors errors={form.errors} />
          <Box xstyle={styles.field}>
            <Label htmlFor="entry-name">Name</Label>
            <Input
              id="entry-name"
              {...errorProps(form.errors, "name")}
              ref={nameInput}
              value={form.data.name}
              required
              maxLength={100}
              onChange={(event) => form.setData("name", event.target.value)}
            />
          </Box>
          <Box xstyle={hasColor ? styles.pair : styles.field}>
            {hasColor && (
              <Box xstyle={styles.field}>
                <Label htmlFor="entry-color">Color</Label>
                <Choice
                  id="entry-color"
                  error={form.errors.color ? "color" : undefined}
                  value={form.data.color ?? colors[0][0]}
                  onChange={(color) => form.setData("color", color)}
                  options={colors.map(([value, label]) => ({ value, label }))}
                />
              </Box>
            )}
            <StatusField
              error={form.errors.status ? "status" : undefined}
              value={form.data.status}
              onChange={(status) => form.setData("status", status)}
            />
          </Box>
          {id && trashNote && (
            <Text tone="muted" size="small">
              {trashNote}
            </Text>
          )}
        </DialogPanel>
        <DialogFooter xstyle={styles.footer}>
          {id && (
            <DeleteAction
              noun={kind}
              busy={form.processing}
              onDelete={() => form.delete(`${url}/${id}`, options)}
            />
          )}
          <Button type="button" variant="outline" onClick={onClose}>
            Cancel
          </Button>
          <Button type="submit" disabled={form.processing}>
            {id ? "Save changes" : title}
          </Button>
        </DialogFooter>
      </form>
    </WorkspaceDialog>
  )
}

export function SearchDialog({
  tasks,
  onClose,
  onEdit,
}: {
  tasks: Task[]
  onClose: () => void
  onEdit: (task: Task) => void
}) {
  const queryInput = useRef<HTMLInputElement>(null)
  const [query, setQuery] = useState("")
  const clean = query.trim().toLocaleLowerCase()

  const results = clean
    ? tasks.filter((task) =>
        `${task.title}\n${task.description ?? ""}`
          .toLocaleLowerCase()
          .includes(clean),
      )
    : []

  return (
    <WorkspaceDialog
      title="Search tasks"
      initialFocus={queryInput}
      onClose={onClose}
    >
      <DialogPanel xstyle={styles.fields}>
        <Input
          ref={queryInput}
          aria-label="Search tasks by name or description"
          value={query}
          onChange={(event) => setQuery(event.target.value)}
          placeholder="Search by name or description"
        />
        <Text
          role="status"
          tone="muted"
          size="small"
          xstyle={results.length === 0 ? styles.emptyResults : undefined}
        >
          {!clean
            ? "Enter a task name or words from its description."
            : results.length === 0
              ? "No matching tasks."
              : `${results.length} ${results.length === 1 ? "task" : "tasks"} found`}
        </Text>
        {results.length > 0 && (
          <Box
            render={<ul />}
            aria-label="Matching tasks"
            xstyle={styles.results}
          >
            {results.map((task) => (
              <Box render={<li />} key={task.id}>
                <Button
                  type="button"
                  variant="ghost"
                  size="sm"
                  xstyle={styles.result}
                  onClick={() => onEdit(task)}
                >
                  <Box render={<span />} xstyle={styles.resultTitle}>
                    {task.title}
                  </Box>
                  {task.completed && (
                    <Badge variant="secondary" size="sm">
                      Completed
                    </Badge>
                  )}
                </Button>
              </Box>
            ))}
          </Box>
        )}
      </DialogPanel>
    </WorkspaceDialog>
  )
}
