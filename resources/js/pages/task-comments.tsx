import { Form, Head, Link } from "@inertiajs/react"
import * as stylex from "@stylexjs/stylex"
import { useId, useState } from "react"

import { StandalonePage, standaloneStyles } from "@/components/standalone-page"
import { Box } from "@/components/ui/box"
import { Button } from "@/components/ui/button"
import { Heading } from "@/components/ui/heading"
import { HStack } from "@/components/ui/hstack"
import { Label } from "@/components/ui/label"
import { Stack } from "@/components/ui/stack"
import { Text } from "@/components/ui/text"
import { Textarea } from "@/components/ui/textarea"
import { tokens } from "@/styles/tokens.stylex"
import { formatDate } from "@/workspace/domain"

const styles = stylex.create({
  thread: { listStyle: "none", padding: 0, margin: 0 },
  comment: {
    paddingBlock: `calc(${tokens["--spacing"]} * 3)`,
    borderBlockStart: `1px solid ${tokens["--border"]}`,
  },
})

interface Comment {
  id: string
  body: string
  authorName: string
  createdAt: string
  canManage: boolean
}

export function TaskComments({
  comments,
  commentsPath,
  taskTitle,
  workspacePath,
}: {
  comments: Comment[]
  commentsPath: string
  taskTitle: string
  workspacePath: string
}) {
  return (
    <StandalonePage
      titleId="task-comments-title"
      actions={
        <Button variant="outline" render={<Link href={workspacePath} />}>
          Back to workspace
        </Button>
      }
    >
      <Head title="Task comments · Todo" />
      <Stack>
        <Heading
          id="task-comments-title"
          render={<h1>Task comments</h1>}
          xstyle={standaloneStyles.title}
        />
        <Text>{taskTitle}</Text>
        {comments.length === 0 ? (
          <Text tone="muted">No comments yet.</Text>
        ) : (
          <Box
            render={<ul {...stylex.props(styles.thread)} />}
            aria-label="Comments"
          >
            {comments.map((comment) => (
              <CommentItem
                key={comment.id}
                comment={comment}
                path={`${commentsPath}/${comment.id}`}
              />
            ))}
          </Box>
        )}
        <CommentForm path={commentsPath} />
      </Stack>
    </StandalonePage>
  )
}

function CommentItem({ comment, path }: { comment: Comment; path: string }) {
  const [action, setAction] = useState<"edit" | "delete" | null>(null)

  return (
    <Box render={<li {...stylex.props(styles.comment)} />}>
      <Stack>
        <Text size="small">
          <strong>{comment.authorName}</strong>
          {" · "}
          <time dateTime={comment.createdAt}>
            {formatDate(new Date(comment.createdAt), {
              dateStyle: "medium",
              timeStyle: "short",
            })}
          </time>
        </Text>
        {action === "edit" ? (
          <CommentForm
            path={path}
            edit={{ body: comment.body, close: () => setAction(null) }}
          />
        ) : (
          <>
            <Text variant="note">{comment.body}</Text>
            {comment.canManage &&
              (action === "delete" ? (
                <Form
                  method="delete"
                  action={path}
                  options={{ preserveScroll: true }}
                >
                  {({ processing }) => (
                    <HStack>
                      <Button
                        type="submit"
                        size="sm"
                        variant="destructive"
                        disabled={processing}
                      >
                        Confirm delete comment
                      </Button>
                      <Button
                        type="button"
                        size="sm"
                        variant="outline"
                        disabled={processing}
                        onClick={() => setAction(null)}
                      >
                        Cancel
                      </Button>
                    </HStack>
                  )}
                </Form>
              ) : (
                <HStack>
                  <Button
                    type="button"
                    size="sm"
                    variant="outline"
                    onClick={() => setAction("edit")}
                  >
                    Edit comment
                  </Button>
                  <Button
                    type="button"
                    size="sm"
                    variant="outline"
                    onClick={() => setAction("delete")}
                  >
                    Delete comment
                  </Button>
                </HStack>
              ))}
          </>
        )}
      </Stack>
    </Box>
  )
}

function CommentForm({
  path,
  edit,
}: {
  path: string
  edit?: { body: string; close: () => void }
}) {
  const id = useId()
  const errorId = `${id}-error`

  return (
    <Form
      method={edit ? "patch" : "post"}
      action={path}
      onSuccess={edit?.close}
      resetOnSuccess={!edit}
      options={{ preserveScroll: true }}
    >
      {({ errors, processing }) => (
        <Stack>
          <Label htmlFor={id}>{edit ? "Edit comment" : "New comment"}</Label>
          <Textarea
            id={id}
            name="body"
            defaultValue={edit?.body}
            required
            maxLength={5000}
            aria-invalid={Boolean(errors.body)}
            aria-describedby={errors.body ? errorId : undefined}
          />
          {errors.body && (
            <Text id={errorId} tone="destructive" role="alert">
              {errors.body}
            </Text>
          )}
          <HStack>
            <Button type="submit" disabled={processing}>
              {edit ? "Save comment" : "Add comment"}
            </Button>
            {edit && (
              <Button
                type="button"
                variant="outline"
                disabled={processing}
                onClick={edit.close}
              >
                Cancel
              </Button>
            )}
          </HStack>
        </Stack>
      )}
    </Form>
  )
}
