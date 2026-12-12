import { useForm } from "@inertiajs/react"
import { useState } from "react"

import { Box } from "@/components/ui/box"
import { Button } from "@/components/ui/button"
import { DialogFooter } from "@/components/ui/dialog"
import { HStack } from "@/components/ui/hstack"
import { Text } from "@/components/ui/text"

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
        <HStack
          key={`${item.kind}:${item.id}`}
          xstyle={[styles.utilityRow, styles.lifecycleRow]}
        >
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
              <>
                <Button
                  variant="outline"
                  size="sm"
                  disabled={form.processing}
                  onClick={() => remove(item, "trash")}
                  aria-label={`Restore ${item.title}`}
                >
                  Restore
                </Button>
                <Button
                  variant="ghost"
                  size="sm"
                  disabled={form.processing}
                  onClick={() => {
                    setError("")
                    setSelected(item)
                  }}
                  aria-label={`Delete permanently: ${item.title}`}
                >
                  Delete permanently
                </Button>
              </>
            )}
          </HStack>
        </HStack>
      ))}
      {selected && (
        <WorkspaceDialog
          title={`Permanently delete ${selected.title}?`}
          description={deleteDescriptions[selected.kind]}
          onClose={() => setSelected(undefined)}
        >
          {error && (
            <Text role="alert" tone="destructive">
              {error}
            </Text>
          )}
          <DialogFooter>
            <Button variant="outline" onClick={() => setSelected(undefined)}>
              Cancel
            </Button>
            <Button
              variant="destructive"
              disabled={form.processing}
              onClick={() => remove(selected, "permanent")}
            >
              Delete permanently
            </Button>
          </DialogFooter>
        </WorkspaceDialog>
      )}
    </>
  )
}
