import { Form } from "@inertiajs/react"
import { useRef, useState } from "react"

import { Badge } from "@/components/ui/badge"
import { Box } from "@/components/ui/box"
import { Button } from "@/components/ui/button"
import { DialogFooter, DialogPanel } from "@/components/ui/dialog"
import { Heading } from "@/components/ui/heading"
import { Input } from "@/components/ui/input"
import { Label } from "@/components/ui/label"
import { Text } from "@/components/ui/text"
import { useEventCallback } from "@/hooks/use-event-callback"

import { styles } from "./editor.styles"
import { WorkspaceDialog } from "./editors"

export interface Member {
  userId: string
  name: string
  email: string
  role: "owner" | "member"
}

export function WorkspaceMembers({
  base,
  members,
  onClose,
}: {
  base: string
  members: Member[]
  onClose: () => void
}) {
  const [removalError, setRemovalError] = useState("")
  const emailInput = useRef<HTMLInputElement>(null)

  const focusEmail = useEventCallback(() => emailInput.current?.focus())

  return (
    <WorkspaceDialog title="Members" onClose={onClose}>
      <DialogPanel xstyle={styles.fields}>
        {removalError && (
          <Text role="alert" xstyle={styles.errors}>
            {removalError}
          </Text>
        )}
        <Box
          render={<ul />}
          aria-label="Workspace members"
          xstyle={styles.memberList}
        >
          {members.map((member) => (
            <Box render={<li />} key={member.userId} xstyle={styles.memberRow}>
              <Box>
                <Box xstyle={styles.memberName}>
                  <Text variant="label" xstyle={styles.wrap}>
                    {member.name}
                  </Text>
                  {member.role === "owner" && (
                    <Badge variant="secondary" size="sm">
                      Owner
                    </Badge>
                  )}
                </Box>
                <Text tone="muted" size="small" xstyle={styles.wrap}>
                  {member.email}
                </Text>
              </Box>
              {member.role !== "owner" && (
                <RemoveMember
                  base={base}
                  member={member}
                  setRemovalError={setRemovalError}
                />
              )}
            </Box>
          ))}
        </Box>
        <Box
          render={<section />}
          aria-labelledby="add-member-heading"
          xstyle={styles.section}
        >
          <Heading
            id="add-member-heading"
            render={<h3>Add a member</h3>}
            xstyle={styles.sectionLabel}
          />
          <Form
            action={`${base}/members`}
            method="post"
            options={memberOptions}
            onError={focusEmail}
            resetOnSuccess
          >
            {({ errors, processing }) => (
              <Box xstyle={styles.field}>
                <Box xstyle={styles.memberForm}>
                  <Box xstyle={styles.field}>
                    <Label htmlFor="member-email">Member email</Label>
                    <Input
                      id="member-email"
                      ref={emailInput}
                      name="email"
                      type="email"
                      aria-invalid={errors.email ? true : undefined}
                      aria-describedby={
                        errors.email ? "member-email-error" : undefined
                      }
                      required
                      maxLength={255}
                    />
                  </Box>
                  <Button type="submit" disabled={processing}>
                    Add member
                  </Button>
                </Box>
                {errors.email && (
                  <Text
                    id="member-email-error"
                    role="alert"
                    tone="destructive"
                    size="small"
                    xstyle={styles.wrap}
                  >
                    {errors.email}
                  </Text>
                )}
              </Box>
            )}
          </Form>
        </Box>
      </DialogPanel>
      <DialogFooter xstyle={styles.footer}>
        <Button type="button" variant="outline" onClick={onClose}>
          Done
        </Button>
      </DialogFooter>
    </WorkspaceDialog>
  )
}

const memberOptions = { preserveScroll: true }

export function RemoveMember({
  base,
  member,
  setRemovalError,
}: {
  base: string
  member: Member
  setRemovalError: (message: string) => void
}) {
  const clearError = useEventCallback(() => setRemovalError(""))

  const reportError = useEventCallback(() => {
    setRemovalError(`Could not remove ${member.email}. Try again.`)

    return false
  })

  return (
    <Form
      action={`${base}/members/${member.userId}`}
      method="delete"
      options={memberOptions}
      onStart={clearError}
      onError={reportError}
      onHttpException={reportError}
      onNetworkError={reportError}
    >
      {({ processing }) => (
        <Button
          type="submit"
          size="sm"
          variant="destructive-outline"
          disabled={processing}
          aria-label={`Remove ${member.email}`}
        >
          Remove
        </Button>
      )}
    </Form>
  )
}
