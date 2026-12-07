import { Head } from "@inertiajs/react"
import * as stylex from "@stylexjs/stylex"

import { Box } from "@/components/ui/box"
import { Button } from "@/components/ui/button"
import {
  Empty,
  EmptyContent,
  EmptyDescription,
  EmptyHeader,
} from "@/components/ui/empty"
import { Heading } from "@/components/ui/heading"
import { HStack } from "@/components/ui/hstack"
import { Stack } from "@/components/ui/stack"
import { Text } from "@/components/ui/text"

const styles = stylex.create({
  frame: { blockSize: "100dvh" },
})

const errorCopy = new Map([
  [
    401,
    {
      title: "Sign in required",
      detail: "Open Workspaces to sign in and continue.",
    },
  ],
  [
    403,
    {
      title: "Access denied",
      detail:
        "You don't have permission to do this. Go to Workspaces to see what you can access.",
    },
  ],
  [
    404,
    {
      title: "Page not found",
      detail: "This page may have moved, or the link may be incorrect.",
    },
  ],
  [
    419,
    {
      title: "Page expired",
      detail: "Open the page again before you continue.",
    },
  ],
  [
    429,
    {
      title: "Too many requests",
      detail: "Wait a moment before you try again.",
    },
  ],
])

const fallback = {
  title: "Something went wrong",
  detail: "Todo couldn't open this page. Try again or go to Workspaces.",
}

export function ErrorPage({ error }: { error: { status: number } }) {
  const { status } = error
  const { title, detail } = errorCopy.get(status) ?? fallback
  const canRetry = status === 419 || status === 429 || status >= 500

  return (
    <Box render={<main />} aria-labelledby="error-title">
      <Head title={title} />
      <Stack xstyle={styles.frame}>
        <Empty>
          <EmptyHeader>
            <Text tone="muted">Error {status}</Text>
            <Heading id="error-title" render={<h1 />}>
              {title}
            </Heading>
            <EmptyDescription>{detail}</EmptyDescription>
          </EmptyHeader>
          <EmptyContent>
            <HStack>
              {canRetry && (
                <Button
                  onClick={() => window.location.assign(window.location.href)}
                >
                  Try again
                </Button>
              )}
              <Button
                variant={canRetry ? "outline" : "default"}
                render={<a aria-label="Go to Workspaces" href="/workspaces" />}
              >
                Go to Workspaces
              </Button>
            </HStack>
          </EmptyContent>
        </Empty>
      </Stack>
    </Box>
  )
}
