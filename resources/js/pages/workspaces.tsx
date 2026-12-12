import { Form, Head, Link } from "@inertiajs/react"
import * as stylex from "@stylexjs/stylex"
import { ChevronRightIcon, LayersIcon, PlusIcon } from "lucide-react"
import { useRef } from "react"

import { StandalonePage, standaloneStyles } from "@/components/standalone-page"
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
import { useEventCallback } from "@/hooks/use-event-callback"
import { tokens } from "@/styles/tokens.stylex"

const styles = stylex.create({
  intro: {
    display: "flex",
    alignItems: "center",
    gap: `calc(${tokens["--spacing"]} * 4)`,
    justifyContent: "space-between",
    flexWrap: "wrap",
  },
  description: {
    marginBlockStart: tokens["--spacing"],
  },
  directory: {
    border: `1px solid ${tokens["--border"]}`,
    borderRadius: tokens["--radius"],
    overflow: "hidden",
  },
  workspaceItem: {
    borderBlockStart: {
      default: null,
      ":not(:first-child)": `1px solid ${tokens["--border"]}`,
    },
  },
  workspaceLink: {
    display: "flex",
    alignItems: "center",
    justifyContent: "space-between",
    gap: `calc(${tokens["--spacing"]} * 3)`,
    minBlockSize: "3rem",
    padding: `calc(${tokens["--spacing"]} * 3)`,
    backgroundColor: {
      default: null,
      ":hover": tokens["--accent"],
    },
    outline: {
      default: null,
      ":focus-visible": `2px solid ${tokens["--ring"]}`,
    },
    outlineOffset: "-2px",
    fontSize: "0.875rem",
    fontWeight: 500,
    overflowWrap: "anywhere",
  },
  workspaceIcon: { flexShrink: 0, color: tokens["--muted-foreground"] },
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
    <DialogTrigger render={<Button />}>
      <PlusIcon size={16} aria-hidden="true" /> New workspace
    </DialogTrigger>
  )

  const focusName = useEventCallback(() => nameInput.current?.focus())

  return (
    <StandalonePage
      titleId="workspaces-title"
      actions={
        <HStack>
          <ThemeSwitcher />
          {authEnabled && (
            <Form method="post" action="/auth/logout">
              <Button variant="outline" type="submit">
                Log out
              </Button>
            </Form>
          )}
        </HStack>
      }
    >
      <Head title="Workspaces · Todo" />
      <Dialog>
        <Stack>
          <Box render={<div {...stylex.props(styles.intro)} />}>
            <Box>
              <Heading
                id="workspaces-title"
                render={<h1>Workspaces</h1>}
                xstyle={standaloneStyles.title}
              />
              {workspaces.length > 0 && (
                <Text tone="muted" size="small" xstyle={styles.description}>
                  Choose a workspace to open.
                </Text>
              )}
            </Box>
            {workspaces.length > 0 && createTrigger}
          </Box>
          {workspaces.length > 0 ? (
            <Box render={<nav />} aria-label="Your workspaces">
              <Box render={<ul {...stylex.props(styles.directory)} />}>
                {workspaces.map((workspace) => (
                  <Box
                    render={<li {...stylex.props(styles.workspaceItem)} />}
                    key={workspace.id}
                  >
                    <Link
                      href={`/workspaces/${workspace.id}`}
                      {...stylex.props(styles.workspaceLink)}
                    >
                      <HStack>
                        <LayersIcon
                          size={16}
                          aria-hidden="true"
                          {...stylex.props(styles.workspaceIcon)}
                        />
                        <Box render={<span />}>{workspace.name}</Box>
                      </HStack>
                      <ChevronRightIcon
                        size={16}
                        aria-hidden="true"
                        {...stylex.props(styles.workspaceIcon)}
                      />
                    </Link>
                  </Box>
                ))}
              </Box>
            </Box>
          ) : (
            <Empty>
              <EmptyHeader>
                <EmptyMedia variant="icon" aria-hidden="true">
                  <LayersIcon size={18} />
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
        </Stack>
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
            onError={focusName}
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
    </StandalonePage>
  )
}
