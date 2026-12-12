import { useForm } from "@inertiajs/react"
import { useState } from "react"

import { Box } from "@/components/ui/box"
import { Button } from "@/components/ui/button"
import { DialogFooter } from "@/components/ui/dialog"
import { HStack } from "@/components/ui/hstack"
import { Text } from "@/components/ui/text"
import { useEventCallback } from "@/hooks/use-event-callback"

import type { Task, WorkspaceData } from "./domain"

import { type EntryEditor, WorkspaceDialog } from "./editors"
import { styles } from "./views.styles"

interface LifecycleItem {
  id: string
  kind: "project" | "section" | "label" | "task"
  title: string
  edit: () => void
}

const deleteDescriptions = {
  project: "This also permanently deletes the project’s sections and tasks.",
  section: "Tasks in this section move to the main project list.",
  label: "This removes the label from its tasks. The tasks stay.",
  task: "This also permanently deletes any subtasks.",
}

export function ResourceLifecycle({
  base,
  data,
  view,
  onEditTask,
  onEditEntry,
  onEditSection,
}: {
  base: string
  data: WorkspaceData
  view: "drafts" | "trash"
  onEditTask: (task: Task) => void
  onEditEntry: (entry: EntryEditor) => void
  onEditSection: (id: string) => void
}) {
  const [error, setError] = useState("")
  const [selected, setSelected] = useState<LifecycleItem>()
  const form = useForm()
  const status = view === "drafts" ? "draft" : "in_trash"

  const items: LifecycleItem[] = [
    ...data.tasks
      .filter((item) => item.status === status)
      .map((item): LifecycleItem => ({
        id: item.id,
        kind: "task",
        title: item.title,
        edit: () => onEditTask(item),
      })),
    ...data.projects
      .filter((item) => item.status === status)
      .map((item): LifecycleItem => ({
        id: item.id,
        kind: "project",
        title: item.name,
        edit: () => onEditEntry({ kind: "project", ...item }),
      })),
    ...data.sections
      .filter((item) => item.status === status)
      .map((item): LifecycleItem => ({
        id: item.id,
        kind: "section",
        title: item.name,
        edit: () => onEditSection(item.id),
      })),
    ...data.labels
      .filter((item) => item.status === status)
      .map((item): LifecycleItem => ({
        id: item.id,
        kind: "label",
        title: item.name,
        edit: () => onEditEntry({ kind: "label", ...item }),
      })),
  ]

  function remove(item: LifecycleItem, action: "trash" | "permanent") {
    setError("")

    const message =
      action === "trash"
        ? "Could not restore this item. Try again."
        : "Could not delete this item. Try again."

    form.delete(`${base}/${item.kind}s/${item.id}/${action}`, {
      preserveScroll: true,
      onError: () => setError(message),
      onHttpException: () => {
        setError(message)

        return false
      },
      onNetworkError: () => {
        setError(message)

        return false
      },
      onSuccess: () => setSelected(undefined),
    })
  }

  const restoreItem = useEventCallback((item: LifecycleItem) =>
    remove(item, "trash"),
  )

  const selectItem = useEventCallback((item: LifecycleItem) => {
    setError("")
    setSelected(item)
  })

  const closeDialog = useEventCallback(() => setSelected(undefined))

  const deleteSelected = useEventCallback(() => {
    if (selected) remove(selected, "permanent")
  })

  return (
    <>
      {!selected && error && (
        <Text role="alert" tone="destructive">
          {error}
        </Text>
      )}
      {items.length === 0 && (
        <Text tone="muted" size="small">
          {view === "trash" ? "Trash is empty." : "No drafts yet."}
        </Text>
      )}
      {items.map((item) => (
        <HStack key={`${item.kind}:${item.id}`} xstyle={lifecycleRow}>
          <Box xstyle={styles.utilityCopy}>
            <Text size="small" xstyle={styles.utilityTitle}>
              {item.title}
            </Text>
            <Text size="small" tone="muted" xstyle={styles.resourceKind}>
              {item.kind}
            </Text>
          </Box>
          <HStack xstyle={styles.utilityActions}>
            {view === "drafts" ? (
              <Button
                variant="outline"
                size="sm"
                onClick={item.edit}
                aria-label={`Edit ${item.title}`}
              >
                Edit
              </Button>
            ) : (
              <TrashActions
                item={item}
                busy={form.processing}
                onRestore={restoreItem}
                onDelete={selectItem}
              />
            )}
          </HStack>
        </HStack>
      ))}
      {selected && (
        <WorkspaceDialog
          title={`Permanently delete ${selected.title}?`}
          description={deleteDescriptions[selected.kind]}
          onClose={closeDialog}
        >
          {error && (
            <Text role="alert" tone="destructive">
              {error}
            </Text>
          )}
          <DialogFooter>
            <Button variant="outline" onClick={closeDialog}>
              Cancel
            </Button>
            <Button
              variant="destructive"
              disabled={form.processing}
              onClick={deleteSelected}
            >
              Delete permanently
            </Button>
          </DialogFooter>
        </WorkspaceDialog>
      )}
    </>
  )
}

const lifecycleRow = [styles.utilityRow, styles.lifecycleRow]

export function TrashActions({
  item,
  busy,
  onRestore,
  onDelete,
}: {
  item: LifecycleItem
  busy: boolean
  onRestore: (item: LifecycleItem) => void
  onDelete: (item: LifecycleItem) => void
}) {
  const restore = useEventCallback(() => onRestore(item))

  const confirmDelete = useEventCallback(() => onDelete(item))

  return (
    <>
      <Button
        variant="outline"
        size="sm"
        disabled={busy}
        onClick={restore}
        aria-label={`Restore ${item.title}`}
      >
        Restore
      </Button>
      <Button
        variant="ghost"
        size="sm"
        disabled={busy}
        onClick={confirmDelete}
        aria-label={`Delete permanently: ${item.title}`}
      >
        Delete permanently
      </Button>
    </>
  )
}
