import { useId, useRef, useState } from "react"

import { Box } from "@/components/ui/box"
import { Button } from "@/components/ui/button"
import { Input } from "@/components/ui/input"
import { Label } from "@/components/ui/label"
import { Text } from "@/components/ui/text"
import { Textarea } from "@/components/ui/textarea"

import { styles } from "./editor.styles"
import {
  browserCaptureModel,
  captureErrorMessage,
  captureTextLimit,
  readCaptureFile,
  suggestTaskTitles,
  type CaptureContent,
} from "./task-capture-model"

export function TaskCapture({
  editing,
  parentId,
  onUse,
}: {
  editing: boolean
  parentId: string | null
  onUse: (title: string) => void
}) {
  const [open, setOpen] = useState(false)
  const panelId = useId()

  if (editing || parentId !== null) return null

  return (
    <Box xstyle={styles.field}>
      <Button
        type="button"
        variant="outline"
        aria-expanded={open}
        aria-controls={open ? panelId : undefined}
        onClick={() => setOpen(!open)}
      >
        {open ? "Close AI capture" : "Capture with AI"}
      </Button>
      {open && (
        <CapturePanel
          id={panelId}
          onUse={(title) => {
            setOpen(false)
            onUse(title)
          }}
        />
      )}
    </Box>
  )
}

function CapturePanel({
  id,
  onUse,
}: {
  id: string
  onUse: (title: string) => void
}) {
  const [supported] = useState(() => Boolean(browserCaptureModel()))
  const [text, setText] = useState("")
  const [file, setFile] = useState<CaptureContent>()
  const [reading, setReading] = useState(false)
  const [fileError, setFileError] = useState(false)
  const [busy, setBusy] = useState(false)
  const [status, setStatus] = useState("")
  const [titles, setTitles] = useState<string[]>([])
  const request = useRef<AbortController | null>(null)
  const fileInput = useRef<HTMLInputElement>(null)

  const [attachPanel] = useState(
    () =>
      function attach(element: HTMLDivElement | null) {
        if (element) return () => request.current?.abort()
      },
  )

  function clearSourceFile() {
    setFile(undefined)
    setFileError(false)
    setStatus("")
    setTitles([])
  }

  function removeFile() {
    if (fileInput.current) fileInput.current.value = ""

    clearSourceFile()
  }

  async function chooseFile(input: HTMLInputElement) {
    const selected = input.files?.[0]
    clearSourceFile()

    if (!selected) return

    setReading(true)

    try {
      setFile(await readCaptureFile(selected))
    } catch (error) {
      setFileError(true)
      setStatus(captureErrorMessage(error, "Could not read the selected file."))
    } finally {
      setReading(false)
    }
  }

  async function generate() {
    const source = file ?? { type: "text", value: text }

    if (
      request.current ||
      reading ||
      fileError ||
      (source.type === "text" && !source.value.trim())
    )
      return

    const controller = new AbortController()
    request.current = controller

    const signal = AbortSignal.any([
      controller.signal,
      AbortSignal.timeout(120_000),
    ])

    setBusy(true)
    setTitles([])
    setStatus("Preparing Chrome’s on-device model…")

    try {
      const suggestions = await suggestTaskTitles(source, signal, setStatus)
      setTitles(suggestions)
      setStatus(
        suggestions.length > 0
          ? "Choose a suggestion to replace the task name. You can edit it before saving."
          : "No tasks found in this source.",
      )
    } catch (error) {
      if (!controller.signal.aborted) {
        setStatus(
          signal.aborted
            ? "Chrome’s model took too long. Try again or add the task manually."
            : captureErrorMessage(
                error,
                "Could not generate suggestions. Try again or add the task manually.",
              ),
        )
      }
    } finally {
      request.current = null
      setBusy(false)
    }
  }

  function stop() {
    request.current?.abort()
    setStatus("Generation stopped.")
  }

  if (!supported)
    return (
      <Text id={id} size="small" role="status">
        On-device AI is not available in this browser. Add the task manually.
      </Text>
    )

  return (
    <Box id={id} ref={attachPanel} xstyle={styles.section}>
      <Text size="small">
        Use an English source. Chrome processes it on this device and may need
        to download its model first.
      </Text>
      <Box xstyle={styles.field}>
        <Label htmlFor={`${id}-text`}>Source text</Label>
        <Textarea
          id={`${id}-text`}
          size="sm"
          rows={3}
          xstyle={styles.captureText}
          value={text}
          disabled={busy || reading || Boolean(file)}
          aria-describedby={`${id}-text-limit`}
          onChange={(event) => {
            removeFile()
            setText(event.target.value.slice(0, captureTextLimit + 1))
          }}
        />
        <Text id={`${id}-text-limit`} size="small">
          Up to 4,000 characters.
        </Text>
      </Box>
      <Box xstyle={styles.field}>
        <Label htmlFor={`${id}-file`}>Local file</Label>
        <Input
          id={`${id}-file`}
          ref={fileInput}
          type="file"
          accept=".txt,.png"
          disabled={busy || reading}
          aria-describedby={`${id}-file-types`}
          onChange={(event) => void chooseFile(event.currentTarget)}
        />
        <Text id={`${id}-file-types`} size="small">
          UTF-8 .txt (up to 4,000 characters) or PNG (up to 2 MiB and 2,048 ×
          2,048 pixels). A file takes the place of pasted text.
        </Text>
        {(file !== undefined || fileError) && (
          <Button
            type="button"
            variant="outline"
            disabled={busy}
            onClick={removeFile}
          >
            Remove file
          </Button>
        )}
      </Box>
      {busy ? (
        <Button type="button" variant="outline" onClick={stop}>
          Stop generating
        </Button>
      ) : (
        <Button
          type="button"
          variant="outline"
          disabled={reading || fileError || (!file && !text.trim())}
          onClick={() => void generate()}
        >
          Suggest tasks
        </Button>
      )}
      <Text size="small" role="status">
        {reading ? "Reading the file…" : status}
      </Text>
      {titles.length > 0 && (
        <Box render={<ul />} xstyle={styles.results}>
          {titles.map((title) => (
            <Box render={<li />} key={title}>
              <Button
                type="button"
                variant="outline"
                aria-label={`Use suggestion: ${title}`}
                xstyle={styles.result}
                onClick={() => onUse(title)}
              >
                {title}
              </Button>
            </Box>
          ))}
        </Box>
      )}
    </Box>
  )
}
