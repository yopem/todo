import { Head, Link } from "@inertiajs/react"
import * as stylex from "@stylexjs/stylex"

import { StandalonePage, standaloneStyles } from "@/components/standalone-page"
import { Box } from "@/components/ui/box"
import { Button } from "@/components/ui/button"
import { Heading } from "@/components/ui/heading"
import { HStack } from "@/components/ui/hstack"
import { Stack } from "@/components/ui/stack"
import { Text } from "@/components/ui/text"
import { tokens } from "@/styles/tokens.stylex"

const styles = stylex.create({
  events: {
    padding: 0,
    margin: 0,
    listStyle: "none",
  },
  event: {
    borderBlockEnd: `1px solid ${tokens["--border"]}`,
    paddingBlock: `calc(${tokens["--spacing"]} * 3)`,
    overflowWrap: "anywhere",
  },
})

const actions = {
  created: "Created",
  updated: "Edited",
  completed: "Completed",
  reopened: "Reopened",
  trashed: "Moved to Trash",
  restored: "Restored",
} as const

interface ActivityEvent {
  id: number
  taskTitle: string
  actorName: string | null
  capturedAt: string
  action: keyof typeof actions
}

export function TaskActivity({
  events,
  next,
  showLatest,
  workspaceId,
  workspaceName,
}: {
  events: ActivityEvent[]
  next: number | null
  showLatest: boolean
  workspaceId: string
  workspaceName: string
}) {
  const base = `/workspaces/${workspaceId}`
  const activity = `${base}/activity`

  return (
    <StandalonePage
      titleId="task-activity-title"
      actions={
        <Button variant="outline" render={<Link href={`${base}/today`} />}>
          Back to workspace
        </Button>
      }
    >
      <Head title={`Activity · ${workspaceName} · Todo`} />
      <Stack>
        <Box>
          <Heading
            id="task-activity-title"
            render={<h1>Task activity</h1>}
            xstyle={standaloneStyles.title}
          />
          <Text tone="muted" size="small">
            {workspaceName}
          </Text>
        </Box>
        {events.length === 0 ? (
          <Text tone="muted">No task activity on this page.</Text>
        ) : (
          <Box
            render={<ol {...stylex.props(styles.events)} />}
            role="list"
            aria-label="Task activity"
          >
            {events.map((event) => (
              <Box
                render={<li {...stylex.props(styles.event)} />}
                key={event.id}
              >
                <Text>
                  {actions[event.action]}: {event.taskTitle}
                </Text>
                <Text tone="muted" size="small">
                  <time dateTime={event.capturedAt}>
                    {event.capturedAt.slice(0, 16).replace("T", " ")} UTC
                  </time>
                  {event.actorName && ` · ${event.actorName}`}
                </Text>
              </Box>
            ))}
          </Box>
        )}
        <HStack>
          {showLatest && (
            <Button variant="outline" render={<Link href={activity} />}>
              Latest activity
            </Button>
          )}
          {next !== null && (
            <Button
              variant="outline"
              render={<Link href={`${activity}?before=${next}`} />}
            >
              Older activity
            </Button>
          )}
        </HStack>
      </Stack>
    </StandalonePage>
  )
}
