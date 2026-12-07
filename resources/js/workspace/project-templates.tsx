import { Form } from "@inertiajs/react"
import { useState } from "react"

import { Box } from "@/components/ui/box"
import { Button } from "@/components/ui/button"
import { DialogFooter, DialogPanel } from "@/components/ui/dialog"
import { Input } from "@/components/ui/input"
import { Label } from "@/components/ui/label"
import { Text } from "@/components/ui/text"

import { styles } from "./editor.styles"
import { WorkspaceDialog } from "./editors"

export interface ProjectTemplate {
  id: string
  name: string
}

const copyRules =
  "Copies project color, active sections (even empty ones), and open active tasks in order. Tasks keep their titles, descriptions, priorities, section placement, and subtask links. Skips completed, draft, and trashed items and their descendants. Does not copy labels, dates, times, durations, repeats, reminders, or assignees."

export function ProjectTemplates({
  base,
  templates,
  source,
  hasAccount,
  onClose,
}: {
  base: string
  templates: ProjectTemplate[]
  source?: ProjectTemplate
  hasAccount: boolean
  onClose: () => void
}) {
  return (
    <WorkspaceDialog
      title={source ? "Save as template" : "Project templates"}
      description={
        hasAccount
          ? "Only your account can use its templates in this workspace. Projects you create from them follow normal workspace access."
          : "Templates need a signed-in account. Anonymous workspace access does not identify a private owner."
      }
      onClose={onClose}
    >
      {hasAccount && (
        <DialogPanel xstyle={styles.fields}>
          <Text size="small" tone="muted">
            {copyRules}
          </Text>
          {source ? (
            <Form
              action={`${base}/projects/${source.id}/template`}
              method="post"
              options={{ preserveScroll: true }}
              onSuccess={onClose}
            >
              {({ processing }) => (
                <Box xstyle={styles.field}>
                  <Text xstyle={styles.wrap}>
                    Save a snapshot named <strong>{source.name}</strong>. Later
                    project changes do not change this template.
                  </Text>
                  <Button type="submit" disabled={processing}>
                    Save template
                  </Button>
                </Box>
              )}
            </Form>
          ) : (
            <TemplateLibrary
              base={base}
              templates={templates}
              onProjectCreated={onClose}
            />
          )}
        </DialogPanel>
      )}
      <DialogFooter xstyle={styles.footer}>
        <Button type="button" variant="outline" onClick={onClose}>
          Close
        </Button>
      </DialogFooter>
    </WorkspaceDialog>
  )
}

function TemplateLibrary({
  base,
  templates,
  onProjectCreated,
}: {
  base: string
  templates: ProjectTemplate[]
  onProjectCreated: () => void
}) {
  const [action, setAction] = useState<{
    kind: "create" | "delete"
    id: string
  }>()

  const selected = templates.find((template) => template.id === action?.id)

  if (selected && action) {
    return (
      <TemplateAction
        key={`${action.kind}:${selected.id}`}
        endpoint={`${base}/project-templates/${selected.id}`}
        name={selected.name}
        deleting={action.kind === "delete"}
        onCancel={() => setAction(undefined)}
        onSuccess={
          action.kind === "create"
            ? onProjectCreated
            : () => setAction(undefined)
        }
      />
    )
  }

  if (templates.length === 0) {
    return (
      <Text tone="muted">
        No templates yet. Open an active project to save one.
      </Text>
    )
  }

  return (
    <Box render={<ul />} xstyle={styles.memberList}>
      {templates.map((template) => (
        <Box render={<li />} key={template.id} xstyle={styles.section}>
          <Text variant="label" xstyle={styles.wrap}>
            {template.name}
          </Text>
          <Box xstyle={styles.checks}>
            <Button
              type="button"
              variant="outline"
              aria-label={`Use template ${template.name}`}
              onClick={() => setAction({ kind: "create", id: template.id })}
            >
              Use template
            </Button>
            <Button
              type="button"
              variant="ghost"
              aria-label={`Delete template ${template.name}`}
              onClick={() => setAction({ kind: "delete", id: template.id })}
            >
              Delete
            </Button>
          </Box>
        </Box>
      ))}
    </Box>
  )
}

function TemplateAction({
  endpoint,
  name,
  deleting,
  onCancel,
  onSuccess,
}: {
  endpoint: string
  name: string
  deleting: boolean
  onCancel: () => void
  onSuccess: () => void
}) {
  return (
    <Form
      action={deleting ? endpoint : `${endpoint}/projects`}
      method={deleting ? "delete" : "post"}
      options={{ preserveScroll: deleting }}
      onSuccess={onSuccess}
    >
      {({ errors, processing }) => (
        <Box xstyle={styles.field}>
          {deleting ? (
            <Text xstyle={styles.wrap}>
              Delete <strong>{name}</strong>? This does not delete any projects.
            </Text>
          ) : (
            <>
              <Label htmlFor="template-project-name">Project name</Label>
              <Input
                id="template-project-name"
                name="name"
                defaultValue={name}
                required
                maxLength={255}
                aria-invalid={Boolean(errors.name)}
                aria-describedby={
                  errors.name ? "template-project-error" : undefined
                }
              />
              {errors.name && (
                <Text
                  id="template-project-error"
                  role="alert"
                  xstyle={styles.errors}
                >
                  {errors.name}
                </Text>
              )}
            </>
          )}
          <Box xstyle={styles.checks}>
            <Button
              type="button"
              variant="outline"
              onClick={onCancel}
              disabled={processing}
            >
              Cancel
            </Button>
            <Button
              type="submit"
              variant={deleting ? "destructive" : "default"}
              disabled={processing}
            >
              {deleting ? "Delete template" : "Create project"}
            </Button>
          </Box>
        </Box>
      )}
    </Form>
  )
}
