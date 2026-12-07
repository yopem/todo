import { useForm } from "@inertiajs/react"
import * as stylex from "@stylexjs/stylex"

import { Box } from "@/components/ui/box"
import { Button } from "@/components/ui/button"
import { Checkbox } from "@/components/ui/checkbox"
import { DialogFooter, DialogPanel } from "@/components/ui/dialog"
import { Label } from "@/components/ui/label"
import { Text } from "@/components/ui/text"

import type { Project } from "./domain"
import type { Member } from "./workspace-members"

import { styles } from "./editor.styles"
import { WorkspaceDialog } from "./editors"

export function ProjectAccess({
  base,
  project,
  members,
  memberIds,
  onClose,
}: {
  base: string
  project: Project
  members: Member[]
  memberIds?: string[]
  onClose: () => void
}) {
  const form = useForm({
    restricted: memberIds !== undefined,
    member_ids: memberIds ?? [],
  })

  const selectable = members.filter(({ role }) => role === "member")
  const error = form.errors.restricted ?? form.errors.member_ids

  return (
    <WorkspaceDialog
      title="Project access"
      description={`${project.name}: All workspace members have access unless you restrict this project. The owner always has access.`}
      onClose={onClose}
    >
      <form
        {...stylex.props(styles.form)}
        onSubmit={(event) => {
          event.preventDefault()
          form.transform(({ restricted, member_ids }) => ({
            restricted,
            member_ids: restricted ? member_ids : [],
          }))
          form.patch(`${base}/projects/${project.id}/access`, {
            preserveScroll: true,
            onSuccess: onClose,
          })
        }}
      >
        <DialogPanel xstyle={styles.fields}>
          <Label>
            <Checkbox
              checked={form.data.restricted}
              disabled={form.processing}
              onCheckedChange={(checked) => form.setData("restricted", checked)}
            />
            Restrict this project
          </Label>
          {form.data.restricted && (
            <Box
              role="group"
              aria-label="Members with access"
              xstyle={styles.field}
            >
              {selectable.map(({ userId, email }) => (
                <Label key={userId} xstyle={styles.wrap}>
                  <Checkbox
                    checked={form.data.member_ids.includes(userId)}
                    disabled={form.processing}
                    onCheckedChange={(checked) =>
                      form.setData(
                        "member_ids",
                        checked
                          ? [...form.data.member_ids, userId]
                          : form.data.member_ids.filter((id) => id !== userId),
                      )
                    }
                  />
                  {email}
                </Label>
              ))}
              {selectable.length === 0 && (
                <Text tone="muted">No other workspace members.</Text>
              )}
              <Text size="small" tone="muted">
                Restricting this project stops calendar sync for this workspace.
                It does not remove events already copied to an external
                calendar.
              </Text>
            </Box>
          )}
          {error && (
            <Text role="alert" tone="destructive">
              {error}
            </Text>
          )}
        </DialogPanel>
        <DialogFooter xstyle={styles.footer}>
          <Button type="button" variant="outline" onClick={onClose}>
            Cancel
          </Button>
          <Button type="submit" disabled={form.processing}>
            Save access
          </Button>
        </DialogFooter>
      </form>
    </WorkspaceDialog>
  )
}
