import * as stylex from "@stylexjs/stylex"
import { useState, type SubmitEvent } from "react"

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
  onSave,
  onDelete,
  onClose,
}: {
  filter?: SavedFilter
  onSave: (filter: SavedFilter) => boolean
  onDelete: (filter: SavedFilter) => boolean
  onClose: () => void
}) {
  const [name, setName] = useState(filter?.name ?? "")
  const [query, setQuery] = useState(filter?.query ?? "")
  const [error, setError] = useState("")
  const [confirmDelete, setConfirmDelete] = useState(false)

  function save(event: SubmitEvent<HTMLFormElement>) {
    event.preventDefault()

    if (!name.trim()) {
      setError("Enter a name.")

      return
    }

    const result = compileSavedFilter(query)

    if (!result.ok) {
      setError(result.error)

      return
    }

    const saved = onSave({
      id: filter?.id ?? `filter:${crypto.randomUUID()}`,
      name: name.trim(),
      query: query.trim(),
    })

    if (!saved) setError("Could not save the filter in this browser.")
  }

  function remove() {
    if (!filter) return

    if (!confirmDelete) {
      setConfirmDelete(true)

      return
    }

    if (!onDelete(filter)) setError("Could not delete the filter.")
  }

  return (
    <WorkspaceDialog
      title={filter ? "Edit filter" : "Add filter"}
      description='All terms must match. Example: "release plan" priority:p1 due:overdue.'
      onClose={onClose}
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
              value={name}
              onChange={(event) => setName(event.target.value)}
              required
              maxLength={100}
            />
          </Box>
          <Box xstyle={styles.field}>
            <Label htmlFor="filter-query">Query</Label>
            <Input
              id="filter-query"
              value={query}
              onChange={(event) => setQuery(event.target.value)}
              required
              maxLength={500}
            />
            <Text tone="muted" size="small">
              Use text, priority, due, project, label, or is terms.
            </Text>
          </Box>
        </DialogPanel>
        <DialogFooter>
          {filter && (
            <Button
              type="button"
              variant={confirmDelete ? "destructive" : "ghost"}
              onClick={remove}
            >
              {confirmDelete ? "Confirm delete filter" : "Delete filter"}
            </Button>
          )}
          <Button type="button" variant="outline" onClick={onClose}>
            Cancel
          </Button>
          <Button type="submit">
            {filter ? "Save changes" : "Add filter"}
          </Button>
        </DialogFooter>
      </form>
    </WorkspaceDialog>
  )
}
