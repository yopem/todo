import type { ChangeEvent } from "react"

import * as stylex from "@stylexjs/stylex"
import { useRef, useState, type SubmitEvent } from "react"

import { Box } from "@/components/ui/box"
import { Button } from "@/components/ui/button"
import { DialogFooter, DialogPanel } from "@/components/ui/dialog"
import { Input } from "@/components/ui/input"
import { Label } from "@/components/ui/label"
import { Text } from "@/components/ui/text"
import { useEventCallback } from "@/hooks/use-event-callback"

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
  const nameInput = useRef<HTMLInputElement>(null)
  const [name, setName] = useState(filter?.name ?? "")
  const [query, setQuery] = useState(filter?.query ?? "")
  const [error, setError] = useState("")
  const [invalidField, setInvalidField] = useState<"name" | "query">()
  const queryInput = useRef<HTMLInputElement>(null)
  const [confirmDelete, setConfirmDelete] = useState(false)

  const save = useEventCallback((event: SubmitEvent<HTMLFormElement>) => {
    event.preventDefault()

    if (!name.trim()) {
      setInvalidField("name")
      setError("Enter a name.")
      nameInput.current?.focus()

      return
    }

    const result = compileSavedFilter(query)

    if (!result.ok) {
      setInvalidField("query")
      setError(result.error)
      queryInput.current?.focus()

      return
    }

    setInvalidField(undefined)

    const saved = onSave({
      id: filter?.id ?? `filter:${crypto.randomUUID()}`,
      name: name.trim(),
      query: query.trim(),
    })

    if (!saved) setError("Could not save the filter in this browser.")
  })

  const remove = useEventCallback(() => {
    if (!filter) return

    if (!confirmDelete) {
      setConfirmDelete(true)

      return
    }

    setInvalidField(undefined)

    if (!onDelete(filter)) setError("Could not delete the filter.")
  })

  const changeName = useEventCallback((event: ChangeEvent<HTMLInputElement>) =>
    setName(event.target.value),
  )

  const changeQuery = useEventCallback((event: ChangeEvent<HTMLInputElement>) =>
    setQuery(event.target.value),
  )

  return (
    <WorkspaceDialog
      title={filter ? "Edit filter" : "Add filter"}
      initialFocus={nameInput}
      onClose={onClose}
    >
      <form onSubmit={save} {...stylex.props(styles.form)}>
        <DialogPanel xstyle={styles.fields}>
          {error && (
            <Text id="filter-error" role="alert" xstyle={styles.errors}>
              {error}
            </Text>
          )}
          <Box xstyle={styles.field}>
            <Label htmlFor="filter-name">Name</Label>
            <Input
              id="filter-name"
              aria-invalid={invalidField === "name" || undefined}
              aria-describedby={
                invalidField === "name" ? "filter-error" : undefined
              }
              ref={nameInput}
              value={name}
              onChange={changeName}
              required
              maxLength={100}
            />
          </Box>
          <Box xstyle={styles.field}>
            <Label htmlFor="filter-query">Query</Label>
            <Input
              id="filter-query"
              ref={queryInput}
              aria-invalid={invalidField === "query" || undefined}
              aria-describedby={
                invalidField === "query"
                  ? "filter-query-help filter-query-example filter-error"
                  : "filter-query-help filter-query-example"
              }
              value={query}
              onChange={changeQuery}
              required
              maxLength={500}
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
              >
                {confirmDelete ? "Confirm delete filter" : "Delete filter"}
              </Button>
            </Box>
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
