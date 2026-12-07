import { Form, Head, Link } from "@inertiajs/react"
import * as stylex from "@stylexjs/stylex"
import { ChevronRight, Layers, Plus } from "lucide-react"
import { useRef } from "react"

import { ThemeSwitcher } from "@/components/theme-switcher"
import { Box } from "@/components/ui/box"
import { Button } from "@/components/ui/button"
import {
  Dialog,
  DialogClose,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogPanel,
  DialogPopup,
  DialogTitle,
  DialogTrigger,
} from "@/components/ui/dialog"
import {
  Empty,
  EmptyContent,
  EmptyDescription,
  EmptyHeader,
  EmptyMedia,
} from "@/components/ui/empty"
import { Heading } from "@/components/ui/heading"
import { HStack } from "@/components/ui/hstack"
import { Input } from "@/components/ui/input"
import { Label } from "@/components/ui/label"
import { Stack } from "@/components/ui/stack"
import { Text } from "@/components/ui/text"
import { tokens } from "@/styles/tokens.stylex"

const styles = stylex.create({
  content: {
    inlineSize: "min(36rem, calc(100% - 2rem))",
    marginInline: "auto",
    marginBlock: `calc(${tokens["--spacing"]} * 8)`,
  },
  account: { marginInlineStart: "auto" },
  workspaceItem: {
    marginBlockStart: {
      default: null,
      ":not(:first-child)": `calc(${tokens["--spacing"]} * 2)`,
    },
  },
  workspaceLink: {
    display: "flex",
    alignItems: "center",
    justifyContent: "space-between",
    gap: `calc(${tokens["--spacing"]} * 3)`,
    minBlockSize: "2.75rem",
    padding: `calc(${tokens["--spacing"]} * 3)`,
    border: `1px solid ${tokens["--border"]}`,
    borderRadius: tokens["--radius"],
    backgroundColor: {
      default: tokens["--card"],
      ":hover": tokens["--accent"],
    },
    outlineColor: tokens["--ring"],
    overflowWrap: "anywhere",
  },
  workspaceArrow: { flexShrink: 0, color: tokens["--muted-foreground"] },
})

export function Workspaces({
  authEnabled,
  workspaces,
}: {
  authEnabled: boolean
  workspaces: { id: string; name: string }[]
}) {
  const nameInput = useRef<HTMLInputElement>(null)

  const createTrigger = (
    <DialogTrigger render={<Button variant="outline" />}>
      <Plus size={16} aria-hidden="true" /> New workspace
    </DialogTrigger>
  )

  return (
    <Box render={<main />}>
      <Head title="Workspaces" />
      <Stack xstyle={styles.content}>
        <HStack xstyle={styles.account}>
          <ThemeSwitcher />
          {authEnabled && (
            <Form method="post" action="/auth/logout">
              <Button variant="outline" type="submit">
                Sign out
              </Button>
            </Form>
          )}
        </HStack>
        <Heading render={<h1>Workspaces</h1>} />
        <Dialog>
          {workspaces.length > 0 ? (
            <>
              <Text tone="muted">Choose a workspace to open.</Text>
              <Box render={<nav />} aria-label="Your workspaces">
                <Box render={<ul />}>
                  {workspaces.map((workspace) => (
                    <Box
                      render={<li />}
                      key={workspace.id}
                      xstyle={styles.workspaceItem}
                    >
                      <Link
                        href={`/workspaces/${workspace.id}`}
                        {...stylex.props(styles.workspaceLink)}
                      >
                        <Box render={<span />}>{workspace.name}</Box>
                        <ChevronRight
                          size={16}
                          aria-hidden="true"
                          {...stylex.props(styles.workspaceArrow)}
                        />
                      </Link>
                    </Box>
                  ))}
                </Box>
              </Box>
              <Box>{createTrigger}</Box>
            </>
          ) : (
            <Empty>
              <EmptyHeader>
                <EmptyMedia variant="icon" aria-hidden="true">
                  <Layers size={18} />
                </EmptyMedia>
                <Heading>No workspaces yet</Heading>
                <EmptyDescription>
                  {authEnabled
                    ? "Ask an owner for access, or create a workspace of your own."
                    : "You can create a workspace whenever you need one."}
                </EmptyDescription>
              </EmptyHeader>
              <EmptyContent>{createTrigger}</EmptyContent>
            </Empty>
          )}
          <DialogPopup initialFocus={nameInput} showCloseButton={false}>
            <DialogHeader>
              <DialogTitle>Create workspace</DialogTitle>
              <DialogDescription>
                Enter a name for your workspace.
              </DialogDescription>
            </DialogHeader>
            <Form
              method="post"
              action="/workspaces"
              resetOnSuccess
              onError={() => nameInput.current?.focus()}
            >
              {({ errors, processing }) => (
                <>
                  <DialogPanel>
                    <Stack>
                      <Label htmlFor="workspace-name">Workspace name</Label>
                      <Input
                        ref={nameInput}
                        id="workspace-name"
                        name="name"
                        required
                        maxLength={255}
                        aria-invalid={Boolean(errors.name)}
                        aria-describedby={
                          errors.name ? "workspace-name-error" : undefined
                        }
                      />
                      {errors.name && (
                        <Text
                          id="workspace-name-error"
                          tone="destructive"
                          role="alert"
                        >
                          {errors.name}
                        </Text>
                      )}
                    </Stack>
                  </DialogPanel>
                  <DialogFooter variant="bare">
                    <DialogClose render={<Button variant="outline" />}>
                      Cancel
                    </DialogClose>
                    <Button type="submit" disabled={processing}>
                      Create workspace
                    </Button>
                  </DialogFooter>
                </>
              )}
            </Form>
          </DialogPopup>
        </Dialog>
      </Stack>
    </Box>
  )
}
