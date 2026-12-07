import type { InertiaFormProps } from "@inertiajs/react"

import { useState, type RefObject } from "react"

import { Box } from "@/components/ui/box"
import { Button } from "@/components/ui/button"
import { Input } from "@/components/ui/input"
import { Label } from "@/components/ui/label"
import { Text } from "@/components/ui/text"

import type { TaskDraft, WorkspaceData } from "./domain"

import { styles } from "./editor.styles"
import { reviewQuickAdd } from "./quick-add"

export function TaskNameField({
  data,
  editing,
  form,
  inputRef,
}: {
  data: Pick<WorkspaceData, "projects" | "labels">
  editing: boolean
  form: InertiaFormProps<TaskDraft>
  inputRef: RefObject<HTMLInputElement | null>
}) {
  const [message, setMessage] = useState("")
  const fields = form.data
  const canQuickAdd = !editing && fields.parent_id === null

  function review() {
    const result = reviewQuickAdd(fields, data, new Date())

    if (result.draft) {
      form.setData(result.draft)
      setMessage("Review or change the fields below before you add the task.")
    } else {
      setMessage(`${result.message} Task name and fields kept as entered.`)
    }
  }

  return (
    <Box xstyle={styles.field}>
      <Label htmlFor="task-title">Task name</Label>
      <Input
        id="task-title"
        ref={inputRef}
        value={fields.title}
        required
        maxLength={255}
        placeholder="What needs to get done?"
        aria-describedby={canQuickAdd ? "quick-add-help" : undefined}
        onChange={(event) => {
          form.setData("title", event.target.value)
          setMessage("")
        }}
      />
      {canQuickAdd && (
        <>
          <Text id="quick-add-help" size="small" tone="muted">
            Try: Call Sam tomorrow at 3pm every week p1 #Work @Calls. After the
            name, use today, tomorrow, or a weekday; at 3pm or at 15:00; every
            day, every week, or every month; and p1 to p4. Use #Project and
            @Label with existing names. Quote names with spaces: #&quot;Road
            Map&quot;. Time or repeat without a date uses the selected date or
            today.
          </Text>
          <Button
            type="button"
            variant="outline"
            size="sm"
            disabled={!fields.title.trim() || form.processing}
            onClick={review}
          >
            Review Quick Add
          </Button>
          <Text role="status" size="small" tone="muted" xstyle={styles.wrap}>
            {message}
          </Text>
        </>
      )}
    </Box>
  )
}
