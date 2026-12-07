import { Form, Head, Link } from "@inertiajs/react"
import * as stylex from "@stylexjs/stylex"

import { ThemeSwitcher } from "@/components/theme-switcher"
import { Box } from "@/components/ui/box"
import { Button } from "@/components/ui/button"
import { Heading } from "@/components/ui/heading"
import { HStack } from "@/components/ui/hstack"
import { Input } from "@/components/ui/input"
import { Label } from "@/components/ui/label"
import { Stack } from "@/components/ui/stack"
import { Text } from "@/components/ui/text"

const styles = stylex.create({
  content: {
    inlineSize: "min(36rem, calc(100% - 2rem))",
    marginInline: "auto",
    marginBlock: "48px",
  },
})

export function Workspaces({
  authEnabled,
  workspaces,
}: {
  authEnabled: boolean
  workspaces: { id: string; name: string }[]
}) {
  return (
    <Box render={<main />}>
      <Head title="Workspaces" />
      <Stack xstyle={styles.content}>
        <HStack>
          <Heading render={<h1 />}>Workspaces</Heading>
          <ThemeSwitcher />
          {authEnabled && (
            <Form method="post" action="/auth/logout">
              <Button variant="outline" type="submit">
                Sign out
              </Button>
            </Form>
          )}
        </HStack>
        {workspaces.length === 0 ? (
          <Text tone="muted">
            {authEnabled
              ? "Create a workspace or ask an owner to add you."
              : "Create a workspace to get started."}
          </Text>
        ) : (
          <Box render={<ul />} aria-label="Your workspaces">
            {workspaces.map((workspace) => (
              <Box render={<li />} key={workspace.id}>
                <Button
                  variant="ghost"
                  render={<Link href={`/workspaces/${workspace.id}`} />}
                >
                  {workspace.name}
                </Button>
              </Box>
            ))}
          </Box>
        )}
        <Form method="post" action="/workspaces" resetOnSuccess>
          {({ errors, processing }) => (
            <Stack>
              <Label htmlFor="workspace-name">Workspace name</Label>
              <Input id="workspace-name" name="name" required maxLength={255} />
              {errors.name && <Text role="alert">{errors.name}</Text>}
              <Button type="submit" disabled={processing}>
                Create workspace
              </Button>
            </Stack>
          )}
        </Form>
      </Stack>
    </Box>
  )
}
