import { Form } from "@inertiajs/react"
import { useRef, useState } from "react"

import { Badge } from "@/components/ui/badge"
import { Box } from "@/components/ui/box"
import { Button } from "@/components/ui/button"
import { DialogFooter, DialogPanel } from "@/components/ui/dialog"
import { Input } from "@/components/ui/input"
import { Label } from "@/components/ui/label"
import { Text } from "@/components/ui/text"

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
                <Form
                  action={`${base}/members/${member.userId}`}
                  method="delete"
                  options={{ preserveScroll: true }}
                  onStart={() => setRemovalError("")}
                  onError={() =>
                    setRemovalError(
                      `Could not remove ${member.email}. Try again.`,
                    )
                  }
                  onHttpException={() => {
                    setRemovalError(
                      `Could not remove ${member.email}. Try again.`,
                    )

                    return false
                  }}
                  onNetworkError={() => {
                    setRemovalError(
                      `Could not remove ${member.email}. Try again.`,
                    )

                    return false
                  }}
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
              )}
            </Box>
          ))}
        </Box>
        <Box
          render={<section />}
          aria-labelledby="add-member-heading"
          xstyle={styles.section}
        >
          <Text
            id="add-member-heading"
            role="heading"
            aria-level={3}
            size="small"
            variant="label"
          >
            Add a member
          </Text>
          <Form
            action={`${base}/members`}
            method="post"
            options={{ preserveScroll: true }}
            onError={() => emailInput.current?.focus()}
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
