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
  const [confirmDelete, setConfirmDelete] = useState(false)

  function save(event: SubmitEvent<HTMLFormElement>) {
    event.preventDefault()

    if (!name.trim()) {
      setError("Enter a name.")

      return
    }

    const syntax = query === filter?.query ? filter.syntax : "expression"

    const result = compileSavedFilter(query, syntax ?? "legacy")

    if (!result.ok) {
      setError(result.error)

      return
    }

    const saved = onSave({
      id: filter?.id ?? `filter:${crypto.randomUUID()}`,
      name: name.trim(),
      query: query.trim(),
      syntax,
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
      initialFocus={nameInput}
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
              ref={nameInput}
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
              aria-describedby="filter-query-help filter-query-fields filter-query-example"
              value={query}
              onChange={(event) => setQuery(event.target.value)}
              required
              maxLength={500}
            />
            <Text id="filter-query-help" tone="muted" size="small">
              Use spaces or &amp; to require both terms, | for either term, and
              ! to exclude a term. Use parentheses to group terms and quotes for
              literal text. Operators apply in this order: !, &amp;, |.
            </Text>
            <Text id="filter-query-fields" tone="muted" size="small">
              Use priority:p1–p4, project:inbox or project:ID, label:ID, and
              due:today, due:tomorrow, due:overdue, due:upcoming, due:none, or
              due:YYYY-MM-DD. Filters show open tasks unless the query uses
              is:open or is:completed.
            </Text>
            <Text id="filter-query-example" tone="muted" size="small">
              Example:{" "}
              <code {...stylex.props(styles.queryExample)}>
                {'"release plan" & (due:overdue | due:tomorrow) & !priority:p4'}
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
