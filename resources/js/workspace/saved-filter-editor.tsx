import { router } from "@inertiajs/react"
import * as stylex from "@stylexjs/stylex"
import { useRef, useState, type SubmitEvent } from "react"

import { Box } from "@/components/ui/box"
import { Button } from "@/components/ui/button"
import { DialogFooter, DialogPanel } from "@/components/ui/dialog"
import { Input } from "@/components/ui/input"
import { Label } from "@/components/ui/label"
import { Text } from "@/components/ui/text"

import type { SavedFilter } from "./saved-filter-store"

import { styles } from "./editor.styles"
import { WorkspaceDialog } from "./editors"
import { compileSavedFilter } from "./saved-filters"

export function SavedFilterEditor({
  filter,
  syncBase,
  onSave,
  onDelete,
  onClose,
}: {
  filter?: SavedFilter
  syncBase?: string
  onSave: (filter: SavedFilter) => boolean
  onDelete: (filter: SavedFilter) => boolean
  onClose: () => void
}) {
  const nameInput = useRef<HTMLInputElement>(null)
  const [name, setName] = useState(filter?.name ?? "")
  const [query, setQuery] = useState(filter?.query ?? "")
  const [error, setError] = useState("")
  const [confirmDelete, setConfirmDelete] = useState(false)
  const [saving, setSaving] = useState(false)

  function sync(
    method: "post" | "patch" | "delete",
    data?: { name: string; query: string },
  ) {
    if (!syncBase || saving) return

    const message =
      method === "delete"
        ? "Could not delete the filter."
        : "Could not save the filter to your account."

    const href = filter ? `${syncBase}/${filter.id.slice(7)}` : syncBase

    setError("")
    setSaving(true)
    router.visit(href, {
      method,
      data,
      preserveState: true,
      preserveScroll: true,
      onSuccess: onClose,
      onError: (errors) => setError(errors.name ?? errors.query ?? message),
      onHttpException: reportFailure,
      onNetworkError: reportFailure,
      onFinish: () => setSaving(false),
    })

    function reportFailure() {
      setError(message)

      return false
    }
  }

  function save(event: SubmitEvent<HTMLFormElement>) {
    event.preventDefault()

    if (saving) return

    if (!name.trim()) {
      setError("Enter a name.")

      return
    }

    const result = compileSavedFilter(query)

    if (!result.ok) {
      setError(result.error)

      return
    }

    const values = { name: name.trim(), query: query.trim() }

    if (syncBase) {
      sync(filter ? "patch" : "post", values)

      return
    }

    const saved = onSave({
      id: filter?.id ?? `filter:${crypto.randomUUID()}`,
      ...values,
    })

    if (!saved) setError("Could not save the filter in this browser.")
  }

  function remove() {
    if (!filter || saving) return

    if (!confirmDelete) {
      setConfirmDelete(true)

      return
    }

    if (syncBase) sync("delete")
    else if (!onDelete(filter)) setError("Could not delete the filter.")
  }

  return (
    <WorkspaceDialog
      title={filter ? "Edit filter" : "Add filter"}
      description={
        syncBase
          ? "This filter syncs to your account in this workspace."
          : "This filter stays in this browser."
      }
      initialFocus={nameInput}
      onClose={() => {
        if (!saving) onClose()
      }}
    >
      <form onSubmit={save} {...stylex.props(styles.form)}>
        <DialogPanel xstyle={styles.fields}>
          {error && (
            <Text role="alert" xstyle={styles.errors}>
              {error}
            </Text>
          )}
          <Box xstyle={styles.field}>
            <Label htmlFor="filter-name">Name</Label>
            <Input
              id="filter-name"
              ref={nameInput}
              value={name}
              onChange={(event) => setName(event.target.value)}
              required
              maxLength={100}
              disabled={saving}
            />
          </Box>
          <Box xstyle={styles.field}>
            <Label htmlFor="filter-query">Query</Label>
            <Input
              id="filter-query"
              aria-describedby="filter-query-help filter-query-example"
              value={query}
              onChange={(event) => setQuery(event.target.value)}
              required
              maxLength={500}
              disabled={saving}
            />
            <Text id="filter-query-help" tone="muted" size="small">
              All terms must match. Use text or add terms with priority:, due:,
              project:, label:, or is:.
            </Text>
            <Text id="filter-query-example" tone="muted" size="small">
              Example:{" "}
              <code {...stylex.props(styles.queryExample)}>
                {'"release plan" priority:p1 due:overdue'}
              </code>
            </Text>
          </Box>
        </DialogPanel>
        <DialogFooter xstyle={styles.footer}>
          {filter && (
            <Box xstyle={styles.dangerAction}>
              <Button
                type="button"
                variant={confirmDelete ? "destructive" : "ghost"}
                onClick={remove}
                disabled={saving}
              >
                {confirmDelete ? "Confirm delete filter" : "Delete filter"}
              </Button>
            </Box>
          )}
          <Button
            type="button"
            variant="outline"
            onClick={onClose}
            disabled={saving}
          >
            Cancel
          </Button>
          <Button type="submit" disabled={saving}>
            {filter ? "Save changes" : "Add filter"}
          </Button>
        </DialogFooter>
      </form>
    </WorkspaceDialog>
  )
}
