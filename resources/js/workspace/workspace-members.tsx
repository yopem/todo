import { Form } from "@inertiajs/react"

import { Button } from "@/components/ui/button"
import { DialogFooter, DialogPanel } from "@/components/ui/dialog"
import { Input } from "@/components/ui/input"
import { Label } from "@/components/ui/label"
import { Stack } from "@/components/ui/stack"
import { Text } from "@/components/ui/text"

import { WorkspaceDialog } from "./editors"

export interface Member {
  userId: number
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
  return (
    <WorkspaceDialog title="Members" onClose={onClose}>
      <DialogPanel>
        <Stack>
          {members.map((member) => (
            <Stack key={member.userId}>
              <Stack>
                <Text>
                  {member.name}
                  {member.role === "owner" ? " (Owner)" : ""}
                </Text>
                <Text tone="muted">{member.email}</Text>
              </Stack>
              {member.role !== "owner" && (
                <Form
                  action={`${base}/members/${member.userId}`}
                  method="delete"
                  options={{ preserveScroll: true }}
                >
                  {({ processing }) => (
                    <Button
                      type="submit"
                      variant="outline"
                      disabled={processing}
                      aria-label={`Remove ${member.email}`}
                    >
                      Remove
                    </Button>
                  )}
                </Form>
              )}
            </Stack>
          ))}
          <Form
            action={`${base}/members`}
            method="post"
            options={{ preserveScroll: true }}
            resetOnSuccess
          >
            {({ errors, processing }) => (
              <Stack>
                <Label htmlFor="member-email">Member email</Label>
                <Input
                  id="member-email"
                  name="email"
                  type="email"
                  required
                  maxLength={255}
                />
                {errors.email && <Text role="alert">{errors.email}</Text>}
                <Button type="submit" disabled={processing}>
                  Add member
                </Button>
              </Stack>
            )}
          </Form>
        </Stack>
      </DialogPanel>
      <DialogFooter>
        <Button type="button" variant="outline" onClick={onClose}>
          Done
        </Button>
      </DialogFooter>
    </WorkspaceDialog>
  )
}
